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
    // Edges that rounding has moved beyond the edge of a pixel (within 4 ULPs along each axis) do
    // not touch the next one; northing blur does not mask a larger easting offset.
    // At x = 500_000 with step 0.5, 1 ULP = 2^-34 m = 1.16415e-10 px, so 4 ULPs = 4.6566e-10 px.
    let zone = zone_of([3. - 4e-10, 4., 5., 5. + 1e-9]);
    let found = scan(&zone, &grid, zone.window, &mut Scratch::default());
    assert_eq!(found, Pixels::from([((4, 3), 1.), ((4, 4), 1.)]));
    // 6e-10 px = 5 ULPs in world coordinates (> 4 ULPs) must stay visible in column 2.
    let wider_east = zone_of([3. - 6e-10, 4., 5., 5. + 1e-9]);
    let found_east = scan(
        &wider_east,
        &grid,
        wider_east.window,
        &mut Scratch::default(),
    );
    assert!(found_east.contains_key(&(4, 2)));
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
        let max_blur = zone.blur[0].max(zone.blur[1]);
        let mut perimeter_blur = 0.;
        for ring in &zone.pixels.rings {
            for edge in zone.pixels.ring(ring).windows(2) {
                let (dx, dy) = ((edge[1].x - edge[0].x).abs(), (edge[1].y - edge[0].y).abs());
                perimeter_blur += zone.blur[0] * dy + zone.blur[1] * dx;
            }
        }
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
            let limit = 2. * max_blur.max(f64::EPSILON) * (through + 2) as f64;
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
        let difference = (zone.area - area).abs();
        assert!(
            difference <= 1e-8 * area + perimeter_blur,
            "zone {number}: {difference:e} of {area}"
        );
        let total: f64 = fast.values().sum();
        assert!(zone.allows(total), "zone {number}: {total} of {area}");
    }
    println!("{compared} zones compared, {exact} used exact arithmetic");
    println!("worst fraction: {worst:.2} of what is allowed");
    assert!(compared > 100 && exact > 0);
}

#[test]
fn outward_edge_expansion_is_monotone_and_axis_independent() {
    let cancel = AtomicBool::new(false);
    let mut scratch = Scratch::default();
    let step = 2.0_f64.powi(-31);
    for shift in [0., 4_000_000.] {
        let grid = Grid {
            width: 16,
            height: 16,
            transform: [shift, 1., 0., shift + 16., 0., -1.],
            crs: "EPSG:3857".into(),
        };
        for east in [true, false] {
            let mut prev = Pixels::new();
            for k in 0..=40 {
                let d = k as f64 * step;
                let (x1, y1) = if east {
                    (shift + 5. + d, shift + 5.)
                } else {
                    (shift + 5., shift + 5. + d)
                };
                let mut zone = Zone::default();
                zone.world.push_ring(
                    rectangle(shift + 4., shift + 4., x1, y1).into_iter(),
                    0,
                    false,
                );
                zone.place(&grid, usize::MAX, &cancel).unwrap();
                let cur = scan(&zone, &grid, zone.window, &mut scratch);
                for (&cell, &old) in &prev {
                    let now = *cur.get(&cell).unwrap_or(&0.);
                    assert!(
                        now >= old,
                        "shift={shift} east={east} step={k}: cell {cell:?} shrank {old} -> {now}"
                    );
                }
                prev = cur;
            }
        }
    }
    // Changing northing alone must not change easting's first positive-contact step.
    let step_utm = 2.0_f64.powi(-34);
    let mut first_step = |northing: f64| {
        let grid = Grid {
            width: 16,
            height: 16,
            transform: [500_000., 10., 0., northing + 160., 0., -10.],
            crs: "EPSG:32631".into(),
        };
        (0..=300)
            .find(|&k| {
                let end = 500_060. + k as f64 * step_utm;
                let mut zone = Zone::default();
                zone.world.push_ring(
                    rectangle(500_040., northing + 40., end, northing + 45.).into_iter(),
                    0,
                    false,
                );
                zone.place(&grid, usize::MAX, &cancel).unwrap();
                scan(&zone, &grid, zone.window, &mut scratch).len() > 2
            })
            .unwrap()
    };
    assert_eq!(first_step(0.), first_step(5_600_000.));
}

#[test]
fn symmetric_diamonds_have_bit_identical_quadrant_fractions() {
    let cancel = AtomicBool::new(false);
    let mut scratch = Scratch::default();
    let grid = Grid {
        width: 16,
        height: 16,
        transform: [0., 1., 0., 16., 0., -1.],
        crs: "EPSG:3857".into(),
    };
    for w in 1..=7 {
        for h in 1..=7 {
            let (wf, hf) = (w as f64, h as f64);
            let ring = closed(&[(8. - wf, 8.), (8., 8. - hf), (8. + wf, 8.), (8., 8. + hf)]);
            let mut zone = Zone::default();
            zone.world.push_ring(ring.into_iter(), 0, false);
            zone.place(&grid, usize::MAX, &cancel).unwrap();
            let found = scan(&zone, &grid, zone.window, &mut scratch);
            for (&(r, c), &f) in &found {
                assert_eq!(
                    found.get(&(r, 15 - c)),
                    Some(&f),
                    "w={w} h={h} ({r},{c}) H-mirror"
                );
                assert_eq!(
                    found.get(&(15 - r, c)),
                    Some(&f),
                    "w={w} h={h} ({r},{c}) V-mirror"
                );
                assert_eq!(
                    found.get(&(15 - r, 15 - c)),
                    Some(&f),
                    "w={w} h={h} ({r},{c}) HV-mirror"
                );
            }
        }
    }
}

