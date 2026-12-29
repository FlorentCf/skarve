//! Bounded local-file execution: compile once, partition coverage, decode one tile at a time.
use crate::{
    aggregate::{self, Acc, Options, Recipe},
    coverage::{self, Cell, Plan, Span},
    io::LocalSource,
    model::{Sum, check_cancel},
    source::WindowSource,
    tile_cache::TileCache,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

const TILE: usize = 256;
const TILE_BYTES: usize = 64 * 1024 * 1024;
const PLAN_BYTES: usize = 256 * 1024 * 1024;
const MAX_TILES: usize = 16_384;

/// Partial accumulators waiting for earlier tiles to finish. A histogram or
/// category table is separate for each band of each tile. Keep one bounded
/// group of them, then merge each result in the original order.
pub(crate) struct TileWaves {
    tiles: usize,
    per_wave: usize,
    bytes: usize,
}

impl TileWaves {
    const BYTES: usize = 16 << 20;

    pub(crate) fn new(
        tasks: &[crate::source::NativeTileTask],
        bands: usize,
        options: &Options,
        max_bytes: usize,
    ) -> Result<Self> {
        let samples = if options.needs_quantiles() {
            // A partial can hold only the selected cells of its tile. Allow
            // for the spare capacity of a growing vector.
            let cells = tasks
                .iter()
                .map(|t| {
                    t.spans.iter().fold(t.cells.len(), |n, s| {
                        n.saturating_add(s.end.saturating_sub(s.start))
                    })
                })
                .max()
                .unwrap_or(0);
            options
                .quantile_max_samples
                .unwrap_or(cells)
                .min(cells)
                .saturating_mul(2)
        } else {
            0
        };
        let per_tile = Acc::retained_bytes_with_samples(options, samples)?
            .checked_mul(bands)
            .context("tile result memory overflow")?;
        // A single tile can itself exceed this target. Account for it in
        // full, including when a worker must process all bands together.
        // Quantiles can retain several MiB of samples per tile. The read
        // budget lets several such tiles run together on a multi-core host.
        let target = if options.needs_quantiles() {
            TILE_BYTES
        } else {
            Self::BYTES
        };
        let per_wave = (target.min(max_bytes) / per_tile.max(1)).max(1);
        let bytes = per_tile.saturating_mul(per_wave.min(tasks.len()));
        ensure!(
            bytes <= crate::model::MAX_BYTES,
            "tile result memory budget exceeded"
        );
        Ok(Self {
            tiles: tasks.len(),
            per_wave,
            bytes,
        })
    }

    /// There is one job per tile for interleaved or weighted data, and one
    /// per band for independent planes.
    pub(crate) fn ranges(
        &self,
        jobs_per_tile: usize,
    ) -> impl Iterator<Item = std::ops::Range<usize>> {
        (0..self.tiles).step_by(self.per_wave).map(move |start| {
            start * jobs_per_tile..(start + self.per_wave).min(self.tiles) * jobs_per_tile
        })
    }

    pub(crate) fn run<T: Send>(
        &self,
        jobs_per_tile: usize,
        workers: usize,
        cancel: &AtomicBool,
        reduce: impl Fn(usize) -> Result<T> + Sync,
        merge: impl FnMut(T) -> Result<()>,
    ) -> Result<()> {
        self.run_prepared(
            jobs_per_tile,
            workers,
            cancel,
            |jobs| Ok((jobs.len(), ())),
            reduce,
            merge,
        )
    }

    /// Downloads and partial results have separate budgets. A single
    /// download can feed several groups, or cover only part of one.
    /// Hold its bytes for exactly the jobs that use them.
    pub(crate) fn run_prepared<T: Send, H>(
        &self,
        jobs_per_tile: usize,
        workers: usize,
        cancel: &AtomicBool,
        prepare: impl Fn(std::ops::Range<usize>) -> Result<(usize, H)>,
        reduce: impl Fn(usize) -> Result<T> + Sync,
        mut merge: impl FnMut(T) -> Result<()>,
    ) -> Result<()> {
        let total = self
            .tiles
            .checked_mul(jobs_per_tile)
            .context("tile job count overflow")?;
        let group = self.per_wave.saturating_mul(jobs_per_tile);
        let mut next = 0;
        while next < total {
            check_cancel(cancel)?;
            let (n, _held) = prepare(next..total)?;
            ensure!(
                (1..=total - next).contains(&n),
                "invalid number of prepared tiles"
            );
            let end = next + n;
            while next < end {
                let jobs = next..next.saturating_add(group).min(end);
                next = jobs.end;
                if workers <= 1 {
                    for job in jobs {
                        check_cancel(cancel)?;
                        merge(reduce(job)?)?;
                    }
                    continue;
                }
                let results = crate::parallel::map_indexed(workers, jobs.len(), cancel, |i| {
                    reduce(jobs.start + i)
                })?;
                for result in results {
                    merge(result)?;
                }
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Selection {
    spans: Vec<Span>,
    cells: Vec<Cell>,
    selected: Sum,
    intersecting: usize,
}
/// Source data stays on disk; one bounded 256/512-edge native window is read at a time.
/// Limits: 64 MiB tile/decode allocation, 256 MiB coverage partition accounting, 16384 tiles.
pub fn measure_local_file(
    path: &str,
    geometry: &Value,
    crs: &str,
    options: &Options,
    cancel: &AtomicBool,
) -> Result<Value> {
    let start = Instant::now();
    check_cancel(cancel)?;
    let source = LocalSource::open(path)?;
    let open_ms = start.elapsed().as_secs_f64() * 1000.;
    measure_cached_source(
        &source,
        geometry,
        crs,
        options,
        cancel,
        &mut TileCache::default(),
        open_ms,
    )
}

/// Registered source path with bounded decoded data reuse; geometry always compiled anew.
pub fn measure_cached_source(
    source: &dyn WindowSource,
    geometry: &Value,
    crs: &str,
    options: &Options,
    cancel: &AtomicBool,
    cache: &mut TileCache,
    open_ms: f64,
) -> Result<Value> {
    crate::source::check_on_failure(source, || {
        measure_source(source, geometry, crs, options, cancel, cache, open_ms)
    })
}

fn measure_source(
    source: &dyn WindowSource,
    geometry: &Value,
    crs: &str,
    options: &Options,
    cancel: &AtomicBool,
    cache: &mut TileCache,
    open_ms: f64,
) -> Result<Value> {
    if source.stored_summaries().is_some() {
        if options.summaries_eligible() {
            return crate::stored_summary::measure(
                source, geometry, crs, options, cancel, cache, open_ms,
            );
        }
        if !source.boundary_prefetch_enabled() && options.summaries_order_stat_eligible() {
            return crate::stored_summary::measure_order_stats(
                source, geometry, crs, options, cancel, cache, open_ms,
            );
        }
    }
    let start = Instant::now();
    let source_access_before = source.diagnostics();
    source.verify_before_query()?;
    let identity_ms = start.elapsed().as_secs_f64() * 1000.;
    let band_indices =
        crate::stored_summary::selected_bands(options, source.metadata().bands.len())?;
    ensure!(
        band_indices
            .iter()
            .all(|&b| b < source.metadata().bands.len()),
        "band index out of range"
    );
    ensure!(
        band_indices.len() <= 20 || options.weight_band.is_none(),
        "more than20 output bands currently require unweighted source execution"
    );
    ensure!(
        band_indices
            .iter()
            .enumerate()
            .all(|(i, b)| !band_indices[..i].contains(b)),
        "duplicate bands not supported"
    );
    if let Some(band) = options.weight_band {
        ensure!(
            band < source.metadata().bands.len(),
            "weight band out of range"
        );
    }
    let mut read_bands = band_indices.clone();
    if let Some(band) = options.weight_band {
        if !read_bands.contains(&band) {
            read_bands.push(band);
        }
    }
    // Compact decoded tile bands retain original requested output order.
    let tile_options = Options {
        statistics: options.statistics.clone(),
        category_values: options.category_values.clone(),
        quantiles: options.quantiles.clone(),
        quantile_max_samples: options.quantile_max_samples,
        bands: (0..band_indices.len()).collect(),
        histogram_edges: options.histogram_edges.clone(),
        weight_band: options.weight_band.map(|band| {
            read_bands
                .iter()
                .position(|&b| b == band)
                .expect("weight band included")
        }),
    };
    if let Some(edges) = &options.histogram_edges {
        ensure!(
            (2..=257).contains(&edges.len())
                && edges.iter().all(|v| v.is_finite())
                && edges.windows(2).all(|p| p[0] < p[1]),
            "histogram edges must be finite strictly increasing, 2..257 entries"
        );
    }
    let plan =
        coverage::compile_for_source(&source.metadata().grid, geometry, crs, cancel, PLAN_BYTES)?;
    let partition_start = Instant::now();
    // Fast direct native-tile execution path (Pure-Rust GeoTIFF/COG & SKV direct typed SIMD).
    // Aligns directly to the source's physical tile grid (e.g., 1024x1024 for WorldCover COGs,
    // 256x256 for DEM/WorldPop), eliminates Vec<f64>+Vec<bool> Raster allocations, and executes
    // across bounded CPU cores with exact deterministic tile merge order.
    if let Some((tile_w, tile_h)) = source.native_tile_grid().filter(|_| cache.limit() == 0) {
        let mut min_ty = usize::MAX;
        let mut max_ty = 0usize;
        let mut min_tx = usize::MAX;
        let mut max_tx = 0usize;
        for span in &plan.spans {
            let ty = span.row / tile_h;
            let tx0 = span.start / tile_w;
            let tx1 = (span.end - 1) / tile_w;
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);
            min_tx = min_tx.min(tx0);
            max_tx = max_tx.max(tx1);
        }
        for cell in &plan.cells {
            let ty = cell.row / tile_h;
            let tx = cell.col / tile_w;
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
        }
        let mut tasks: Vec<crate::source::NativeTileTask> = Vec::new();
        let mut partition_bytes = plan
            .bytes()
            .checked_mul(2)
            .and_then(|bytes| bytes.checked_add(4096 + 256))
            .context("streamed plan size overflow")?;
        ensure!(
            partition_bytes <= PLAN_BYTES,
            "streamed plan memory budget exceeded"
        );
        if min_ty <= max_ty && min_tx <= max_tx {
            let span_ty = max_ty - min_ty + 1;
            let span_tx = max_tx - min_tx + 1;
            let grid_w = source.metadata().grid.width;
            let grid_h = source.metadata().grid.height;
            let use_dense = span_ty
                .checked_mul(span_tx)
                .is_some_and(|cells| cells <= 262_144);
            if use_dense {
                let mut slots = vec![usize::MAX; span_ty * span_tx];
                let get_or_insert = |ty: usize,
                                     tx: usize,
                                     slots: &mut [usize],
                                     tasks: &mut Vec<crate::source::NativeTileTask>,
                                     partition_bytes: &mut usize|
                 -> Result<usize> {
                    let flat = (ty - min_ty) * span_tx + (tx - min_tx);
                    let cur = slots[flat];
                    if cur != usize::MAX {
                        return Ok(cur);
                    }
                    ensure!(
                        tasks.len() < MAX_TILES,
                        "streamed tile-count budget exceeded"
                    );
                    *partition_bytes = partition_bytes
                        .checked_add(256)
                        .context("streamed plan size overflow")?;
                    ensure!(
                        *partition_bytes <= PLAN_BYTES,
                        "streamed plan memory budget exceeded"
                    );
                    let idx = tasks.len();
                    let x = tx * tile_w;
                    let y = ty * tile_h;
                    tasks.push(crate::source::NativeTileTask {
                        tile_y: ty,
                        tile_x: tx,
                        x,
                        y,
                        width: tile_w.min(grid_w - x),
                        height: tile_h.min(grid_h - y),
                        spans: Vec::new(),
                        cells: Vec::new(),
                    });
                    slots[flat] = idx;
                    Ok(idx)
                };
                for span in &plan.spans {
                    check_cancel(cancel)?;
                    let ty = span.row / tile_h;
                    let local_row = span.row - ty * tile_h;
                    let mut col = span.start;
                    while col < span.end {
                        let tx = col / tile_w;
                        let tile_x0 = tx * tile_w;
                        let end = span.end.min(tile_x0 + tile_w);
                        let idx =
                            get_or_insert(ty, tx, &mut slots, &mut tasks, &mut partition_bytes)?;
                        partition_bytes = partition_bytes
                            .checked_add(std::mem::size_of::<Span>() * 2)
                            .context("streamed plan size overflow")?;
                        ensure!(
                            partition_bytes <= PLAN_BYTES,
                            "streamed plan memory budget exceeded"
                        );
                        tasks[idx].spans.push(Span {
                            row: local_row,
                            start: col - tile_x0,
                            end: end - tile_x0,
                        });
                        col = end;
                    }
                }
                for (n, cell) in plan.cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let ty = cell.row / tile_h;
                    let tx = cell.col / tile_w;
                    let idx = get_or_insert(ty, tx, &mut slots, &mut tasks, &mut partition_bytes)?;
                    partition_bytes = partition_bytes
                        .checked_add(std::mem::size_of::<Cell>() * 2)
                        .context("streamed plan size overflow")?;
                    ensure!(
                        partition_bytes <= PLAN_BYTES,
                        "streamed plan memory budget exceeded"
                    );
                    tasks[idx].cells.push(Cell {
                        row: cell.row - ty * tile_h,
                        col: cell.col - tx * tile_w,
                        fraction: cell.fraction,
                    });
                }
                // Keep canonical row-major tile order for deterministic merging.
                tasks.sort_unstable_by_key(|t| (t.tile_y, t.tile_x));
            } else {
                let mut map: BTreeMap<(usize, usize), usize> = BTreeMap::new();
                let get_or_insert = |ty: usize,
                                     tx: usize,
                                     map: &mut BTreeMap<(usize, usize), usize>,
                                     tasks: &mut Vec<crate::source::NativeTileTask>,
                                     partition_bytes: &mut usize|
                 -> Result<usize> {
                    if let Some(&idx) = map.get(&(ty, tx)) {
                        return Ok(idx);
                    }
                    ensure!(
                        tasks.len() < MAX_TILES,
                        "streamed tile-count budget exceeded"
                    );
                    *partition_bytes = partition_bytes
                        .checked_add(256)
                        .context("streamed plan size overflow")?;
                    ensure!(
                        *partition_bytes <= PLAN_BYTES,
                        "streamed plan memory budget exceeded"
                    );
                    let idx = tasks.len();
                    let x = tx * tile_w;
                    let y = ty * tile_h;
                    tasks.push(crate::source::NativeTileTask {
                        tile_y: ty,
                        tile_x: tx,
                        x,
                        y,
                        width: tile_w.min(grid_w - x),
                        height: tile_h.min(grid_h - y),
                        spans: Vec::new(),
                        cells: Vec::new(),
                    });
                    map.insert((ty, tx), idx);
                    Ok(idx)
                };
                for span in &plan.spans {
                    check_cancel(cancel)?;
                    let ty = span.row / tile_h;
                    let local_row = span.row - ty * tile_h;
                    let mut col = span.start;
                    while col < span.end {
                        let tx = col / tile_w;
                        let tile_x0 = tx * tile_w;
                        let end = span.end.min(tile_x0 + tile_w);
                        let idx =
                            get_or_insert(ty, tx, &mut map, &mut tasks, &mut partition_bytes)?;
                        partition_bytes = partition_bytes
                            .checked_add(std::mem::size_of::<Span>() * 2)
                            .context("streamed plan size overflow")?;
                        ensure!(
                            partition_bytes <= PLAN_BYTES,
                            "streamed plan memory budget exceeded"
                        );
                        tasks[idx].spans.push(Span {
                            row: local_row,
                            start: col - tile_x0,
                            end: end - tile_x0,
                        });
                        col = end;
                    }
                }
                for (n, cell) in plan.cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let ty = cell.row / tile_h;
                    let tx = cell.col / tile_w;
                    let idx = get_or_insert(ty, tx, &mut map, &mut tasks, &mut partition_bytes)?;
                    partition_bytes = partition_bytes
                        .checked_add(std::mem::size_of::<Cell>() * 2)
                        .context("streamed plan size overflow")?;
                    ensure!(
                        partition_bytes <= PLAN_BYTES,
                        "streamed plan memory budget exceeded"
                    );
                    tasks[idx].cells.push(Cell {
                        row: cell.row - ty * tile_h,
                        col: cell.col - tx * tile_w,
                        fraction: cell.fraction,
                    });
                }
                tasks.sort_unstable_by_key(|t| (t.tile_y, t.tile_x));
            }
        }
        let partition_ms = partition_start.elapsed().as_secs_f64() * 1000.;
        let tile_count = tasks.len();
        let select_quantiles = tile_options.quantile_max_samples.is_none()
            && tile_options.needs_unweighted_quantiles()
            && !tile_options.wants_new("weighted_median")
            && !tile_options.wants_new("weighted_quantiles")
            && options.weight_band.is_none()
            && plan.intersecting > 2_000_000
            && band_indices.iter().any(|&bi| {
                matches!(
                    source.metadata().bands[bi].data_type.as_str(),
                    "Float32" | "Float64" | "UInt32" | "Int32"
                )
            });
        let selection_bytes = if select_quantiles {
            crate::quantile_select::STATE_BYTES
        } else {
            0
        };
        let other_options;
        let partial_options = if select_quantiles {
            other_options = tile_options.without_unweighted_quantiles();
            &other_options
        } else {
            &tile_options
        };
        let waves = TileWaves::new(&tasks, band_indices.len(), partial_options, TILE_BYTES)?;
        let reducer_bytes = Acc::retained_bytes(&tile_options)?
            .checked_mul(band_indices.len())
            .and_then(|n| n.checked_add(n.max(waves.bytes)))
            .and_then(|n| n.checked_add(Acc::transient_bytes(&tile_options)))
            .context("streamed reducer memory overflow")?;
        ensure!(
            partition_bytes
                .saturating_add(reducer_bytes)
                .saturating_add(selection_bytes)
                .saturating_add(TILE_BYTES)
                .saturating_add(cache.limit())
                <= crate::model::MAX_BYTES,
            "streamed reducer memory budget exceeded"
        );
        let threads = crate::parallel::effective_threads(None);
        let exec_start = Instant::now();
        let native_reduction = {
            let _scan = crate::source::Scan::bounded(source);
            if select_quantiles {
                reduce_huge_unweighted_quantiles(
                    source,
                    &tasks,
                    &band_indices,
                    &tile_options,
                    TILE_BYTES,
                    cache.limit(),
                    threads,
                    cancel,
                )?
            } else {
                source.reduce_native_tiles(
                    &tasks,
                    &band_indices,
                    options.weight_band,
                    &tile_options,
                    TILE_BYTES,
                    cache.limit(),
                    threads,
                    cancel,
                )?
            }
        };
        if let Some(reduction) = native_reduction {
            let io_ms = open_ms + exec_start.elapsed().as_secs_f64() * 1000.;
            source.verify_immutable()?;
            let source_access_after = source.diagnostics();
            let network_delta = |key: &str| {
                source_access_after["remote"][key]
                    .as_u64()
                    .unwrap_or(0)
                    .saturating_sub(source_access_before["remote"][key].as_u64().unwrap_or(0))
            };
            let bands = reduction
                .accumulators
                .into_iter()
                .zip(&band_indices)
                .map(|(accumulator, &bi)| {
                    let unit = source.metadata().bands[bi].unit.clone();
                    accumulator.finish_cancellable(
                        bi,
                        plan.selected,
                        plan.polygon_area,
                        plan.intersecting,
                        unit,
                        &tile_options,
                        cancel,
                    )
                })
                .collect::<Result<Vec<_>>>()?;
            return Ok(json!({
                "bands": bands,
                "grid": source.metadata().grid,
                "source_id": source.metadata().source_id,
                "mode": "native_grid_planar",
                "precision": "f64_compensated",
                "strategy": "scanline_streamed_native",
                "plan": plan.diagnostics(),
                "plan_reused": false,
                "streaming": {
                    "tile_size": tile_w.max(tile_h),
                    "native_tile_grid": [tile_w, tile_h],
                    "threads": threads,
                    "source_window_policy": Value::Null,
                    "source_window_planner_reservation_bytes": 0,
                    "tiles_selected": tile_count,
                    "tiles_read": reduction.tiles_read,
                    "decoded_value_bytes": reduction.decoded_bytes,
                    "read_bands": read_bands,
                    "cache_hits": reduction.cache_hits,
                    "cache_misses": reduction.cache_misses,
                    "cache_resident_bytes": cache.bytes(),
                    "cache_budget_bytes": cache.limit(),
                    "cache_entries": cache.len(),
                    "cache_hit_payload_bytes": 0,
                    "cache_admitted_payload_bytes": 0,
                    "cache_evictions": 0,
                    "cache_evicted_accounted_bytes": 0,
                    "cache_admission_rejections": 0,
                    "raster_io_calls": reduction.raster_io_calls,
                    "network_requests": network_delta("requests"),
                    "network_bytes": network_delta("received_bytes"),
                    "network_get_requests": network_delta("get_requests"),
                    "network_head_requests": network_delta("head_requests"),
                    "physical_read_bytes": Value::Null,
                    "decompression_ms": Value::Null,
                    "max_tile_resident_bytes": reduction.max_tile_resident_bytes,
                    "tile_allocation_budget": TILE_BYTES,
                    "reducer_bound_bytes": reducer_bytes,
                    "partition_accounted_bytes": partition_bytes,
                    "partition_budget": PLAN_BYTES,
                },
                "timing_ms": {
                    "validation": plan.validation_ms,
                    "compilation": plan.compilation_ms,
                    "partition": partition_ms,
                    "source_open": open_ms,
                    "source_identity": identity_ms,
                    "cache": 0.0,
                    "read_decode": reduction.read_decode_ms,
                    "normalization": 0.0,
                    "io": io_ms,
                    "aggregation": reduction.aggregation_ms,
                    "total": start.elapsed().as_secs_f64() * 1000. + open_ms,
                }
            }));
        }
    }
    // Query geometry is already exact and compiled. Base occupied tiles expose
    // real window diversity without estimating coverage from polygon bboxes.
    // Reserve both sets/vector/policy scratch before allocation; if this optional
    // planning state does not fit, preserve the established fixed-edge path.
    let planner_reservation = MAX_TILES * 320 + 4096;
    let layout_candidate = read_bands.iter().any(|&i| {
        let (w, h) = source.metadata().bands[i].block_size;
        w == h && w.is_power_of_two() && w > TILE
    });
    let source_window_policy = if read_bands.len() <= 20
        && layout_candidate
        && plan
            .bytes()
            .saturating_mul(2)
            .saturating_add(planner_reservation)
            <= PLAN_BYTES
    {
        let mut occupied = std::collections::BTreeSet::new();
        for span in &plan.spans {
            check_cancel(cancel)?;
            for tx in span.start / TILE..(span.end - 1) / TILE + 1 {
                ensure!(
                    occupied.len() < MAX_TILES || occupied.contains(&(span.row / TILE, tx)),
                    "streamed tile-count budget exceeded"
                );
                occupied.insert((span.row / TILE, tx));
            }
        }
        for (n, cell) in plan.cells.iter().enumerate() {
            if n % 4096 == 0 {
                check_cancel(cancel)?;
            }
            let key = (cell.row / TILE, cell.col / TILE);
            ensure!(
                occupied.len() < MAX_TILES || occupied.contains(&key),
                "streamed tile-count budget exceeded"
            );
            occupied.insert(key);
        }
        let tiles = occupied.iter().copied().collect::<Vec<_>>();
        Some(crate::source::select_window_edge(
            source,
            TILE,
            &read_bands,
            &tiles,
            TILE_BYTES,
        )?)
    } else {
        None
    };
    let tile_edge = source_window_policy
        .as_ref()
        .map_or(TILE, |p| p.selected_edge);
    let mut selections: BTreeMap<(usize, usize), Selection> = BTreeMap::new();
    let mut partition_bytes = plan
        .bytes()
        .checked_mul(2)
        .and_then(|bytes| bytes.checked_add(4096 + 256))
        .context("streamed plan size overflow")?;
    ensure!(
        partition_bytes <= PLAN_BYTES,
        "streamed plan memory budget exceeded"
    );
    for span in &plan.spans {
        check_cancel(cancel)?;
        let mut col = span.start;
        while col < span.end {
            let key = (span.row / tile_edge, col / tile_edge);
            if !selections.contains_key(&key) {
                ensure!(
                    selections.len() < MAX_TILES,
                    "streamed tile-count budget exceeded"
                );
                partition_bytes += 256;
            }
            partition_bytes = partition_bytes
                .checked_add(std::mem::size_of::<Span>() * 2)
                .context("streamed plan size overflow")?;
            ensure!(
                partition_bytes <= PLAN_BYTES,
                "streamed plan memory budget exceeded"
            );
            let selected = selections.entry(key).or_default();
            let end = span.end.min((key.1 + 1) * tile_edge);
            selected.spans.push(Span {
                row: span.row % tile_edge,
                start: col % tile_edge,
                end: end - key.1 * tile_edge,
            });
            selected.selected.add((end - col) as f64);
            selected.intersecting += end - col;
            col = end;
        }
    }
    for (n, cell) in plan.cells.iter().enumerate() {
        if n % 4096 == 0 {
            check_cancel(cancel)?;
        }
        let key = (cell.row / tile_edge, cell.col / tile_edge);
        if !selections.contains_key(&key) {
            ensure!(
                selections.len() < MAX_TILES,
                "streamed tile-count budget exceeded"
            );
            partition_bytes += 256;
        }
        partition_bytes = partition_bytes
            .checked_add(std::mem::size_of::<Cell>() * 2)
            .context("streamed plan size overflow")?;
        ensure!(
            partition_bytes <= PLAN_BYTES,
            "streamed plan memory budget exceeded"
        );
        let selected = selections.entry(key).or_default();
        selected.cells.push(Cell {
            row: cell.row % tile_edge,
            col: cell.col % tile_edge,
            fraction: cell.fraction,
        });
        selected.selected.add(cell.fraction);
        selected.intersecting += 1;
    }
    let partition_ms = partition_start.elapsed().as_secs_f64() * 1000.;
    let tile_count = selections.len();
    let reducer_bytes = Acc::retained_bytes(&tile_options)?
        .checked_mul(band_indices.len() * 2)
        .and_then(|n| n.checked_add(Acc::transient_bytes(&tile_options)))
        .context("streamed reducer memory overflow")?;
    ensure!(
        partition_bytes
            .saturating_add(reducer_bytes)
            .saturating_add(TILE_BYTES)
            .saturating_add(cache.limit())
            <= crate::model::MAX_BYTES,
        "streamed reducer memory budget exceeded"
    );
    let recipe = Recipe::new(&tile_options);
    let mut accumulators: Vec<_> = band_indices.iter().map(|_| Acc::new(&recipe)).collect();
    let mut io_ms = open_ms;
    let mut aggregation_ms = 0.;
    let mut decoded_bytes: u64 = 0;
    let mut max_tile_resident_bytes = 0;
    let mut cache_hits = 0;
    let mut cache_misses = 0;
    let mut cache_ms = 0.;
    let mut read_decode_ms = 0.;
    let mut normalization_ms = 0.;
    let mut raster_io_calls = 0;
    let cache_identity = crate::tile_cache::source_key(source)?;
    let cache_before = cache.stats();
    let adaptive_groups = options.weight_band.is_none();
    let mut selection_list: Vec<_> = selections.into_iter().collect();
    for chunk in selection_list.chunks_mut(16) {
        if chunk.len() >= 2 {
            let prep_bands = if !adaptive_groups {
                &read_bands[..]
            } else {
                &band_indices[..]
            };
            let uncached: Vec<[usize; 4]> = chunk
                .iter()
                .filter_map(|((ty, tx), _)| {
                    let (x, y) = (tx * tile_edge, ty * tile_edge);
                    let width = tile_edge.min(source.metadata().grid.width - x);
                    let height = tile_edge.min(source.metadata().grid.height - y);
                    let key = crate::tile_cache::window_key(
                        &cache_identity,
                        [x, y, width, height],
                        prep_bands,
                    );
                    (!cache.contains(&key)).then_some([x, y, width, height])
                })
                .collect();
            if uncached.len() >= 2 {
                let prep_start = Instant::now();
                source.prepare_windows(&uncached, prep_bands, TILE_BYTES, cancel)?;
                io_ms += prep_start.elapsed().as_secs_f64() * 1000.;
            }
        }
        for ((ty, tx), selection) in chunk.iter_mut() {
            let (ty, tx) = (*ty, *tx);
            check_cancel(cancel)?;
            let (x, y) = (tx * tile_edge, ty * tile_edge);
            let width = tile_edge.min(source.metadata().grid.width - x);
            let height = tile_edge.min(source.metadata().grid.height - y);
            let mut tile_plan = None;
            let mut group_start = 0;
            let read_band_limit = source.max_read_bands();
            ensure!(
                (20..=64).contains(&read_band_limit),
                "invalid source read band capability"
            );
            while group_start < band_indices.len() {
                let mut group_end = (group_start + read_band_limit).min(band_indices.len());
                if adaptive_groups {
                    // The source capability bounds physical read width, while actual
                    // decoder buffers can require a smaller group. Keep geometry and each
                    // band's numerical order; change only the admitted read width.
                    // A one-band physical floor above the budget still rejects.
                    while source.read_buffer_bound(
                        width,
                        height,
                        &band_indices[group_start..group_end],
                    )? > TILE_BYTES
                    {
                        ensure!(
                            group_end > group_start + 1,
                            "source read exceeds streaming memory budget even for one band"
                        );
                        group_end -= 1;
                    }
                }
                let output_group = &band_indices[group_start..group_end];
                let grouped_read;
                let read_bands = if !adaptive_groups {
                    &read_bands
                } else {
                    grouped_read = output_group.to_vec();
                    &grouped_read
                };
                let mut group_options = tile_options.clone();
                group_options.bands = (0..output_group.len()).collect();
                let io_start = Instant::now();
                let key = crate::tile_cache::window_key(
                    &cache_identity,
                    [x, y, width, height],
                    &read_bands,
                );
                let cached = cache.get(&key);
                cache_ms += io_start.elapsed().as_secs_f64() * 1000.;
                let raster = if let Some(raster) = cached {
                    source.verify_window([x, y, width, height], read_bands, cancel)?;
                    cache_hits += 1;
                    raster
                } else {
                    cache_misses += 1;
                    if !adaptive_groups {
                        ensure!(
                            source.read_buffer_bound(width, height, &read_bands)? <= TILE_BYTES,
                            "source read exceeds streaming memory budget"
                        );
                    }
                    let (raster, metrics) = source.read_selected_window_cancellable(
                        x,
                        y,
                        width,
                        height,
                        &read_bands,
                        TILE_BYTES,
                        cancel,
                    )?;
                    crate::source::validate_window(
                        source.metadata(),
                        &raster,
                        [x, y, width, height],
                        &read_bands,
                    )?;
                    read_decode_ms += metrics.read_decode_ms;
                    normalization_ms += metrics.normalization_ms;
                    raster_io_calls += metrics.raster_io_calls;
                    decoded_bytes +=
                        (raster.grid.width * raster.grid.height * raster.bands.len() * 8) as u64;
                    let raster = Arc::new(raster);
                    let cache_started = Instant::now();
                    cache.insert(key, Arc::clone(&raster));
                    cache_ms += cache_started.elapsed().as_secs_f64() * 1000.;
                    raster
                };
                io_ms += io_start.elapsed().as_secs_f64() * 1000.;
                check_cancel(cancel)?;
                max_tile_resident_bytes = max_tile_resident_bytes.max(raster.bytes());
                let tile_plan = tile_plan.get_or_insert_with(|| Plan {
                    grid_id: raster.grid.identity(),
                    grid: raster.grid.clone(),
                    identity: format!("{}:tile:{ty}:{tx}", plan.identity),
                    spans: std::mem::take(&mut selection.spans),
                    cells: std::mem::take(&mut selection.cells),
                    selected: selection.selected.value(),
                    polygon_area: selection.selected.value(),
                    intersecting: selection.intersecting,
                    strategy: "scanline_streamed".to_string(),
                    validation_ms: 0.,
                    compilation_ms: 0.,
                });
                let aggregate_start = Instant::now();
                // A wider admitted source read never widens the resident reducer
                // contract. Each reducer sees at most20 references in the same
                // raster; no values or masks are cloned between these groups.
                for first in (0..output_group.len()).step_by(20) {
                    let end = (first + 20).min(output_group.len());
                    group_options.bands = (first..end).collect();
                    let results = aggregate::measure_states(
                        &raster,
                        &tile_plan,
                        &group_options,
                        None,
                        cancel,
                    )?;
                    for (accumulator, result) in accumulators
                        [group_start + first..group_start + end]
                        .iter_mut()
                        .zip(results)
                    {
                        accumulator.merge_acc(result)?;
                    }
                }
                aggregation_ms += aggregate_start.elapsed().as_secs_f64() * 1000.;
                group_start = group_end;
            }
        }
    }
    source.verify_immutable()?;
    let cache_after = cache.stats();
    let source_access_after = source.diagnostics();
    let network_delta = |key: &str| {
        source_access_after["remote"][key]
            .as_u64()
            .unwrap_or(0)
            .saturating_sub(source_access_before["remote"][key].as_u64().unwrap_or(0))
    };
    let bands = accumulators
        .into_iter()
        .zip(&band_indices)
        .map(|(accumulator, &bi)| {
            let unit = source.metadata().bands[bi].unit.clone();
            accumulator.finish_cancellable(
                bi,
                plan.selected,
                plan.polygon_area,
                plan.intersecting,
                unit,
                &tile_options,
                cancel,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"bands":bands,"grid":source.metadata().grid,"source_id":source.metadata().source_id,
        "mode":"native_grid_planar","precision":"f64_compensated","strategy":"scanline_streamed",
        "plan":plan.diagnostics(),"plan_reused":false,
        "streaming":{"tile_size":tile_edge,"source_window_policy":source_window_policy,"source_window_planner_reservation_bytes":if source_window_policy.is_some() {planner_reservation} else {0},"tiles_selected":tile_count,"tiles_read":cache_misses,"decoded_value_bytes":decoded_bytes,
            "read_bands":read_bands,"cache_hits":cache_hits,"cache_misses":cache_misses,
            "cache_resident_bytes":cache.bytes(),"cache_budget_bytes":cache.limit(),"cache_entries":cache.len(),
            "cache_hit_payload_bytes":cache_after.hit_payload_bytes-cache_before.hit_payload_bytes,
            "cache_admitted_payload_bytes":cache_after.admitted_payload_bytes-cache_before.admitted_payload_bytes,
            "cache_evictions":cache_after.evictions-cache_before.evictions,
            "cache_evicted_accounted_bytes":cache_after.evicted_accounted_bytes-cache_before.evicted_accounted_bytes,
            "cache_admission_rejections":cache_after.admission_rejections-cache_before.admission_rejections,
            "raster_io_calls":raster_io_calls,"network_requests":network_delta("requests"),
            "network_bytes":network_delta("received_bytes"),"network_get_requests":network_delta("get_requests"),
            "network_head_requests":network_delta("head_requests"),
            "physical_read_bytes":Value::Null,"decompression_ms":Value::Null,
            "max_tile_resident_bytes":max_tile_resident_bytes,"tile_allocation_budget":TILE_BYTES,
            "reducer_bound_bytes":reducer_bytes,"partition_accounted_bytes":partition_bytes,"partition_budget":PLAN_BYTES},
        "timing_ms":{"validation":plan.validation_ms,"compilation":plan.compilation_ms,"partition":partition_ms,
            "source_open":open_ms,"source_identity":identity_ms,"cache":cache_ms,"read_decode":read_decode_ms,
            "normalization":normalization_ms,"io":io_ms,"aggregation":aggregation_ms,"total":start.elapsed().as_secs_f64()*1000.+open_ms}}),
    )
}

/// Exact unweighted quantiles for zones too large to keep every pixel value in memory.
///
/// All other statistics come from one ordinary multi-core pass. The quantiles come from
/// [`quantile_select`](crate::quantile_select), which reads undecided tiles again instead of
/// storing their pixels.
#[allow(clippy::too_many_arguments)]
fn reduce_huge_unweighted_quantiles(
    source: &dyn WindowSource,
    tasks: &[crate::source::NativeTileTask],
    band_indices: &[usize],
    tile_options: &Options,
    max_bytes: usize,
    cache_limit: usize,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Option<crate::source::NativeTileReduction>> {
    use crate::quantile_select::{self, Selection, Share};
    let other_options = tile_options.without_unweighted_quantiles();
    let Some(mut reduction) = source.reduce_native_tiles(
        tasks,
        band_indices,
        None,
        &other_options,
        max_bytes,
        cache_limit,
        threads,
        cancel,
    )?
    else {
        return Ok(None);
    };

    let started = Instant::now();
    let probabilities = tile_options.target_unweighted_probabilities();
    let recipe = Recipe::new(tile_options);
    let share = Share::new(source, probabilities.len(), band_indices.len());
    let scan = crate::source::Scan::bounded(source);
    let mut read_ms = 0.0;
    for (accumulators, bands) in reduction
        .accumulators
        .chunks_mut(share.bands)
        .zip(band_indices.chunks(share.bands))
    {
        let mut selections: Vec<Selection> = bands
            .iter()
            .map(|_| Selection::survey(&probabilities, tasks.len(), share))
            .collect();
        let reads = quantile_select::run(&scan, tasks, bands, &mut selections, max_bytes, cancel)?;
        reduction.raster_io_calls += reads.metrics.raster_io_calls;
        read_ms += reads.metrics.read_decode_ms;
        for (acc, selection) in accumulators.iter_mut().zip(selections) {
            selection.finish(acc.add_unweighted_quantiles(&recipe))?;
        }
    }
    reduction.read_decode_ms += read_ms;
    reduction.aggregation_ms += started.elapsed().as_secs_f64() * 1000.0 - read_ms;
    Ok(Some(reduction))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::NativeTileTask;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_download_can_cover_more_or_fewer_tiles_than_a_reducer_group() -> Result<()> {
        let waves = TileWaves {
            tiles: 13,
            per_wave: 3,
            bytes: 0,
        };
        let held = Arc::new(());
        for workers in [1, 4] {
            let mut merged = Vec::new();
            waves.run_prepared(
                1,
                workers,
                &AtomicBool::new(false),
                |pending| {
                    assert_eq!(Arc::strong_count(&held), 1);
                    Ok((pending.len().min(6), Arc::clone(&held)))
                },
                |job| {
                    assert_eq!(Arc::strong_count(&held), 2);
                    Ok(job)
                },
                |job| {
                    merged.push(job);
                    Ok(())
                },
            )?;
            assert_eq!(merged, (0..13).collect::<Vec<_>>());
            assert_eq!(Arc::strong_count(&held), 1);
        }
        Ok(())
    }

    #[test]
    fn tile_results_are_merged_before_the_next_group_starts() -> Result<()> {
        let options = Options {
            statistics: Some(vec!["histogram".into()]),
            histogram_edges: Some((0..=256).map(f64::from).collect()),
            ..Options::default()
        };
        let tasks: Vec<_> = (0..13)
            .map(|x| NativeTileTask {
                x,
                y: 0,
                tile_x: x,
                tile_y: 0,
                width: 1,
                height: 1,
                spans: vec![Span {
                    row: 0,
                    start: 0,
                    end: 1,
                }],
                cells: vec![],
            })
            .collect();
        let bands = 4;
        let bytes = Acc::retained_bytes(&options)? * bands;
        let waves = TileWaves::new(&tasks, bands, &options, bytes * 3)?;
        assert_eq!(waves.bytes, bytes * 3);
        for n in [1, bands] {
            let live = AtomicUsize::new(0);
            let mut merged = Vec::new();
            waves.run(
                n,
                4,
                &AtomicBool::new(false),
                |job| {
                    assert!(live.fetch_add(1, Ordering::SeqCst) < 3 * n);
                    Ok(job)
                },
                |job| {
                    live.fetch_sub(1, Ordering::SeqCst);
                    merged.push(job);
                    Ok(())
                },
            )?;
            assert_eq!(merged, (0..tasks.len() * n).collect::<Vec<_>>());
            assert_eq!(live.into_inner(), 0);
        }
        // One result still has to fit, even with a smaller staging target.
        let one = TileWaves::new(&tasks, bands, &options, 1)?;
        assert_eq!(one.bytes, bytes);
        assert_eq!(one.ranges(bands).count(), tasks.len());
        Ok(())
    }
}
