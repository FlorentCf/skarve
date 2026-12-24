//! Longitudes that mean the same place, such as -10 and 350.
//!
//! Climate data often run from 0 to 360 degrees, while zones mostly have longitudes from -180 to
//! 180. Zones and rasters may use either, and a zone may cross the edge of a raster that goes
//! around the globe.
use crate::{
    coverage::clip,
    model::{Grid, check_cancel},
    proj_native::authority_and_code,
    shape::{Ring, Shape},
    shape_check::Checker,
};
use anyhow::{Result, bail, ensure};
use geo::Coord;
use serde_json::Value;
use std::sync::atomic::AtomicBool;

/// Degrees once around the globe.
pub(crate) const TURN: f64 = 360.;
/// Longitudes and latitudes may exceed their limits by this many degrees (about 10 cm). Published
/// boundaries contain values such as 180.00000000000003.
pub(crate) const TOLERANCE: f64 = 1e-6;
/// A zone that reaches beyond the edge of a raster by less than this many degrees (about 0.1 mm)
/// does so because of rounding. That part is not looked for at the other end of the raster.
pub(crate) const NOISE: f64 = 1e-9;

/// The longitudes and latitudes of a raster.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Longitudes {
    west: f64,
    east: f64,
    south: f64,
    north: f64,
}

/// All longitudes and latitudes.
pub(crate) const GLOBE: Longitudes = Longitudes {
    west: -180.,
    east: 180.,
    south: -90.,
    north: 90.,
};

impl Longitudes {
    /// `None` if the raster is not in degrees.
    pub fn of(grid: &Grid) -> Option<Self> {
        if !are_degrees(&grid.crs) {
            return None;
        }
        let (width, height) = (grid.width as f64, grid.height as f64);
        let corners = [(0., 0.), (width, 0.), (0., height), (width, height)];
        let corners = corners.map(|(x, y)| grid.pixel_to_world(x, y));
        let least = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
        let most = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
        let (x, y) = (corners.map(|c| c.0), corners.map(|c| c.1));
        Some(Self {
            west: least(x),
            east: most(x),
            south: least(y),
            north: most(y),
        })
    }

    /// Move each part of a zone to where the raster has its longitudes. A part that belongs to
    /// both ends of the raster is then there twice. Returns whether the zone was changed.
    pub fn bring(
        &self,
        zone: &mut Shape,
        checker: &mut Checker,
        cancel: &AtomicBool,
    ) -> Result<bool> {
        let Some((lo, hi)) = zone.bounds() else {
            return Ok(false);
        };
        self.check(zone, lo, hi)?;
        // Some rasters have a CRS in degrees by mistake.
        let is_globe = self.west >= -1.5 * TURN && self.east <= 2. * TURN;
        if !is_globe
            || self.has(lo.x, hi.x, 0.)
            || self.turns(lo.x, hi.x).iter().all(|&turn| turn == 0.)
        {
            return Ok(false);
        }
        check_cancel(cancel)?;
        let given = std::mem::take(zone);
        let mut rings = &given.rings[..];
        let mut part = 0;
        while let Some(&Ring { part: name, .. }) = rings.first() {
            let count = rings.iter().take_while(|r| r.part == name).count();
            let (these, others) = rings.split_at(count);
            rings = others;
            let outer = given.ring(&these[0]).iter();
            let lo = outer.clone().fold(f64::INFINITY, |x, p| x.min(p.x));
            let hi = outer.fold(f64::NEG_INFINITY, |x, p| x.max(p.x));
            ensure!(
                hi - lo <= TURN + 2. * TOLERANCE,
                "geographic bounds exceeded: the zone reaches from longitude {lo} to {hi}, which \
                 is more than once around the globe"
            );
            let mut turns = self.turns(lo, hi);
            // A raster that goes around the globe and a bit further has some places twice. Only
            // one of them counts.
            let mut clips = false;
            if self.east - self.west > TURN + NOISE {
                if let Some(&turn) = turns.iter().find(|&&turn| self.has(lo, hi, turn)) {
                    turns = vec![turn];
                } else {
                    clips = true;
                }
            }
            if turns.is_empty() {
                turns.push(0.);
            }
            for (i, turn) in turns.into_iter().enumerate() {
                for ring in these {
                    let mut points = given.ring(ring).to_vec();
                    points.iter_mut().for_each(|p| p.x += turn * TURN);
                    if clips {
                        points = clip(&points, 0, self.west, true);
                        points = clip(&points, 0, self.west + TURN, false);
                        points.extend(points.first().copied());
                    }
                    zone.push_ring(points, part, ring.hole);
                    if let Some(ring) = zone.rings.last_mut() {
                        ring.copy = i > 0 && !clips;
                    }
                }
                part += 1;
            }
        }
        // For example parts from longitude 175 to 185 and from -180 to -175.
        if hi.x - lo.x > TURN + NOISE && checker.check(zone, cancel)?.is_err() {
            bail!(
                "invalid polygon: parts overlap, because longitudes that differ by 360 degrees \
                 mean the same place"
            );
        }
        Ok(true)
    }