#[test]
fn rect_fast_path_matches_general_scanline_bit_for_bit() {
    let cancel = AtomicBool::new(false);
    let mut scratch = Scratch::default();
    let grids = [
        Grid {
            width: 64,
            height: 64,
            transform: [0., 1., 0., 64., 0., -1.],
            crs: "EPSG:3857".into(),
        },
        Grid {
            width: 64,
            height: 64,
            transform: [4_000_000., 10., 0., 5_600_640., 0., -10.],
            crs: "EPSG:32631".into(),
        },
    ];
    let mut state = 0x5EED_CAFE_1234_5678_u64;
    let mut next_f64 = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };
    for grid in &grids {
        let [ox, dx, _, oy, _, dy] = grid.transform;
        for case in 0..250 {
            let (px0, py0, px1, py1) = match case {
                0 => (4.0, 5.0, 12.0, 15.0),
                1 => (4.25, 5.75, 4.85, 6.45),
                2 => (4.25, 5.0, 4.85, 11.0),
                3 => (4.0, 5.25, 11.0, 5.85),
                4 => (4.0 + 1e-9, 5.0, 12.0 + 1e-10, 15.0 - 1e-9),
                _ => {
                    let a = next_f64() * 58.0;
                    let b = next_f64() * 58.0;
                    let w = 0.05 + next_f64() * 20.0;
                    let h = 0.05 + next_f64() * 20.0;
                    (a, b, (a + w).min(63.9), (b + h).min(63.9))
                }
            };
            let wx0 = ox + px0 * dx;
            let wx1 = ox + px1 * dx;
            let wy0 = oy + py1 * dy;
            let wy1 = oy + py0 * dy;
            let ring = rectangle(wx0, wy0, wx1, wy1);
            let mut fast_zone = Zone::default();
            fast_zone.world.push_ring(ring.iter().copied(), 0, false);
            fast_zone.place(grid, usize::MAX, &cancel).unwrap();
            assert!(
                fast_zone.rect.is_some(),
                "case {case} expected rect fast-path"
            );

            let mut general_zone = Zone::default();
            general_zone.world.push_ring(ring.into_iter(), 0, false);
            general_zone.place(grid, usize::MAX, &cancel).unwrap();
            general_zone.rect = None;

            for win in [
                fast_zone.window,
                [
                    fast_zone.window[0] + 1,
                    fast_zone.window[1] + 1,
                    fast_zone.window[2].saturating_sub(1),
                    fast_zone.window[3].saturating_sub(1),
                ],
            ] {
                if win[0] >= win[2] || win[1] >= win[3] {
                    continue;
                }
                let mut fast_out = Covered::default();
                let mut gen_out = Covered::default();
                fast_zone
                    .scan(grid, win, &mut scratch, &mut fast_out, usize::MAX, &cancel)
                    .unwrap();
                general_zone
                    .scan(grid, win, &mut scratch, &mut gen_out, usize::MAX, &cancel)
                    .unwrap();
                let fast_spans: Vec<_> = fast_out
                    .spans
                    .iter()
                    .map(|s| (s.row, s.start, s.end))
                    .collect();
                let gen_spans: Vec<_> = gen_out
                    .spans
                    .iter()
                    .map(|s| (s.row, s.start, s.end))
                    .collect();
                assert_eq!(fast_spans, gen_spans, "case {case} spans mismatch");
                let fast_cells: Vec<_> = fast_out
                    .cells
                    .iter()
                    .map(|c| (c.row, c.col, c.fraction.to_bits()))
                    .collect();
                let gen_cells: Vec<_> = gen_out
                    .cells
                    .iter()
                    .map(|c| (c.row, c.col, c.fraction.to_bits()))
                    .collect();
                assert_eq!(fast_cells, gen_cells, "case {case} cells mismatch");
            }
        }
    }
}

