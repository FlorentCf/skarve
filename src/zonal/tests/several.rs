//! Several rasters in one call, and weights that are stored in another raster.
use super::*;
use crate::{
    alignment::{Common, common_grid},
    source::MAX_BANDS,
    zonal::rasters::{Chosen, Fault, Queries, Refused, Tables, Weights},
};

const UNWEIGHTED: &[&str] = &[
    "count", "pixels", "coverage", "sum", "max", "median", "frac",
];
const WEIGHTED: &[&str] = &["weights", "weighted_sum", "weighted_mean", "weighted_std"];
const WEIGHTED_CLASSES: &[&str] = &["weighted_frac", "class_weight"];
/// Where they change from one value to the next depends on the last digits.
const JUMPING: &[&str] = &["weighted_median", "weighted_majority", "weighted_p90"];

/// A raster, and where it lies on a lattice of small pixels: where it begins, and how many of them
/// its own pixels have.
struct Lying {
    source: Arc<Source>,
    first: [i64; 2],
    factor: [usize; 2],
}

/// Small pixels, of which those of all rasters consist.
struct Lattice {
    origin: Grid,
    /// How many of them the pixels of `origin` have.
    parts: [usize; 2],
}

impl Lattice {
    fn random_raster(
        &self,
        r: &mut Random,
        first: [i64; 2],
        factor: [usize; 2],
        bands: usize,
    ) -> Lying {
        let [x, a, b, y, c, d] = self.origin.transform;
        let own = [0, 1].map(|side| first[side] as f64 / self.parts[side] as f64);
        let size = [0, 1].map(|side| factor[side] as f64 / self.parts[side] as f64);
        let grid = Grid {
            width: r.int(5, 40) as usize,
            height: r.int(5, 40) as usize,
            transform: [
                x + own[0] * a + own[1] * b,
                a * size[0],
                b * size[1],
                y + own[0] * c + own[1] * d,
                c * size[0],
                d * size[1],
            ],
            crs: self.origin.crs.clone(),
        };
        let types = [
            RawScalarType::Float32,
            RawScalarType::Byte,
            RawScalarType::Int16,
            RawScalarType::Float64,
        ];
        let types: Vec<RawScalarType> = (0..bands).map(|_| types[r.int(0, 3) as usize]).collect();
        let tile = match r.int(0, 3) {
            0 => None,
            1 => Some((grid.width, 1)),
            _ => Some((r.int(3, 50) as usize, r.int(3, 50) as usize)),
        };
        let source = Source::new(grid, &types, tile).fill(|_, _| r.int(-1, 5) as f64);
        Lying {
            source: Arc::new(source),
            first,
            factor,
        }
    }

    /// A band of a raster, and one of its weights, on a grid with the small pixels.
    fn together(&self, raster: &Lying, band: usize, nodata: &[f64], weights: &Lying) -> Source {
        let own = &raster.source.metadata.grid;
        let grid = Common {
            factor: raster.factor,
            weights: Vec::new(),
        }
        .grid(own);
        let stored = |other: &Lying, band: usize, place: [usize; 2]| {
            let size = [
                other.source.metadata.grid.width,
                other.source.metadata.grid.height,
            ];
            let [x, y] = [0, 1].map(|side| {
                let small = place[side] as i64 + raster.first[side] - other.first[side];
                let pixel = small.div_euclid(other.factor[side] as i64);
                usize::try_from(pixel)
                    .ok()
                    .filter(|&pixel| pixel < size[side])
            });
            Some(other.source.values[band][y? * size[0] + x?])
        };
        let width = grid.width;
        let source = Source::new(grid, &[RawScalarType::Float64; 2], None);
        source.fill(|of, i| {
            let place = [i % width, i / width];
            if of == 1 {
                return stored(weights, 0, place).unwrap_or(NODATA);
            }
            let value = stored(raster, band, place).unwrap();
            if nodata.contains(&value) {
                NODATA
            } else {
                value
            }
        })
    }
}

/// How far a corner can move, in pixels, because coordinates have about 16 digits.
fn blur_of(grid: &Grid) -> f64 {
    let [x, a, b, y, c, d] = grid.transform;
    let moved = (d.abs() + c.abs()) * x.abs() + (b.abs() + a.abs()) * y.abs();
    4. * f64::EPSILON * moved / (a * d - b * c).abs()
}

