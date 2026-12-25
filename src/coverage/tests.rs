use super::*;
use std::collections::BTreeMap;

/// SplitMix64.
pub(crate) struct Random(pub u64);

impl Random {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn float(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * ((self.next() >> 11) as f64 / (1_u64 << 53) as f64)
    }
    pub fn int(&mut self, from: i64, to: i64) -> i64 {
        from + (self.next() % (to - from + 1) as u64) as i64
    }
    pub fn pick(&mut self, values: &[f64]) -> f64 {
        values[self.next() as usize % values.len()]
    }
}

pub(crate) type Points = Vec<Coord<f64>>;

fn closed(points: &[(f64, f64)]) -> Points {
    let first = points.first();
    let points = points.iter().chain(first);
    points.map(|&(x, y)| Coord { x, y }).collect()
}

fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> Points {
    closed(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

fn star(r: &mut Random, (x, y): (f64, f64), near: f64, far: f64, corners: i64) -> Points {
    let turn = r.float(0., 7.);
    let corner = |i| {
        let angle = turn + i as f64 / corners as f64 * std::f64::consts::TAU;
        let distance = r.float(near, far);
        (x + distance * angle.cos(), y + distance * angle.sin())
    };
    closed(&(0..corners).map(corner).collect::<Vec<_>>())
}

/// Rings of a random zone in pixels, with their part and whether they are holes.
pub(crate) fn random_rings(r: &mut Random, width: f64, height: f64) -> Vec<(u32, bool, Points)> {
    let center = (r.float(-3., width + 3.), r.float(-3., height + 3.));
    let (x, y) = (center.0.floor(), center.1.floor());
    let one = |ring| vec![(0, false, ring)];
    match r.int(0, 7) {
        0 => {
            let (size, corners) = (r.float(0.2, 20.), r.int(3, 60));
            one(star(r, center, size * 0.3, size, corners))
        }
        // Corners on the edges of pixels.
        1 => {
            let (size, corners, k) = (r.float(3., 20.), r.int(3, 30), r.pick(&[1., 2., 4.]));
            let mut ring = star(r, center, size * 0.5, size, corners);
            for p in &mut ring {
                (p.x, p.y) = ((p.x * k).round() / k, (p.y * k).round() / k);
            }
            one(ring)
        }
        // Whole pixels.
        2 => one(rectangle(
            x,
            y,
            x + r.int(1, 12) as f64,
            y + r.int(1, 12) as f64,
        )),
        3 => {
            let (size, corners) = (r.float(4., 20.), r.int(3, 20));
            let shell = star(r, center, size * 0.8, size, 24);
            let hole = star(r, center, size * 0.1, size * 0.6, corners);
            vec![(0, false, shell), (0, true, hole)]
        }
        // Parts that share edges.
        4 => {
            let step = r.pick(&[0.7, 1., 1.5, 3.]);
            let at = |i: i64, j: i64| (x + i as f64 * step, y + j as f64 * step);
            let mut parts = Vec::new();
            for (i, j) in (0..16).map(|n| (n / 4, n % 4)) {
                let ((x0, y0), (x1, y1)) = (at(i, j), at(i + 1, j + 1));
                if r.int(0, 9) < 6 {
                    parts.push((parts.len() as u32, false, rectangle(x0, y0, x1, y1)));
                }
            }
            parts
        }
        // A thin strip.
        5 => {
            let (angle, length) = (r.float(0., 7.), r.float(1., 40.));
            let wide = 10_f64.powf(r.float(-7., 0.));
            let (dx, dy) = (angle.cos(), angle.sin());
            let (x, y) = center;
            let end = (x + dx * length, y + dy * length);
            one(closed(&[
                (x, y),
                end,
                (end.0 - dy * wide, end.1 + dx * wide),
                (x - dy * wide, y + dx * wide),
            ]))
        }
        6 => {
            let (size, corners) = (10_f64.powf(r.float(-5., -0.5)), r.int(3, 8));
            one(star(r, center, size * 0.5, size, corners))
        }
        _ => {
            let size = r.pick(&[0.5, 1., 2.]);
            one(closed(&[
                (x - size, y),
                (x, y - size),
                (x + size, y),
                (x, y + size),
            ]))
        }
    }
}

pub(crate) fn random_grid(r: &mut Random) -> Grid {
    let x = r.pick(&[1., 0.1, 10., 30., 1. / 3600., 0.25, 463.312_716_5]);
    let mut y = -r.pick(&[x, x, x, 1., 0.1, 10.]);
    let (x0, y0) = (
        r.pick(&[0., 500_000., -180., 1e6 + 0.1, 3.7]),
        r.pick(&[0., 6e6, 90., 0.1, 55.5]),
    );
    let mut lean = [0.; 2];
    if r.int(0, 9) == 0 {
        lean = [x * r.float(-0.5, 0.5), y * r.float(-0.5, 0.5)];
        y *= r.pick(&[1., -1.]);
    }
    Grid {
        width: r.int(8, 40) as usize,
        height: r.int(8, 40) as usize,
        transform: [x0, x, lean[0], y0, lean[1], y],
        crs: "LOCAL".into(),
    }
}

type Pixels = BTreeMap<(usize, usize), f64>;

fn pixels(covered: &Covered) -> Pixels {
    let whole = covered.spans.iter().flat_map(|s| {
        assert!(s.start < s.end);
        (s.start..s.end).map(|col| ((s.row, col), 1.))
    });
    let parts = covered.cells.iter().map(|c| ((c.row, c.col), c.fraction));
    let all: Vec<_> = whole.chain(parts).collect();
    let map: Pixels = all.iter().copied().collect();
    assert_eq!(map.len(), all.len(), "a pixel was given twice");
    map
}

fn scan(zone: &Zone, grid: &Grid, window: [usize; 4], scratch: &mut Scratch) -> Pixels {
    let mut out = Covered::default();
    let cancel = AtomicBool::new(false);
    zone.scan(grid, window, scratch, &mut out, usize::MAX, &cancel)
        .unwrap();
    pixels(&out)
}

/// Rounding the corners matters less for short edges than for long ones.
#[test]
fn a_tiny_zone_has_its_pixel_and_no_others() {
    let grid = Grid {
        width: 10,
        height: 10,
        transform: [500_000., 0.5, 0., 6_000_000., 0., -0.5],
        crs: "EPSG:32632".into(),
    };
    let cancel = AtomicBool::new(false);
    let zone_of = |[x0, y0, x1, y1]: [f64; 4]| {
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
        let points = corners.map(|(x, y)| {
            let (x, y) = grid.pixel_to_world(x, y);
            Coord { x, y }
        });
        let mut zone = Zone::default();
        zone.world.push_ring(points.into_iter(), 0, false);
        zone.place(&grid, usize::MAX, &cancel).unwrap();
        zone
    };
    for size in [0.1, 1e-3, 1e-4, 2e-5] {
        let zone = zone_of([3.3, 4.4, 3.3 + size, 4.4 + size]);
        let found = scan(&zone, &grid, zone.window, &mut Scratch::default());
        assert_eq!(found.keys().collect::<Vec<_>>(), [&(4, 3)], "{size}");
        // Coordinates in the millions have so many digits.
        let fraction = found[&(4, 3)];
        assert!(
            (fraction / (size * size) - 1.).abs() < 1e-8 / size,
            "{size}: {fraction}"
        );
    }
    // Edges that rounding has moved beyond the edge of a pixel do not touch the next one.
    let zone = zone_of([3. - 1e-9, 4., 5., 5. + 1e-9]);
    let found = scan(&zone, &grid, zone.window, &mut Scratch::default());
    assert_eq!(found, Pixels::from([((4, 3), 1.), ((4, 4), 1.)]));
}

#[test]
fn a_strip_as_thin_as_its_coordinates_allow_loses_nothing() {
    let cancel = AtomicBool::new(false);
    // Pixels of a centimeter, as in images from drones.
    let lean = [500_000., 0.01, 0.002, 6_000_000., 0.003, -0.01];
    for transform in [[500_000., 0.01, 0., 6_000_000., 0., -0.01], lean] {
        let grid = Grid {
            width: 10,
            height: 10,
            transform,
            crs: "EPSG:32632".into(),
        };
        // The corners are rounded to 1e-7 pixels.
        for width in [5e-7, 1e-6, 2e-6, 3e-6, 5e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            let corners = [
                (1.2, 2.1),
                (7.7, 8.3),
                (7.7, 8.3 + width),
                (1.2, 2.1 + width),
            ];
            let mut zone = Zone::default();
            let points = closed(&corners).into_iter().map(|p| {
                let (x, y) = grid.pixel_to_world(p.x, p.y);
                Coord { x, y }
            });
            zone.world.push_ring(points, 0, false);
            zone.place(&grid, usize::MAX, &cancel).unwrap();
            let found = scan(&zone, &grid, zone.window, &mut Scratch::default());
            assert!(found.len() >= 12, "{width}: {found:?}");
            let total: f64 = found.values().sum();
            let lost = 1. - total / zone.area;
            assert!(lost.abs() < 1e-3, "{width}: {total} of {}", zone.area);
        }
    }
}

/// The fast method, the exact one and clipping each pixel must agree, however a window is split.
#[test]
fn fast_coverage_agrees_with_exact_coverage() {
    // Longer runs: SKARVE_FUZZ=<seed>,<number of zones> cargo test --release fast_coverage
    let setting = std::env::var("SKARVE_FUZZ").unwrap_or("1,200".into());
    let (seed, zones) = setting.split_once(',').unwrap();
    let mut r = Random(seed.parse().unwrap());
    let cancel = AtomicBool::new(false);
    let (mut checker, mut scratch) = (Checker::default(), Scratch::default());
    let (mut compared, mut exact) = (0, 0);
    let mut worst = 0_f64;
    for number in 0..zones.parse().unwrap() {
        let grid = random_grid(&mut r);
        let (width, height) = (grid.width, grid.height);
        let mut zone = Zone::default();
        for (part, hole, points) in random_rings(&mut r, width as f64, height as f64) {
            let points = points.iter().map(|p| {
                let (x, y) = grid.pixel_to_world(p.x, p.y);
                Coord { x, y }
            });
            zone.world.push_ring(points, part, hole);
        }
        // Rounding the corners of a thin strip can make it cross itself.
        if checker.check(&zone.world, &cancel).unwrap().is_err()
            || zone.place(&grid, usize::MAX, &cancel).is_err()
        {
            continue;
        }
        let all = [0, 0, width, height];
        let fast = scan(&zone, &grid, all, &mut scratch);

        let (x, y) = (
            r.int(0, width as i64) as usize,
            r.int(0, height as i64) as usize,
        );
        let mut parts = Pixels::new();
        for window in [
            [0, 0, x, y],
            [x, 0, width, y],
            [0, y, x, height],
            [x, y, width, height],
        ] {
            parts.extend(scan(&zone, &grid, window, &mut scratch));
        }
        assert!(parts.keys().eq(fast.keys()), "zone {number}");
        for (key, part) in &parts {
            assert_eq!(*part, fast[key], "zone {number}");
        }
        if zone.exact {
            exact += 1;
            continue;
        }

        let mut clipped = Covered::default();
        clip_every_pixel(&zone, &mut clipped, usize::MAX, &cancel).unwrap();
        let clipped = pixels(&clipped);
        (zone.exact, zone.window) = (true, all);
        let truth = scan(&zone, &grid, all, &mut scratch);
        let area = crate::precise::area(&grid, &zone.world, &cancel).unwrap();
        compared += 1;
        let none = 0.;
        for key in truth.keys().chain(fast.keys()).chain(clipped.keys()) {
            // Every edge through a pixel can be off by the rounding error of its corners.
            let corner = [(key.1 as i64, 0), (key.0 as i64, 1)];
            let [x, y] = corner.map(|(v, axis)| (v - zone.origin[axis]) as f64);
            let through = (zone.edges.iter())
                .filter(|e| e.a.y <= y + 1. && e.b.y >= y)
                .filter(|e| e.a.x.min(e.b.x) <= x + 1. && e.a.x.max(e.b.x) >= x)
                .count();
            let limit = 2. * zone.blur.max(f64::EPSILON) * (through + 2) as f64;
            let expected = truth.get(key).unwrap_or(&none);
            for found in [&fast, &clipped] {
                let difference = (found.get(key).unwrap_or(&none) - expected).abs();
                worst = worst.max(difference / limit);
                assert!(
                    difference <= limit,
                    "zone {number}, pixel {key:?}: {difference:e} is more than {limit:e}"
                );
            }
        }
        let difference = (zone.area - area).abs() / area;
        assert!(difference <= 1e-8, "zone {number}: {difference:e}");
        let total: f64 = fast.values().sum();
        assert!(zone.allows(total), "zone {number}: {total} of {area}");
    }
    println!("{compared} zones compared, {exact} used exact arithmetic");
    println!("worst fraction: {worst:.2} of what is allowed");
    assert!(compared > 100 && exact > 0);
}
