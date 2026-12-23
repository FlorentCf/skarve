//! Bounded local-file execution: compile once, partition coverage, decode one tile at a time.
use crate::{
    aggregate::{self, Acc, Options},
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
    let plan = coverage::compile_with_budget(
        &source.metadata().grid,
        geometry,
        crs,
        "scanline",
        cancel,
        PLAN_BYTES,
    )?;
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
        let threads = crate::parallel::effective_threads(None);
        let exec_start = Instant::now();
        let use_huge_radix_quantiles = tile_options.quantile_max_samples.is_none()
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
        let native_reduction = if use_huge_radix_quantiles {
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
    let mut accumulators: Vec<_> = band_indices
        .iter()
        .map(|_| {
            Acc::new(
                options
                    .histogram_edges
                    .as_ref()
                    .map_or(0, |edges| edges.len() - 1),
                &tile_options,
            )
        })
        .collect();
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

#[inline]
fn f64_to_sortable_u64(v: f64) -> u64 {
    let b = if v == 0.0 { 0u64 } else { v.to_bits() };
    if (b >> 63) != 0 { !b } else { b ^ (1u64 << 63) }
}

#[inline]
fn sortable_u64_to_f64(u: u64) -> f64 {
    let b = if (u >> 63) != 0 { u ^ (1u64 << 63) } else { !u };
    f64::from_bits(b)
}

#[derive(Clone, Copy, Default)]
struct TileSpanBound {
    min_u: u64,
    max_u: u64,
    count: u64,
}

fn merge_u64_intervals(mut intervals: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable_by_key(|&(a, b)| (a, b));
    let mut merged = Vec::with_capacity(intervals.len());
    let (mut cur_a, mut cur_b) = intervals[0];
    for &(a, b) in &intervals[1..] {
        if a <= cur_b.saturating_add(1) {
            cur_b = cur_b.max(b);
        } else {
            merged.push((cur_a, cur_b));
            cur_a = a;
            cur_b = b;
        }
    }
    merged.push((cur_a, cur_b));
    merged
}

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
    // Strip unweighted `median` and `quantiles` for multi-core SIMD Pass 1 over all other stats.
    let mut pass1_stats: Vec<String> = tile_options
        .statistics
        .clone()
        .unwrap_or_default()
        .into_iter()
        .filter(|s| s != "median" && s != "quantiles")
        .collect();
    if pass1_stats.is_empty() {
        pass1_stats.push("count".to_string());
    }
    let pass1_options = Options {
        statistics: Some(pass1_stats),
        category_values: tile_options.category_values.clone(),
        quantiles: None,
        quantile_max_samples: None,
        bands: tile_options.bands.clone(),
        histogram_edges: tile_options.histogram_edges.clone(),
        weight_band: None,
    };
    let Some(mut reduction) = source.reduce_native_tiles(
        tasks,
        band_indices,
        None,
        &pass1_options,
        max_bytes,
        cache_limit,
        threads,
        cancel,
    )?
    else {
        return Ok(None);
    };

    let mut probs = Vec::new();
    if tile_options.wants_new("median") {
        probs.push(0.5f64);
    }
    if let Some(qs) = &tile_options.quantiles {
        for &p in qs {
            probs.push(p);
        }
    }
    probs.sort_by(|a, b| a.total_cmp(b));
    probs.dedup_by(|a, b| a.to_bits() == b.to_bits());

    let nb = band_indices.len();
    let nt = tasks.len();
    let mut tile_bounds = vec![vec![TileSpanBound::default(); nt]; nb];
    let mut boundary_cells: Vec<Vec<(u64, f64, f64)>> = vec![Vec::new(); nb];

    let t_io0 = Instant::now();
    for (ti, task) in tasks.iter().enumerate() {
        check_cancel(cancel)?;
        let Some(metrics) = source.visit_native_tile(
            task.tile_y,
            task.tile_x,
            band_indices,
            max_bytes,
            cancel,
            &mut |views| {
                for (bp, view) in views.iter().enumerate() {
                    for cell in &task.cells {
                        if cell.fraction > 0.0 {
                            let (v, valid) = view.sample_normalized(cell.row, cell.col);
                            if valid {
                                let cv = if v == 0.0 { 0.0 } else { v };
                                boundary_cells[bp].push((
                                    f64_to_sortable_u64(cv),
                                    cv,
                                    cell.fraction,
                                ));
                            }
                        }
                    }
                    let mut min_v = f64::INFINITY;
                    let mut max_v = f64::NEG_INFINITY;
                    let mut cnt = 0u64;
                    for s in &task.spans {
                        for col in s.start..s.end {
                            let (v, valid) = view.sample_normalized(s.row, col);
                            if valid {
                                let cv = if v == 0.0 { 0.0 } else { v };
                                min_v = min_v.min(cv);
                                max_v = max_v.max(cv);
                                cnt += 1;
                            }
                        }
                    }
                    if cnt > 0 {
                        tile_bounds[bp][ti] = TileSpanBound {
                            min_u: f64_to_sortable_u64(min_v),
                            max_u: f64_to_sortable_u64(max_v),
                            count: cnt,
                        };
                    }
                }
                Ok(())
            },
        )?
        else {
            return Ok(None);
        };
        reduction.raster_io_calls += metrics.raster_io_calls;
    }
    reduction.read_decode_ms += t_io0.elapsed().as_secs_f64() * 1000.0;

    let t_agg0 = Instant::now();
    // Compute certified `[u_lo(p), u_hi(p)]` brackets per band.
    let mut band_brackets: Vec<Vec<(u64, u64)>> = vec![Vec::new(); nb];
    let mut band_targets: Vec<Vec<(f64, f64)>> = vec![Vec::new(); nb];
    let mut band_active: Vec<bool> = vec![false; nb];

    for bp in 0..nb {
        let mut c_int = 0u64;
        let mut global_min_u = u64::MAX;
        let mut global_max_u = 0u64;
        for tb in &tile_bounds[bp] {
            if tb.count > 0 {
                c_int += tb.count;
                global_min_u = global_min_u.min(tb.min_u);
                global_max_u = global_max_u.max(tb.max_u);
            }
        }
        let mut b_sum = Sum::default();
        for &(u, _, f) in &boundary_cells[bp] {
            b_sum.add(f);
            global_min_u = global_min_u.min(u);
            global_max_u = global_max_u.max(u);
        }
        if c_int == 0 && boundary_cells[bp].is_empty() {
            continue;
        }
        band_active[bp] = true;
        let b_val = b_sum.value().max(0.0);
        let b_err = (boundary_cells[bp].len() as f64 + 4.0) * f64::EPSILON * b_val.max(1.0);
        let w_lo = (b_val - b_err).max(0.0) + c_int as f64;
        let w_hi = (b_val + b_err) + c_int as f64;

        // Upper-mass events `(min_u, mass_hi)` for lower quantile bracket `u_lo(p)`.
        let mut ev_min: Vec<(u64, f64)> = Vec::with_capacity(nt + boundary_cells[bp].len());
        // Lower-mass events `(max_u, mass_lo)` for upper quantile bracket `u_hi(p)`.
        let mut ev_max: Vec<(u64, f64)> = Vec::with_capacity(nt + boundary_cells[bp].len());
        for tb in &tile_bounds[bp] {
            if tb.count > 0 {
                ev_min.push((tb.min_u, tb.count as f64));
                ev_max.push((tb.max_u, tb.count as f64));
            }
        }
        for &(u, _, f) in &boundary_cells[bp] {
            ev_min.push((u, f * (1.0 + 2.0 * f64::EPSILON)));
            ev_max.push((u, (f * (1.0 - 2.0 * f64::EPSILON)).max(0.0)));
        }
        ev_min.sort_unstable_by_key(|e| e.0);
        ev_max.sort_unstable_by_key(|e| e.0);

        let mut raw_intervals = Vec::with_capacity(probs.len());
        let mut targets = Vec::with_capacity(probs.len());
        for &p in &probs {
            if p <= 0.0 {
                raw_intervals.push((global_min_u, global_min_u));
                targets.push((0.0, 0.0));
                continue;
            }
            if p >= 1.0 {
                raw_intervals.push((global_max_u, global_max_u));
                targets.push((w_lo, w_hi));
                continue;
            }
            let t_lo = (p * w_lo * (1.0 - 8.0 * f64::EPSILON)).max(0.0);
            let t_hi = p * w_hi * (1.0 + 8.0 * f64::EPSILON);
            targets.push((t_lo, t_hi));

            let mut acc_hi = 0.0f64;
            let mut u_lo = global_min_u;
            for &(u, m) in &ev_min {
                acc_hi = (acc_hi + m) * (1.0 + f64::EPSILON);
                if acc_hi >= t_lo {
                    u_lo = u;
                    break;
                }
            }
            let mut acc_lo = 0.0f64;
            let mut u_hi = global_max_u;
            for &(u, m) in &ev_max {
                acc_lo = (acc_lo + m) * (1.0 - f64::EPSILON);
                if acc_lo > t_hi {
                    u_hi = u;
                    break;
                }
            }
            if u_lo > u_hi {
                std::mem::swap(&mut u_lo, &mut u_hi);
            }
            raw_intervals.push((u_lo, u_hi));
        }
        band_brackets[bp] = merge_u64_intervals(raw_intervals);
        band_targets[bp] = targets;
    }

    // Optional 16-bit IEEE-754 order-preserving radix narrowing if straddling interior pixels > 4M.
    for shift in [48u32, 32, 16] {
        let mut need_radix_band = vec![false; nb];
        let mut any_radix = false;
        for bp in 0..nb {
            if !band_active[bp] {
                continue;
            }
            let mut straddling_px = 0u64;
            for tb in &tile_bounds[bp] {
                if tb.count > 0
                    && band_brackets[bp]
                        .iter()
                        .any(|&(l, r)| tb.min_u <= r && tb.max_u >= l)
                {
                    straddling_px += tb.count;
                }
            }
            if straddling_px > 4_000_000
                && band_brackets[bp]
                    .iter()
                    .any(|&(l, r)| (l >> shift) != (r >> shift))
            {
                need_radix_band[bp] = true;
                any_radix = true;
            }
        }
        if !any_radix {
            break;
        }
        // For each band needing radix refinement at `shift`, histogram top-(64-shift) or 16-bit slice
        // when `(l >> (shift + 16)) == (r >> (shift + 16))` (always true from top-down 48 -> 32 -> 16!).
        for bp in 0..nb {
            if !need_radix_band[bp] {
                continue;
            }
            let old_brackets = band_brackets[bp].clone();
            let mut hist_per_bracket = vec![vec![0u64; 65_536]; old_brackets.len()];
            let mut below_per_bracket = vec![0u64; old_brackets.len()];

            for (ti, task) in tasks.iter().enumerate() {
                let tb = tile_bounds[bp][ti];
                if tb.count == 0 {
                    continue;
                }
                let overlaps = old_brackets
                    .iter()
                    .any(|&(l, r)| tb.min_u <= r && tb.max_u >= l);
                if !overlaps {
                    for (bi_idx, &(l, _)) in old_brackets.iter().enumerate() {
                        let base = if shift == 48 {
                            0
                        } else {
                            l & !((1u64 << (shift + 16)) - 1)
                        };
                        if tb.max_u < base {
                            below_per_bracket[bi_idx] += tb.count;
                        } else if tb.max_u < l
                            && (shift == 48 || (tb.min_u >> (shift + 16)) == (l >> (shift + 16)))
                            && (tb.min_u >> shift) == (tb.max_u >> shift)
                        {
                            let bucket = ((tb.min_u >> shift) & 0xFFFF) as usize;
                            hist_per_bracket[bi_idx][bucket] += tb.count;
                        }
                    }
                    if old_brackets.iter().all(|&(l, _)| {
                        let base = if shift == 48 {
                            0
                        } else {
                            l & !((1u64 << (shift + 16)) - 1)
                        };
                        tb.max_u < base
                            || tb.min_u
                                > (if shift == 48 {
                                    u64::MAX
                                } else {
                                    base | ((1u64 << (shift + 16)) - 1)
                                })
                    }) {
                        continue;
                    }
                }
                check_cancel(cancel)?;
                let single_band = [band_indices[bp]];
                source.visit_native_tile(
                    task.tile_y,
                    task.tile_x,
                    &single_band,
                    max_bytes,
                    cancel,
                    &mut |views| {
                        let view = &views[0];
                        for s in &task.spans {
                            for col in s.start..s.end {
                                let (v, valid) = view.sample_normalized(s.row, col);
                                if valid {
                                    let u = f64_to_sortable_u64(if v == 0.0 { 0.0 } else { v });
                                    for (bi_idx, &(l, _)) in old_brackets.iter().enumerate() {
                                        let prefix_match = shift == 48
                                            || (u >> (shift + 16)) == (l >> (shift + 16));
                                        if prefix_match {
                                            let bucket = ((u >> shift) & 0xFFFF) as usize;
                                            hist_per_bracket[bi_idx][bucket] += 1;
                                        } else if u < l {
                                            below_per_bracket[bi_idx] += 1;
                                        }
                                    }
                                }
                            }
                        }
                        Ok(())
                    },
                )?;
            }

            let mut narrowed = Vec::new();
            for (&p, &(t_lo, t_hi)) in probs.iter().zip(&band_targets[bp]) {
                if p <= 0.0 || p >= 1.0 {
                    // Already exact single-point bracket.
                    for &(l, r) in &old_brackets {
                        if l == r {
                            narrowed.push((l, r));
                        }
                    }
                    continue;
                }
                for (bi_idx, &(l, r)) in old_brackets.iter().enumerate() {
                    let prefix = if shift == 48 {
                        0u64
                    } else {
                        l & !((1u64 << (shift + 16)) - 1)
                    };
                    let mut b_below_hi = 0.0f64;
                    let mut b_below_lo = 0.0f64;
                    let mut b_hist_hi = vec![0.0f64; 65_536];
                    let mut b_hist_lo = vec![0.0f64; 65_536];
                    for &(u, _, f) in &boundary_cells[bp] {
                        let f_hi = f * (1.0 + 2.0 * f64::EPSILON);
                        let f_lo = (f * (1.0 - 2.0 * f64::EPSILON)).max(0.0);
                        if shift == 48 || (u >> (shift + 16)) == (l >> (shift + 16)) {
                            let bk = ((u >> shift) & 0xFFFF) as usize;
                            b_hist_hi[bk] += f_hi;
                            b_hist_lo[bk] += f_lo;
                        } else if u < prefix {
                            b_below_hi += f_hi;
                            b_below_lo += f_lo;
                        }
                    }
                    let mut cum_hi = below_per_bracket[bi_idx] as f64 + b_below_hi;
                    let mut cum_lo = below_per_bracket[bi_idx] as f64 + b_below_lo;
                    let mut bk_lo = ((l >> shift) & 0xFFFF) as usize;
                    let mut bk_hi = ((r >> shift) & 0xFFFF) as usize;
                    let mut found_lo = false;
                    let mut found_hi = false;
                    for bk in 0..65_536 {
                        cum_hi = (cum_hi + hist_per_bracket[bi_idx][bk] as f64 + b_hist_hi[bk])
                            * (1.0 + f64::EPSILON);
                        if !found_lo && cum_hi >= t_lo {
                            bk_lo = bk;
                            found_lo = true;
                        }
                        cum_lo = (cum_lo + hist_per_bracket[bi_idx][bk] as f64 + b_hist_lo[bk])
                            * (1.0 - f64::EPSILON);
                        if !found_hi && cum_lo > t_hi {
                            bk_hi = bk;
                            found_hi = true;
                        }
                    }
                    if found_lo {
                        let cand_l = (prefix | ((bk_lo as u64) << shift)).max(l);
                        let cand_r = if found_hi {
                            (prefix | (((bk_hi as u64) << shift) | ((1u64 << shift) - 1))).min(r)
                        } else {
                            r
                        };
                        if cand_l <= cand_r {
                            narrowed.push((cand_l, cand_r));
                        }
                    }
                }
            }
            if !narrowed.is_empty() {
                band_brackets[bp] = merge_u64_intervals(narrowed);
            }
        }
    }

    // Final exact collection over straddling tiles + witness collapse for all pruned tiles/gaps.
    let mut exact_maps: Vec<std::collections::BTreeMap<u64, u64>> =
        vec![std::collections::BTreeMap::new(); nb];
    let mut gap_counts: Vec<Vec<u64>> = band_brackets
        .iter()
        .map(|br| vec![0u64; br.len() + 1])
        .collect();
    let mut gap_reps: Vec<Vec<Option<f64>>> = band_brackets
        .iter()
        .map(|br| vec![None; br.len() + 1])
        .collect();

    let mut need_tile = vec![false; nt];
    for bp in 0..nb {
        if !band_active[bp] {
            continue;
        }
        let br = &band_brackets[bp];
        for (ti, tb) in tile_bounds[bp].iter().enumerate() {
            if tb.count == 0 {
                continue;
            }
            // Check if `[tb.min_u, tb.max_u]` falls strictly inside a single exterior gap!
            let mut single_gap = None;
            for (g, &(l, r)) in br.iter().enumerate() {
                if tb.max_u < l {
                    let prev_ok = g == 0 || tb.min_u > br[g - 1].1;
                    if prev_ok {
                        single_gap = Some(g);
                    }
                    break;
                }
                if g + 1 == br.len() && tb.min_u > r {
                    single_gap = Some(br.len());
                }
            }
            if let Some(g) = single_gap {
                gap_counts[bp][g] += tb.count;
                if gap_reps[bp][g].is_none() {
                    gap_reps[bp][g] = Some(sortable_u64_to_f64(tb.min_u));
                }
            } else if tb.min_u == tb.max_u {
                *exact_maps[bp].entry(tb.min_u).or_insert(0) += tb.count;
            } else {
                need_tile[ti] = true;
            }
        }
    }

    for (ti, task) in tasks.iter().enumerate() {
        if !need_tile[ti] {
            continue;
        }
        check_cancel(cancel)?;
        let Some(metrics) = source.visit_native_tile(
            task.tile_y,
            task.tile_x,
            band_indices,
            max_bytes,
            cancel,
            &mut |views| {
                for (bp, view) in views.iter().enumerate() {
                    if !band_active[bp] {
                        continue;
                    }
                    let tb = tile_bounds[bp][ti];
                    if tb.count == 0 || tb.min_u == tb.max_u {
                        continue;
                    }
                    let br = &band_brackets[bp];
                    let in_single_gap = br.iter().enumerate().any(|(g, &(l, r))| {
                        (tb.max_u < l && (g == 0 || tb.min_u > br[g - 1].1))
                            || (g + 1 == br.len() && tb.min_u > r)
                    });
                    if in_single_gap {
                        continue;
                    }
                    for s in &task.spans {
                        for col in s.start..s.end {
                            let (v, valid) = view.sample_normalized(s.row, col);
                            if valid {
                                let cv = if v == 0.0 { 0.0 } else { v };
                                let u = f64_to_sortable_u64(cv);
                                let mut matched_bracket = false;
                                let mut placed_gap = None;
                                for (g, &(l, r)) in br.iter().enumerate() {
                                    if u < l {
                                        placed_gap = Some(g);
                                        break;
                                    }
                                    if u <= r {
                                        matched_bracket = true;
                                        break;
                                    }
                                }
                                if matched_bracket {
                                    *exact_maps[bp].entry(u).or_insert(0) += 1;
                                } else {
                                    let g = placed_gap.unwrap_or(br.len());
                                    gap_counts[bp][g] += 1;
                                    if gap_reps[bp][g].is_none() {
                                        gap_reps[bp][g] = Some(cv);
                                    }
                                }
                            }
                        }
                    }
                }
                Ok(())
            },
        )?
        else {
            return Ok(None);
        };
        reduction.raster_io_calls += metrics.raster_io_calls;
    }

    // Build quantile-only `Reducers` per band and transplant exact quantile samples into Pass 1 `Acc`.
    let q_only_options = Options {
        statistics: Some(
            tile_options
                .statistics
                .clone()
                .unwrap_or_default()
                .into_iter()
                .filter(|s| s == "median" || s == "quantiles")
                .collect(),
        ),
        category_values: None,
        quantiles: tile_options.quantiles.clone(),
        quantile_max_samples: None,
        bands: vec![0],
        histogram_edges: None,
        weight_band: None,
    };
    let full_merge_key: Arc<str> = Arc::from(tile_options.reducer_identity());
    for bp in 0..nb {
        let mut q_red = crate::reducers::Reducers::new_with_identity(
            &q_only_options,
            Arc::clone(&full_merge_key),
        );
        for &(_, val, frac) in &boundary_cells[bp] {
            q_red.cell(val, frac, None);
        }
        for (&cnt, &rep) in gap_counts[bp].iter().zip(&gap_reps[bp]) {
            if cnt > 0 {
                let rv = rep.expect("nonzero gap has representative value");
                q_red.push_pruned_quantile_mass(rv, cnt)?;
            }
        }
        for (&u, &cnt) in &exact_maps[bp] {
            q_red.push_pruned_quantile_mass(sortable_u64_to_f64(u), cnt)?;
        }
        q_red.check_error()?;

        // Upgrade `reduction.accumulators[bp]`'s options/extensions to include the exact quantiles.
        let acc = &mut reduction.accumulators[bp];
        acc.merge_key = Arc::clone(&full_merge_key);
        if let Some(ext) = &mut acc.extensions {
            ext.options = tile_options.clone();
            ext.samples = q_red.samples;
            ext.explicit_sample_count = q_red.explicit_sample_count;
        } else {
            let mut ext = crate::reducers::Reducers::new_with_identity(
                tile_options,
                Arc::clone(&full_merge_key),
            );
            ext.samples = q_red.samples;
            ext.explicit_sample_count = q_red.explicit_sample_count;
            acc.extensions = Some(ext);
        }
    }
    reduction.aggregation_ms += t_agg0.elapsed().as_secs_f64() * 1000.0;
    Ok(Some(reduction))
}