fn bits_of(tables: &Tables) -> Vec<Vec<u64>> {
    let column = |c: &Column| c.values.iter().map(|v| v.to_bits()).collect();
    tables.columns.iter().map(column).collect()
}

fn queries<'a>(
    rasters: Vec<Chosen>,
    weights: Weights,
    zones: &'a dyn Zones,
    statistics: &[&str],
    cancel: &'a AtomicBool,
) -> Queries<'a> {
    Queries {
        rasters,
        weights,
        zones,
        crs: Some("LOCAL"),
        reproject: false,
        nodata: Vec::new(),
        statistics: parse(statistics),
        invalid: Invalid::Error,
        threads: Some(2),
        cancel,
    }
}

fn chosen(source: &Arc<Source>, bands: &[usize]) -> Chosen {
    Chosen {
        name: "one".into(),
        raster: source.clone(),
        bands: bands.to_vec(),
    }
}

#[test]
fn rasters_and_weights_with_other_pixels_are_measured_right() {
    // Longer runs: SKARVE_FUZZ=<seed>,<rounds> cargo test --release rasters_and_weights
    let setting = std::env::var("SKARVE_FUZZ").unwrap_or("1,25".into());
    let (seed, rounds) = setting.split_once(',').unwrap();
    let mut r = Random(seed.parse().unwrap());
    let cancel = AtomicBool::new(false);
    let (mut compared, mut jumping, mut weightless) = (0, 0, 0);
    for round in 0..rounds.parse().unwrap() {
        let mut several = |most: i64| [0; 2].map(|_| r.int(1, most) as usize);
        let (parts, factor) = (several(3), several(5));
        let lattice = Lattice {
            origin: random_grid(&mut r),
            parts,
        };
        let mut place = |most: i64| [0; 2].map(|_| r.int(-most, most));
        let first = place(40);
        let weights = lattice.random_raster(&mut r, first, factor, 1);
        // Some rasters have the same grid, and others are somewhere else or have larger pixels.
        let mut rasters: Vec<(Lying, Vec<usize>)> = Vec::new();
        for _ in 0..r.int(1, 4) {
            let bands = r.int(1, 3) as usize;
            let (first, factor) = match r.int(0, 3) {
                0 => {
                    let first = [0; 2].map(|_| r.int(-9, 9));
                    (first, parts.map(|parts| parts * r.int(1, 2) as usize))
                }
                _ => ([0; 2], parts),
            };
            let mut raster = lattice.random_raster(&mut r, first, factor, bands);
            if let Some((before, _)) = rasters.last()
                && (before.first, before.factor) == (first, factor)
            {
                let grid = before.source.metadata.grid.clone();
                let types = vec![RawScalarType::Int16; bands];
                let source = Source::new(grid, &types, raster.source.tile);
                raster.source = Arc::new(source.fill(|_, _| r.int(-1, 5) as f64));
            }
            let mut chosen: Vec<usize> = (0..bands).collect();
            chosen.rotate_left(r.int(0, bands as i64 - 1) as usize);
            chosen.truncate(r.int(1, bands as i64) as usize);
            rasters.push((raster, chosen));
        }
        let nodata = [&[][..], &[3.], &[0., 2.]][r.int(0, 2) as usize].to_vec();

        // The zones have to be valid on all grids.
        let commons: Vec<_> = (rasters.iter())
            .map(|(raster, _)| {
                let grid = &raster.source.metadata.grid;
                common_grid(grid, &weights.source.metadata.grid).unwrap()
            })
            .collect();
        let together: Vec<Vec<Source>> = (rasters.iter())
            .map(|(raster, bands)| {
                let together = |&band| lattice.together(raster, band, &nodata, &weights);
                bands.iter().map(together).collect()
            })
            .collect();
        let (width, height) = (lattice.origin.width as f64, lattice.origin.height as f64);
        let mut zones = Vec::new();
        while zones.len() < 12 {
            let rings = random_rings(&mut r, width, height);
            if rings.is_empty() {
                zones.push(Value::Null);
                continue;
            }
            let zone = geometry(&rings, &lattice.origin);
            let is_valid = |grid: &Grid| Zone::read(&zone, grid, usize::MAX, &cancel).is_ok();
            let grids = rasters
                .iter()
                .map(|(raster, _)| &raster.source.metadata.grid);
            let small = together.iter().map(|sources| &sources[0].metadata.grid);
            let mut own = rasters.iter().zip(&commons);
            if grids.chain(small).all(is_valid)
                && own.all(|((raster, _), common)| {
                    is_valid(&common.grid(&raster.source.metadata.grid))
                })
            {
                zones.push(zone);
            }
        }
        let names: Vec<&str> = [WEIGHTED, UNWEIGHTED, JUMPING, WEIGHTED_CLASSES].concat();
        let statistics = parse(&names);
        let are_remote = r.int(0, 2) == 0;
        let shared = |lying: &Lying| -> Arc<SharedSource> {
            match are_remote {
                true => Arc::new(Remote::new(&lying.source, 5, 3)),
                false => lying.source.clone(),
            }
        };
        let run_on = |some: std::ops::Range<usize>, threads, limits| {
            let chosen = rasters[some].iter().map(|(raster, bands)| Chosen {
                name: String::new(),
                raster: shared(raster),
                bands: bands.clone(),
            });
            let weights = Weights::Other(shared(&weights), 0);
            let mut queries = queries(chosen.collect(), weights, &zones, &names, &cancel);
            queries.nodata = nodata.clone();
            queries.threads = Some(threads);
            queries.measure(queries.plan().unwrap(), limits).unwrap()
        };
        let tables = run_on(0..rasters.len(), 1, LIMITS);
        let other = run_on(0..rasters.len(), 3, TIGHT);
        assert_eq!(bits_of(&other), bits_of(&tables), "round {round}");
        for raster in 0..rasters.len() {
            // Others do not matter.
            let alone = run_on(raster..raster + 1, 2, LIMITS);
            let of_raster = tables
                .columns
                .iter()
                .filter(|column| column.raster == raster);
            let of_raster: Vec<&Column> = of_raster.collect();
            assert_eq!(of_raster.len(), alone.columns.len());
            for (one, other) in of_raster.iter().zip(&alone.columns) {
                assert_eq!(one.class, other.class);
                let same = one.values.iter().zip(&other.values);
                same.for_each(|(a, b)| assert_eq!(a.to_bits(), b.to_bits(), "round {round}"));
            }
            assert_eq!(tables.touching[raster], alone.touching[0]);

            let (lying, bands) = &rasters[raster];
            let blur = 100. * blur_of(&together[raster][0].metadata.grid);
            let is_known = commons[raster].factor == lying.factor;
            weightless += usize::from(commons[raster].weights.is_empty());
            let is_weightless = tables.weightless.contains(&raster);
            assert_eq!(is_weightless, commons[raster].weights.is_empty());
            for (i, zone) in zones.iter().enumerate() {
                let on = |grid: &Grid| match zone.is_null() {
                    true => Default::default(),
                    false => cover(zone, grid),
                };
                let (pixels, area) = on(&lying.source.metadata.grid);
                let (small, _) = on(&together[raster][0].metadata.grid);
                for (band, &of_raster) in bands.iter().enumerate() {
                    let mut own = values(&lying.source, of_raster, Weighting::None, None, &pixels);
                    let stored = |value: f64| (value - 1.) / 0.5;
                    own.retain(|pixel| !nodata.contains(&stored(pixel.value)));
                    let fine = &together[raster][band];
                    let fine = values(fine, 0, stored_in(1), None, &small);
                    let weight: f64 = fine.iter().map(|p| p.covered * p.weight).sum();
                    let of_band = |c: &&Column| (c.raster, c.band) == (raster, band);
                    let mut columns = tables.columns.iter().filter(of_band);
                    let weights_found = columns.find(|c| names[c.statistic] == "weights");
                    let weights_found = weights_found.unwrap().values[i];
                    let has_weight = weight.max(weights_found) > 0.;
                    let columns = tables.columns.iter();
                    for column in columns.filter(|c| (c.raster, c.band) == (raster, band)) {
                        let statistic = statistics[column.statistic];
                        let name = names[column.statistic];
                        if JUMPING.contains(&name) {
                            if !is_known {
                                continue;
                            }
                            jumping += 1;
                        }
                        let pixels = if statistic.is_weighted() { &fine } else { &own };
                        let mut truth = match (name, column.class) {
                            ("class_weight", Some(class)) => {
                                let of_class = pixels.iter().filter(|p| p.value == class);
                                of_class.map(|p| p.covered * p.weight).sum()
                            }
                            _ => expected(statistic, column.class, pixels, area),
                        };
                        let is_sum = ["weights", "weighted_sum", "class_weight"].contains(&name);
                        if is_sum {
                            // Each weight is there for so many small pixels.
                            truth /= (weights.factor[0] * weights.factor[1]) as f64;
                        }
                        let found = column.values[i];
                        // Corners of the zones are rounded, and the deviation of equal values is
                        // not exactly zero.
                        let limit = if name == "weighted_std" { 1e-6 } else { 1e-8 };
                        let mut limit = (limit + blur) * truth.abs().max(1.);
                        // The less weight there is, the more does rounding change a mean.
                        if statistic.is_weighted() && !is_sum && has_weight {
                            if weight < blur {
                                continue;
                            }
                            limit /= weight.min(1.);
                        }
                        assert!(
                            (found - truth).abs() <= limit || found.is_nan() && truth.is_nan(),
                            "round {round}, zone {i}, raster {raster}, band {band}, {name} of \
                             {:?}: {found} and not {truth}\n{zone}",
                            column.class
                        );
                        compared += 1;
                    }
                }
            }
        }
    }
    println!("{compared} values compared, {jumping} of them jump, {weightless} without weights");
    assert!(compared > 5_000 && jumping > 100);
}