#[test]
fn fma_scan_matches_software_scan_bit_for_bit() {
    let cancel = AtomicBool::new(false);
    let grids = [
        Grid {
            width: 32,
            height: 32,
            transform: [0.0, 1.0, 0.0, 32.0, 0.0, -1.0],
            crs: "EPSG:3857".to_owned(),
        },
        Grid {
            width: 64,
            height: 64,
            transform: [4_000_000.0, 10.0, 0.0, 5_000_640.0, 0.0, -10.0],
            crs: "EPSG:3857".to_owned(),
        },
        Grid {
            width: 64,
            height: 64,
            transform: [
                29.0,
                0.0008333333333333334,
                0.0,
                -1.0,
                0.0,
                -0.0008333333333333334,
            ],
            crs: "EPSG:4326".to_owned(),
        },
    ];
    let mut state = 0x55AA_1234_9876_FEDC_u64;
    let mut next_f64 = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };
    let mut scratch = Scratch::default();
    for grid in &grids {
        let [ox, dx, _, oy, _, dy] = grid.transform;
        let to_world = |px: f64, py: f64| Coord {
            x: ox + px * dx,
            y: oy + py * dy,
        };
        // Exact-tie diamond + 24 slanted hexagons/polygons with holes.
        let mut shapes: Vec<(Vec<Coord<f64>>, Option<Vec<Coord<f64>>>)> = vec![(
            vec![
                to_world(6.0, 8.0),
                to_world(8.0, 3.0),
                to_world(10.0, 8.0),
                to_world(8.0, 13.0),
                to_world(6.0, 8.0),
            ],
            None,
        )];
        for _ in 0..24 {
            let cx = 6.0 + next_f64() * 20.0;
            let cy = 6.0 + next_f64() * 20.0;
            let r = 1.5 + next_f64() * 6.0;
            let sides = 5 + ((next_f64() * 7.0) as usize).min(6);
            let rot = next_f64() * std::f64::consts::TAU;
            let mut outer = Vec::with_capacity(sides + 1);
            let mut inner = Vec::with_capacity(sides + 1);
            for k in 0..sides {
                let a = rot + (k as f64) * std::f64::consts::TAU / (sides as f64);
                let rr = r * (0.7 + 0.3 * next_f64());
                outer.push(to_world(cx + rr * a.cos(), cy + rr * a.sin()));
                inner.push(to_world(
                    cx + (0.35 * rr) * a.cos(),
                    cy + (0.35 * rr) * a.sin(),
                ));
            }
            outer.push(outer[0]);
            inner.reverse();
            inner.push(inner[0]);
            shapes.push((outer, Some(inner)));
        }
        for (idx, (outer, hole)) in shapes.into_iter().enumerate() {
            let mut zone = Zone::default();
            zone.world.push_ring(outer.into_iter(), 0, false);
            if let Some(h) = hole {
                zone.world.push_ring(h.into_iter(), 0, true);
            }
            zone.place(grid, usize::MAX, &cancel).unwrap();
            let w = zone.window;
            let left = (w[0] as i64 - zone.origin[0]) as f64;
            let right = (w[2] as i64 - zone.origin[0]) as f64;
            let first = (w[1] as i64 - zone.origin[1]) as f64;
            let mut out_sw = Covered::default();
            zone.scan_loop::<false>(
                w,
                left,
                right,
                first,
                &mut scratch,
                &mut out_sw,
                usize::MAX,
                &cancel,
            )
            .unwrap();
            let mut out_dispatch = Covered::default();
            zone.scan(
                grid,
                w,
                &mut scratch,
                &mut out_dispatch,
                usize::MAX,
                &cancel,
            )
            .unwrap();
            let sw_spans: Vec<_> = out_sw
                .spans
                .iter()
                .map(|s| (s.row, s.start, s.end))
                .collect();
            let dp_spans: Vec<_> = out_dispatch
                .spans
                .iter()
                .map(|s| (s.row, s.start, s.end))
                .collect();
            assert_eq!(sw_spans, dp_spans, "shape {idx} spans differ");
            let sw_cells: Vec<_> = out_sw
                .cells
                .iter()
                .map(|c| (c.row, c.col, c.fraction.to_bits()))
                .collect();
            let dp_cells: Vec<_> = out_dispatch
                .cells
                .iter()
                .map(|c| (c.row, c.col, c.fraction.to_bits()))
                .collect();
            assert_eq!(sw_cells, dp_cells, "shape {idx} cells differ");
        }
    }
}

/// Regression test for PR #20 #8158430691: docs/NUMERICS.md promises dropped coverage is at most
/// 4 coordinate ULPs per edge through the pixel. At x = 4,000,000 m (1 ULP = 2^-31 m) with unit
/// cells and dy = 0.5, k <= 4 ULPs into column 6 snap to the pixel boundary while k >= 5 ULPs
/// (including k = 5 and Astra's k = 22) must preserve exact positive coverage (k * 2^-32).
#[test]
fn positive_coverage_matches_four_ulp_contract() {
    let cancel = AtomicBool::new(false);
    let grid = Grid {
        width: 16,
        height: 16,
        transform: [4_000_000., 1., 0., 4_000_016., 0., -1.],
        crs: "EPSG:3857".into(),
    };
    let ulp = f64::from_bits(4_000_006.0_f64.to_bits() + 1) - 4_000_006.0;
    assert_eq!(ulp, 2.0_f64.powi(-31));
    let mut scratch = Scratch::default();
    let mut prev = 0.0_f64;
    for k in 0..=32 {
        let x1 = 4_000_006.0 + (k as f64) * ulp;
        let ring = rectangle(4_000_004.0, 4_000_005.0, x1, 4_000_005.5);
        for use_rect in [true, false] {
            let mut zone = Zone::default();
            zone.world.push_ring(ring.iter().copied(), 0, false);
            zone.place(&grid, usize::MAX, &cancel).unwrap();
            if !use_rect {
                zone.rect = None;
            }
            let found = scan(&zone, &grid, zone.window, &mut scratch);
            // Row 10 corresponds to y in [4_000_005, 4_000_006]; col 6 is x in [4_000_006, 4_000_007].
            let frac = found.get(&(10, 6)).copied().unwrap_or(0.0);
            if k <= 4 {
                assert_eq!(
                    frac, 0.0,
                    "k={k} (<=4 ULPs, use_rect={use_rect}) should snap to boundary"
                );
            } else {
                let expected = (k as f64) * ulp * 0.5;
                assert!(
                    frac > 0.0 && (frac - expected).abs() <= 1e-15 * expected.max(1e-30),
                    "k={k} (>4 ULPs, use_rect={use_rect}): got {frac:e}, expected {expected:e}"
                );
            }
            if use_rect {
                assert!(frac >= prev, "k={k}: non-monotone {frac:e} < {prev:e}");
                prev = frac;
            }
        }
    }
}

