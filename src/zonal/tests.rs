mod layouts;

use super::*;
use crate::{
    coverage::{
        Covered, Scratch, Zone,
        tests::{Random, random_grid, random_rings},
    },
    model::{Band, Raster, Sum},
    source::{BandMetadata, RasterMetadata, ReadMetrics, WindowSource, normalize_raw_sample},
    typed_reduce::TypedBandView,
};
use num_bigint::BigUint;
use serde_json::{Value, json};
use std::sync::atomic::AtomicUsize;

/// A raster in memory that can be stored in tiles of any size.
struct Source {
    metadata: RasterMetadata,
    types: Vec<RawScalarType>,
    /// Values as they are stored, in 64 bits.
    values: Vec<Vec<f64>>,
    tile: Option<(usize, usize)>,
    reads: AtomicUsize,
}

const NODATA: f64 = -9.;

impl Source {
    fn new(grid: Grid, types: &[RawScalarType], tile: Option<(usize, usize)>) -> Self {
        let band = |t: &RawScalarType| BandMetadata {
            data_type: crate::memory_source::scalar_type_gdal_name(*t).into(),
            nodata: Some(NODATA),
            scale: 0.5,
            offset: 1.,
            unit: None,
            block_size: (7, 1),
        };
        let pixels = grid.width * grid.height;
        Self {
            values: vec![vec![0.; pixels]; types.len()],
            metadata: RasterMetadata {
                grid,
                bands: types.iter().map(band).collect(),
                source_id: "test".into(),
            },
            types: types.to_vec(),
            tile,
            reads: AtomicUsize::new(0),
        }
    }

    fn fill(mut self, mut value: impl FnMut(usize, usize) -> f64) -> Self {
        for (band, (values, kind)) in self.values.iter_mut().zip(&self.types).enumerate() {
            for (i, v) in values.iter_mut().enumerate() {
                *v = value(band, i);
                if *v < 0. {
                    *v = NODATA;
                }
                if *kind == RawScalarType::Byte {
                    // The type has no place for the missing value.
                    *v = v.max(0.);
                }
            }
        }
        self
    }

    fn value(&self, band: usize, col: usize, row: usize) -> (f64, bool) {
        let raw = self.values[band][row * self.metadata.grid.width + col];
        let BandMetadata { scale, offset, .. } = self.metadata.bands[band];
        normalize_raw_sample(raw, 255, Some(NODATA), scale, offset)
    }
}

impl WindowSource for Source {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }
    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }
    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        self.tile
    }
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        _: usize,
        _: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        assert!(self.tile.is_none(), "tiles are read whole");
        self.reads.fetch_add(1, Ordering::Relaxed);
        let read = |band: &usize| {
            let rows = (y..y + height).flat_map(|row| (x..x + width).map(move |col| (col, row)));
            let (values, valid) = rows.map(|(col, row)| self.value(*band, col, row)).unzip();
            Band {
                values,
                valid,
                unit: None,
            }
        };
        let raster = Raster {
            grid: self.metadata.grid.shifted_window(x, y, width, height),
            bands: indices.iter().map(read).collect(),
            source_id: "test".into(),
        };
        Ok((raster, ReadMetrics::default()))
    }
    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        _: usize,
        _: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let Some((width, height)) = self.tile else {
            return Ok(None);
        };
        self.reads.fetch_add(1, Ordering::Relaxed);
        let grid = &self.metadata.grid;
        let (x, y) = (tile_x * width, tile_y * height);
        assert!(x < grid.width && y < grid.height);
        // Tiles at the border are padded, as in a GeoTIFF.
        let stored: Vec<Vec<u8>> = bands
            .iter()
            .map(|&band| {
                let mut bytes = Vec::new();
                for (row, col) in (y..y + height).flat_map(|r| (x..x + width).map(move |c| (r, c)))
                {
                    let inside = row < grid.height && col < grid.width;
                    let v = if inside {
                        self.values[band][row * grid.width + col]
                    } else {
                        f64::NAN
                    };
                    match self.types[band] {
                        RawScalarType::Byte => bytes.push(v as u8),
                        RawScalarType::Int16 => bytes.extend((v as i16).to_le_bytes()),
                        RawScalarType::Float32 => bytes.extend((v as f32).to_le_bytes()),
                        _ => bytes.extend(v.to_le_bytes()),
                    }
                }
                bytes
            })
            .collect();
        let views: Vec<TypedBandView<'_>> = (bands.iter().zip(&stored))
            .map(|(&band, samples_le)| TypedBandView {
                samples_le,
                mask: None,
                width,
                height,
                scalar_type: self.types[band],
                pixel_stride_bytes: self.types[band].byte_width(),
                band_offset_bytes: 0,
                nodata: Some(NODATA),
                scale: self.metadata.bands[band].scale,
                offset: self.metadata.bands[band].offset,
            })
            .collect();
        visitor(&views)?;
        Ok(Some(ReadMetrics::default()))
    }
}