/// Pixels of one size with values from their number.
fn plain(
    [width, height]: [usize; 2],
    [x, y]: [f64; 2],
    pixel: f64,
    value: impl Fn(usize) -> f64,
) -> Arc<Source> {
    let grid = Grid {
        width,
        height,
        transform: [x, pixel, 0., y, 0., -pixel],
        crs: "LOCAL".into(),
    };
    let mut source = Source::new(grid, &[RawScalarType::Float64], Some((4, 4)));
    (
        source.metadata.bands[0].scale,
        source.metadata.bands[0].offset,
    ) = (1., 0.);
    Arc::new(source.fill(|_, i| value(i)))
}

fn numbers(tables: &Tables) -> Vec<&[f64]> {
    tables
        .columns
        .iter()
        .map(|column| &column.values[..])
        .collect()
}

#[test]
fn weights_with_smaller_or_larger_pixels_keep_their_total() {
    let cancel = AtomicBool::new(false);
    let zones = vec![square(0., 0., 4.), square(0., 2., 2.), square(3., 0., 1.)];
    let names = ["mean", "weights", "weighted_mean", "count"];
    // Temperatures in four large pixels, and the people in each square meter.
    let values = plain([2, 2], [0., 4.], 2., |i| [10., 20., 30., 40.][i]);
    let people = plain([4, 4], [0., 4.], 1., |i| [5., 0., 0., 1.][i % 4]);
    let run = |raster: &Arc<Source>, weights: &Arc<Source>| {
        let weights = Weights::Other(weights.clone(), 0);
        queries(vec![chosen(raster, &[0])], weights, &zones, &names, &cancel)
            .run()
            .unwrap()
    };
    let tables = run(&values, &people);
    // Of 24 people, 20 are in the left pixels, which have a mean of 20 degrees.
    let all = (20. * 20. + 4. * 30.) / 24.;
    let expected: [&[f64]; 4] = [
        &[25., 10., 40.],
        &[24., 10., 2. / 2.],
        &[all, 10., 40.],
        // Pixels of the raster, and not smaller ones.
        &[4., 1., 0.25],
    ];
    assert_eq!(numbers(&tables), expected);
    assert_eq!(
        tables
            .columns
            .iter()
            .map(|c| c.statistic)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );

    // The other way round, a large pixel has its people everywhere.
    let tables = run(&people, &values);
    let expected: [&[f64]; 4] = [
        &[1.5, 2.5, 1.],
        &[100., 10., 10.],
        &[1.3, 2.5, 1.],
        &[16., 4., 1.],
    ];
    let found = numbers(&tables);
    assert_eq!(found[..2], expected[..2]);
    assert!((found[2][0] - expected[2][0]).abs() < 1e-12);
    assert_eq!(found[3], expected[3]);

    // Pixels beyond the weights have none, and also not where the weights are missing.
    let few = plain([1, 3], [0., 4.], 1., |i| [1., -9., 2.][i]);
    let tables = run(&values, &few);
    let expected: [&[f64]; 2] = [&[3., 1., 0.], &[(10. + 2. * 30.) / 3., 10., f64::NAN]];
    assert_eq!(numbers(&tables)[1], expected[0]);
    assert_eq!(numbers(&tables)[2][..2], expected[1][..2]);
    assert!(numbers(&tables)[2][2].is_nan());
    assert_eq!(tables.weightless, [0; 0]);

    let far = plain([1, 3], [50., 4.], 1., |_| 1.);
    let tables = run(&values, &far);
    assert_eq!(numbers(&tables)[1], [0.; 3]);
    assert_eq!((tables.weightless, tables.touching), (vec![0], vec![3]));
}

