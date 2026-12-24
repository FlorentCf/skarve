use super::*;
use crate::{
    coverage::{Covered, Scratch, Zone, tests::Random},
    geometry::{prepare_geometry, prepare_whole_geometry, wkb_to_value},
    longitudes::are_degrees,
    model::MAX_BYTES,
};
use serde_json::Value;

const DEGREES: &str = "EPSG:4326";

/// The width of the world in EPSG:3857.
const MERCATOR: f64 = 40_075_016.685_578_49;

static NEVER: AtomicBool = AtomicBool::new(false);

fn grid(crs: &str, left: f64, top: f64, pixel: f64, width: usize, height: usize) -> Grid {
    Grid {
        width,
        height,
        transform: [left, pixel, 0., top, 0., -pixel],
        crs: crs.into(),
    }
}

fn box_of(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
    corners.map(Point::from).to_vec()
}

/// A zone of one part. The first ring is its outline, and the others are holes.
fn zone(rings: &[Vec<Point>]) -> Shape {
    let mut zone = Shape::default();
    for (i, ring) in rings.iter().enumerate() {
        zone.push_ring(ring.iter().copied(), 0, i > 0);
    }
    zone
}

fn json(zone: &Shape) -> Value {
    wkb_to_value(&zone.to_wkb())
}

/// Move a zone to a raster and find the share of each pixel that it covers, row by row.
fn shares(zone: &Shape, from: &str, grid: &Grid) -> Result<(Zone, Vec<f64>)> {
    let input = json(zone);
    let (moved, _) = prepare_geometry(&input, from, grid, true, &NEVER)?;
    covered(&moved, grid)
}

fn covered(zone: &Value, grid: &Grid) -> Result<(Zone, Vec<f64>)> {
    let zone = Zone::read(zone, grid, MAX_BYTES, &NEVER)?;
    let mut covered = Covered::default();
    let window = [0, 0, grid.width, grid.height];
    let mut scratch = Scratch::default();
    zone.scan(grid, window, &mut scratch, &mut covered, usize::MAX, &NEVER)?;
    let mut shares = vec![0.; grid.width * grid.height];
    for cell in &covered.cells {
        shares[cell.row * grid.width + cell.col] += cell.fraction;
    }
    for span in &covered.spans {
        let row = span.row * grid.width;
        shares[row + span.start..row + span.end].fill(1.);
    }
    Ok((zone, shares))
}

/// Once around the globe. After that, the same places come again.
fn turn_of(crs: &str) -> f64 {
    match crs {
        "EPSG:3857" => MERCATOR,
        crs if are_degrees(crs) => TURN,
        _ => 0.,
    }
}

/// Points in each pixel of a raster, and where they are in the CRS of some zones.
struct Points {
    from: String,
    grid: Grid,
    places: Vec<Point>,
}

/// Points along each side of a pixel.
const FINE: usize = 6;

impl Points {
    fn new(from: &str, grid: Grid) -> Self {
        let (columns, rows) = (grid.width * FINE, grid.height * FINE);
        let at = |i: usize| (i as f64 + 0.5) / FINE as f64;
        let points = (0..rows).flat_map(|j| (0..columns).map(move |i| (at(i), at(j))));
        let points: Vec<Point> = points
            .map(|(x, y)| grid.pixel_to_world(x, y).into())
            .collect();
        let mut places = points.clone();
        let mut back = Projection::new(&grid.crs, from).unwrap().unwrap();
        back.apply(&mut places).unwrap();
        // Points beyond the edge of a map come back somewhere else.
        let mut again = places.clone();
        let mut there = Projection::new(from, &grid.crs).unwrap().unwrap();
        there.apply(&mut again).unwrap();
        let pixel = grid.transform[1];
        for ((place, again), point) in places.iter_mut().zip(&again).zip(&points) {
            let (gap, turn) = (*again - *point, turn_of(&grid.crs));
            let turns = (gap.x / turn).round();
            let gap = Coord {
                x: if turns.is_finite() {
                    gap.x - turns * turn
                } else {
                    gap.x
                },
                y: gap.y,
            };
            if gap.x.hypot(gap.y) > 1e-3 * pixel || !is_finite(*again) {
                *place = (f64::NAN, f64::NAN).into();
            }
        }
        Self {
            from: from.into(),
            grid,
            places,
        }
    }