/// Limits so small that every way through the engine is taken.
const TIGHT: Limits = Limits {
    zones: 15,
    block: 200,
    corners: 100,
    states: 20_000,
    entries: 50,
    worker: 10_000,
    workers: 40_000,
    bands: 2,
    quantiles: 300,
};

const STATISTICS: &[&str] = &[
    "count",
    "pixels",
    "coverage",
    "sum",
    "mean",
    "min",
    "max",
    "range",
    "var",
    "std",
    "cv",
    "median",
    "p10",
    "quantile(1)",
    "weights",
    "weighted_sum",
    "weighted_mean",
    "weighted_std",
    "weighted_median",
];
const CLASSES: &[&str] = &["majority", "minority", "variety", "median"];

fn parse(names: &[&str]) -> Vec<Statistic> {
    names.iter().map(|n| Statistic::parse(n).unwrap()).collect()
}

/// A zone as GeoJSON.
fn geometry(rings: &[(u32, bool, Vec<geo::Coord>)], grid: &Grid) -> Value {
    let mut parts: Vec<Vec<Value>> = Vec::new();
    for (part, _, points) in rings {
        parts.resize(parts.len().max(*part as usize + 1), Vec::new());
        let corners = points.iter().map(|p| {
            let (x, y) = grid.pixel_to_world(p.x, p.y);
            json!([x, y])
        });
        parts[*part as usize].push(corners.collect());
    }
    json!({"type": "MultiPolygon", "coordinates": parts})
}

/// The pixels of a zone and how much of each is covered, and its area.
fn cover(zone: &Value, grid: &Grid) -> (Vec<(usize, usize, f64)>, f64) {
    let cancel = AtomicBool::new(false);
    let zone = Zone::read(zone, grid, usize::MAX, &cancel).unwrap();
    let mut covered = Covered::default();
    let mut scratch = Scratch::default();
    let limit = usize::MAX;
    (zone.scan(
        grid,
        zone.window,
        &mut scratch,
        &mut covered,
        limit,
        &cancel,
    ))
    .unwrap();
    let whole = (covered.spans.iter()).flat_map(|s| (s.start..s.end).map(|c| (c, s.row, 1.)));
    let parts = covered.cells.iter().map(|c| (c.col, c.row, c.fraction));
    (whole.chain(parts).collect(), zone.area)
}

/// The value, covered part and weight of all pixels that have a value.
fn values(source: &Source, band: usize, pixels: &[(usize, usize, f64)]) -> Vec<(f64, f64, f64)> {
    let weights = source.types.len() - 1;
    let value = |&(col, row, fraction): &(usize, usize, f64)| {
        let (value, valid) = source.value(band, col, row);
        let (weight, weighted) = source.value(weights, col, row);
        valid.then_some((value, fraction, if weighted { weight } else { 0. }))
    };
    pixels.iter().filter_map(value).collect()
}

/// A product of two numbers that are not negative, in units of 2^-2148.
fn units(factors: [f64; 2]) -> BigUint {
    let [(a, up), (b, more)] = factors.map(|x| {
        let (exponent, digits) = (x.to_bits() >> 52, x.to_bits() & ((1 << 52) - 1));
        match exponent {
            0 => (digits, 0),
            _ => (digits | 1 << 52, exponent - 1),
        }
    });
    BigUint::from(u128::from(a) * u128::from(b)) << (up + more)
}