    /// Whether the raster has a part from one longitude to another if that is moved around the
    /// globe some times.
    fn has(&self, lo: f64, hi: f64, turn: f64) -> bool {
        lo + turn * TURN >= self.west - NOISE && hi + turn * TURN <= self.east + NOISE
    }

    /// How many times a part can be moved around the globe to lie on the raster.
    fn turns(&self, lo: f64, hi: f64) -> Vec<f64> {
        let first = ((self.west + NOISE - hi) / TURN).ceil() as i64;
        let last = ((self.east - NOISE - lo) / TURN).floor() as i64;
        (first..=last).map(|turn| turn as f64).collect()
    }

    /// Refuse a zone that is not in degrees, or that can be understood in two ways.
    pub fn check(&self, zone: &Shape, lo: Coord<f64>, hi: Coord<f64>) -> Result<()> {
        for p in [lo, hi] {
            ensure!(
                p.x >= self.west.min(-1.5 * TURN) - TOLERANCE
                    && p.x <= self.east.max(1.5 * TURN) + TOLERANCE
                    && p.y >= self.south.min(-90.) - TOLERANCE
                    && p.y <= self.north.max(90.) + TOLERANCE,
                "geographic bounds exceeded: the zone reaches ({}, {}), which is not a longitude \
                 and latitude",
                p.x,
                p.y
            );
        }
        if hi.x - lo.x <= 180. {
            return Ok(());
        }
        check_edges(zone)
    }
}

/// Refuse edges that may be meant to go the shorter way over the antimeridian.
pub(crate) fn check_edges(zone: &Shape) -> Result<()> {
    for ring in &zone.rings {
        for edge in zone.ring(ring).windows(2) {
            let width = (edge[1].x - edge[0].x).abs();
            // An edge all the way around the globe is no shortcut, and neither is one along a
            // pole.
            ensure!(
                width <= 180.
                    || width >= TURN - 2. * TOLERANCE
                    || edge.iter().all(|p| p.y.abs() >= 90. - NOISE),
                "antimeridian edge unsupported: the edge from longitude {} to {} is longer than \
                 180 degrees; split the zone at the antimeridian, or give longitudes beyond it, \
                 such as 181",
                edge[0].x,
                edge[1].x
            );
        }
    }
    Ok(())
}

/// Give long edges corners in between. Repairing a zone leaves out corners on a straight line, so
/// that an edge along a parallel could look like a shortcut.
pub(crate) fn divide_edges(zone: &mut Shape) {
    let width = |edge: &[Coord<f64>]| (edge[1].x - edge[0].x).abs();
    if zone.points.windows(2).all(|edge| width(edge) <= 90.) {
        return;
    }
    let given = std::mem::take(zone);
    for ring in &given.rings {
        let points = given.ring(ring);
        let divided = points.windows(2).flat_map(|edge| {
            let count = (width(edge) / 90.).ceil().max(1.) as u32;
            let step = edge[1] - edge[0];
            (0..count).map(move |i| edge[0] + step * (f64::from(i) / f64::from(count)))
        });
        zone.push_ring(divided.chain(points.last().copied()), ring.part, ring.hole);
    }
}

