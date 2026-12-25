//! Statistics of any number of zones, on all cores and in bounded memory.
//!
//! First every zone is read, checked, and placed on the raster. Then the zones are sorted along a
//! curve through the raster, and workers take one group of neighbors after the other. A worker
//! finds the pixels of its zones, sorts them by tile, and reads each tile once for all of them.
//! A zone that reaches over several blocks of tiles is divided between workers.
//!
//! What a zone gets depends only on that zone and the raster. The tiles of a zone are always
//! merged in the same order, so neither the number of threads nor the other zones change a digit.
mod input;
mod large;
mod measure;
mod pixels;
pub(crate) mod request;
mod statistics;
mod supply;
mod survey;
mod tally;
mod tiling;
mod weigh;

pub(crate) use input::{Offsets, WkbArray, Zones};
pub(crate) use statistics::Statistic;

use crate::{
    ground::PixelAreas,
    model::{Grid, check_cancel},
    parallel::{self, MAX_THREADS, Permits},
    projection::Projection,
    reproject::Route,
    source::{RawScalarType, SharedSource},
};
use anyhow::{Context, Result, ensure};
use measure::{LIMITS, Limits};
use serde::Deserialize;
use statistics::Class;
use std::{
    collections::BTreeSet,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use tally::{Needs, State};

/// Zones that an error message names.
const NAMED_FAULTS: usize = 5;
/// Distinct values of a band for which there may be a column each.
const MAX_CLASSES: usize = 1000;
/// Values in all these columns together.
const MAX_CLASS_VALUES: usize = 1 << 28;
/// Memory a source may use to decode one tile.
const TILE_BYTES: usize = 1 << 30;

/// What to do with a zone whose area is not clear, or that cannot be placed on the raster.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Invalid {
    /// Stop before any pixel is read, and name the zones.
    #[default]
    Error,
    /// Leave all values of the zone empty.
    Null,
    /// Resolve outlines that cross themselves or each other. Anything else is still an error.
    Repair,
}

/// What the pixels weigh in weighted statistics.
#[derive(Clone, Copy)]
pub(crate) enum Weighting<'a> {
    None,
    /// What is stored in this band.
    Band(usize),
    /// Their area on the ground.
    Area,
    /// A band from another aligned raster (same CRS and pixel resolution/orientation;
    /// an integer pixel origin shift is permitted).
    Source {
        source: &'a SharedSource,
        band: usize,
    },
}

/// Validated external weights raster aligned to the value raster's pixel grid.
#[derive(Clone, Copy)]
pub(super) struct ExternalWeights<'a> {
    pub source: &'a SharedSource,
    pub band: usize,
    /// Pixel offset `[ox, oy]` such that value pixel `(x, y)` maps to weights pixel `(x + ox, y + oy)`.
    pub offset: [i64; 2],
    /// Weights raster dimensions `[width, height]`.
    pub size: [usize; 2],
}

impl ExternalWeights<'_> {
    /// Clip a value-raster window `[vx, vy, vw, vh]` to the overlapping sub-window in the weights
    /// raster, returning `Some((weights_window, local_dx, local_dy))` or `None` if disjoint.
    pub fn overlap(&self, window: [usize; 4]) -> Option<([usize; 4], usize, usize)> {
        let [vx, vy, vw, vh] = window;
        let [ox, oy] = self.offset;
        let [ww, wh] = self.size;
        let wx0 = vx as i64 + ox;
        let wy0 = vy as i64 + oy;
        let wx1 = wx0 + vw as i64;
        let wy1 = wy0 + vh as i64;
        let ix0 = wx0.max(0);
        let iy0 = wy0.max(0);
        let ix1 = wx1.min(ww as i64);
        let iy1 = wy1.min(wh as i64);
        if ix0 >= ix1 || iy0 >= iy1 {
            return None;
        }
        Some((
            [
                ix0 as usize,
                iy0 as usize,
                (ix1 - ix0) as usize,
                (iy1 - iy0) as usize,
            ],
            (ix0 - wx0) as usize,
            (iy0 - wy0) as usize,
        ))
    }
}