/// Blocker A regression (Astra v06 PADDING.md / depth.py + extent.py):
/// 1. Adding empty leading rows or columns whose origin crosses 2^22 must not change positive
///    support at a corner that stayed below 2^22 (k = 0..4 snap, k = 5..24 strictly positive).
/// 2. Extending the opposite side of a polygon across 2^22 on a fixed raster must not change
///    positive support at the fixed sliver corner (both axis-aligned rect and general scanline,
///    positive and negative coordinates, x and y axes).
#[test]
fn positive_support_is_invariant_under_padding_and_far_endpoint_across_power_of_two() {
    let cancel = AtomicBool::new(false);
    let mut scratch = Scratch::default();
    let edge = (1u64 << 22) as f64 - 6.0; // 4,194,298.0 (< 2^22)
    let base = edge - 6.0; // 4,194,292.0
    let step = f64::from_bits(edge.to_bits() + 1) - edge;
    assert_eq!(step, 2.0_f64.powi(-31));

    // Counterexample 1: empty padding north (positive y) and west (negative x) crossing 2^22.
    for orientation in ["north", "west"] {
        let grids = if orientation == "north" {
            [
                Grid {
                    width: 16,
                    height: 8,
                    transform: [4_000_000., 1., 0., base + 8., 0., -1.],
                    crs: "EPSG:3857".into(),
                },
                Grid {
                    width: 16,
                    height: 16,
                    transform: [4_000_000., 1., 0., base + 16., 0., -1.],
                    crs: "EPSG:3857".into(),
                },
            ]
        } else {
            [
                Grid {
                    width: 8,
                    height: 16,
                    transform: [-base - 8., 1., 0., 4_000_016., 0., -1.],
                    crs: "EPSG:3857".into(),
                },
                Grid {
                    width: 16,
                    height: 16,
                    transform: [-base - 16., 1., 0., 4_000_016., 0., -1.],
                    crs: "EPSG:3857".into(),
                },
            ]
        };
        for k in 0..=24 {
            let end = edge + (k as f64) * step;
            let ring = if orientation == "north" {
                rectangle(4_000_005., base + 4., 4_000_005.5, end)
            } else {
                rectangle(-end, 4_000_005., -base - 4., 4_000_005.5)
            };
            for use_rect in [true, false] {
                let mut results = Vec::new();
                for (g_idx, grid) in grids.iter().enumerate() {
                    let mut zone = Zone::default();
                    zone.world.push_ring(ring.iter().copied(), 0, false);
                    zone.place(grid, usize::MAX, &cancel).unwrap();
                    if !use_rect {
                        zone.rect = None;
                    }
                    let found = scan(&zone, grid, zone.window, &mut scratch);
                    // World cell containing the sliver:
                    let (row, col) = if orientation == "north" {
                        // y in [edge, edge + 1], x in [4000005, 4000006]
                        let r = if g_idx == 0 { 1 } else { 9 };
                        (r, 5)
                    } else {
                        // x in [-edge - 1, -edge], y in [4000005, 4000006]
                        let c = if g_idx == 0 { 1 } else { 9 };
                        (10, c)
                    };
                    results.push(found.get(&(row, col)).copied().unwrap_or(0.0));
                }
                assert_eq!(
                    results[0].to_bits(),
                    results[1].to_bits(),
                    "padding mismatch orientation={orientation} k={k} use_rect={use_rect}: {:?}",
                    results
                );
                if k <= 4 {
                    assert_eq!(results[0], 0.0, "orientation={orientation} k={k}");
                } else {
                    let expected = (k as f64) * step * 0.5;
                    assert!(
                        results[0] > 0.0 && (results[0] - expected).abs() <= 1e-15 * expected,
                        "orientation={orientation} k={k} use_rect={use_rect}: got {:e}, expected {:e}",
                        results[0],
                        expected
                    );
                }
            }
        }
    }

    // Counterexample 2: fixed raster, extending opposite box side across 2^22 (east & south).
    for axis in ["east", "south"] {
        let grid = if axis == "east" {
            Grid {
                width: 16,
                height: 16,
                transform: [edge - 4., 1., 0., 4_000_016., 0., -1.],
                crs: "EPSG:3857".into(),
            }
        } else {
            Grid {
                width: 16,
                height: 16,
                transform: [4_000_000., 1., 0., -edge + 4., 0., -1.],
                crs: "EPSG:3857".into(),
            }
        };
        for k in 0..=24 {
            let lo = edge - (k as f64) * step;
            for mode in 0..3 {
                let mut fracs = Vec::new();
                for extent in [2.0_f64, 10.0_f64] {
                    let ring = if axis == "east" {
                        rectangle(lo, 4_000_005., edge + extent, 4_000_005.5)
                    } else {
                        rectangle(4_000_005., -edge - extent, 4_000_005.5, -lo)
                    };
                    let mut zone = Zone::default();
                    zone.world.push_ring(ring.iter().copied(), 0, false);
                    zone.place(&grid, usize::MAX, &cancel).unwrap();
                    if mode >= 1 {
                        zone.rect = None;
                    }
                    if mode == 2 {
                        zone.all_orthogonal = false;
                    }
                    let found = scan(&zone, &grid, zone.window, &mut scratch);
                    let cell = if axis == "east" { (10, 3) } else { (3, 5) };
                    fracs.push(found.get(&cell).copied().unwrap_or(0.0));
                }
                assert_eq!(
                    fracs[0].to_bits(),
                    fracs[1].to_bits(),
                    "far-endpoint mismatch axis={axis} k={k} mode={mode}: {:?}",
                    fracs
                );
                if k <= 4 {
                    assert_eq!(fracs[0], 0.0, "axis={axis} k={k} mode={mode}");
                } else {
                    let expected = (k as f64) * step * 0.5;
                    assert!(
                        fracs[0] > 0.0 && (fracs[0] - expected).abs() <= 1e-15 * expected,
                        "axis={axis} k={k} mode={mode}: got {:e}, expected {:e}",
                        fracs[0],
                        expected
                    );
                }
            }
        }
    }
}