/// Whether the coordinates of a CRS are longitudes and latitudes in degrees.
pub(crate) fn are_degrees(crs: &str) -> bool {
    let crs = crs.trim();
    if let Some((authority, code)) = authority_and_code(crs) {
        return if authority.eq_ignore_ascii_case("EPSG") {
            let code = code.parse::<u16>();
            // The first codes are not in degrees, the next ones are, and so on.
            code.is_ok_and(|code| BORDERS.partition_point(|&border| border <= code) % 2 == 1)
        } else {
            let code = code.to_ascii_uppercase();
            ["CRS84", "CRS84H", "CRS83", "CRS27", "84"].contains(&code.as_str())
        };
    }
    if crs.starts_with('{') {
        return serde_json::from_str(crs).is_ok_and(|crs| projjson_has_degrees(&crs));
    }
    if crs.contains("+proj=") {
        let value = |key| {
            let mut words = crs.split_whitespace();
            words.find_map(|word| word.strip_prefix(key))
        };
        let is_plain = |name| matches!(name, Some("longlat" | "latlong" | "lonlat" | "latlon"));
        return is_plain(value("+proj="))
            || value("+proj=") == Some("ob_tran") && is_plain(value("+o_proj="));
    }
    wkt_unit(crs).is_some_and(|unit| (unit - 1_f64.to_radians()).abs() < 1e-9)
}

fn projjson_has_degrees(crs: &Value) -> bool {
    match crs["type"].as_str() {
        Some("GeographicCRS" | "DerivedGeographicCRS" | "GeodeticCRS") => {
            let axes = &crs["coordinate_system"];
            axes["subtype"] == "ellipsoidal" && axes["axis"][0]["unit"] == "degree"
        }
        Some("CompoundCRS") => projjson_has_degrees(&crs["components"][0]),
        Some("BoundCRS") => projjson_has_degrees(&crs["source_crs"]),
        _ => false,
    }
}

/// The unit of longitudes and latitudes in WKT, in radians. `None` if the coordinates are
/// something else.
fn wkt_unit(wkt: &str) -> Option<f64> {
    let text: String = wkt.split_whitespace().collect();
    let text = text
        .replace('(', "[")
        .replace(')', "]")
        .to_ascii_uppercase();
    let first = |names: &[&str]| names.iter().filter_map(|name| text.find(name)).min();
    let start = first(&[
        "GEOGCS[",
        "GEOGCRS[",
        "GEOGRAPHICCRS[",
        "GEODCRS[",
        "GEODETICCRS[",
    ])?;
    let others = [
        "PROJCS[",
        "PROJCRS[",
        "PROJECTEDCRS[",
        "LOCAL_CS[",
        "ENGCRS[",
    ];
    if first(&others).is_some_and(|other| other < start) {
        return None;
    }
    let mut text = &text[start..];
    if !text.starts_with("GEOGCS[") {
        // In WKT2, the unit of the prime meridian comes first.
        text = &text[text.find("CS[ELLIPSOIDAL")?..];
    }
    let after_name = text.split("UNIT[\"").nth(1)?.split_once("\",")?.1;
    after_name.split([',', ']']).next()?.parse().ok()
}