    /// The share of the points in each pixel that lie in a zone.
    fn in_zone(&self, zone: &Shape) -> Vec<f64> {
        let (lo, hi) = zone.bounds().unwrap();
        let turn = turn_of(&self.from);
        let mut shares = vec![0.; self.grid.width * self.grid.height];
        for (i, place) in self.places.iter().enumerate() {
            let is_inside = [-turn, 0., turn].iter().any(|turn| {
                let p = Coord {
                    x: place.x + turn,
                    y: place.y,
                };
                p.x >= lo.x && p.x <= hi.x && contains(zone, p)
            });
            if is_inside {
                let (column, row) = (i % (self.grid.width * FINE), i / (self.grid.width * FINE));
                shares[row / FINE * self.grid.width + column / FINE] += 1.;
            }
        }
        let count = (FINE * FINE) as f64;
        shares.into_iter().map(|share| share / count).collect()
    }

    /// Whether all points along the outline of a zone exist.
    fn is_on_the_globe(&self, zone: &Shape) -> bool {
        let edges = zone
            .rings
            .iter()
            .flat_map(|ring| zone.ring(ring).windows(2));
        let points = edges.flat_map(|edge| {
            let (a, b) = (edge[0], edge[1]);
            (0..100).map(move |i| a + (b - a) * (f64::from(i) / 100.))
        });
        let mut points: Vec<Point> = points.collect();
        if let Some(mut way) = Projection::new(&self.from, DEGREES).unwrap() {
            way.apply(&mut points).unwrap();
        }
        points.into_iter().all(is_finite)
    }

    /// Compare a zone that was moved with the points that lie in it.
    fn check(&self, zone: &Shape) {
        let expected = self.in_zone(zone);
        let shares = match shares(zone, &self.from, &self.grid) {
            Ok((_, shares)) => shares,
            Err(fault) => {
                let is_nowhere = !self.is_on_the_globe(zone);
                let known = is_nowhere && fault.to_string().contains("has no place");
                let grid = &self.grid.crs;
                assert!(known, "{} to {grid}: {fault:#}: {zone:?}", self.from);
                return;
            }
        };
        let (mut total, mut partly) = (0., 0.);
        for (i, (share, expected)) in shares.iter().zip(&expected).enumerate() {
            let (column, row) = (i % self.grid.width, i / self.grid.width);
            assert!(
                (share - expected).abs() < 0.3,
                "{} to {}: {share} of the pixel in column {column}, row {row}, but {expected} of \
                 its points: {zone:?}",
                self.from,
                self.grid.crs
            );
            total += share - expected;
            partly += f64::from((0.001..0.999).contains(share));
        }
        // Along two edges, all pixels can have the same error of half the distance between points.
        assert!(
            total.abs() < 0.5 + partly / FINE as f64,
            "{} to {}: {total} pixels more than expected, {partly} partly covered: {zone:?}",
            self.from,
            self.grid.crs
        );
    }
}

fn contains(zone: &Shape, p: Point) -> bool {
    let edges = zone
        .rings
        .iter()
        .flat_map(|ring| zone.ring(ring).windows(2));
    let crossed = edges.filter(|edge| {
        let (a, b) = (edge[0], edge[1]);
        (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y)
    });
    crossed.count() % 2 == 1
}