/// The lowest value at or below which this many hundredths of the mass lie. Exact, because equal
/// pixels often add up to just that.
fn quantile(p: f64, mut values: Vec<(f64, [f64; 2])>) -> f64 {
    values.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sum = BigUint::default();
    let sums = values.into_iter().map(|(value, factors)| {
        sum += units(factors);
        (value, sum.clone())
    });
    let sums: Vec<_> = sums.collect();
    let Some((_, total)) = sums.last() else {
        return f64::NAN;
    };
    let enough = total * (p * 100.).round() as u32;
    let found = sums
        .iter()
        .find(|(_, sum)| *sum > BigUint::default() && sum * 100_u32 >= enough);
    found.map_or(f64::NAN, |found| found.0)
}

fn expected(statistic: Statistic, pixels: &[(f64, f64, f64)], area: f64) -> f64 {
    let sum = |f: &dyn Fn(&(f64, f64, f64)) -> f64| pixels.iter().map(f).sum::<f64>();
    let (count, weights) = (sum(&|p| p.1), sum(&|p| p.1 * p.2));
    let mean = sum(&|p| p.0 * p.1) / count;
    let weighted_mean = sum(&|p| p.0 * p.1 * p.2) / weights;
    let or_nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    let min = or_nan(pixels.iter().map(|p| p.0).reduce(f64::min));
    let max = or_nan(pixels.iter().map(|p| p.0).reduce(f64::max));
    let variance = sum(&|p| p.1 * (p.0 - mean).powi(2)) / count;
    let mut classes: Vec<(f64, Sum)> = Vec::new();
    let mut sorted = pixels.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (value, fraction, _) in sorted {
        if classes.last().is_none_or(|last| last.0 != value) {
            classes.push((value, Sum::default()));
        }
        classes.last_mut().unwrap().1.add(fraction);
    }
    let extreme = |of: fn(f64, f64) -> f64| {
        let best = classes.iter().map(|c| c.1.value()).reduce(of);
        or_nan(best.and_then(|best| classes.iter().find(|c| c.1.value() == best).map(|c| c.0)))
    };
    match statistic {
        Statistic::Count => count,
        Statistic::Pixels => pixels.len() as f64,
        Statistic::Coverage => (count / area).clamp(0., 1.),
        Statistic::Sum => sum(&|p| p.0 * p.1),
        Statistic::Mean => mean,
        Statistic::Min => min,
        Statistic::Max => max,
        Statistic::Range => max - min,
        Statistic::Variance => variance,
        Statistic::Stdev => variance.sqrt(),
        Statistic::Variation => variance.sqrt() / mean,
        Statistic::Quantile(p) => quantile(p, pixels.iter().map(|v| (v.0, [v.1, 1.])).collect()),
        Statistic::Majority => extreme(f64::max),
        Statistic::Minority => extreme(f64::min),
        Statistic::Variety => classes.len() as f64,
        Statistic::WeightedSum => sum(&|p| p.0 * p.1 * p.2),
        Statistic::Weights => weights,
        Statistic::WeightedMean => weighted_mean,
        Statistic::WeightedStdev => {
            (sum(&|p| p.1 * p.2 * (p.0 - weighted_mean).powi(2)) / weights).sqrt()
        }
        Statistic::WeightedQuantile(p) => {
            quantile(p, pixels.iter().map(|v| (v.0, [v.1, v.2])).collect())
        }
        other => panic!("{other:?}"),
    }
}

fn bits(table: &Table) -> Vec<Vec<u64>> {
    let column = |c: &Column| c.values.iter().map(|v| v.to_bits()).collect();
    table.columns.iter().map(column).collect()
}