#[test]
fn weights_in_the_rasters_themselves_and_areas_are_as_for_one_raster() {
    let cancel = AtomicBool::new(false);
    let zones = vec![square(0.5, 0.5, 3.), square(-1., 2., 2.5)];
    let names = ["weighted_mean", "sum", "weights"];
    let raster = |seed: usize, crs: &str| {
        let grid = Grid {
            crs: crs.into(),
            ..plain([4, 4], [0., 4.], 1., |_| 0.).metadata.grid.clone()
        };
        let source = Source::new(grid, &[RawScalarType::Int16; 3], Some((3, 3)));
        Arc::new(source.fill(|band, i| ((i * seed + band * 7) % 11) as f64))
    };
    for crs in ["LOCAL", "EPSG:4326"] {
        let rasters = [raster(3, crs), raster(5, crs)];
        let weightings = [
            (Weights::Own(2), stored_in(2)),
            (Weights::Area, Weighting::Area),
        ];
        for (weights, weighting) in weightings
            .into_iter()
            .take(if crs == "LOCAL" { 1 } else { 2 })
        {
            let all = vec![chosen(&rasters[0], &[1, 0]), chosen(&rasters[1], &[2])];
            let mut together = queries(all, weights, &zones, &names, &cancel);
            together.crs = Some(crs);
            let mut expected = Vec::new();
            for (raster, bands) in rasters.iter().zip([vec![1, 0], vec![2]]) {
                let query = Query {
                    source: raster.as_ref(),
                    crs,
                    bands,
                    weights: weighting,
                    statistics: parse(&names),
                    ..query(raster.as_ref(), &zones, &cancel)
                };
                expected.extend(bits(&run(&query).unwrap()));
            }
            let tables = together.run().unwrap();
            assert_eq!(bits_of(&tables), expected);
            let places = tables
                .columns
                .iter()
                .map(|c| [c.raster, c.band, c.statistic]);
            let places: Vec<[usize; 3]> = places.collect();
            assert!(places.is_sorted());
            assert_eq!(places.len(), 9);
        }
    }
}