pub(crate) struct Query<'a> {
    pub source: &'a SharedSource,
    pub zones: &'a dyn Zones,
    /// CRS of the zones.
    pub crs: &'a str,
    /// Whether the zones may be moved to the CRS of the raster if they have another one.
    pub reproject: bool,
    pub bands: Vec<usize>,
    pub weights: Weighting<'a>,
    /// Values that mark missing pixels, besides those that the raster itself names. As stored, which
    /// is before scale and offset.
    pub nodata: Vec<f64>,
    pub statistics: Vec<Statistic>,
    pub invalid: Invalid,
    pub threads: Option<usize>,
    pub cancel: &'a AtomicBool,
}

/// The value of one statistic of one band for each zone.
#[derive(Debug)]
pub(crate) struct Column {
    /// Position in [`Query::bands`].
    pub band: usize,
    /// Position in [`Query::statistics`].
    pub statistic: usize,
    /// The value of the pixels that this column is about, if it is about a class of pixels.
    pub class: Option<f64>,
    /// NaN marks a missing value.
    pub values: Vec<f64>,
}

#[derive(Debug)]
pub(crate) struct Table {
    /// Number of zones, which is the length of each column.
    pub zones: usize,
    /// All statistics of the first band, then those of the next one.
    pub columns: Vec<Column>,
    /// Number of zones that touch the raster.
    pub touching: usize,
    /// Number of zones without values because they are not valid, and the reasons for the first.
    pub invalid: usize,
    pub faults: Vec<(usize, String)>,
}

pub(crate) fn run(query: &Query<'_>) -> Result<Table> {
    run_with(query, LIMITS)
}

fn run_with(query: &Query<'_>, limits: Limits) -> Result<Table> {
    ensure!(
        cfg!(target_endian = "little"),
        "big-endian computers are not supported"
    );
    let (source, meta) = (query.source, query.source.metadata());
    check_cancel(query.cancel)?;
    let mut read = query.bands.clone();
    if let Weighting::Band(band) = query.weights {
        read.push(band);
    }
    ensure!(
        !query.bands.is_empty() && read.iter().all(|&b| b < meta.bands.len()),
        "the raster has {} bands, and a query needs one or more of them",
        meta.bands.len()
    );
    ensure!(
        !query.statistics.is_empty(),
        "a query needs at least one statistic"
    );
    meta.grid.validate_planar()?;
    let moves = query.crs != meta.grid.crs && {
        // The names can differ although the CRS is the same.
        Projection::new(query.crs, &meta.grid.crs)?.is_some()
    };
    ensure!(
        !moves || query.reproject,
        "the zones are in {}, but the raster is in {}; ask for reprojection to allow that",
        query.crs,
        meta.grid.crs
    );
    let route = if moves {
        Route::new(query.crs, &meta.grid)?.map(Arc::new)
    } else {
        None
    };
    let needs = statistics::needs(&query.statistics, query.weights)?;
    let external_weights = match query.weights {
        Weighting::Source {
            source: w_source,
            band,
        } => {
            let w_meta = w_source.metadata();
            ensure!(
                band < w_meta.bands.len(),
                "the weights raster has {} bands, and band {} was requested",
                w_meta.bands.len(),
                band + 1
            );
            let offset = crate::stack_source::aligned_pixel_offset(
                &meta.grid,
                &w_meta.grid,
                "weights raster",
            )?;
            needs.any_weights().then_some(ExternalWeights {
                source: w_source,
                band,
                offset,
                size: [w_meta.grid.width, w_meta.grid.height],
            })
        }
        _ => None,
    };
    let weights = match query.weights {
        Weighting::Band(band) if needs.any_weights() => Some(band),
        _ => None,
    };
    let needs_ground =
        needs.any_areas() || (needs.any_weights() && matches!(query.weights, Weighting::Area));
    let ground = needs_ground.then(|| PixelAreas::new(&meta.grid));
    let zones = query.zones.len();
    let simple = (query.statistics.iter()).filter(|statistic| statistic.has_one_value());
    let simple = simple.count() * query.bands.len();
    let column = |statistic: &Statistic| -> Result<Vec<AtomicU64>> {
        let zones = if statistic.has_one_value() { zones } else { 0 };
        let mut column = Vec::new();
        column.try_reserve_exact(zones).with_context(|| {
            let gigabytes = (simple as f64) * (zones as f64) * 8e-9;
            format!("{simple} columns for {zones} zones need {gigabytes:.1} GB of memory")
        })?;
        column.resize_with(zones, || AtomicU64::new(f64::NAN.to_bits()));
        Ok(column)
    };
    let columns = (query.bands.iter()).flat_map(|_| query.statistics.iter().map(column));
    let columns = columns.collect::<Result<_>>()?;
    let distinct = |band: &usize| match RawScalarType::from_gdal_name(&meta.bands[*band].data_type)
        .map(|t| t.byte_width())
    {
        Ok(1) => 1 << 8,
        Ok(2) => 1 << 16,
        _ => u64::MAX,
    };
    let threads = parallel::effective_threads(query.threads);
    let ext_requests = external_weights.map_or(0, |ew| ew.source.requests_at_once());
    let requests = source.requests_at_once().max(ext_requests);
    let workers = match requests {
        0 | 1 => threads,
        _ => requests.max(2 * threads).min(MAX_THREADS),
    };
    let engine = Engine {
        query,
        limits,
        grid: &meta.grid,
        route,
        keeps_values: needs.recipe.quantiles || needs.recipe.weighted_quantiles,
        distinct: query.bands.iter().map(distinct).max().unwrap_or(u64::MAX),
        weights,
        external_weights,
        ground: ground.transpose()?,
        needs,
        threads,
        requests,
        workers,
        processors: (workers > threads).then(|| Permits::new(threads)),
        columns,
        classes: Mutex::new(Classes {
            values: vec![BTreeSet::new(); query.bands.len()],
            entries: Vec::new(),
        }),
    };
    source.verify_before_query()?;
    let distinct_ext = external_weights.filter(|ew| {
        !std::ptr::eq(
            ew.source as *const SharedSource as *const (),
            source as *const SharedSource as *const (),
        )
    });
    if let Some(ew) = distinct_ext {
        ew.source.verify_before_query()?;
    }
    let scan = Scan::new(source);
    let ext_scan = distinct_ext.map(|ew| Scan::new(ew.source));
    let (mut touching, mut invalid, mut faults) = (0, 0, Vec::new());
    for first in (0..zones).step_by(limits.zones) {
        let survey = engine.survey(first, (zones - first).min(limits.zones))?;
        engine.measure(&survey)?;
        touching += survey.touching();
        invalid += survey.invalid;
        faults.extend(survey.faults);
        faults.truncate(NAMED_FAULTS);
    }
    drop(ext_scan);
    drop(scan);
    source.verify_immutable()?;
    if let Some(ew) = distinct_ext {
        ew.source.verify_immutable()?;
    }
    Ok(Table {
        zones,
        columns: engine.into_columns()?,
        touching,
        invalid,
        faults,
    })
}