/// All ways through the engine must give the same digits, and these must be right.
#[test]
fn results_are_right_and_do_not_depend_on_how_the_work_is_divided() {
    // Longer runs: SKARVE_FUZZ=<seed>,<number of rasters> cargo test --release results_are_right
    let setting = std::env::var("SKARVE_FUZZ").unwrap_or("1,8".into());
    let (seed, rasters) = setting.split_once(',').unwrap();
    let mut r = Random(seed.parse().unwrap());
    let cancel = AtomicBool::new(false);
    let mut compared = 0;
    for number in 0..rasters.parse().unwrap() {
        let mut grid = random_grid(&mut r);
        (grid.width, grid.height) = (grid.width * 2, grid.height * 2);
        let (width, height) = (grid.width as f64, grid.height as f64);
        let mut zones = Vec::new();
        while zones.len() < 40 {
            let rings = random_rings(&mut r, width, height);
            let zone = if rings.is_empty() {
                Value::Null
            } else {
                geometry(&rings, &grid)
            };
            // Rounding can make a thin strip cross itself.
            if zone.is_null() || Zone::read(&zone, &grid, usize::MAX, &cancel).is_ok() {
                zones.push(zone);
            }
        }
        let tile = match number % 4 {
            0 => None,
            1 => Some((grid.width, 1)),
            2 => Some((16, 16)),
            _ => Some((r.int(3, 50) as usize, r.int(3, 50) as usize)),
        };
        let types = [
            RawScalarType::Float32,
            RawScalarType::Byte,
            RawScalarType::Int16,
            RawScalarType::Float64,
            RawScalarType::Byte,
        ];
        let few = [r.float(0., 2.), 0.];
        let source = Source::new(grid.clone(), &types, tile).fill(|band, _| match band {
            0 => r.float(-few[0], 9.) as f32 as f64,
            1 | 2 => r.int(-1, 5) as f64,
            3 => r.pick(&[-1., 0.25, 1e6, 3., 1e-3]),
            _ => r.int(0, 3) as f64,
        });

        for (names, weights) in [(STATISTICS, Some(4)), (CLASSES, None)] {
            let statistics = parse(names);
            let run = |zones: &Vec<Value>, threads, limits| {
                let query = Query {
                    source: &source,
                    zones,
                    crs: "LOCAL",
                    reproject: false,
                    bands: vec![0, 1, 2, 3],
                    weights,
                    nodata: Vec::new(),
                    statistics: statistics.clone(),
                    invalid: Invalid::Error,
                    threads: Some(threads),
                    cancel: &cancel,
                };
                run_with(&query, limits).unwrap()
            };
            let table = run(&zones, 1, LIMITS);
            for (threads, limits) in [(3, LIMITS), (1, TIGHT), (4, TIGHT)] {
                let other = run(&zones, threads, limits);
                assert_eq!(
                    bits(&other),
                    bits(&table),
                    "raster {number}, {threads} threads"
                );
            }
            let alone = r.int(0, zones.len() as i64 - 1) as usize;
            for (one, all) in
                (run(&vec![zones[alone].clone()], 2, LIMITS).columns.iter()).zip(&table.columns)
            {
                assert_eq!(one.values[0].to_bits(), all.values[alone].to_bits());
            }

            for (i, zone) in zones.iter().enumerate() {
                let (covered, area) = if zone.is_null() {
                    Default::default()
                } else {
                    cover(zone, &grid)
                };
                for band in 0..4 {
                    let pixels = values(&source, band, &covered);
                    let largest = pixels.iter().map(|p| p.0).fold(0., f64::max);
                    for column in table.columns.iter().filter(|c| c.band == band) {
                        let (found, statistic) = (column.values[i], statistics[column.statistic]);
                        let truth = expected(statistic, &pixels, area);
                        let limit = 1e-9 * truth.abs().max(1e-3) + 1e-15 * largest;
                        assert!(
                            (found - truth).abs() <= limit || found.is_nan() && truth.is_nan(),
                            "raster {number}, zone {i}, band {band}, {statistic:?}: {found} and \
                             not {truth}\n{zone}"
                        );
                        compared += 1;
                    }
                }
            }
        }
    }
    println!("{compared} values compared");
    assert!(compared > 5_000);
}

fn square(x: f64, y: f64, size: f64) -> Value {
    let (x1, y1) = (x + size, y + size);
    json!({"type": "Polygon", "coordinates": [[[x, y], [x1, y], [x1, y1], [x, y1], [x, y]]]})
}

/// Pixels of size 1 with their number as value, stored in tiles of 4 by 4.
fn numbered(width: usize, height: usize, crs: &str) -> Source {
    let grid = Grid {
        width,
        height,
        transform: [0., 1., 0., height as f64, 0., -1.],
        crs: crs.into(),
    };
    let mut source = Source::new(grid, &[RawScalarType::Float64], Some((4, 4)));
    source.metadata.bands[0].scale = 1.;
    source.metadata.bands[0].offset = 0.;
    source.fill(|_, i| i as f64)
}