/// A random zone somewhere near a place, some of them with a hole.
fn random_zone(r: &mut Random, center: Point, size: Point, degrees: bool) -> Option<Shape> {
    let mut star = |least: f64, most: f64| {
        let (corners, start) = (r.int(3, 12), r.float(0., 1.));
        let corners = (0..corners).map(|i| {
            let angle = (i as f64 + start) / corners as f64 * std::f64::consts::TAU;
            let far = r.float(least, most);
            let mut p = Coord {
                x: center.x + size.x * far * angle.cos(),
                y: center.y + size.y * far * angle.sin(),
            };
            if degrees {
                p.y = p.y.clamp(-90., 90.);
            }
            p
        });
        let mut ring: Vec<Point> = corners.collect();
        ring.push(ring[0]);
        ring
    };
    let mut rings = vec![star(0.5, 1.)];
    let hole = star(0.1, 0.3);
    if r.int(0, 2) == 0 {
        rings.push(hole);
    }
    if r.int(0, 3) == 0 {
        rings[0] = box_of(
            center.x - size.x,
            (center.y - size.y).max(if degrees { -90. } else { f64::MIN }),
            center.x + size.x,
            (center.y + size.y).min(if degrees { 90. } else { f64::MAX }),
        );
    }
    let zone = zone(&rings);
    Checker::default().check(&zone, &NEVER).unwrap().ok()?;
    Some(zone)
}

/// Compare random zones on a raster with the places that its pixels show.
fn check_random(number: u64, from: &str, grid: Grid) {
    // Longer runs: SKARVE_FUZZ=<seed>,<number of zones> cargo test --release random_zones
    let setting = std::env::var("SKARVE_FUZZ").unwrap_or("0,12".into());
    let (seed, zones) = setting.split_once(',').unwrap();
    let r = &mut Random(number + 1000 * seed.parse::<u64>().unwrap());
    let degrees = are_degrees(from);
    let points = Points::new(from, grid);
    let there: Vec<Point> = (points.places.iter().copied())
        .filter(|p| is_finite(*p))
        .collect();
    let (lo, hi) = bounds(there.iter().copied());
    let whole = (hi - lo).x.max((hi - lo).y);
    let (mut count, zones) = (0, zones.parse().unwrap());
    while count < zones {
        let mut center = there[r.next() as usize % there.len()];
        if degrees && r.int(0, 4) == 0 {
            center = (r.float(-180., 180.), r.float(-90., 90.)).into();
        }
        let size = whole * 10_f64.powf(r.float(-1.5, 0.3));
        let mut size: Point = (size, size * r.float(0.3, 1.)).into();
        if degrees {
            // No edge may be longer than 180 degrees.
            size = (size.x.min(89.), size.y.min(80.)).into();
        } else if from == "EPSG:3857" {
            size.x = size.x.min(0.49 * MERCATOR);
        }
        if let Some(zone) = random_zone(r, center, size, degrees) {
            points.check(&zone);
            count += 1;
        }
    }
}

/// Rasters in CRSs that every build knows.
fn common() -> Vec<Grid> {
    let world = MERCATOR;
    vec![
        grid("EPSG:32631", 300_000., 5_900_000., 20_000., 30, 40),
        grid("EPSG:32660", 400_000., 8_200_000., 25_000., 30, 20),
        grid("EPSG:32733", 200_000., 9_000_000., 100., 25, 25),
        grid("EPSG:3857", -world / 2., world / 2., world / 40., 40, 40),
        grid("EPSG:3857", 0., 7_000_000., 50_000., 30, 30),
        grid(DEGREES, -180., 90., 10., 36, 18),
        grid(DEGREES, 0., 90., 10., 36, 18),
        grid(DEGREES, -2., 55., 0.3, 40, 30),
        grid(DEGREES, 170., -10., 0.5, 40, 30),
    ]
}

#[test]
fn random_zones_cover_the_places_that_pixels_show() {
    for (i, from) in ["EPSG:4326", "EPSG:3857", "EPSG:32631"].iter().enumerate() {
        for (j, grid) in common().into_iter().enumerate() {
            let is_near = !from.starts_with("EPSG:326") || [0, 4, 7].contains(&j);
            if *from != grid.crs && is_near {
                check_random((10 * i + j) as u64, from, grid);
            }
        }
    }
}

#[cfg(feature = "gdal")]
const HOMOLOSINE: &str = "+proj=igh +lon_0=0 +datum=WGS84 +units=m +no_defs";