/// Ends the scan of a source, also if a query fails.
struct Scan<'a>(&'a SharedSource);

impl<'a> Scan<'a> {
    fn new(source: &'a SharedSource) -> Self {
        source.begin_scan();
        Self(source)
    }
}

impl Drop for Scan<'_> {
    fn drop(&mut self) {
        self.0.end_scan();
    }
}

struct Engine<'a> {
    query: &'a Query<'a>,
    limits: Limits,
    grid: &'a Grid,
    /// How the zones get to the CRS of the raster if they have another one.
    route: Option<Arc<Route>>,
    needs: Needs,
    /// Whether the statistics need all values of a zone, and how many different ones a band can
    /// have.
    keeps_values: bool,
    distinct: u64,
    /// Band of the value raster that holds the weights.
    weights: Option<usize>,
    /// Another aligned raster holding pixel weights.
    external_weights: Option<ExternalWeights<'a>>,
    /// The area of the pixels on the ground, if a statistic needs it.
    ground: Option<PixelAreas>,
    /// Threads that compute at the same time.
    threads: usize,
    /// Requests to a server at the same time, or 0 if the raster is not on one.
    requests: usize,
    /// Threads that read the raster. If there are more than `threads`, some of them wait for the
    /// server, and those that compute need a permit.
    workers: usize,
    processors: Option<Permits>,
    /// One for each band and statistic. Those of a statistic with several values are empty.
    columns: Vec<Vec<AtomicU64>>,
    classes: Mutex<Classes>,
}

/// The pixels of one value in a zone.
#[derive(Clone, Copy, Debug)]
struct ClassOfZone {
    zone: usize,
    /// Position in [`Query::bands`].
    band: usize,
    /// `None` if the zone has no data in that band.
    class: Option<Class>,
}

