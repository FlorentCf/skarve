//! Longitudes that mean the same place, such as -10 and 350.
//!
//! Climate data often run from 0 to 360 degrees, while zones mostly have longitudes from -180 to
//! 180. Zones and rasters may use either, and a zone may cross the edge of a raster that goes
//! around the globe.
use crate::{
    coverage::clip,
    crs::are_degrees,
    model::{Grid, check_cancel},
    shape::{Ring, Shape},
    shape_check::Checker,
};
use anyhow::{Result, bail, ensure};
use geo::Coord;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::{Covered, Scratch, Zone, tests::Random};
    use serde_json::{Value, json};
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