#[cfg(feature = "gdal")]
#[test]
fn random_zones_are_right_on_maps_with_edges() {
    let satellite = "+proj=geos +lon_0=-75 +h=35786023 +sweep=x +ellps=GRS80 +units=m";
    let maps = [
        // Mollweide, Robinson and Equal Earth: the world, with corners that show nothing.
        grid("ESRI:54009", -18_040_000., 9_020_000., 902_000., 40, 20),
        grid("ESRI:54030", -17_000_000., 8_600_000., 860_000., 40, 20),
        grid("EPSG:8857", 5_000_000., 8_400_000., 400_000., 32, 30),
        // Interrupted maps of the world, of the North Atlantic and of South America.
        grid(HOMOLOSINE, -20_015_000., 8_700_000., 1_001_000., 40, 18),
        grid(HOMOLOSINE, -6_000_000., 6_500_000., 150_000., 30, 30),
        grid(HOMOLOSINE, -9_500_000., 1_000_000., 250_000., 30, 30),
        // A tile of a sinusoidal map that lies partly beyond its edge.
        grid("ESRI:54008", -16_000_000., 5_559_752., 92_662., 36, 36),
        // The whole disk of a satellite, and a part of it.
        grid(satellite, -5_434_895., 5_434_895., 362_326., 30, 30),
        grid(satellite, -2_000_000., 4_000_000., 100_000., 30, 30),
    ];
    for (i, map) in maps.into_iter().enumerate() {
        check_random(100 + i as u64, DEGREES, map);
    }
}

#[cfg(feature = "gdal")]
#[test]
fn random_zones_are_right_near_poles_and_the_180th_meridian() {
    let maps = [
        grid("EPSG:3031", -4_000_000., 4_000_000., 266_667., 30, 30),
        grid("EPSG:3031", 100_000., 900_000., 20_000., 30, 30),
        grid("EPSG:3413", -3_800_000., 5_800_000., 250_000., 30, 44),
        // All of the world but one point around the north pole.
        grid(
            "+proj=laea +lat_0=90 +lon_0=0 +datum=WGS84",
            -9e6,
            9e6,
            6e5,
            30,
            30,
        ),
        // Mercator maps with their edge at longitude -30, and at both ends of the raster.
        grid("EPSG:3832", -10_000_000., 12_000_000., 600_000., 30, 40),
        grid("EPSG:3832", -20_037_508., 12_000_000., 1_001_875.4, 40, 24),
        grid("EPSG:2193", 1_000_000., 6_300_000., 50_000., 28, 32),
        grid("EPSG:3035", 2_500_000., 5_500_000., 125_000., 32, 32),
        grid("EPSG:6933", -17_367_530., 7_314_540., 868_376.5, 40, 16),
    ];
    for (i, map) in maps.into_iter().enumerate() {
        check_random(200 + i as u64, DEGREES, map);
    }
}

/// The globe turned so that a place has longitude 0 and latitude 0. Regional climate models do
/// that, because the pixels there have about the same size everywhere.
#[cfg(feature = "gdal")]
fn turned(longitude: f64, latitude: f64) -> String {
    format!(
        "+proj=ob_tran +o_proj=longlat +o_lon_p=0 +o_lat_p={} +lon_0={longitude} +datum=WGS84 \
         +to_meter=0.0174532925199433 +no_defs",
        90. - latitude
    )
}

#[cfg(feature = "gdal")]
#[test]
fn random_zones_are_right_on_a_turned_globe() {
    let [europe, arctic] = [turned(18., 50.75), turned(-40., 83.45)];
    let rasters = [
        grid(&europe, -28.375, 21.835, 1.1, 42, 41),
        grid(&europe, -180., 90., 10., 36, 18),
        grid(&arctic, -22.88, 28.16, 1.2, 40, 40),
        grid(&arctic, 0., 90., 10., 36, 18),
    ];
    for (i, grid) in rasters.into_iter().enumerate() {
        check_random(400 + i as u64, DEGREES, grid.clone());
        check_random(410 + i as u64, "EPSG:3413", grid);
    }
    for (i, grid) in common().into_iter().enumerate() {
        check_random(420 + i as u64, &europe, grid.clone());
        check_random(430 + i as u64, &arctic, grid);
    }
}