struct Classes {
    /// The bits of all values, for each band.
    values: Vec<BTreeSet<u64>>,
    /// Those of a zone and band follow each other.
    entries: Vec<ClassOfZone>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Engine<'_> {
    /// Write the values of a zone to the table. `states` belong to the bands from `band` on.
    fn finish(
        &self,
        index: usize,
        area: f64,
        band: usize,
        states: impl Iterator<Item = State>,
        classes: &mut Vec<ClassOfZone>,
    ) -> Result<()> {
        let statistics = &self.query.statistics;
        let mut values = vec![f64::NAN; statistics.len()];
        let has_classes = !statistics.iter().all(|s| s.has_one_value());
        for (band, state) in (band..).zip(states) {
            let found = statistics::finish(
                state,
                area,
                self.grid,
                statistics,
                &mut values,
                self.query.cancel,
            )
            .with_context(|| format!("zone {index}"))?;
            let columns = &self.columns[band * statistics.len()..][..statistics.len()];
            for (column, value) in columns.iter().zip(&values) {
                if let Some(place) = column.get(index) {
                    place.store(value.to_bits(), Ordering::Relaxed);
                }
            }
            if !has_classes {
                continue;
            }
            ensure!(
                found.len() <= MAX_CLASSES,
                "{}",
                self.too_many_classes(band)
            );
            let of_zone = |class| ClassOfZone {
                zone: index,
                band,
                class,
            };
            if found.is_empty() {
                classes.push(of_zone(None));
            }
            classes.extend(found.into_iter().map(|class| of_zone(Some(class))));
        }
        Ok(())
    }

    fn too_many_classes(&self, band: usize) -> String {
        format!(
            "band {} has more than {MAX_CLASSES} different values in the zones, and each would \
             become a column; that is meant for rasters of classes",
            self.query.bands[band] + 1
        )
    }

    /// Take over the classes that a worker has found.
    fn keep(&self, found: &mut Vec<ClassOfZone>) -> Result<()> {
        if found.is_empty() {
            return Ok(());
        }
        let all = &mut *lock(&self.classes);
        for entry in found.iter() {
            let values = &mut all.values[entry.band];
            values.extend(entry.class.map(|class| class.value.to_bits()));
            ensure!(
                values.len() <= MAX_CLASSES,
                "{}",
                self.too_many_classes(entry.band)
            );
        }
        all.entries.append(found);
        Ok(())
    }

    fn into_columns(self) -> Result<Vec<Column>> {
        let zones = self.query.zones.len();
        let Classes { values, entries } = self
            .classes
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        let values: Vec<Vec<f64>> = values
            .into_iter()
            .map(|bits| {
                let mut values: Vec<f64> = bits.into_iter().map(f64::from_bits).collect();
                values.sort_by(f64::total_cmp);
                values
            })
            .collect();
        let statistics = &self.query.statistics;
        let of_classes = statistics.iter().filter(|s| !s.has_one_value()).count();
        let count = of_classes * values.iter().map(Vec::len).sum::<usize>();
        ensure!(
            count.saturating_mul(zones) <= MAX_CLASS_VALUES,
            "the classes need {count} columns for {zones} zones, which is too much for one query"
        );
        let mut columns = Vec::with_capacity(self.columns.len() + count);
        for (i, bits) in self.columns.into_iter().enumerate() {
            let (band, statistic) = (i / statistics.len(), i % statistics.len());
            let column = |class, values| Column {
                band,
                statistic,
                class,
                values,
            };
            if statistics[statistic].has_one_value() {
                let bits = bits.into_iter().map(AtomicU64::into_inner);
                columns.push(column(None, bits.map(f64::from_bits).collect()));
                continue;
            }
            let values = &values[band];
            let mut found = vec![vec![f64::NAN; zones]; values.len()];
            let entries = entries.chunk_by(|a, b| (a.zone, a.band) == (b.zone, b.band));
            for entries in entries.filter(|entries| entries[0].band == band) {
                let classes = || entries.iter().filter_map(|entry| entry.class);
                let share = statistics::share(statistics[statistic], classes());
                let zone = entries[0].zone;
                found.iter_mut().for_each(|column| column[zone] = share(0.));
                for class in classes() {
                    let place = values.binary_search_by(|v| v.total_cmp(&class.value));
                    let place = place.ok().context("a class got lost")?;
                    found[place][zone] = share(statistics[statistic].of_class(&class));
                }
            }
            let found = values.iter().zip(found);
            columns.extend(found.map(|(value, values)| column(Some(*value), values)));
        }
        Ok(columns)
    }
}

#[cfg(test)]
mod tests;