#[test]
fn orthogonal_scan_matches_general_scan_exactly() {
    let cancel = AtomicBool::new(false);
    let mut scratch = Scratch::default();
    let grids = [
        Grid {
            width: 32,
            height: 32,
            transform: [0.0, 1.0, 0.0, 32.0, 0.0, -1.0],
            crs: "EPSG:3857".to_owned(),
        },
        Grid {
            width: 32,
            height: 32,
            transform: [4_194_294.0, 1.0, 0.0, 4_194_326.0, 0.0, -1.0],
            crs: "EPSG:3857".to_owned(),
        },
        Grid {
            width: 32,
            height: 32,
            transform: [
                29.0,
                0.008333333333333333,
                0.0,
                -1.0,
                0.0,
                -0.008333333333333333,
            ],
            crs: "EPSG:4326".to_owned(),
        },
    ];

    for (g_idx, grid) in grids.iter().enumerate() {
        let [ox, dx, _, oy, _, dy] = grid.transform;
        let to_world = |px: f64, py: f64| Coord {
            x: ox + px * dx,
            y: oy + py * dy,
        };

        // 1. Dense sub-pixel staircase (10 steps per pixel!) with an interior hole, exact
        //    integer-boundary edges, and a second disjoint part.
        let mut stair = Vec::new();
        stair.push(to_world(2.0, 2.0));
        stair.push(to_world(14.3, 2.0));
        for k in 0..80 {
            let x = 14.3 - (k as f64) * 0.1;
            let y0 = 3.0 + (k as f64) * 0.1;
            let y1 = 3.0 + ((k + 1) as f64) * 0.1;
            if k == 0 {
                stair.push(to_world(x, y1));
            } else {
                stair.push(to_world(x, y0));
                stair.push(to_world(x, y1));
            }
        }
        stair.push(to_world(2.0, 3.0 + 80.0 * 0.1));
        stair.push(to_world(2.0, 2.0));

        // Hole inside the staircase with a sub-pixel notch and integer-aligned sides.
        let hole = vec![
            to_world(4.0, 4.0),
            to_world(4.0, 6.4),
            to_world(5.7, 6.4),
            to_world(5.7, 5.2),
            to_world(6.0, 5.2),
            to_world(6.0, 4.0),
            to_world(4.0, 4.0),
        ];

        // Second part clipped partially outside the raster and crossing window boundaries.
        let part2 = vec![
            to_world(20.25, 18.0),
            to_world(34.5, 18.0),
            to_world(34.5, 22.75),
            to_world(24.0, 22.75),
            to_world(24.0, 20.5),
            to_world(20.25, 20.5),
            to_world(20.25, 18.0),
        ];

        let mut zone = Zone::default();
        zone.world.push_ring(stair.clone(), 0, false);
        zone.world.push_ring(hole.clone(), 0, true);
        zone.world.push_ring(part2.clone(), 1, false);
        zone.place(grid, usize::MAX, &cancel).unwrap();
        assert!(zone.all_orthogonal, "grid {g_idx} should be orthogonal");
        assert!(zone.rect.is_none());

        let mut zone_csr = Zone::default();
        zone_csr.world.push_ring(stair, 0, false);
        zone_csr.world.push_ring(hole, 0, true);
        zone_csr.world.push_ring(part2, 1, false);
        zone_csr.place_for_scan(grid, usize::MAX, &cancel).unwrap();
        assert!(
            zone_csr.ortho.is_some(),
            "grid {g_idx} should build OrthoBuckets"
        );
        assert!(
            zone_csr.edges.is_empty(),
            "CSR ortho zone should not build Edge vec"
        );

        // Verify multi-block Zone::blocks parity between CSR OrthoBuckets and general Edge blocks.
        let mut csr_blocks = Vec::new();
        zone_csr.blocks([8, 8], &mut scratch, |row, cols| {
            csr_blocks.push((row, cols))
        });
        let mut edge_blocks = Vec::new();
        zone.blocks([8, 8], &mut scratch, |row, cols| {
            edge_blocks.push((row, cols))
        });
        assert_eq!(
            csr_blocks, edge_blocks,
            "grid {g_idx} multi-block blocks() mismatch"
        );

        // Test both full window and several clipped sub-windows!
        let windows = [
            zone.window,
            [3, 3, 12, 10],
            [5, 2, 15, 12],
            [20, 17, 32, 24],
            [0, 0, 32, 32],
        ];
        for (w_idx, win) in windows.into_iter().enumerate() {
            let mut fast_out = Covered::default();
            zone.scan(grid, win, &mut scratch, &mut fast_out, usize::MAX, &cancel)
                .unwrap();

            let mut csr_out = Covered::default();
            zone_csr
                .scan(grid, win, &mut scratch, &mut csr_out, usize::MAX, &cancel)
                .unwrap();

            let mut gen_out = Covered::default();
            let w = [
                win[0].max(zone.window[0]),
                win[1].max(zone.window[1]),
                win[2].min(zone.window[2]),
                win[3].min(zone.window[3]),
            ];
            if w[0] < w[2] && w[1] < w[3] {
                let left = (w[0] as i64 - zone.origin[0]) as f64;
                let right = (w[2] as i64 - zone.origin[0]) as f64;
                let first = (w[1] as i64 - zone.origin[1]) as f64;
                zone.scan_loop::<false>(
                    w,
                    left,
                    right,
                    first,
                    &mut scratch,
                    &mut gen_out,
                    usize::MAX,
                    &cancel,
                )
                .unwrap();
            }

            let gen_spans: Vec<_> = gen_out
                .spans
                .iter()
                .map(|s| (s.row, s.start, s.end))
                .collect();
            let gen_cells: Vec<_> = gen_out
                .cells
                .iter()
                .map(|c| (c.row, c.col, c.fraction))
                .collect();

            for (label, got) in [("edges_ortho", &fast_out), ("csr_ortho", &csr_out)] {
                let got_spans: Vec<_> = got.spans.iter().map(|s| (s.row, s.start, s.end)).collect();
                assert_eq!(
                    got_spans, gen_spans,
                    "grid {g_idx} window {w_idx} {label} spans mismatch"
                );
                let got_cells: Vec<_> = got
                    .cells
                    .iter()
                    .map(|c| (c.row, c.col, c.fraction))
                    .collect();
                assert_eq!(
                    got_cells.len(),
                    gen_cells.len(),
                    "grid {g_idx} window {w_idx} {label} cell count mismatch"
                );
                for (fc, gc) in got_cells.iter().zip(&gen_cells) {
                    assert_eq!(
                        (fc.0, fc.1),
                        (gc.0, gc.1),
                        "grid {g_idx} window {w_idx} {label} cell coord mismatch"
                    );
                    assert!(
                        (fc.2 - gc.2).abs() <= 4.0 * f64::EPSILON,
                        "grid {g_idx} window {w_idx} {label} cell ({},{}) fraction mismatch: fast={} gen={}",
                        fc.0,
                        fc.1,
                        fc.2,
                        gc.2
                    );
                }
            }
        }
    }

    // Regression: an integer-aligned orthogonal polygon with a 1-row-tall shelf that does not
    // cross a multi-row block's midpoint must still report every block it covers.
    let int_grid = Grid {
        width: 32,
        height: 32,
        transform: [0.0, 1.0, 0.0, 32.0, 0.0, -1.0],
        crs: "EPSG:3857".to_owned(),
    };
    let shelf = vec![
        Coord { x: 0.0, y: 20.0 },
        Coord { x: 16.0, y: 20.0 },
        Coord { x: 16.0, y: 21.0 },
        Coord { x: 4.0, y: 21.0 },
        Coord { x: 4.0, y: 28.0 },
        Coord { x: 0.0, y: 28.0 },
        Coord { x: 0.0, y: 20.0 },
    ];
    let mut z_edge = Zone::default();
    z_edge.world.push_ring(shelf.clone(), 0, false);
    z_edge.place(&int_grid, usize::MAX, &cancel).unwrap();
    let mut z_csr = Zone::default();
    z_csr.world.push_ring(shelf, 0, false);
    z_csr
        .place_for_scan(&int_grid, usize::MAX, &cancel)
        .unwrap();
    assert!(z_csr.ortho.is_some());
    for block_edge in [2, 3, 4, 8] {
        let mut eb = Vec::new();
        z_edge.blocks([block_edge, block_edge], &mut scratch, |r, c| {
            eb.push((r, c))
        });
        let mut cb = Vec::new();
        z_csr.blocks([block_edge, block_edge], &mut scratch, |r, c| {
            cb.push((r, c))
        });
        assert_eq!(cb, eb, "integer shelf blocks({block_edge}) mismatch");
    }
}