#[cfg(feature = "gdal")]
#[test]
fn random_zones_are_right_from_one_map_to_another() {
    let world = || grid(DEGREES, -180., 90., 10., 36, 18);
    let ways = [
        ("EPSG:3031", world()),
        ("EPSG:3031", grid(DEGREES, 0., -60., 5., 72, 6)),
        ("EPSG:3413", world()),
        ("EPSG:3413", grid(DEGREES, 150., 90., 2., 40, 20)),
        ("EPSG:3035", grid(DEGREES, -30., 75., 2., 50, 25)),
        ("EPSG:2193", grid(DEGREES, 160., -30., 1., 40, 25)),
        (
            "EPSG:3035",
            grid("EPSG:3413", 0., -500_000., 150_000., 30, 30),
        ),
        (
            "EPSG:3031",
            grid(
                "EPSG:3857",
                -MERCATOR / 2.,
                -8_000_000.,
                MERCATOR / 40.,
                40,
                12,
            ),
        ),
        (
            "EPSG:3413",
            grid("ESRI:54009", -18_040_000., 9_020_000., 902_000., 40, 10),
        ),
        (
            "EPSG:2154",
            grid("EPSG:3035", 3_200_000., 3_200_000., 40_000., 28, 28),
        ),
        (
            "EPSG:2193",
            grid("EPSG:3857", 18_000_000., -4_000_000., 100_000., 40, 28),
        ),
    ];
    for (i, (from, map)) in ways.into_iter().enumerate() {
        check_random(300 + i as u64, from, map);
    }
}

/// Move a zone corner by corner, after each edge was divided into many.
fn moved_with_many_corners(zone: &Shape, from: &str, grid: &Grid) -> Shape {
    let mut way = Projection::new(from, &grid.crs).unwrap().unwrap();
    let mut moved = Shape::default();
    for ring in &zone.rings {
        let edges = zone.ring(ring).windows(2).flat_map(|edge| {
            let (a, b) = (edge[0], edge[1]);
            (0..2000).map(move |i| a + (b - a) * (f64::from(i) / 2000.))
        });
        let mut points: Vec<Point> = edges.collect();
        way.apply(&mut points).unwrap();
        points.push(points[0]);
        moved.push_ring(points, ring.part, ring.hole);
    }
    moved
}

#[test]
fn edges_keep_the_course_that_they_have_in_the_crs_of_the_zone() {
    let r = &mut Random(5);
    let cases = [
        (
            DEGREES,
            grid("EPSG:32631", 300_000., 6_700_000., 20_000., 30, 40),
        ),
        (
            DEGREES,
            grid("EPSG:32631", 400_000., 6_700_000., 10., 40, 40),
        ),
        (
            DEGREES,
            grid("EPSG:32733", 200_000., 9_000_000., 500., 40, 40),
        ),
        (DEGREES, grid("EPSG:3857", 0., 7_000_000., 50_000., 30, 30)),
        ("EPSG:32631", grid(DEGREES, 0., 60., 0.25, 40, 40)),
        (
            "EPSG:32631",
            grid("EPSG:32632", -300_000., 6_700_000., 20_000., 30, 40),
        ),
    ];
    for (from, grid) in cases {
        let middle = grid.pixel_to_world(grid.width as f64 / 2., grid.height as f64 / 2.);
        let corner = grid.pixel_to_world(0., 0.);
        let mut places = [middle, corner].map(Point::from);
        let mut back = Projection::new(&grid.crs, from).unwrap().unwrap();
        back.apply(&mut places).unwrap();
        let size = (places[1] - places[0]).x.abs();
        for _ in 0..12 {
            let size = size * r.float(0.05, 1.);
            let Some(zone) = random_zone(r, places[0], (size, size * 0.7).into(), false) else {
                continue;
            };
            let (found, got) = shares(&zone, from, &grid).unwrap();
            let expected = json(&moved_with_many_corners(&zone, from, &grid));
            let (right, expected) = covered(&expected, &grid).unwrap();
            for (got, expected) in got.iter().zip(&expected) {
                assert!(
                    (got - expected).abs() < 3e-4,
                    "{from} {}: {got} {expected}",
                    grid.crs
                );
            }
            let gap = (found.area - right.area).abs();
            assert!(gap < 1e-3 + 1e-5 * right.area, "{gap} of {}", right.area);
        }
    }
}