fn query<'a>(source: &'a Source, zones: &'a dyn Zones, cancel: &'a AtomicBool) -> Query<'a> {
    Query {
        source,
        zones,
        crs: &source.metadata.grid.crs,
        reproject: false,
        bands: vec![0],
        weights: None,
        nodata: Vec::new(),
        statistics: parse(&["count", "coverage", "mean"]),
        invalid: Invalid::Error,
        threads: Some(2),
        cancel,
    }
}

fn rows(table: &Table) -> Vec<Vec<f64>> {
    let row = |i| table.columns.iter().map(|c| c.values[i]).collect();
    (0..table.zones).map(row).collect()
}

#[test]
fn a_query_can_name_more_missing_values() {
    let cancel = AtomicBool::new(false);
    // The upper row of the first four columns: pixels 0 to 3.
    let ring = json!([[0, 1], [4, 1], [4, 2], [0, 2], [0, 1]]);
    let zones = vec![json!({"type": "Polygon", "coordinates": [ring]})];
    for tile in [None, Some((4, 4))] {
        let source = Source {
            tile,
            ..numbered(8, 2, "LOCAL")
        };
        let run = |nodata: &[f64], weights| {
            let query = Query {
                nodata: nodata.to_vec(),
                weights,
                statistics: parse(&["count", "sum", "min", "max", "median"]),
                ..query(&source, &zones, &cancel)
            };
            rows(&run(&query).unwrap())
        };
        assert_eq!(run(&[], None), [[4., 6., 0., 3., 1.]]);
        assert_eq!(run(&[f64::NAN, 9., NODATA], None), [[4., 6., 0., 3., 1.]]);
        assert_eq!(run(&[0.], None), [[3., 6., 1., 3., 2.]]);
        assert_eq!(run(&[0., 3., 1e300], Some(0)), [[2., 3., 1., 2., 1.]]);
    }
}

#[test]
fn an_invalid_zone_is_named_and_can_be_skipped_or_repaired() {
    let cancel = AtomicBool::new(false);
    let source = Source {
        tile: None,
        ..numbered(8, 8, "LOCAL")
    };
    let bow_tie = json!([[[1., 1.], [5., 5.], [5., 1.], [1., 5.], [1., 1.]]]);
    let zones = vec![
        square(0., 0., 2.),
        json!({"type": "Polygon", "coordinates": bow_tie}),
        Value::Null,
        square(100., 100., 2.),
        square(7., 7., 2.),
        json!({"type": "Point", "coordinates": [1., 1.]}),
    ];
    let mut query = query(&source, &zones, &cancel);
    let error = format!("{:#}", run(&query).unwrap_err());
    assert!(
        error.starts_with("2 zones are not valid; zone 1: "),
        "{error}"
    );
    assert!(
        error.contains("crosses itself near (") && error.contains("zone 5: "),
        "{error}"
    );
    assert!(error.contains("invalid=\"null\"") && error.contains("invalid=\"repair\""));

    query.invalid = Invalid::Null;
    let table = run(&query).unwrap();
    assert_eq!((table.zones, table.invalid), (6, 2));
    assert_eq!(table.faults[0].0, 1);
    let found = format!("{:?}", rows(&table));
    let expected = "[[4.0, 1.0, 52.5], [NaN, NaN, NaN], [0.0, NaN, NaN], [0.0, 0.0, NaN], \
                    [1.0, 0.25, 7.0], [NaN, NaN, NaN]]";
    assert_eq!(found, expected);

    // A point has no area that could be repaired.
    query.invalid = Invalid::Repair;
    let error = format!("{:#}", run(&query).unwrap_err());
    assert!(
        error.starts_with("1 zone is not valid; zone 5: "),
        "{error}"
    );
    let zones = zones[..5].to_vec();
    query.zones = &zones;
    let table = run(&query).unwrap();
    assert_eq!((rows(&table)[1][0], table.invalid), (8., 0));
}