#[test]
fn distant_horizontal_step_does_not_erase_local_five_ulp_support() {
    let cancel = AtomicBool::new(false);
    let edge = (1u64 << 22) as f64 - 0.25;
    let ulp = (edge.next_up() - edge).abs();
    let steps = [0usize, 1, 3, 4, 5, 6, 7, 8, 9, 10, 22, 23];

    for axis in ["north", "south", "east", "west"] {
        let reflected = matches!(axis, "south" | "west");
        let transposed = matches!(axis, "east" | "west");
        let origin = if reflected { -edge - 10.0 } else { edge - 6.0 };
        let grid = Grid {
            width: 16,
            height: 16,
            transform: [origin, 1.0, 0.0, origin + 16.0, 0.0, -1.0],
            crs: "EPSG:3857".to_owned(),
        };
        let place = |mut x: f64, mut y: f64| -> Coord<f64> {
            if transposed {
                std::mem::swap(&mut x, &mut y);
            }
            if reflected {
                x = 16.0 - x;
                y = 16.0 - y;
            }
            Coord {
                x: origin + x,
                y: origin + y,
            }
        };
        // Target pixel corresponding to local (3.5, 6.5) before transform.
        let p_mid = place(3.5, 6.5);
        let target_col = (p_mid.x - origin).floor() as usize;
        let target_row = 15 - (p_mid.y - origin).floor() as usize;

        for &k in &steps {
            let top = 6.0 + k as f64 * ulp;
            let expected = if k > 4 { k as f64 * ulp } else { 0.0 };
            for mode in ["flat", "near", "far", "far_slanted"] {
                let mut ring = vec![place(1.0, 4.0), place(12.0, 4.0)];
                match mode {
                    "flat" => ring.push(place(12.0, top)),
                    "near" => {
                        ring.push(place(12.0, 6.125));
                        ring.push(place(8.0, 6.125));
                        ring.push(place(8.0, top));
                    }
                    "far" => {
                        ring.push(place(12.0, 6.75));
                        ring.push(place(8.0, 6.75));
                        ring.push(place(8.0, top));
                    }
                    // Non-orthogonal distant edge forces general `scan_loop` / `cut_edges_mode` /
                    // `add_cells_mode` path.
                    "far_slanted" => {
                        ring.push(place(12.0, 6.75));
                        ring.push(place(8.25, 6.75));
                        ring.push(place(8.0, top));
                    }
                    _ => unreachable!(),
                }
                ring.push(place(1.0, top));
                ring.push(place(1.0, 4.0));

                let mut scratch = Scratch::default();
                for (path_kind, use_csr, force_general) in [
                    ("csr", true, false),
                    ("edges_ortho", false, false),
                    ("general", false, true),
                ] {
                    let mut zone = Zone::default();
                    zone.world.push_ring(ring.clone(), 0, false);
                    if use_csr {
                        zone.place_for_scan(&grid, usize::MAX, &cancel).unwrap();
                    } else {
                        zone.place(&grid, usize::MAX, &cancel).unwrap();
                    }
                    let mut out = Covered::default();
                    if force_general {
                        let w = zone.window;
                        let left = (w[0] as i64 - zone.origin[0]) as f64;
                        let right = (w[2] as i64 - zone.origin[0]) as f64;
                        let first = (w[1] as i64 - zone.origin[1]) as f64;
                        zone.scan_loop::<false>(
                            w,
                            left,
                            right,
                            first,
                            &mut scratch,
                            &mut out,
                            usize::MAX,
                            &cancel,
                        )
                        .unwrap();
                    } else {
                        zone.scan(
                            &grid,
                            zone.window,
                            &mut scratch,
                            &mut out,
                            usize::MAX,
                            &cancel,
                        )
                        .unwrap();
                    }
                    let got = out
                        .cells
                        .iter()
                        .find(|c| c.row == target_row && c.col == target_col)
                        .map_or(0.0, |c| c.fraction);
                    assert!(
                        (got - expected).abs() <= 1e-18,
                        "axis={axis} k={k} mode={mode} path={path_kind}: got={got} expected={expected}"
                    );
                }
            }
        }
    }

    // Also verify a gently slanted edge whose clipped segment inside pixel (3, 6) stays strictly
    // below 2^22 while row 6 itself straddles 2^22 (so `y + 0.5` is above 2^22).
    let origin = edge - 6.0;
    let grid = Grid {
        width: 16,
        height: 16,
        transform: [origin, 1.0, 0.0, origin + 16.0, 0.0, -1.0],
        crs: "EPSG:3857".to_owned(),
    };
    let ring = vec![
        Coord {
            x: origin + 1.0,
            y: origin + 4.0,
        },
        Coord {
            x: origin + 12.0,
            y: origin + 4.0,
        },
        Coord {
            x: origin + 12.0,
            y: origin + 6.75,
        },
        Coord {
            x: origin + 8.0,
            y: origin + 6.75,
        },
        Coord {
            x: origin + 8.0,
            y: origin + 6.0 + 7.0 * ulp,
        },
        Coord {
            x: origin + 1.0,
            y: origin + 6.0 + 5.0 * ulp,
        },
        Coord {
            x: origin + 1.0,
            y: origin + 4.0,
        },
    ];
    let mut zone = Zone::default();
    zone.world.push_ring(ring, 0, false);
    zone.place(&grid, usize::MAX, &cancel).unwrap();
    let mut scratch = Scratch::default();
    let mut out = Covered::default();
    zone.scan(
        &grid,
        zone.window,
        &mut scratch,
        &mut out,
        usize::MAX,
        &cancel,
    )
    .unwrap();
    let target_row = 15 - 6;
    let target_col = 3;
    let got = out
        .cells
        .iter()
        .find(|c| c.row == target_row && c.col == target_col)
        .map_or(0.0, |c| c.fraction);
    let expected = (5.0 + 2.0 * 2.5 / 7.0) * ulp;
    assert!(
        (got - expected).abs() <= 1e-16,
        "slanted 5-7 ULP edge across 2^22 row lost support: got={got} expected={expected}"
    );
}