/// Overseas territories are no reason to refuse a country.
#[test]
fn parts_far_from_the_raster_only_count_for_the_size() {
    let map = grid("EPSG:32631", 400_000., 5_600_000., 1000., 60, 50);
    let near = box_of(2.2, 50.1, 2.6, 50.4);
    let (alone, expected) = shares(&zone(&[near.clone()]), DEGREES, &map).unwrap();
    let mut country = zone(&[near]);
    let far = [
        box_of(-54.6, 2.1, -51.6, 5.8),
        box_of(165.6, -21.1, 167.1, -20.1),
        box_of(-150., -18., -149., -17.),
        box_of(50., -90., 60., -70.),
    ];
    for (part, ring) in (1..).zip(far) {
        country.push_ring(ring, part, false);
    }
    let (whole, shares) = shares(&country, DEGREES, &map).unwrap();
    assert_eq!(shares, expected);
    assert_eq!(whole.window, alone.window);
    // On the ground, the near part has 953 of about 593,000 square kilometers.
    let share = alone.area / whole.area;
    assert!((0.00159..0.00162).contains(&share), "{share}");
}

/// The size of what is not on the raster comes from its size on the ground.
#[cfg(feature = "gdal")]
#[test]
fn the_size_of_a_zone_does_not_depend_on_the_place_of_the_raster() {
    // Equal areas everywhere, so there is one right answer.
    let world = grid("EPSG:6933", -17_367_530., 7_314_540., 100_000., 347, 146);
    let r = &mut Random(9);
    let mut compared = 0;
    while compared < 40 {
        let center = (r.float(-140., 140.), r.float(-35., 35.)).into();
        let size = r.float(3., 60.);
        let Some(zone) = random_zone(r, center, (size, size * 0.4).into(), true) else {
            continue;
        };
        let (whole, _) = shares(&zone, DEGREES, &world).unwrap();
        let mut corner = [center];
        let mut there = Projection::new(DEGREES, "EPSG:6933").unwrap().unwrap();
        there.apply(&mut corner).unwrap();
        for (x, y) in [(0., 0.), (5e5, 5e5), (-2e6, 3e6)] {
            let map = grid(
                "EPSG:6933",
                corner[0].x + x,
                corner[0].y + y,
                10_000.,
                30,
                30,
            );
            let (part, _) = shares(&zone, DEGREES, &map).unwrap();
            let expected = whole.area * 100.;
            let gap = (part.area / expected - 1.).abs();
            // The ground is measured on a sphere, but the CRS has an ellipsoid.
            assert!(gap < 0.01, "{} instead of {expected}: {zone:?}", part.area);
        }
        compared += 1;
    }
}

