mod layouts;
mod servers;
mod several;

use super::*;
use crate::{
    coverage::{
        Covered, Scratch, Zone,
        tests::{Random, random_grid, random_rings},
    },
    model::{Band, Raster, Sum},
    source::{
        BandMetadata, RasterMetadata, ReadMetrics, Wanted, WindowSource, normalize_raw_sample,
    },
    typed_reduce::{TypedBandView, hiding},
};
use num_bigint::BigUint;
use serde_json::{Value, json};
use servers::Remote;
use std::sync::{Arc, atomic::AtomicUsize};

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
    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        Wanted { window, bands }: Wanted<'_>,
        nodata: &[f64],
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
        let [left, top, columns, rows] = window;
        assert!(left + columns <= grid.width && top + rows <= grid.height);
        // Nobody should look at the other pixels, which can be anything.
        let stored: Vec<Vec<u8>> = bands
            .iter()
            .map(|&band| {
                let mut bytes = Vec::new();
                for (row, col) in (y..y + height).flat_map(|r| (x..x + width).map(move |c| (r, c)))
                {
                    let is_wanted =
                        (left..left + columns).contains(&col) && (top..top + rows).contains(&row);
                    let v = if is_wanted {
                        self.values[band][row * grid.width + col]
                    } else {
                        77.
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
        hiding(nodata, visitor)(&views)?;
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
/// For the bands with few different values.
const CLASS_COLUMNS: &[&str] = &["frac", "class_count", "class_area", "weighted_frac", "area"];
const GROUND: &[&str] = &[
    "area",
    "weights",
    "weighted_sum",
    "weighted_mean",
    "weighted_std",
    "weighted_median",
    "weighted_majority",
    "weighted_minority",
    "mean",
    "p90",
];

fn run(query: &Query<'_>) -> Result<Table> {
    run_with(query, LIMITS)
}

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

/// A pixel with data in a zone.
#[derive(Clone, Copy, Debug)]
struct Pixel {
    value: f64,
    covered: f64,
    weight: f64,
    /// Its area on the ground.
    ground: f64,
}

/// All pixels that have a value. `ground` has the area of each pixel of the raster, if it is known.
fn values(
    source: &Source,
    band: usize,
    weights: Weighting,
    ground: Option<&[f64]>,
    pixels: &[(usize, usize, f64)],
) -> Vec<Pixel> {
    let value = |&(col, row, covered): &(usize, usize, f64)| {
        let (value, valid) = source.value(band, col, row);
        let index = row * source.metadata.grid.width + col;
        // It has none north of the North Pole.
        let ground = ground.map_or(f64::NAN, |ground| ground[index].max(0.));
        let weight = match weights {
            Weighting::None => 0.,
            Weighting::Band { band, pixels } => match source.value(band, col, row) {
                (weight, true) => weight / pixels as f64,
                _ => 0.,
            },
            Weighting::Area => ground,
        };
        valid.then_some(Pixel {
            value,
            covered,
            weight,
            ground,
        })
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

/// The value of a statistic, for one class of pixels if it is about that.
fn expected(statistic: Statistic, class: Option<f64>, pixels: &[Pixel], area: f64) -> f64 {
    let sum = |f: &dyn Fn(&Pixel) -> f64| pixels.iter().map(f).sum::<f64>();
    let count = sum(&|p| p.covered);
    let weights = sum(&|p| p.covered * p.weight);
    let mean = sum(&|p| p.value * p.covered) / count;
    let weighted_mean = sum(&|p| p.value * p.covered * p.weight) / weights;
    let or_nan = |v: Option<f64>| v.unwrap_or(f64::NAN);
    let min = or_nan(pixels.iter().map(|p| p.value).reduce(f64::min));
    let max = or_nan(pixels.iter().map(|p| p.value).reduce(f64::max));
    let variance = sum(&|p| p.covered * (p.value - mean).powi(2)) / count;
    let size = |class: f64, weight: fn(&Pixel) -> f64| {
        let mut size = Sum::default();
        let of_class = pixels.iter().filter(|p| p.value == class);
        of_class.for_each(|p| size.add(p.covered * weight(p)));
        size.value()
    };
    let mut classes: Vec<f64> = pixels.iter().map(|p| p.value).collect();
    classes.sort_by(f64::total_cmp);
    classes.dedup();
    let extreme = |weight: fn(&Pixel) -> f64, largest: bool| {
        let sizes = classes.iter().map(|&class| (class, size(class, weight)));
        let best = sizes.filter(|c| c.1 > 0.).reduce(|a, b| {
            let better = if largest { b.1 > a.1 } else { b.1 < a.1 };
            if better { b } else { a }
        });
        or_nan(best.map(|best| best.0))
    };
    let of_class = |weight: fn(&Pixel) -> f64| {
        let of_class = pixels.iter().filter(|p| Some(p.value) == class);
        of_class.map(|p| p.covered * weight(p)).sum::<f64>()
    };
    match statistic {
        Statistic::Count => count,
        Statistic::Area => sum(&|p| p.covered * p.ground),
        Statistic::Pixels => pixels.len() as f64,
        Statistic::Coverage => (count / area).clamp(0., 1.),
        Statistic::Sum => sum(&|p| p.value * p.covered),
        Statistic::Mean => mean,
        Statistic::Min => min,
        Statistic::Max => max,
        Statistic::Range => max - min,
        Statistic::Variance => variance,
        Statistic::Stdev => variance.sqrt(),
        Statistic::Variation => variance.sqrt() / mean,
        Statistic::Quantile(p) => {
            let values = pixels.iter().map(|v| (v.value, [v.covered, 1.]));
            quantile(p, values.collect())
        }
        Statistic::Majority => extreme(|_| 1., true),
        Statistic::Minority => extreme(|_| 1., false),
        Statistic::Variety => classes.len() as f64,
        Statistic::ClassShare => of_class(|_| 1.) / count,
        Statistic::ClassCount => of_class(|_| 1.),
        Statistic::ClassArea => of_class(|p| p.ground),
        Statistic::WeightedClassShare => of_class(|p| p.weight) / weights,
        Statistic::WeightedMajority => extreme(|p| p.weight, true),
        Statistic::WeightedMinority => extreme(|p| p.weight, false),
        Statistic::WeightedSum => sum(&|p| p.value * p.covered * p.weight),
        Statistic::Weights => weights,
        Statistic::WeightedMean => weighted_mean,
        Statistic::WeightedStdev => {
            let squares = sum(&|p| p.covered * p.weight * (p.value - weighted_mean).powi(2));
            (squares / weights).sqrt()
        }
        Statistic::WeightedQuantile(p) => {
            let values = pixels.iter().map(|v| (v.value, [v.covered, v.weight]));
            quantile(p, values.collect())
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
        // Every other raster shows a place on the ground.
        let ground = match number % 4 {
            1 => {
                let pixel = r.float(0.01, 1.);
                let top = r.float(height * pixel - 90.5, 90.5);
                grid.crs = "EPSG:4326".into();
                grid.transform = [r.float(-180., 0.), pixel, 0., top, 0., -pixel];
                true
            }
            3 => {
                let pixel = r.float(10., 3000.);
                grid.crs = "EPSG:32631".into();
                grid.transform = [3e5, pixel, r.float(-1., 1.), 4e6, r.float(-1., 1.), -pixel];
                true
            }
            _ => false,
        };
        let ground = ground.then(|| {
            let whole = [0, 0, grid.width, grid.height];
            let all = |areas: &[f64]| Ok(areas.to_vec());
            let areas = PixelAreas::new(&grid).unwrap();
            areas.with(whole, whole, &cancel, all).unwrap()
        });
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
        let source = Arc::new(source);

        let stored = Weighting::Band {
            band: 4,
            // So that no digit is lost.
            pixels: 1 << r.int(0, 2),
        };
        let all_bands = [0, 1, 2, 3];
        let mut queries = vec![
            (STATISTICS, &all_bands[..], stored),
            (CLASSES, &all_bands, Weighting::None),
        ];
        if ground.is_some() {
            queries.extend([
                (GROUND, &all_bands[..], Weighting::Area),
                (CLASS_COLUMNS, &[1, 3, 2], stored),
                (CLASS_COLUMNS, &[3, 1], Weighting::Area),
            ]);
        }
        for (names, bands, weights) in queries {
            let statistics = parse(names);
            let run_on = |source: &SharedSource, zones: &Vec<Value>, threads, limits| {
                let query = Query {
                    source,
                    zones,
                    crs: &grid.crs,
                    reproject: false,
                    bands: bands.to_vec(),
                    weights,
                    nodata: Vec::new(),
                    statistics: statistics.clone(),
                    invalid: Invalid::Error,
                    threads: Some(threads),
                    cancel: &cancel,
                };
                run_with(&query, limits).unwrap()
            };
            let run =
                |zones: &Vec<Value>, threads, limits| run_on(&*source, zones, threads, limits);
            let table = run(&zones, 1, LIMITS);
            for (threads, limits) in [(3, LIMITS), (1, TIGHT), (4, TIGHT)] {
                let other = run(&zones, threads, limits);
                assert_eq!(
                    bits(&other),
                    bits(&table),
                    "raster {number}, {threads} threads"
                );
            }
            let remote = Remote::new(&source, 5, r.int(1, 9) as usize);
            let limits = if r.int(0, 1) == 0 { LIMITS } else { TIGHT };
            let other = run_on(&remote, &zones, 2, limits);
            assert_eq!(bits(&other), bits(&table), "raster {number} on a server");
            assert!(remote.reading.most() <= 2);
            let alone = r.int(0, zones.len() as i64 - 1) as usize;
            for one in run(&vec![zones[alone].clone()], 2, LIMITS).columns {
                // There may be fewer classes.
                let key = |c: &Column| (c.band, c.statistic, c.class);
                let mut same = table.columns.iter().filter(|c| key(c) == key(&one));
                let same = same.next().unwrap();
                assert_eq!(one.values[0].to_bits(), same.values[alone].to_bits());
            }

            for (i, zone) in zones.iter().enumerate() {
                let (covered, area) = if zone.is_null() {
                    Default::default()
                } else {
                    cover(zone, &grid)
                };
                for (band, &of_raster) in bands.iter().enumerate() {
                    let pixels = values(&source, of_raster, weights, ground.as_deref(), &covered);
                    let largest = pixels.iter().map(|p| p.value).fold(0., f64::max);
                    for column in table.columns.iter().filter(|c| c.band == band) {
                        let (found, statistic) = (column.values[i], statistics[column.statistic]);
                        let truth = expected(statistic, column.class, &pixels, area);
                        let limit = 1e-9 * truth.abs().max(1e-3) + 1e-15 * largest;
                        assert!(
                            (found - truth).abs() <= limit || found.is_nan() && truth.is_nan(),
                            "raster {number}, zone {i}, band {band}, {statistic:?} of {:?}: {found} \
                             and not {truth}\n{zone}",
                            column.class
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

fn query<'a>(source: &'a SharedSource, zones: &'a dyn Zones, cancel: &'a AtomicBool) -> Query<'a> {
    Query {
        source,
        zones,
        crs: &source.metadata().grid.crs,
        reproject: false,
        bands: vec![0],
        weights: Weighting::None,
        nodata: Vec::new(),
        statistics: parse(&["count", "coverage", "mean"]),
        invalid: Invalid::Error,
        threads: Some(2),
        cancel,
    }
}

/// Weights that are stored in a band.
fn stored_in(band: usize) -> Weighting {
    Weighting::Band { band, pixels: 1 }
}

fn rows(table: &Table) -> Vec<Vec<f64>> {
    let row = |i| table.columns.iter().map(|c| c.values[i]).collect();
    (0..table.columns[0].values.len()).map(row).collect()
}

#[test]
fn a_fallback_window_must_belong_to_the_requested_source() {
    let cancel = AtomicBool::new(false);
    let mut source = numbered(4, 4, "LOCAL");
    source.tile = None;
    // The test reader returns a window labelled "test", even when the
    // registered metadata say the request is for another source.
    source.metadata.source_id = "different".into();
    let zones = vec![square(0., 0., 4.)];
    let error = run(&query(&source, &zones, &cancel))
        .err()
        .expect("wrong window");
    assert!(error.to_string().contains("window identity"), "{error:#}");
}

#[test]
fn quantile_passes_also_reject_a_fallback_window_from_another_source() {
    use crate::{
        coverage::Span,
        quantile_select::{self, Selection, Share},
        source::NativeTileTask,
    };
    let mut source = numbered(4, 4, "LOCAL");
    source.tile = None;
    source.metadata.source_id = "different".into();
    let task = NativeTileTask {
        tile_y: 0,
        tile_x: 0,
        x: 0,
        y: 0,
        width: 4,
        height: 4,
        spans: vec![Span {
            row: 0,
            start: 0,
            end: 4,
        }],
        cells: vec![],
    };
    let selection = Selection::survey(&[0.5], 1, Share::new(&source, 1, 1));
    let error = quantile_select::run(
        &crate::source::Scan::bounded(&source),
        &[task],
        &[0],
        &mut [selection],
        1 << 20,
        &AtomicBool::new(false),
    )
    .err()
    .expect("wrong window");
    assert!(error.to_string().contains("window identity"), "{error:#}");
}

#[test]
fn repeated_quantile_reads_share_one_budget_across_workers() {
    use crate::{
        coverage::Span,
        quantile_select::{self, ReadBudget, Selection, Share},
        source::NativeTileTask,
    };
    let tasks: Vec<_> = (0..4)
        .map(|x| NativeTileTask {
            tile_y: 0,
            tile_x: x,
            x: x * 4,
            y: 0,
            width: 4,
            height: 4,
            spans: (0..4)
                .map(|row| Span {
                    row,
                    start: 0,
                    end: 4,
                })
                .collect(),
            cells: vec![],
        })
        .collect();
    let cancel = AtomicBool::new(false);
    for native in [true, false] {
        let run = |threads, windows, bytes| {
            let mut source = numbered(16, 4, "LOCAL");
            if !native {
                source.tile = None;
            }
            let share = Share::new(&source, 1, 1);
            let mut selection = Selection::survey(&[0.5], tasks.len(), share);
            let reads = quantile_select::run_bounded(
                &crate::source::Scan::bounded(&source),
                &tasks,
                &[0],
                std::slice::from_mut(&mut selection),
                ReadBudget {
                    shared: Some(&source),
                    threads,
                    windows,
                    bytes,
                },
                &cancel,
            );
            let actual = source.reads.load(Ordering::Relaxed);
            match reads {
                Ok(reads) => {
                    assert!(windows > tasks.len());
                    assert_eq!(reads.tiles, actual);
                    assert_eq!(reads.pixels, actual as u64 * 16);
                }
                Err(error) => {
                    assert_eq!(windows, tasks.len());
                    assert_eq!(actual, windows);
                    assert!(
                        error.to_string().contains("summary read budget"),
                        "{error:#}"
                    );
                }
            }
            actual
        };
        // The survey fits, but none of the next pass can start.
        assert_eq!(run(4, tasks.len(), 1 << 20), tasks.len());
        let serial = run(1, 8, 1 << 20);
        assert!(serial > tasks.len());
        assert_eq!(run(4, serial, 1 << 20), serial);
        // Only one window fits in this buffer.
        assert_eq!(run(4, serial, 40 << 10), serial);
    }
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
        let run = |nodata: &[f64], weights: Option<usize>| {
            let query = Query {
                nodata: nodata.to_vec(),
                weights: weights.map_or(Weighting::None, stored_in),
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
    assert_eq!(table.columns[0].values.len(), 6);
    assert_eq!(table.invalid, [1, 5]);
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
    assert_eq!(rows(&table)[1][0], 8.);
    assert!(table.invalid.is_empty());
}

#[test]
fn a_zone_can_pass_a_corner_of_the_raster() {
    let cancel = AtomicBool::new(false);
    let source = numbered(32, 32, "LOCAL");
    // Its box overlaps the raster, but it does not.
    let ring = json!([[-9., 24.], [12., 45.], [11., 45.], [-9., 25.], [-9., 24.]]);
    let zones = vec![json!({"type": "Polygon", "coordinates": [ring]})];
    let mut query = query(&source, &zones, &cancel);
    let find = |query: &Query<'_>, quantiles| {
        let limits = Limits {
            quantiles,
            ..LIMITS
        };
        format!("{:?}", rows(&run_with(query, limits).unwrap()))
    };
    for quantiles in [LIMITS.quantiles, 1] {
        for name in ["max", "median"] {
            query.statistics = parse(&["count", "coverage", name]);
            assert_eq!(find(&query, quantiles), "[[0.0, 0.0, NaN]]");
        }
    }
    assert_eq!(source.reads.load(Ordering::Relaxed), 0);
    // It has nothing of the class that another zone has.
    let zones = vec![zones[0].clone(), square(0., 0., 1.)];
    query.zones = &zones;
    query.statistics = parse(&["class_count", "frac"]);
    assert_eq!(find(&query, 1), "[[0.0, NaN], [1.0, 1.0]]");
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

    let grid = &source.metadata.grid;
    let moved = zones.iter().map(|zone| {
        let moved = crate::geometry::prepare_geometry(zone, "EPSG:4326", grid, true, &cancel);
        moved.unwrap().0.into_owned()
    });
    let moved: Vec<_> = moved.collect();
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

#[test]
fn extrema_center_coords_work_on_rotated_grids_and_break_ties_deterministically() {
    let cancel = AtomicBool::new(false);
    // Rotated 4x4 grid: x = 100 + 2*col + 1*row, y = 200 + 1*col - 2*row
    let grid = Grid {
        width: 4,
        height: 4,
        transform: [100., 2., 1., 200., 1., -2.],
        crs: "EPSG:3857".into(),
    };
    let mut src = Source::new(grid.clone(), &[RawScalarType::Float64], Some((2, 2)));
    src.metadata.bands[0].scale = 1.;
    src.metadata.bands[0].offset = 0.;
    // Tie for min (2.0) at (row=1, col=2) and (row=2, col=1) -> smallest (row, col) is (1, 2).
    // Tie for max (99.0) at (row=0, col=3) and (row=3, col=0) -> smallest (row, col) is (0, 3).
    let src = src.fill(|_, i| match (i / 4, i % 4) {
        (1, 2) | (2, 1) => 2.0,
        (0, 3) | (3, 0) => 99.0,
        _ => 10.0,
    });
    // Polygon covering the entire rotated grid.
    let c0 = grid.pixel_to_world(0., 0.);
    let c1 = grid.pixel_to_world(4., 0.);
    let c2 = grid.pixel_to_world(4., 4.);
    let c3 = grid.pixel_to_world(0., 4.);
    let poly = json!({
        "type": "Polygon",
        "coordinates": [[[c0.0, c0.1], [c1.0, c1.1], [c2.0, c2.1], [c3.0, c3.1], [c0.0, c0.1]]]
    });
    let zones = vec![poly];
    let mut q = Query {
        source: &src,
        zones: &zones,
        crs: "EPSG:3857",
        reproject: false,
        bands: vec![0],
        weights: Weighting::None,
        nodata: Vec::new(),
        statistics: parse(&[
            "min",
            "max",
            "min_center_x",
            "min_center_y",
            "max_center_x",
            "max_center_y",
        ]),
        invalid: Invalid::Error,
        threads: Some(1),
        cancel: &cancel,
    };
    let single = run_with(&q, LIMITS).unwrap();
    q.threads = Some(4);
    let multi = run_with(&q, TIGHT).unwrap();
    assert_eq!(bits(&single), bits(&multi));
    let row = &rows(&multi)[0];
    let (exp_min_x, exp_min_y) = grid.pixel_to_world(2.5, 1.5);
    let (exp_max_x, exp_max_y) = grid.pixel_to_world(3.5, 0.5);
    assert_eq!(row[0], 2.0);
    assert_eq!(row[1], 99.0);
    assert_eq!(row[2], exp_min_x);
    assert_eq!(row[3], exp_min_y);
    assert_eq!(row[4], exp_max_x);
    assert_eq!(row[5], exp_max_y);
}

#[test]
fn compact_border_zones_and_multiband_skv_match_divided_bit_for_bit() {
    use crate::{
        memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage},
        model::Grid,
        skv::{CompileOptions, SkvSource, compile},
        source::{RawScalarType, SourceSpec},
    };
    use std::sync::Arc;

    let cancel = AtomicBool::new(false);
    let (w, h, n_bands) = (300usize, 300usize, 20usize);
    let grid = Grid {
        width: w,
        height: h,
        transform: [0.0, 1.0, 0.0, h as f64, 0.0, -1.0],
        crs: "EPSG:3857".into(),
    };
    let mut band_inputs = Vec::with_capacity(n_bands);
    for b in 0..n_bands {
        let mut bytes = Vec::with_capacity(w * h * 4);
        for y in 0..h {
            for x in 0..w {
                let v = ((x * 7 + y * 13 + b * 19) % 1009) as f32 * 0.25 - 10.0;
                bytes.extend_from_slice(&v.to_le_bytes());
            }
        }
        band_inputs.push(MemoryBandInput {
            scalar_type: RawScalarType::Float32,
            samples_le: MemoryStorage::Owned(Arc::from(bytes)),
            mask: None,
            nodata: None,
            scale: 1.0,
            offset: 0.0,
            unit: None,
            description: String::new(),
        });
    }
    let mem = MemoryRasterSource::new(grid, band_inputs, false).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path128 = dir.path().join("auto128.skv");
    let path256 = dir.path().join("fixed256.skv");
    let rec128 = compile(
        &mem,
        path128.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 128,
            ..CompileOptions::default()
        },
        &cancel,
    )
    .unwrap();
    assert_eq!(rec128["chunk_edge"], 128);
    let rec256 = compile(
        &mem,
        path256.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 256,
            ..CompileOptions::default()
        },
        &cancel,
    )
    .unwrap();
    assert_eq!(rec256["chunk_edge"], 256);

    let open_skv = |p: &std::path::Path| -> SkvSource {
        let spec: SourceSpec = serde_json::from_value(json!({
            "location": p.to_str().unwrap(),
            "format": "skv",
        }))
        .unwrap();
        SkvSource::open(&spec, &cancel).unwrap()
    };
    let skv128 = open_skv(&path128);
    let skv256 = open_skv(&path256);

    // 48 overlapping compact polygons straddling x/y = 128 and 256 tile borders.
    let mut zones = Vec::with_capacity(48);
    for row in 0..6 {
        for col in 0..8 {
            let cx = 96.25 + col as f64 * 24.5;
            let cy = 96.75 + row as f64 * 29.5;
            let r = 18.4;
            let mut ring = Vec::with_capacity(17);
            for k in 0..16 {
                let ang = std::f64::consts::TAU * (k as f64) / 16.0;
                ring.push([cx + r * ang.cos(), cy + r * ang.sin()]);
            }
            ring.push(ring[0]);
            zones.push(json!({"type": "Polygon", "coordinates": [ring]}));
        }
    }

    let stats = parse(&["sum", "mean", "min", "max", "var", "median"]);
    for bands in [
        vec![19],
        vec![0, 1, 2, 3],
        vec![19, 0, 13, 6],
        (0..20).collect(),
    ] {
        let run_case = |src: &SharedSource, threads: usize, limits: Limits| {
            let q = Query {
                source: src,
                zones: &zones,
                crs: "EPSG:3857",
                reproject: false,
                bands: bands.clone(),
                weights: Weighting::None,
                nodata: Vec::new(),
                statistics: stats.clone(),
                invalid: Invalid::Error,
                threads: Some(threads),
                cancel: &cancel,
            };
            run_with(&q, limits).unwrap()
        };
        let t256_tight = run_case(&skv256, 1, TIGHT);
        let t256_1 = run_case(&skv256, 1, LIMITS);
        let t256_4 = run_case(&skv256, 4, LIMITS);
        assert_eq!(bits(&t256_1), bits(&t256_tight));
        assert_eq!(bits(&t256_4), bits(&t256_tight));

        let t128_tight = run_case(&skv128, 1, TIGHT);
        let t128_1 = run_case(&skv128, 1, LIMITS);
        let t128_4 = run_case(&skv128, 4, LIMITS);
        let t128_4_tight = run_case(&skv128, 4, TIGHT);
        assert_eq!(bits(&t128_1), bits(&t128_tight));
        assert_eq!(bits(&t128_4), bits(&t128_tight));
        assert_eq!(bits(&t128_4_tight), bits(&t128_tight));

        let (r128, r256) = (rows(&t128_4), rows(&t256_tight));
        assert_eq!(r128.len(), r256.len());
        for (a_row, b_row) in r128.iter().zip(&r256) {
            for (&a, &b) in a_row.iter().zip(b_row) {
                let tol = 1e-12 * a.abs().max(b.abs()).max(1.0);
                assert!((a - b).abs() <= tol, "128 vs 256 mismatch: {a} vs {b}");
            }
        }
    }
}