#[test]
fn a_zone_can_pass_a_corner_of_the_raster() {
    let cancel = AtomicBool::new(false);
    let source = numbered(32, 32, "LOCAL");
    // Its box overlaps the raster, but it does not.
    let ring = json!([[-9., 24.], [12., 45.], [11., 45.], [-9., 25.], [-9., 24.]]);
    let zones = vec![json!({"type": "Polygon", "coordinates": [ring]})];
    let mut query = query(&source, &zones, &cancel);
    for quantiles in [LIMITS.quantiles, 1] {
        for name in ["max", "median"] {
            query.statistics = parse(&["count", "coverage", name]);
            let table = run_with(
                &query,
                Limits {
                    quantiles,
                    ..LIMITS
                },
            )
            .unwrap();
            assert_eq!(format!("{:?}", rows(&table)), "[[0.0, 0.0, NaN]]");
        }
    }
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
}

#[test]
fn zones_are_moved_only_if_that_was_asked_for() {
    let cancel = AtomicBool::new(false);
    let mut source = numbered(40, 40, "EPSG:32631");
    source.metadata.grid.transform = [500_000., 1000., 0., 5_040_000., 0., -1000.];
    let zones = vec![square(3.1, 45.2, 0.2), square(3.05, 45.3, 0.1)];
    let mut query = query(&source, &zones, &cancel);
    query.crs = "EPSG:4326";
    let error = format!("{:#}", run(&query).unwrap_err());
    assert!(
        error.contains("EPSG:4326") && error.contains("EPSG:32631"),
        "{error}"
    );
    assert!(error.contains("reproject"), "{error}");

    query.reproject = true;
    let table = run(&query).unwrap();
    // 0.2 degrees are about 15.7 by 22.2 km there.
    let count = table.columns[0].values[0];
    assert!((340. ..360.).contains(&count), "{count}");

    let mut reprojector = crate::geometry::Reprojector::new("EPSG:4326", "EPSG:32631")
        .unwrap()
        .unwrap();
    let mut moved = Vec::new();
    for i in 0..zones.len() {
        let mut shape = crate::shape::Shape::default();
        zones.read(i, &mut shape, &cancel).unwrap();
        reprojector.move_corners(&mut shape, &cancel).unwrap();
        let ring: Vec<_> = shape.points.iter().map(|p| json!([p.x, p.y])).collect();
        moved.push(json!({"type": "Polygon", "coordinates": [ring]}));
    }
    query.zones = &moved;
    query.crs = "EPSG:32631";
    assert_eq!(bits(&run(&query).unwrap()), bits(&table));
}

#[test]
fn a_query_can_be_stopped() {
    let cancel = AtomicBool::new(true);
    let source = numbered(8, 8, "LOCAL");
    let zones = vec![square(0., 0., 2.)];
    assert!(run(&query(&source, &zones, &cancel)).is_err());
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
}

/// A tile is not read again for every zone.
#[test]
fn neighbors_share_the_tiles_they_need() {
    let cancel = AtomicBool::new(false);
    let source = numbered(16, 16, "LOCAL");
    let zones: Vec<_> = (0..1000)
        .map(|i| square(0.01 * f64::from(i % 300), 1., 0.9))
        .collect();
    let mut query = query(&source, &zones, &cancel);
    query.threads = Some(1);
    run(&query).unwrap();
    let reads = source.reads.load(Ordering::Relaxed);
    assert!(reads < 10, "{reads}");
}

/// Each class gets a column with its share of every zone.
#[test]
fn shares_of_classes_have_a_column_for_each_class() {
    let cancel = AtomicBool::new(false);
    let source = numbered(4, 1, "LOCAL").fill(|_, i| [7., 2.5, 7., -1.][i]);
    let zones = vec![square(0., 0., 1.), square(0.5, 0., 1.), square(3., 0., 1.)];
    let mut query = query(&source, &zones, &cancel);
    query.statistics = parse(&["variety", "frac", "majority", "minority"]);
    let table = run(&query).unwrap();
    let names: Vec<_> = table
        .columns
        .iter()
        .map(|c| (c.statistic, c.class))
        .collect();
    assert_eq!(
        names,
        [
            (0, None),
            (1, Some(2.5)),
            (1, Some(7.)),
            (2, None),
            (3, None)
        ]
    );
    let found = format!("{:?}", rows(&table));
    let expected = "[[1.0, 0.0, 1.0, 7.0, 7.0], [2.0, 0.5, 0.5, 2.5, 2.5], \
                    [0.0, NaN, NaN, NaN, NaN]]";
    assert_eq!(found, expected);
}