#[test]
fn rasters_with_very_many_bands_can_have_the_same_grid() {
    let cancel = AtomicBool::new(false);
    let zones = vec![square(0., 0., 1.)];
    let grid = plain([1, 1], [0., 1.], 1., |_| 1.).metadata.grid.clone();
    let with_bands = |count: usize, value: f64| {
        let source = Source::new(grid.clone(), &vec![RawScalarType::Float32; count], None);
        // With their scale and offset, this is `value` in band 0, and one more in each other.
        Arc::new(source.fill(|band, _| 2. * (value + band as f64 - 1.)))
    };
    let measure = |rasters: &[Arc<Source>], weights: Weights, statistics: &[&str]| {
        let rasters = rasters.iter().map(|raster| chosen(raster, &[2])).collect();
        let queries = queries(rasters, weights, &zones, statistics, &cancel);
        let tables = queries.run().unwrap();
        let first = numbers(&tables).into_iter().map(|values| values[0]);
        first.collect::<Vec<f64>>()
    };
    // Together they have more than one stack can have.
    let half = MAX_BANDS / 2 + 1;
    let rasters = [1., 2., 3.].map(|value| with_bands(half, value));
    assert_eq!(measure(&rasters, Weights::None, &["mean"]), [3., 4., 5.]);
    // The weights are one more band.
    let weights = || Weights::Other(with_bands(1, 7.), 0);
    let both = ["mean", "weights"];
    let found = measure(&rasters, weights(), &both);
    assert_eq!(found, [3., 7., 4., 7., 5., 7.]);
    let found = measure(&[with_bands(MAX_BANDS, 1.)], weights(), &both);
    assert_eq!(found, [3., 7.]);
}