#[test]
fn zones_get_the_same_corners_alone_and_together() {
    let r = &mut Random(3);
    for (from, map) in [
        (
            DEGREES,
            grid("EPSG:32660", 400_000., 8_200_000., 25_000., 30, 20),
        ),
        ("EPSG:3857", grid(DEGREES, 170., -10., 0.5, 40, 30)),
        (
            "EPSG:32601",
            grid("EPSG:32660", 400_000., 8_200_000., 25_000., 30, 20),
        ),
    ] {
        let mut zones = Vec::new();
        while zones.len() < 20 {
            let (center, size) = if from == DEGREES {
                ((r.float(150., 210.), r.float(50., 90.)), r.float(1., 30.))
            } else if from == "EPSG:3857" {
                (
                    (r.float(1.8e7, 2.2e7), r.float(-3e6, 1e6)),
                    r.float(1e5, 3e6),
                )
            } else {
                ((r.float(2e5, 8e5), r.float(7e6, 9e6)), r.float(1e5, 1e6))
            };
            let zone = random_zone(r, center.into(), (size, size).into(), from == DEGREES);
            zones.extend(zone);
        }
        let route = Arc::new(Route::new(from, &map).unwrap().unwrap());
        let mut together = zones.clone();
        let faults = Reprojector::new(&route).unwrap();
        let faults = { faults }.apply(&mut together, false, &NEVER).unwrap();
        assert!(faults.iter().all(Option::is_none), "{faults:?}");
        let mut other = Reprojector::new(&route).unwrap();
        for (zone, together) in zones.iter().zip(&together) {
            let mut alone = [zone.clone()];
            other.apply(&mut alone, false, &NEVER).unwrap();
            assert_eq!(alone[0].to_wkb(), together.to_wkb());
        }
    }
}

/// The parts of one raster in several files must get the same zone.
#[test]
fn rasters_with_the_same_grid_get_the_same_zone() {
    let zone = json(&zone(&[
        box_of(-4., 42.3, 8.2, 51.),
        box_of(2., 46., 3., 47.),
    ]));
    let tiles = [
        (300_000., 5_500_000.),
        (400_000., 5_500_000.),
        (700_000., 4_800_000.),
    ];
    let moved = tiles.map(|(x, y)| {
        let tile = grid("EPSG:32631", x, y, 100., 1000, 1000);
        prepare_whole_geometry(&zone, DEGREES, &tile, true, &NEVER)
            .unwrap()
            .0
            .into_owned()
    });
    assert!(moved.iter().all(|other| *other == moved[0]));
}

/// A wrong zone does not harm the others.
#[test]
fn zones_that_cannot_be_moved_are_named() {
    let map = grid("EPSG:32631", 400_000., 5_600_000., 1000., 60, 50);
    let good = || zone(&[box_of(2.2, 50.1, 2.6, 50.4)]);
    let mut twice = zone(&[box_of(100., 0., 185., 10.)]);
    twice.push_ring(box_of(-180., 0., -90., 10.), 1, false);
    let mut zones = [
        good(),
        zone(&[box_of(2., 80., 3., 91.)]),
        zone(&[box_of(-100., 0., 100., 10.)]),
        zone(&[box_of(500., 0., 600., 10.)]),
        twice,
        Shape::default(),
        good(),
    ];
    let faults = Reprojector::with(DEGREES, &map, |r| r.apply(&mut zones, false, &NEVER));
    let faults: Vec<_> = (faults.unwrap().unwrap().iter())
        .map(|fault| {
            fault
                .as_ref()
                .map_or(String::new(), |fault| format!("{fault:#}"))
        })
        .collect();
    let expected = [
        "",
        "latitude",
        "longer than 180 degrees",
        "longitude",
        "parts overlap",
        "",
        "",
    ];
    for (fault, expected) in faults.iter().zip(expected) {
        assert_eq!(fault.is_empty(), expected.is_empty(), "{fault}");
        assert!(fault.contains(expected), "{fault}");
    }
    assert_eq!(zones[0].to_wkb(), zones[6].to_wkb());
    assert!(zones[5].points.is_empty());

    // Three times around the globe, on a map that begins again at its edge.
    let wide = zone(&[box_of(-1.4 * MERCATOR, 0., 1.6 * MERCATOR, 1e6)]);
    let globe = grid(DEGREES, -180., 90., 10., 36, 18);
    let fault = shares(&wide, "EPSG:3857", &globe).unwrap_err();
    assert!(
        fault
            .to_string()
            .contains("more than once around the globe"),
        "{fault}"
    );
}

#[test]
fn moving_zones_can_be_stopped() {
    let map = grid("EPSG:32631", 400_000., 5_600_000., 1000., 60, 50);
    let mut zones = [zone(&[box_of(2.2, 50.1, 2.6, 50.4)])];
    let stopped = AtomicBool::new(true);
    let result = Reprojector::with(DEGREES, &map, |r| r.apply(&mut zones, false, &stopped));
    assert!(result.is_err());
}