/// Of all EPSG codes, those from the first to before the second number, from the third to before
/// the fourth one, and so on, have longitudes and latitudes in degrees. This is from version
/// 12.029 of the EPSG dataset, and codes that it does not use may be on either side.
const BORDERS: [u16; 736] = [
    3819, 3822, 3823, 3825, 3888, 3890, 3906, 3907, 4001, 4026, 4027, 4035, 4036, 4037, 4040, 4048,
    4052, 4056, 4074, 4076, 4080, 4082, 4120, 4125, 4127, 4140, 4141, 4172, 4173, 4185, 4188, 4217,
    4218, 4226, 4227, 4228, 4229, 4234, 4236, 4260, 4261, 4287, 4288, 4290, 4292, 4294, 4295, 4296,
    4297, 4327, 4347, 4348, 4463, 4464, 4466, 4467, 4469, 4471, 4472, 4473, 4475, 4476, 4480, 4481,
    4482, 4484, 4490, 4491, 4555, 4556, 4557, 4559, 4600, 4634, 4635, 4647, 4657, 4766, 4801, 4807,
    4808, 4810, 4813, 4816, 4817, 4819, 4820, 4821, 4823, 4825, 4883, 4884, 4885, 4886, 4887, 4888,
    4889, 4890, 4891, 4892, 4893, 4894, 4895, 4896, 4898, 4899, 4900, 4901, 4903, 4905, 4907, 4908,
    4909, 4910, 4921, 4922, 4923, 4924, 4925, 4926, 4927, 4928, 4929, 4930, 4931, 4932, 4933, 4934,
    4935, 4936, 4937, 4938, 4939, 4940, 4941, 4942, 4943, 4944, 4945, 4946, 4947, 4948, 4949, 4950,
    4951, 4952, 4953, 4954, 4955, 4956, 4957, 4958, 4959, 4960, 4961, 4962, 4963, 4964, 4965, 4966,
    4967, 4968, 4969, 4970, 4971, 4972, 4973, 4974, 4975, 4976, 4977, 4978, 4979, 4980, 4981, 4982,
    4983, 4984, 4985, 4986, 4987, 4988, 4989, 4990, 4991, 4992, 4993, 4994, 4995, 4996, 4997, 4998,
    4999, 5000, 5012, 5014, 5132, 5133, 5228, 5234, 5245, 5247, 5251, 5253, 5263, 5265, 5323, 5325,
    5340, 5341, 5342, 5343, 5353, 5355, 5359, 5361, 5364, 5366, 5370, 5374, 5380, 5382, 5392, 5394,
    5451, 5452, 5464, 5465, 5467, 5468, 5488, 5490, 5498, 5501, 5524, 5528, 5545, 5547, 5560, 5562,
    5592, 5594, 5628, 5629, 5681, 5682, 5830, 5831, 5885, 5887, 5942, 5943, 6134, 6136, 6144, 6145,
    6207, 6208, 6310, 6312, 6318, 6320, 6321, 6323, 6324, 6326, 6349, 6350, 6364, 6366, 6649, 6650,
    6667, 6669, 6696, 6701, 6705, 6707, 6782, 6784, 6881, 6884, 6892, 6893, 6894, 6895, 6917, 6918,
    6979, 6981, 6982, 6984, 6986, 6988, 6989, 6991, 7034, 7043, 7072, 7074, 7084, 7089, 7133, 7134,
    7135, 7137, 7138, 7140, 7372, 7374, 7404, 7405, 7406, 7407, 7408, 7411, 7414, 7415, 7423, 7424,
    7657, 7658, 7659, 7660, 7661, 7662, 7663, 7664, 7665, 7666, 7678, 7679, 7680, 7681, 7682, 7684,
    7685, 7687, 7797, 7799, 7816, 7817, 7843, 7845, 7880, 7882, 7885, 7887, 7900, 7913, 7915, 7916,
    7917, 7918, 7919, 7920, 7921, 7922, 7923, 7924, 7925, 7926, 7927, 7928, 7929, 7930, 7931, 7932,
    8042, 8044, 8085, 8087, 8231, 8233, 8235, 8238, 8239, 8241, 8244, 8247, 8248, 8250, 8251, 8253,
    8254, 8256, 8349, 8352, 8360, 8361, 8399, 8400, 8403, 8404, 8426, 8429, 8430, 8432, 8449, 8450,
    8542, 8543, 8544, 8546, 8684, 8686, 8694, 8695, 8698, 8700, 8817, 8819, 8860, 8861, 8888, 8889,
    8899, 8903, 8906, 8908, 8916, 8917, 8918, 8919, 8920, 8921, 8922, 8923, 8924, 8925, 8926, 8927,
    8928, 8929, 8930, 8931, 8932, 8933, 8934, 8935, 8936, 8937, 8938, 8939, 8940, 8941, 8942, 8943,
    8944, 8945, 8946, 8947, 8948, 8950, 8972, 9001, 9002, 9004, 9005, 9007, 9008, 9010, 9011, 9015,
    9016, 9020, 9053, 9070, 9071, 9073, 9074, 9076, 9139, 9141, 9147, 9149, 9152, 9154, 9183, 9185,
    9248, 9249, 9251, 9252, 9253, 9254, 9267, 9268, 9286, 9287, 9289, 9291, 9293, 9295, 9299, 9300,
    9308, 9310, 9332, 9334, 9364, 9365, 9372, 9373, 9379, 9385, 9403, 9404, 9422, 9451, 9452, 9454,
    9462, 9465, 9469, 9471, 9474, 9476, 9500, 9545, 9546, 9548, 9656, 9658, 9695, 9697, 9701, 9708,
    9723, 9740, 9754, 9759, 9763, 9764, 9776, 9780, 9781, 9786, 9866, 9867, 9871, 9872, 9883, 9884,
    9893, 9894, 9907, 9908, 9924, 9925, 9939, 9940, 9948, 9951, 9964, 9965, 9969, 9970, 9974, 9975,
    9989, 9991, 10156, 10159, 10175, 10176, 10177, 10179, 10185, 10186, 10191, 10192, 10196, 10197,
    10204, 10205, 10209, 10210, 10214, 10215, 10219, 10220, 10224, 10225, 10229, 10230, 10237,
    10238, 10245, 10246, 10249, 10250, 10252, 10253, 10256, 10257, 10260, 10261, 10265, 10266,
    10268, 10269, 10272, 10273, 10277, 10278, 10283, 10285, 10293, 10294, 10298, 10301, 10304,
    10306, 10307, 10308, 10309, 10313, 10318, 10319, 10327, 10329, 10345, 10347, 10355, 10358,
    10365, 10366, 10413, 10415, 10468, 10469, 10474, 10476, 10486, 10489, 10507, 10508, 10545,
    10546, 10553, 10557, 10570, 10572, 10605, 10607, 10623, 10624, 10628, 10629, 10635, 10637,
    10638, 10640, 10643, 10645, 10651, 10660, 10670, 10674, 10679, 10687, 10689, 10693, 10724,
    10726, 10735, 10737, 10738, 10740, 10741, 10743, 10758, 10759, 10761, 10763, 10765, 10766,
    10780, 10782, 10784, 10786, 10790, 10792, 10799, 10801, 10806, 10808, 10826, 10827, 10830,
    10832, 10839, 10850, 10860, 10861, 10865, 10866, 10874, 10876, 10891, 10899, 10904, 10905,
    10909, 10911, 10920, 10921, 10940, 10942, 10951, 10953, 10955, 10957, 10958, 10960, 10967,
    10969, 11000, 11001, 11042, 11044, 11158, 11159, 20001, 20002, 20033, 20034, 20037, 20039,
    20040, 20042, 20043, 20044, 20045, 20047,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::{Covered, Scratch, Zone, tests::Random};
    use serde_json::json;
    use std::collections::BTreeMap;

    fn idle() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn grid(west: f64, pixel: f64, size: [usize; 2], crs: &str) -> Grid {
        Grid {
            width: size[0],
            height: size[1],
            transform: [west, pixel, 0., 60., 0., -pixel],
            crs: crs.into(),
        }
    }

    fn bbox(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
        json!([[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]])
    }

    /// The covered part of each pixel, by row and column, and the area of the zone in pixels.
    fn pixels(grid: &Grid, parts: &[Value]) -> Result<(BTreeMap<(usize, usize), f64>, f64)> {
        let input = json!({"type": "MultiPolygon", "coordinates": parts});
        let zone = Zone::read(&input, grid, usize::MAX, &idle())?;
        let (mut covered, scratch) = (Covered::default(), &mut Scratch::default());
        zone.scan(
            grid,
            zone.window,
            scratch,
            &mut covered,
            usize::MAX,
            &idle(),
        )?;
        assert!(zone.allows(covered.total().0.value()));
        let mut pixels = BTreeMap::new();
        for span in &covered.spans {
            pixels.extend((span.start..span.end).map(|column| ((span.row, column), 1.)));
        }
        for cell in &covered.cells {
            assert!(pixels.insert((cell.row, cell.col), cell.fraction).is_none());
        }
        Ok((pixels, zone.expected.area))
    }

    #[test]
    fn a_crs_in_degrees_is_known_in_any_notation() {
        let wkt1 = r#"GEOGCS["WGS 84",DATUM["WGS_1984",SPHEROID["WGS 84",6378137,298.257223563]],
            PRIMEM["Greenwich",0],UNIT["degree",0.0174532925199433]]"#;
        let esri = r#"GEOGCS["GCS_Mars_2000",DATUM["D_Mars_2000",SPHEROID["Mars_2000_IAU_IAG",
            3396190.0,169.8944472236118]],PRIMEM["Reference_Meridian",0.0],
            UNIT["Degree",0.0174532925199433]]"#;
        let grad = r#"GEOGCRS["NTF (Paris)",DATUM["Nouvelle Triangulation Francaise (Paris)",
            ELLIPSOID["Clarke 1880 (IGN)",6378249.2,293.466021293627,LENGTHUNIT["metre",1]]],
            PRIMEM["Paris",2.5969213,ANGLEUNIT["grad",0.015707963267949]],CS[ellipsoidal,2],
            AXIS["geodetic latitude (Lat)",north,ORDER[1],ANGLEUNIT["UNIT",SIZE]]]"#;
        let geocentric = r#"GEODCRS["WGS 84",DATUM["World Geodetic System 1984",ELLIPSOID["WGS 84",
            6378137,298.257223563,LENGTHUNIT["metre",1]]],PRIMEM["Greenwich",0,
            ANGLEUNIT["degree",0.0174532925199433]],CS[Cartesian,3],
            AXIS["(X)",geocentricX,ORDER[1],LENGTHUNIT["metre",1]]]"#;
        let in_grads = grad.replace("UNIT\",SIZE", "grad\",0.015707963267949");
        let in_degrees = grad.replace("UNIT\",SIZE", "degree (of arc)\",0.0174532925199433");
        let compound =
            format!(r#"COMPD_CS["WGS 84 + EGM2008",{wkt1},VERT_CS["EGM2008",UNIT["metre",1]]]"#);
        let projected =
            format!(r#"PROJCS["UTM",{wkt1},PROJECTION["Transverse_Mercator"],UNIT["metre",1]]"#);
        let bound = format!(r#"BOUNDCRS[SOURCECRS[{in_degrees}],TARGETCRS[{projected}]]"#);
        let json = |kind: &str, unit: &str| {
            json!({"type": kind, "coordinate_system": {"subtype": "ellipsoidal",
                   "axis": [{"unit": unit}]}})
        };
        let several =
            json!({"type": "CompoundCRS", "components": [json("GeographicCRS", "degree")]});
        for crs in [
            "EPSG:4326",
            "epsg:4979",
            "EPSG::4269",
            "EPSG:9518",
            " EPSG:4258 ",
            "+init=epsg:4326",
            "urn:ogc:def:crs:EPSG::4326",
            "http://www.opengis.net/def/crs/EPSG/0/4326",
            "OGC:CRS84",
            "CRS84",
            "urn:ogc:def:crs:OGC:1.3:CRS84",
            "WGS84",
            "+proj=longlat +a=6371229 +no_defs",
            "+proj=latlong +datum=WGS84",
            "+proj=ob_tran +o_proj=longlat +o_lat_p=39.25 +lon_0=18 +to_meter=0.0174532925199433",
            wkt1,
            esri,
            &in_degrees,
            &compound,
            &bound,
            &json("GeographicCRS", "degree").to_string(),
            &several.to_string(),
        ] {
            assert!(are_degrees(crs), "{crs}");
        }
        for crs in [
            "",
            "EPSG:32631",
            "EPSG:3857",
            "EPSG:4807",
            "EPSG:4978",
            "EPSG:900913",
            "EPSG:x",
            "EPSG:1",
            "ESRI:54009",
            "GEOGCS",
            "Ångström und Größe",
            "+proj=utm +zone=31",
            "+proj=ob_tran +o_proj=moll",
            &in_grads,
            geocentric,
            &projected,
            "{",
            &json("GeographicCRS", "grad").to_string(),
            &json("ProjectedCRS", "metre").to_string(),
        ] {
            assert!(!are_degrees(crs), "{crs}");
        }
        assert!(BORDERS.is_sorted());
    }

    #[test]
    fn a_zone_is_found_at_its_longitudes_on_any_raster() {
        // Three that go around the globe, one whose first and last columns are at the same place,
        // and one of the Pacific.
        let rasters = [
            (-180., 144),
            (0., 144),
            (-1.25, 144),
            (-181.25, 145),
            (120., 64),
        ];
        let mut random = Random(1);
        let mut number = |lo: f64, hi: f64| random.float(lo, hi);
        let (mut twice, mut last) = (0, 0);
        for round in 0..400 {
            // Between -360 and 540 degrees, and up to one turn wide.
            let (x, y) = (number(-180., 360.), number(-50., 50.));
            let wide = if round % 4 == 0 { 360. } else { 40. };
            let (width, height) = (number(0.01, wide), number(0.01, 30.));
            let left = x - width / 2.;
            // The upper and the lower edge have corners in between, so that none is too long.
            let mut ring = Vec::new();
            for i in 0..=4 {
                ring.push([
                    left + width * f64::from(i) / 4.,
                    y - height * number(0.6, 1.),
                ]);
            }
            for i in (0..=4).rev() {
                ring.push([
                    left + width * f64::from(i) / 4.,
                    y - height * number(0., 0.4),
                ]);
            }
            ring.push(ring[0]);
            let hole = bbox(
                left + width * 0.45,
                y - height * 0.55,
                left + width * 0.55,
                y - height * 0.45,
            );
            let part = json!([ring, hole[0]]);
            for (west, columns) in rasters {
                let raster = grid(west, 2.5, [columns, 48], "EPSG:4326");
                let (found, area) = pixels(&raster, std::slice::from_ref(&part)).unwrap();
                // The same pixels without longitudes, from two turns before the raster to two
                // turns after it.
                let plain = grid(west - 720., 2.5, [columns + 4 * 144, 48], "EPSG:3857");
                let (all, whole) = pixels(&plain, std::slice::from_ref(&part)).unwrap();
                assert!((area - whole).abs() <= 1e-9 * whole, "{area} {whole}");
                let mut expected = BTreeMap::new();
                for ((row, column), fraction) in all {
                    *expected.entry((row, column % 144)).or_insert(0.) += fraction;
                }
                let mut places = BTreeMap::new();
                for (&(row, column), fraction) in &found {
                    *places.entry((row, column % 144)).or_insert(0.) += fraction;
                }
                expected.retain(|&(_, column), _| column < columns);
                for place in expected.keys().chain(places.keys()) {
                    let [found, expected] = [&places, &expected]
                        .map(|pixels: &BTreeMap<_, f64>| pixels.get(place).copied().unwrap_or(0.));
                    assert!(
                        (found - expected).abs() < 1e-9,
                        "{west} {place:?} {found} {expected} {ring:?}"
                    );
                }
                let bounds = found.keys().map(|k| k.1);
                let reach = bounds.clone().max().unwrap_or(0) - bounds.min().unwrap_or(0);
                twice += usize::from(reach as f64 * 2.5 > width + 5.);
                last += usize::from(columns == 145 && found.keys().any(|k| k.1 == 144));
            }
        }
        assert!(twice > 100 && last > 0, "{twice} {last}");
    }

    #[test]
    fn a_zone_that_can_be_understood_in_two_ways_is_refused() {
        let world = grid(-180., 1., [360, 120], "EPSG:4326");
        let climate = grid(0., 1., [360, 120], "EPSG:4326");
        let sum =
            |grid: &Grid, parts: &[Value]| -> f64 { pixels(grid, parts).unwrap().0.values().sum() };
        for (parts, expected) in [
            (vec![bbox(-180., -60., 180., 60.)], 43_200.),
            (vec![bbox(0., -60., 360., 60.)], 43_200.),
            (vec![bbox(-180.0000001, 0., 180., 10.)], 3600.),
            (vec![bbox(-10., 0., 10., 10.)], 200.),
            (
                vec![bbox(170., 0., 190., 10.), bbox(-170., 0., -160., 10.)],
                300.,
            ),
            (
                vec![bbox(350., 0., 370., 10.), bbox(0., 20., 10., 30.)],
                300.,
            ),
        ] {
            assert!((sum(&world, &parts) - expected).abs() < 1e-3, "{parts:?}");
            assert!((sum(&climate, &parts) - expected).abs() < 1e-3, "{parts:?}");
        }
        for (parts, message) in [
            (vec![bbox(560., 0., 570., 5.)], "not a longitude"),
            (vec![bbox(500_000., 0., 500_010., 5.)], "not a longitude"),
            (vec![bbox(0., 89., 1., 91.)], "not a longitude"),
            (vec![bbox(-179., 0., 179., 1.)], "antimeridian"),
            (vec![bbox(-190., 0., 190., 1.)], "more than once"),
            (
                vec![bbox(170., 0., 190., 10.), bbox(-180., 0., -170., 10.)],
                "parts overlap",
            ),
        ] {
            for grid in [&world, &climate] {
                let error = pixels(grid, &parts).unwrap_err().to_string();
                assert!(error.contains(message), "{error}");
            }
        }
        // A projected raster has no such limits, and neither has one with a wrong CRS.
        let meters = grid(-900., 10., [180, 120], "EPSG:3857");
        assert_eq!(sum(&meters, &[bbox(-900., 0., 900., 60.)]), 1080.);
        let wrong = grid(-900., 10., [80, 120], "EPSG:4326");
        assert_eq!(sum(&wrong, &[bbox(-900., 0., -100., 60.)]), 480.);
        assert_eq!(sum(&wrong, &[bbox(-150., 0., 0., 60.)]), 30.);
    }
}