#[test]
fn zones_can_be_valid_for_only_some_of_the_rasters() {
    let fault = |zone, rasters: &[usize], what: &str| Fault {
        zone,
        rasters: rasters.into(),
        what: what.into(),
    };
    let mut refused = Refused::default();
    refused.add([0, 1], &[2, 7], vec![(2, "a".into()), (7, "b".into())]);
    refused.add([2], &[5, 7], vec![(5, "a".into()), (7, "b".into())]);
    // The same rasters, but other statistics.
    refused.add([2], &[5, 7], vec![(5, "a".into()), (7, "b".into())]);
    refused.add([3], &[7], vec![(7, "c".into())]);
    assert_eq!(refused.len(), 3);
    assert_eq!(refused.least(), 1);
    let faults = refused.faults(4);
    let expected = [
        fault(2, &[0, 1], "a"),
        fault(5, &[2], "a"),
        fault(7, &[0, 1, 2], "b"),
        fault(7, &[3], "c"),
    ];
    assert_eq!(faults, expected);
    // All of them, and only the first faults.
    let mut refused = Refused::default();
    for raster in [0, 1] {
        let zones: Vec<usize> = (raster..9).collect();
        let faults = zones.iter().map(|&zone| (zone, "a".into())).take(5);
        refused.add([raster], &zones, faults.collect());
    }
    assert_eq!((refused.len(), refused.least()), (9, 8));
    let expected = [
        fault(0, &[0], "a"),
        fault(1, &[], "a"),
        fault(2, &[], "a"),
        fault(3, &[], "a"),
        fault(4, &[], "a"),
    ];
    assert_eq!(refused.faults(2), expected);
    assert_eq!(Refused::default().least(), 0);

    // This one is beyond the globe, which only matters if it is moved to another CRS.
    let cancel = AtomicBool::new(false);
    let zones = vec![square(0., 0., 1.), square(2e7, 0., 1.)];
    let mut rasters = [0; 3].map(|_| plain([4, 4], [0., 4.], 1., |_| 1.));
    for (raster, crs) in rasters.iter_mut().zip([32631, 4326, 32631]) {
        let raster = Arc::get_mut(raster).unwrap();
        raster.metadata.grid.crs = format!("EPSG:{crs}");
    }
    let rasters = rasters.iter().map(|raster| chosen(raster, &[0]));
    let mut queries = queries(
        rasters.collect(),
        Weights::None,
        &zones,
        &["count"],
        &cancel,
    );
    queries.crs = Some("EPSG:32631");
    queries.reproject = true;
    queries.invalid = Invalid::Null;
    let tables = queries.run().unwrap();
    assert_eq!(
        (tables.invalid, tables.least_invalid),
        (1, 0),
        "{:?}",
        tables.faults
    );
    assert_eq!(
        (tables.faults[0].zone, &tables.faults[0].rasters[..]),
        (1, &[1][..])
    );
    assert_eq!(tables.columns[0].values, [1., 0.]);
    assert!(tables.columns[1].values[1].is_nan());
    assert_eq!(tables.columns[2].values, [1., 0.]);
}

#[test]
fn messages_say_which_raster_they_are_about() {
    let cancel = AtomicBool::new(false);
    let zones = vec![square(0., 0., 1.)];
    let values = plain([4, 4], [0., 4.], 1., |_| 1.);
    let shifted = plain([4, 4], [0.123, 4.], 1.7, |_| 1.);
    let failure = |rasters: &[(&str, &Arc<Source>)], weights: Weights| {
        let rasters = rasters.iter().map(|(name, raster)| Chosen {
            name: name.to_string(),
            ..chosen(raster, &[0])
        });
        let queries = queries(
            rasters.collect(),
            weights,
            &zones,
            &["weighted_mean"],
            &cancel,
        );
        format!("{:#}", queries.run().unwrap_err())
    };
    let weights = || Weights::Other(values.clone(), 0);
    let message = failure(&[("a", &values), ("b", &shifted)], weights());
    assert!(
        message.starts_with("raster b: the pixels of the weights raster ("),
        "{message}"
    );
    let message = failure(&[("a", &shifted)], weights());
    assert!(
        message.starts_with("the pixels of the weights raster ("),
        "{message}"
    );
    let message = failure(&[("a", &values)], Weights::Other(values.clone(), 1));
    assert_eq!(message, "there is no band 2; the weights raster has 1 band");
}