#[test]
fn dd_div_and_piece_contrib_match_exact_rational_and_symmetry() {
    use num_rational::BigRational;
    use num_traits::{Signed, ToPrimitive, Zero};

    let to_rat = |d: Dd| -> BigRational {
        BigRational::from_float(d.0).unwrap() + BigRational::from_float(d.1).unwrap()
    };

    // 1. Verify DWDivDW2 matches BigRational to >100 bits and is strictly odd under sign flips.
    let vals = [
        Dd::from(1.0),
        Dd::from(3.0),
        Dd::from(7.0),
        Dd::sub_f64(10.0, 0.3),
        Dd::sub_f64(1.0, 1e-15),
        Dd::norm(1.0 / 3.0, 1e-17),
        Dd::norm(12345.6789, -3.5e-13),
        Dd::from(1e-12),
        Dd::from(1e6),
    ];
    for &a in &vals {
        for &b in &vals {
            let q = a.div_mode::<false>(b);
            assert_eq!((-a).div_mode::<false>(b), -q, "oddness in numerator failed");
            assert_eq!(a.div_mode::<false>(-b), -q, "oddness in denominator failed");
            assert_eq!((-a).div_mode::<false>(-b), q, "evenness failed");
            let exact = to_rat(a) / to_rat(b);
            let rel = ((to_rat(q) - &exact) / &exact).abs().to_f64().unwrap();
            assert!(rel < 1e-30, "DWDivDW2 relative error too large: {rel:e}");
        }
    }

    // 2. Verify piece_contrib_mode matches exact Green's-theorem integral across all 4 branches
    //    (interior, spanning, left-entry triangle, right-exit trapezoid) and both signs.
    let cases = [
        (0.25, 0.75, 0.6),               // interior
        (-1.3, 2.7, 1.0),                // full span across [0, 1]
        (-2.4, 0.37, 0.8),               // enters left, ends inside (0, 1)
        (0.63, 3.1, 0.9),                // starts inside (0, 1), exits right
        (1.0 - 1e-14, 1.0 + 1e-14, 1.0), // tight cancellation near x = 1
        (-1e-100, 1e-100, 1.0),          // extreme underflow guard on b^2
    ];
    let zero = BigRational::zero();
    let one = BigRational::from_integer(1.into());
    let half = BigRational::new(1.into(), 2.into());
    for &(l, r, h_abs) in &cases {
        let left = Dd::from(l);
        let right = Dd::from(r);
        let span = right - left;
        let height = Dd::from(h_abs);
        let scale = if r.ceil() > l.floor() + 1.0 {
            height.div_mode::<false>(span)
        } else {
            Dd::ZERO
        };
        let p_pos = Piece {
            left,
            right,
            height,
            scale,
        };
        // Exact mirror across x = 0.5 with negative height.
        let p_neg = Piece {
            left: Dd::from(1.0) - right,
            right: Dd::from(1.0) - left,
            height: -height,
            scale,
        };
        let got_pos = piece_contrib_mode::<false>(&p_pos, 0.0, 1.0, Dd::ZERO, Dd::ONE);
        let got_neg = piece_contrib_mode::<false>(&p_neg, 0.0, 1.0, Dd::ZERO, Dd::ONE);
        assert_eq!(
            got_pos.to_f64().to_bits(),
            got_neg.to_f64().to_bits(),
            "mirror symmetry failed for ({l}, {r}, {h_abs})"
        );
        let lr = to_rat(left);
        let rr = to_rat(right);
        let hr = to_rat(height);
        let exact = if lr >= zero && rr <= one {
            &hr * (&lr + &rr) * &half
        } else {
            let from = if lr > zero { lr.clone() } else { zero.clone() };
            let to = if rr < one { rr.clone() } else { one.clone() };
            let num = (&from + &to) * &half * (&to - &from) + (&rr - &to);
            &hr * num / (&rr - &lr)
        };
        let got_f = got_pos.to_f64();
        let exp_f = exact.to_f64().unwrap();
        assert!(
            (got_f - exp_f).abs() <= 2.0 * f64::EPSILON * exp_f.abs().max(1e-300),
            "piece_contrib mismatch for ({l}, {r}, {h_abs}): got={got_f:e} exp={exp_f:e}"
        );
    }

    // 3. Verify rotated/tilted multi-row polygons match exact rational scan and remain split-invariant.
    let cancel = AtomicBool::new(false);
    let grid = Grid {
        width: 64,
        height: 64,
        transform: [467_143.161, 100.0, 0.0, 5_711_353.869, 0.0, -100.0],
        crs: "EPSG:32631".into(),
    };
    let cx = 467_143.161 + 3137.4;
    let cy = 5_711_353.869 - 3182.7;
    let mut ring = Vec::with_capacity(129);
    for i in 0..128 {
        let th = (i as f64) * std::f64::consts::TAU / 128.0;
        ring.push(Coord {
            x: cx + 2813.0 * th.cos(),
            y: cy + 2813.0 * th.sin(),
        });
    }
    ring.push(ring[0]);
    let mut zone = Zone::default();
    zone.world.push_ring(ring, 0, false);
    zone.place(&grid, usize::MAX, &cancel).unwrap();
    let mut scratch = Scratch::default();
    let full = scan(&zone, &grid, zone.window, &mut scratch);
    let mid_y = (zone.window[1] + zone.window[3]) / 2;
    let top = scan(
        &zone,
        &grid,
        [zone.window[0], zone.window[1], zone.window[2], mid_y],
        &mut scratch,
    );
    let bot = scan(
        &zone,
        &grid,
        [zone.window[0], mid_y, zone.window[2], zone.window[3]],
        &mut scratch,
    );
    assert_eq!(full.len(), top.len() + bot.len());
    for (k, v) in top.into_iter().chain(bot) {
        assert_eq!(
            full.get(&k).copied().map(f64::to_bits),
            Some(v.to_bits()),
            "split window mismatch at {k:?}"
        );
    }
    let total: f64 = full.values().sum();
    assert!(
        zone.allows(total),
        "circle sum {total} outside expected {:?}",
        zone.expected
    );
}