#[test]
fn a_raster_beyond_its_map_is_named() {
    let map = grid("EPSG:32631", 4e8, 5_600_000., 1000., 60, 50);
    let fault = shares(&zone(&[box_of(2.2, 50.1, 2.6, 50.4)]), DEGREES, &map).unwrap_err();
    assert!(
        fault.to_string().contains("does not exist in its CRS"),
        "{fault:#}"
    );
}

#[cfg(feature = "gdal")]
#[test]
fn zones_can_contain_a_pole() {
    // The Arctic, as a box in longitudes and latitudes, is a disk on the map.
    let map = grid("EPSG:3413", -3_000_000., 3_000_000., 50_000., 120, 120);
    let mut edge = [(0., 70.).into()];
    let mut there = Projection::new(DEGREES, "EPSG:3413").unwrap().unwrap();
    there.apply(&mut edge).unwrap();
    let radius = distance(edge[0], ZERO) / 50_000.;
    let disk = std::f64::consts::PI * radius * radius;
    for (west, east) in [(-180., 180.), (0., 360.), (-90., 270.)] {
        // Without an edge that is longer than 180 degrees.
        let north = [(east, 90.), (west, 90.), (west, 70.)];
        let south = [(west, 70.), (west + 180., 70.), (east, 70.)];
        let ring: Vec<Point> = south.into_iter().chain(north).map(Point::from).collect();
        let (found, shares) = shares(&zone(&[ring]), DEGREES, &map).unwrap();
        let sum: f64 = shares.iter().sum();
        assert!((sum / disk - 1.).abs() < 1e-7, "{sum} {disk}");
        assert!(
            (found.area / disk - 1.).abs() < 1e-7,
            "{} {disk}",
            found.area
        );
    }

    // The same disk the other way around, with a hole at the pole.
    let globe = grid(DEGREES, -180., 90., 2., 180, 90);
    let circle = |radius: f64| -> Vec<Point> {
        let corner = |i: i32| {
            let angle = f64::from(i % 720) * std::f64::consts::TAU / 720.;
            (radius * angle.cos(), radius * angle.sin()).into()
        };
        (0..=720).map(corner).collect()
    };
    let radius = distance(edge[0], ZERO);
    let (_, cap) = shares(&zone(&[circle(radius)]), "EPSG:3413", &globe).unwrap();
    let (_, ring) = shares(
        &zone(&[circle(radius), circle(radius / 2.)]),
        "EPSG:3413",
        &globe,
    )
    .unwrap();
    let mut inner = [(radius / 2., 0.).into()];
    Projection::new("EPSG:3413", DEGREES)
        .unwrap()
        .unwrap()
        .apply(&mut inner)
        .unwrap();
    let rows = |shares: &[f64]| shares.iter().sum::<f64>() / 180.;
    assert!((rows(&cap) - 10.).abs() < 1e-4, "{}", rows(&cap));
    let expected = (inner[0].y - 70.) / 2.;
    assert!(
        (rows(&ring) - expected).abs() < 1e-4,
        "{} {expected}",
        rows(&ring)
    );

    // Everything within 15,000 km of New York, which includes both poles.
    let new_york = "+proj=aeqd +lat_0=40.7 +lon_0=-74 +R=6371000 +units=m";
    let (_, near) = shares(&zone(&[circle(15e6)]), new_york, &globe).unwrap();
    let ground = |row: usize| {
        let [north, south] = [row, row + 1].map(|row| (90. - 2. * row as f64).to_radians().sin());
        (north - south) / 2. / 180.
    };
    let part: f64 = near
        .iter()
        .enumerate()
        .map(|(i, share)| share * ground(i / 180))
        .sum();
    let expected = (1. - (15e6_f64 / 6_371_000.).cos()) / 2.;
    assert!((part / expected - 1.).abs() < 1e-3, "{part} {expected}");
}
