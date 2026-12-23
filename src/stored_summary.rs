//! Optional sufficient states owned by a serving source. Storage identity and
//! reads remain the reader's responsibility; native coverage/reducers are shared.
use crate::{
    aggregate::Options,
    model::{Grid, Sum},
    persistent::TileSummary,
};
use anyhow::{Context, Result, ensure};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug)]
pub struct SummaryLayout {
    pub tile_edge: usize,
    /// Leaf-first (columns, rows, first record); parent dimensions use ceil/2.
    pub levels: Vec<(usize, usize, usize)>,
}
impl SummaryLayout {
    pub fn new(grid: &Grid, tile_edge: usize, hierarchical: bool) -> Result<Self> {
        grid.validate()?;
        ensure!(
            [16, 32, 64, 128, 256, 512].contains(&tile_edge),
            "unsupported summary tile edge"
        );
        let (mut nx, mut ny, mut offset) = (
            grid.width.div_ceil(tile_edge),
            grid.height.div_ceil(tile_edge),
            0usize,
        );
        let mut levels = Vec::new();
        loop {
            ensure!(levels.len() < 32, "summary level budget exceeded");
            levels.push((nx, ny, offset));
            offset = nx
                .checked_mul(ny)
                .and_then(|n| offset.checked_add(n))
                .context("summary record count overflow")?;
            if !hierarchical || (nx == 1 && ny == 1) {
                break;
            }
            nx = nx.div_ceil(2);
            ny = ny.div_ceil(2);
        }
        Ok(Self { tile_edge, levels })
    }
    pub fn validate(&self, grid: &Grid) -> Result<()> {
        ensure!(
            !self.levels.is_empty() && self.levels.len() <= 32,
            "invalid summary levels"
        );
        let expected = Self::new(grid, self.tile_edge, self.levels.len() > 1)?;
        ensure!(
            self.levels == expected.levels,
            "summary hierarchy does not match native grid"
        );
        Ok(())
    }
    pub fn records(&self) -> Result<usize> {
        let &(nx, ny, first) = self.levels.last().context("missing summary levels")?;
        nx.checked_mul(ny)
            .and_then(|n| first.checked_add(n))
            .context("summary record count overflow")
    }
    pub fn bounds(&self, grid: &Grid, record: usize) -> Result<[usize; 4]> {
        self.validate(grid)?;
        ensure!(record < self.records()?, "summary record out of bounds");
        let (level, &(nx, _, offset)) = self
            .levels
            .iter()
            .enumerate()
            .rev()
            .find(|(_, (_, _, first))| record >= *first)
            .context("invalid summary record")?;
        let edge = self
            .tile_edge
            .checked_shl(level as u32)
            .context("summary edge overflow")?;
        let local = record - offset;
        let x = (local % nx)
            .checked_mul(edge)
            .context("summary x overflow")?;
        let y = (local / nx)
            .checked_mul(edge)
            .context("summary y overflow")?;
        Ok([
            x,
            y,
            x.saturating_add(edge).min(grid.width),
            y.saturating_add(edge).min(grid.height),
        ])
    }
}

/// Implementations return precisely the requested band order and must validate
/// checksums, immutable generation, state/count bounds and cancellation. A query
/// never follows the original-source provenance to find boundary values.
pub trait StoredSummarySource {
    fn summary_layout(&self) -> &SummaryLayout;
    fn read_summary(
        &self,
        record: usize,
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<Vec<TileSummary>>;
    /// Includes encoded input, decoding scratch and returned states. At most20
    /// bands are requested at once; all allocations are charged before reading.
    fn summary_read_buffer_bound(&self, bands: &[usize]) -> Result<usize>;
    /// Optional bounded remote directory prefetch for already-required interior
    /// summary nodes. Must never fetch unselected raw payloads or skip checksums.
    fn prefetch_summary_nodes(
        &self,
        _nodes: &[usize],
        _bands: &[usize],
        _cancel: &AtomicBool,
    ) -> Result<()> {
        Ok(())
    }
}

/// Shared persistent-state validation. On-disk empty extrema are zero; Acc's
/// internal empty extrema are infinities. Compensated components are retained.
pub fn validated_state(
    parts: [f64; 2],
    valid_count: u64,
    min: f64,
    max: f64,
    cells: usize,
) -> Result<TileSummary> {
    let sum = Sum::from_parts(parts)?;
    let valid_count = usize::try_from(valid_count)?;
    ensure!(
        valid_count <= cells
            && min.is_finite()
            && max.is_finite()
            && (valid_count == 0 || min <= max),
        "invalid persistent summary state"
    );
    ensure!(
        valid_count > 0 || (sum.parts() == [0., 0.] && min == 0. && max == 0.),
        "empty persistent summary must have zero state"
    );
    if valid_count > 0 {
        let mean = sum.value() / valid_count as f64;
        let tolerance = 1e-8 + 1e-10 * mean.abs().max(min.abs()).max(max.abs());
        ensure!(
            mean >= min - tolerance && mean <= max + tolerance,
            "persistent summary sum inconsistent with extrema/count"
        );
    }
    Ok(TileSummary {
        sum,
        valid_count,
        min: if valid_count > 0 { min } else { f64::INFINITY },
        max: if valid_count > 0 {
            max
        } else {
            f64::NEG_INFINITY
        },
    })
}

/// Broader source orchestration, with existing20-band reducer/read validation
/// retained for every group. This does not expand resident Raster limits.
pub(crate) fn selected_bands(options: &Options, band_count: usize) -> Result<Vec<usize>> {
    let bands = options.selected_bands(band_count);
    ensure!(
        !bands.is_empty() && bands.len() <= 64,
        "source output band count must be1..64"
    );
    ensure!(
        bands
            .iter()
            .enumerate()
            .all(|(i, b)| *b < band_count && !bands[..i].contains(b)),
        "source band index out of range or duplicate"
    );
    for group in bands.chunks(20) {
        let mut part = options.clone();
        part.bands = group.to_vec();
        part.validate(band_count)?;
    }
    Ok(bands)
}

const BOUNDARY_READ_BYTES: usize = 64 << 20;
// Fixed two-leaf descriptors and temporary window/cache keys. No output raster
// is retained by the queue. Coverage-vector capacities are charged separately.
const BOUNDARY_QUEUE_METADATA_BYTES: usize = 4096;
struct BoundaryLeaf {
    bounds: [usize; 4],
    spans: Vec<crate::coverage::Span>,
    cells: Vec<crate::coverage::Cell>,
    full_read_bound: usize,
}
impl BoundaryLeaf {
    fn cell_bytes(&self) -> usize {
        self.cells
            .capacity()
            .saturating_mul(std::mem::size_of::<crate::coverage::Cell>())
            .saturating_add(
                self.spans
                    .capacity()
                    .saturating_mul(std::mem::size_of::<crate::coverage::Span>()),
            )
    }
    fn window(&self) -> [usize; 4] {
        [
            self.bounds[0],
            self.bounds[1],
            self.bounds[2] - self.bounds[0],
            self.bounds[3] - self.bounds[1],
        ]
    }
}
#[derive(Default)]
struct BoundaryReadState {
    raw_tiles: usize,
    raw_cells: usize,
    raw_reads: usize,
    decoded: u64,
    read_decode_ms: f64,
    normalization_ms: f64,
}
fn full_boundary_read_bound(
    source: &dyn crate::source::WindowSource,
    bounds: [usize; 4],
    bands: &[usize],
) -> Option<usize> {
    let limit = source.max_read_bands();
    if !(20..=64).contains(&limit) || bands.len() > limit {
        return None;
    }
    // Eligibility is optional. The unchanged eager group path reports errors
    // and shrinks groups exactly as before if the full selection cannot fit.
    source
        .read_buffer_bound(bounds[2] - bounds[0], bounds[3] - bounds[1], bands)
        .ok()
        .filter(|&bound| bound <= BOUNDARY_READ_BYTES)
}
fn boundary_queue_bytes(first: usize, second: usize) -> usize {
    first
        .saturating_add(second)
        .saturating_add(BOUNDARY_QUEUE_METADATA_BYTES)
}
fn boundary_pair_quota_fits(
    state: &BoundaryReadState,
    windows: &[[usize; 4]],
    band_count: usize,
) -> bool {
    let projected = windows.iter().try_fold(state.decoded, |sum, window| {
        (window[2] as u64)
            .checked_mul(window[3] as u64)
            .and_then(|n| n.checked_mul(band_count as u64))
            .and_then(|n| n.checked_mul(8))
            .and_then(|n| sum.checked_add(n))
    });
    state
        .raw_reads
        .checked_add(windows.len())
        .is_some_and(|n| n <= 16384)
        && projected.is_some_and(|n| n <= 2 << 30)
}
#[allow(clippy::too_many_arguments)]
fn consume_boundary(
    source: &dyn crate::source::WindowSource,
    bands: &[usize],
    options: &Options,
    leaf: BoundaryLeaf,
    cache_identity: &str,
    cache: &mut crate::tile_cache::TileCache,
    cancel: &AtomicBool,
    accumulators: &mut [crate::aggregate::Acc],
    selected: &mut Sum,
    intersecting: &mut usize,
    metrics: &mut BoundaryReadState,
) -> Result<()> {
    use crate::{
        coverage::{Cell, Span},
        model::check_cancel,
        typed_reduce::reduce_typed_tile_into,
    };
    use std::sync::Arc;
    const READ_BYTES: usize = BOUNDARY_READ_BYTES;
    check_cancel(cancel)?;
    let meta = source.metadata();
    let BoundaryLeaf {
        bounds,
        spans,
        cells,
        ..
    } = leaf;
    let (width, height) = (bounds[2] - bounds[0], bounds[3] - bounds[1]);
    let mut leaf_cells = cells.len();
    for span in &spans {
        let len = span.end - span.start;
        selected.add(len as f64);
        *intersecting += len;
        leaf_cells += len;
    }
    for cell in &cells {
        selected.add(cell.fraction);
        *intersecting += 1;
    }
    metrics.raw_cells += leaf_cells;
    metrics.raw_tiles += 1;
    let read_band_limit = source.max_read_bands();
    ensure!(
        (20..=64).contains(&read_band_limit),
        "invalid source read band capability"
    );
    let native_grid = source.native_tile_grid().filter(|&(tw, th)| {
        tw > 0
            && th > 0
            && bounds[0] % tw == 0
            && bounds[1] % th == 0
            && width <= tw
            && height <= th
    });
    let mut local_geometry: Option<(Vec<Span>, Vec<Cell>)> = None;
    let mut group_start = 0;
    while group_start < bands.len() {
        let mut group_end = (group_start + read_band_limit).min(bands.len());
        while source.read_buffer_bound(width, height, &bands[group_start..group_end])? > READ_BYTES
        {
            ensure!(
                group_end > group_start + 1,
                "source summary boundary read exceeds query budget"
            );
            group_end -= 1;
        }
        let group = &bands[group_start..group_end];
        let key = crate::tile_cache::window_key(
            cache_identity,
            [bounds[0], bounds[1], width, height],
            group,
        );
        let cached = cache.get(&key);
        if cached.is_none()
            && let Some((tw, th)) = native_grid
        {
            let next_decoded = metrics
                .decoded
                .checked_add((width * height * group.len() * 8) as u64)
                .context("source summary decoded byte overflow")?;
            ensure!(
                next_decoded <= 2 << 30 && metrics.raw_reads < 16384,
                "source summary read budget exceeded"
            );
            let (local_spans, local_cells) = local_geometry.get_or_insert_with(|| {
                let ls = spans
                    .iter()
                    .map(|s| Span {
                        row: s.row - bounds[1],
                        start: s.start - bounds[0],
                        end: s.end - bounds[0],
                    })
                    .collect();
                let lc = cells
                    .iter()
                    .map(|c| Cell {
                        row: c.row - bounds[1],
                        col: c.col - bounds[0],
                        fraction: c.fraction,
                    })
                    .collect();
                (ls, lc)
            });
            let mut visited = false;
            if let Some(read_metrics) = source.visit_native_tile(
                bounds[1] / th,
                bounds[0] / tw,
                group,
                READ_BYTES,
                cancel,
                &mut |views| {
                    visited = true;
                    for (offset, view) in views.iter().enumerate() {
                        reduce_typed_tile_into(
                            &mut accumulators[group_start + offset],
                            view,
                            local_spans,
                            local_cells,
                            options,
                            None,
                            cancel,
                        )?;
                    }
                    Ok(())
                },
            )? {
                if visited {
                    metrics.decoded = next_decoded;
                    metrics.raw_reads += 1;
                    metrics.read_decode_ms += read_metrics.read_decode_ms;
                    group_start = group_end;
                    continue;
                }
            }
        }
        let raster = if let Some(raster) = cached {
            raster
        } else {
            metrics.decoded = metrics
                .decoded
                .checked_add((width * height * group.len() * 8) as u64)
                .context("source summary decoded byte overflow")?;
            ensure!(
                metrics.decoded <= 2 << 30 && metrics.raw_reads < 16384,
                "source summary read budget exceeded"
            );
            let (raster, read_metrics) = source.read_selected_window_cancellable(
                bounds[0], bounds[1], width, height, group, READ_BYTES, cancel,
            )?;
            crate::source::validate_window(
                meta,
                &raster,
                [bounds[0], bounds[1], width, height],
                group,
            )?;
            metrics.raw_reads += 1;
            metrics.read_decode_ms += read_metrics.read_decode_ms;
            metrics.normalization_ms += read_metrics.normalization_ms;
            let raster = Arc::new(raster);
            cache.insert(key, Arc::clone(&raster));
            raster
        };
        for span in &spans {
            check_cancel(cancel)?;
            let row_base = (span.row - bounds[1]) * width;
            for col in span.start..span.end {
                let pos = row_base + col - bounds[0];
                for (offset, band) in raster.bands.iter().enumerate() {
                    accumulators[group_start + offset].cell(band, pos, 1.0, None, None);
                }
            }
        }
        for (cell_number, cell) in cells.iter().enumerate() {
            if cell_number % 4096 == 0 {
                check_cancel(cancel)?;
            }
            let pos = (cell.row - bounds[1]) * width + cell.col - bounds[0];
            for (offset, band) in raster.bands.iter().enumerate() {
                accumulators[group_start + offset].cell(band, pos, cell.fraction, None, None);
            }
        }
        group_start = group_end;
    }
    Ok(())
}

enum WaveStep {
    Inside { record: usize, bounds: [usize; 4] },
    Boundary(usize),
}

fn wave_queue_bytes(cell_bytes: usize, leaf_count: usize, step_count: usize) -> usize {
    cell_bytes
        .saturating_add(leaf_count.saturating_mul(256))
        .saturating_add(step_count.saturating_mul(64))
        .saturating_add(BOUNDARY_QUEUE_METADATA_BYTES)
}

#[allow(clippy::too_many_arguments)]
fn consume_inside(
    provider: &dyn StoredSummarySource,
    layout: &SummaryLayout,
    bands: &[usize],
    record: usize,
    bounds: [usize; 4],
    cancel: &AtomicBool,
    accumulators: &mut [crate::aggregate::Acc],
    selected: &mut Sum,
    intersecting: &mut usize,
    summary_reads: &mut usize,
    full: &mut usize,
    nodes: &mut usize,
) -> Result<()> {
    let (width, height) = (bounds[2] - bounds[0], bounds[3] - bounds[1]);
    for (gi, group) in bands.chunks(20).enumerate() {
        ensure!(
            provider.summary_read_buffer_bound(group)? <= BOUNDARY_READ_BYTES,
            "source summary read exceeds query budget"
        );
        let states = provider.read_summary(record, group, cancel)?;
        ensure!(
            states.len() == group.len(),
            "source returned incompatible summary band count"
        );
        *summary_reads += 1;
        for (offset, state) in states.into_iter().enumerate() {
            accumulators[gi * 20 + offset].merge_summary(
                state.sum,
                state.valid_count,
                state.min,
                state.max,
            );
        }
    }
    selected.add((width * height) as f64);
    *intersecting += width * height;
    *full += (bounds[2].div_ceil(layout.tile_edge) - bounds[0] / layout.tile_edge)
        * (bounds[3].div_ceil(layout.tile_edge) - bounds[1] / layout.tile_edge);
    *nodes += 1;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn flush_local_parallel_leaves(
    source: &dyn crate::source::WindowSource,
    bands: &[usize],
    options: &Options,
    leaves: &mut Vec<BoundaryLeaf>,
    threads: usize,
    cache_identity: &str,
    cache: &mut crate::tile_cache::TileCache,
    cancel: &AtomicBool,
    accumulators: &mut [crate::aggregate::Acc],
    selected: &mut Sum,
    intersecting: &mut usize,
    metrics: &mut BoundaryReadState,
) -> Result<()> {
    if leaves.is_empty() {
        return Ok(());
    }
    let batch = std::mem::take(leaves);
    let Some((tw, th)) = source.native_tile_grid() else {
        for leaf in batch {
            consume_boundary(
                source,
                bands,
                options,
                leaf,
                cache_identity,
                cache,
                cancel,
                accumulators,
                selected,
                intersecting,
                metrics,
            )?;
        }
        return Ok(());
    };
    let all_aligned = batch.len() >= 2
        && batch.iter().all(|l| {
            let (w, h) = (l.bounds[2] - l.bounds[0], l.bounds[3] - l.bounds[1]);
            l.bounds[0] % tw == 0 && l.bounds[1] % th == 0 && w <= tw && h <= th
        });
    if !all_aligned {
        for leaf in batch {
            consume_boundary(
                source,
                bands,
                options,
                leaf,
                cache_identity,
                cache,
                cancel,
                accumulators,
                selected,
                intersecting,
                metrics,
            )?;
        }
        return Ok(());
    }
    let mut projected_decoded = metrics.decoded;
    let mut tasks = Vec::with_capacity(batch.len());
    let mut total_cells = 0usize;
    for l in &batch {
        let (w, h) = (l.bounds[2] - l.bounds[0], l.bounds[3] - l.bounds[1]);
        projected_decoded = projected_decoded
            .checked_add((w * h * bands.len() * 8) as u64)
            .context("source summary decoded byte overflow")?;
        for s in &l.spans {
            let len = s.end - s.start;
            total_cells += len;
        }
        total_cells += l.cells.len();
    }
    ensure!(
        projected_decoded <= 2 << 30 && metrics.raw_reads + batch.len() <= 16384,
        "source summary read budget exceeded"
    );
    for l in &batch {
        let [x0, y0, x1, y1] = l.bounds;
        tasks.push(crate::source::NativeTileTask {
            tile_y: y0 / th,
            tile_x: x0 / tw,
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
            spans: l
                .spans
                .iter()
                .map(|s| crate::coverage::Span {
                    row: s.row - y0,
                    start: s.start - x0,
                    end: s.end - x0,
                })
                .collect(),
            cells: l
                .cells
                .iter()
                .map(|c| crate::coverage::Cell {
                    row: c.row - y0,
                    col: c.col - x0,
                    fraction: c.fraction,
                })
                .collect(),
        });
    }
    if let Some(reduction) = source.reduce_native_tiles(
        &tasks,
        bands,
        None,
        options,
        BOUNDARY_READ_BYTES,
        0,
        threads,
        cancel,
    )? {
        for l in &batch {
            for s in &l.spans {
                let len = s.end - s.start;
                selected.add(len as f64);
                *intersecting += len;
            }
            for c in &l.cells {
                selected.add(c.fraction);
                *intersecting += 1;
            }
        }
        for (dst, src) in accumulators.iter_mut().zip(reduction.accumulators) {
            dst.merge_acc(src)?;
        }
        metrics.raw_tiles += batch.len();
        metrics.raw_cells += total_cells;
        metrics.raw_reads += batch.len();
        metrics.decoded = projected_decoded;
        metrics.read_decode_ms += reduction.read_decode_ms;
        return Ok(());
    }
    for leaf in batch {
        consume_boundary(
            source,
            bands,
            options,
            leaf,
            cache_identity,
            cache,
            cancel,
            accumulators,
            selected,
            intersecting,
            metrics,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn flush_boundary_wave(
    source: &dyn crate::source::WindowSource,
    provider: &dyn StoredSummarySource,
    layout: &SummaryLayout,
    bands: &[usize],
    options: &Options,
    wave_steps: &mut Vec<WaveStep>,
    wave_leaves: &mut Vec<BoundaryLeaf>,
    wave_cell_bytes: &mut usize,
    wave_max_read_bound: &mut usize,
    cache_identity: &str,
    cache: &mut crate::tile_cache::TileCache,
    cancel: &AtomicBool,
    accumulators: &mut [crate::aggregate::Acc],
    selected: &mut Sum,
    intersecting: &mut usize,
    summary_reads: &mut usize,
    full: &mut usize,
    nodes: &mut usize,
    boundary: &mut BoundaryReadState,
    preparation_ms: &mut f64,
    preparation_calls: &mut usize,
) -> Result<()> {
    use crate::model::check_cancel;
    use std::time::Instant;
    if wave_steps.is_empty() && wave_leaves.is_empty() {
        return Ok(());
    }
    let steps = std::mem::take(wave_steps);
    let raw_leaves = std::mem::take(wave_leaves);
    let charge = wave_queue_bytes(*wave_cell_bytes, raw_leaves.len(), steps.len());
    *wave_cell_bytes = 0;
    *wave_max_read_bound = 0;
    let mut leaves: Vec<Option<BoundaryLeaf>> = raw_leaves.into_iter().map(Some).collect();
    let nx = layout.levels.first().map_or(0, |&(nx, _, _)| nx);
    let edge = layout.tile_edge;
    let mut dir_nodes: Vec<usize> = Vec::with_capacity(steps.len());
    for step in &steps {
        match *step {
            WaveStep::Inside { record, .. } => dir_nodes.push(record),
            WaveStep::Boundary(idx) => {
                if nx > 0
                    && edge > 0
                    && let Some(leaf) = leaves[idx].as_ref()
                {
                    let [x0, y0, ..] = leaf.bounds;
                    if x0 % edge == 0 && y0 % edge == 0 {
                        dir_nodes.push((y0 / edge) * nx + (x0 / edge));
                    }
                }
            }
        }
    }
    if !dir_nodes.is_empty() {
        provider.prefetch_summary_nodes(&dir_nodes, bands, cancel)?;
    }
    let mut prefetched_until = 0usize;
    for step in steps {
        match step {
            WaveStep::Inside { record, bounds } => {
                consume_inside(
                    provider,
                    layout,
                    bands,
                    record,
                    bounds,
                    cancel,
                    accumulators,
                    selected,
                    intersecting,
                    summary_reads,
                    full,
                    nodes,
                )?;
            }
            WaveStep::Boundary(idx) => {
                if idx >= prefetched_until {
                    let mut upcoming_indices = Vec::new();
                    let mut upcoming_windows = Vec::new();
                    let mut max_rb = 0usize;
                    for (j, slot) in leaves.iter().enumerate().skip(idx) {
                        if let Some(l) = slot.as_ref() {
                            let w = l.window();
                            let k = crate::tile_cache::window_key(cache_identity, w, bands);
                            if !cache.contains(&k) {
                                upcoming_indices.push(j);
                                upcoming_windows.push(w);
                                max_rb = max_rb.max(l.full_read_bound);
                            }
                        }
                    }
                    if upcoming_windows.len() >= 2
                        && charge.saturating_add(max_rb) <= BOUNDARY_READ_BYTES
                        && boundary_pair_quota_fits(boundary, &upcoming_windows, bands.len())
                    {
                        check_cancel(cancel)?;
                        let prepare_started = Instant::now();
                        let covered = source.prefetch_boundary_wave(
                            &upcoming_windows,
                            bands,
                            BOUNDARY_READ_BYTES - charge,
                            cancel,
                        )?;
                        *preparation_ms += prepare_started.elapsed().as_secs_f64() * 1000.;
                        *preparation_calls += 1;
                        check_cancel(cancel)?;
                        let covered = covered.min(upcoming_indices.len());
                        prefetched_until = if covered == 0 || covered == upcoming_indices.len() {
                            leaves.len()
                        } else {
                            upcoming_indices[covered]
                        };
                    } else {
                        prefetched_until = leaves.len();
                    }
                }
                let leaf = leaves[idx].take().expect("wave boundary leaf");
                consume_boundary(
                    source,
                    bands,
                    options,
                    leaf,
                    cache_identity,
                    cache,
                    cancel,
                    accumulators,
                    selected,
                    intersecting,
                    boundary,
                )?;
            }
        }
    }
    Ok(())
}

/// Source-owned hierarchical single query. The rectangle certificate, exact
/// boundary coverage and accumulator are the existing persistent algorithms.
pub(crate) fn measure(
    source: &dyn crate::source::WindowSource,
    geometry: &serde_json::Value,
    crs: &str,
    options: &Options,
    cancel: &AtomicBool,
    cache: &mut crate::tile_cache::TileCache,
    open_ms: f64,
) -> Result<serde_json::Value> {
    use crate::{
        aggregate::Acc,
        hierarchy::{GeometryPredicate, Relation},
        model::check_cancel,
    };
    use serde_json::json;
    use std::time::Instant;
    const READ_BYTES: usize = BOUNDARY_READ_BYTES;
    let started = Instant::now();
    check_cancel(cancel)?;
    source.verify_before_query()?;
    ensure!(
        options.summaries_eligible(),
        "source summaries cannot answer requested statistics"
    );
    let provider = source
        .stored_summaries()
        .context("source has no stored summaries")?;
    let meta = source.metadata();
    let bands = selected_bands(options, meta.bands.len())?;
    let layout = provider.summary_layout();
    layout.validate(&meta.grid)?;
    let predicate = GeometryPredicate::new(&meta.grid, geometry, crs, cancel)?;
    let accumulator_bound = Acc::retained_bytes(options)?
        .checked_mul(bands.len())
        .context("summary accumulator bound overflow")?;
    let memory_bound = accumulator_bound
        .saturating_add(READ_BYTES)
        .saturating_add(
            layout
                .tile_edge
                .saturating_mul(layout.tile_edge)
                .saturating_mul(std::mem::size_of::<crate::coverage::Cell>() * 2),
        )
        .saturating_add(2 << 20)
        .saturating_add(predicate.vertices().saturating_mul(8192))
        .saturating_add(source.retained_memory_bound())
        .saturating_add(cache.limit());
    ensure!(
        memory_bound <= crate::model::MAX_BYTES,
        "source summary query memory budget exceeded"
    );
    let mut accumulators: Vec<_> = bands.iter().map(|_| Acc::new(0, options)).collect();
    let mut pending = if layout.levels.len() == 1 {
        let [x0, y0, x1, y1] = predicate.bounds();
        let count = (x1.div_ceil(layout.tile_edge) - x0 / layout.tile_edge)
            .saturating_mul(y1.div_ceil(layout.tile_edge) - y0 / layout.tile_edge);
        ensure!(count <= 16384, "source flat summary task budget exceeded");
        (y0 / layout.tile_edge..y1.div_ceil(layout.tile_edge))
            .rev()
            .flat_map(|y| {
                (x0 / layout.tile_edge..x1.div_ceil(layout.tile_edge))
                    .rev()
                    .map(move |x| (0, x, y))
            })
            .collect::<Vec<_>>()
    } else {
        vec![(layout.levels.len() - 1, 0, 0)]
    };
    let mut selected = Sum::default();
    let (
        mut intersecting,
        mut candidates,
        mut nodes,
        mut summary_reads,
        mut full,
        mut boundary_work,
        mut predicate_work,
    ) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut boundary = BoundaryReadState::default();
    let cache_identity = crate::tile_cache::source_key(source)?;
    let [px0, py0, px1, py1] = predicate.bounds();
    let bounding_leaves = (px1
        .div_ceil(layout.tile_edge)
        .saturating_sub(px0 / layout.tile_edge))
    .saturating_mul(
        py1.div_ceil(layout.tile_edge)
            .saturating_sub(py0 / layout.tile_edge),
    );
    let read_ahead = source.boundary_prefetch_enabled() && bounding_leaves > 1;
    let wave_batch_size = if read_ahead {
        source.boundary_prefetch_batch_size(&bands).max(2)
    } else {
        2
    };
    let use_wave_queue = read_ahead && wave_batch_size > 2;
    let threads = crate::parallel::effective_threads(None);
    let use_local_parallel = !read_ahead && threads > 1 && source.native_tile_grid().is_some();
    let mut local_parallel_leaves: Vec<BoundaryLeaf> = Vec::new();
    let mut queued: Option<BoundaryLeaf> = None;
    let mut wave_steps: Vec<WaveStep> = Vec::new();
    let mut wave_leaves: Vec<BoundaryLeaf> = Vec::new();
    let mut wave_cell_bytes = 0usize;
    let mut wave_max_read_bound = 0usize;
    let (mut planning_ms, mut preparation_ms) = (0., 0.);
    let (mut preparation_calls, mut queue_peak_bytes, mut queue_peak_leaves) =
        (0usize, 0usize, 0usize);
    while let Some((level, tx, ty)) = pending.pop() {
        check_cancel(cancel)?;
        let record = layout.levels[level].2 + ty * layout.levels[level].0 + tx;
        let bounds = layout.bounds(&meta.grid, record)?;
        candidates += 1;
        let (relation, _, classify_work) = predicate.classify_counted(bounds);
        predicate_work = predicate_work.saturating_add(classify_work);
        ensure!(
            candidates <= 262_144 && predicate_work <= 500_000_000,
            "source summary predicate work budget exceeded"
        );
        if relation == Relation::Outside {
            continue;
        }
        if level > 0 && relation == Relation::Boundary {
            let (nx, ny, _) = layout.levels[level - 1];
            for y in (ty * 2..(ty * 2 + 2).min(ny)).rev() {
                for x in (tx * 2..(tx * 2 + 2).min(nx)).rev() {
                    pending.push((level - 1, x, y));
                }
            }
            continue;
        }
        let (width, height) = (bounds[2] - bounds[0], bounds[3] - bounds[1]);
        if relation == Relation::Inside {
            if use_wave_queue {
                wave_steps.push(WaveStep::Inside { record, bounds });
                if wave_steps.len() >= 2048 {
                    flush_boundary_wave(
                        source,
                        provider,
                        layout,
                        &bands,
                        options,
                        &mut wave_steps,
                        &mut wave_leaves,
                        &mut wave_cell_bytes,
                        &mut wave_max_read_bound,
                        &cache_identity,
                        cache,
                        cancel,
                        &mut accumulators,
                        &mut selected,
                        &mut intersecting,
                        &mut summary_reads,
                        &mut full,
                        &mut nodes,
                        &mut boundary,
                        &mut preparation_ms,
                        &mut preparation_calls,
                    )?;
                }
                continue;
            }
            if let Some(first) = queued.take() {
                consume_boundary(
                    source,
                    &bands,
                    options,
                    first,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut boundary,
                )?;
            }
            consume_inside(
                provider,
                layout,
                &bands,
                record,
                bounds,
                cancel,
                &mut accumulators,
                &mut selected,
                &mut intersecting,
                &mut summary_reads,
                &mut full,
                &mut nodes,
            )?;
            continue;
        }
        boundary_work = boundary_work.saturating_add(height.saturating_mul(predicate.vertices()));
        ensure!(
            boundary_work <= 500_000_000
                && boundary.raw_tiles
                    + usize::from(queued.is_some())
                    + wave_leaves.len()
                    + local_parallel_leaves.len()
                    < 16384,
            "source summary boundary work budget exceeded"
        );
        let full_read_bound = if read_ahead {
            let plan_started = Instant::now();
            let bound = full_boundary_read_bound(source, bounds, &bands);
            // Before constructing the next coverage vector, reserve its worst
            // Vec growth plus any retained leaves and unchanged read bound.
            // The original one-leaf geometry scratch remains separately charged.
            let next_cell_bound = width
                .saturating_mul(height)
                .max(4)
                .saturating_mul(2 * std::mem::size_of::<crate::coverage::Cell>());
            if use_wave_queue {
                let can_retain = wave_leaves.is_empty()
                    || (wave_leaves.len() < wave_batch_size
                        && bound.is_some_and(|n| {
                            wave_queue_bytes(
                                wave_cell_bytes.saturating_add(next_cell_bound),
                                wave_leaves.len() + 1,
                                wave_steps.len() + 1,
                            )
                            .saturating_add(wave_max_read_bound.max(n))
                                <= READ_BYTES
                        }));
                planning_ms += plan_started.elapsed().as_secs_f64() * 1000.;
                if !can_retain {
                    flush_boundary_wave(
                        source,
                        provider,
                        layout,
                        &bands,
                        options,
                        &mut wave_steps,
                        &mut wave_leaves,
                        &mut wave_cell_bytes,
                        &mut wave_max_read_bound,
                        &cache_identity,
                        cache,
                        cancel,
                        &mut accumulators,
                        &mut selected,
                        &mut intersecting,
                        &mut summary_reads,
                        &mut full,
                        &mut nodes,
                        &mut boundary,
                        &mut preparation_ms,
                        &mut preparation_calls,
                    )?;
                }
            } else {
                let can_retain = queued.as_ref().is_none_or(|first| {
                    bound.is_some_and(|n| {
                        boundary_queue_bytes(first.cell_bytes(), next_cell_bound)
                            .saturating_add(first.full_read_bound.max(n))
                            <= READ_BYTES
                    })
                });
                planning_ms += plan_started.elapsed().as_secs_f64() * 1000.;
                if !can_retain {
                    if let Some(first) = queued.take() {
                        consume_boundary(
                            source,
                            &bands,
                            options,
                            first,
                            &cache_identity,
                            cache,
                            cancel,
                            &mut accumulators,
                            &mut selected,
                            &mut intersecting,
                            &mut boundary,
                        )?;
                    }
                }
            }
            bound
        } else {
            None
        };
        let (spans, cells) = predicate.boundary_parts(bounds, cancel)?;
        if spans.is_empty() && cells.is_empty() {
            continue;
        }
        let leaf = BoundaryLeaf {
            bounds,
            spans,
            cells,
            full_read_bound: full_read_bound.unwrap_or(0),
        };
        if !read_ahead {
            if use_local_parallel {
                local_parallel_leaves.push(leaf);
                if local_parallel_leaves.len() >= 64 {
                    flush_local_parallel_leaves(
                        source,
                        &bands,
                        options,
                        &mut local_parallel_leaves,
                        threads,
                        &cache_identity,
                        cache,
                        cancel,
                        &mut accumulators,
                        &mut selected,
                        &mut intersecting,
                        &mut boundary,
                    )?;
                }
            } else {
                consume_boundary(
                    source,
                    &bands,
                    options,
                    leaf,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut boundary,
                )?;
            }
            continue;
        }
        if use_wave_queue {
            let plan_started = Instant::now();
            let key = crate::tile_cache::window_key(&cache_identity, leaf.window(), &bands);
            let next_charge = wave_queue_bytes(
                wave_cell_bytes.saturating_add(leaf.cell_bytes()),
                wave_leaves.len() + 1,
                wave_steps.len() + 1,
            );
            let next_max_rb = wave_max_read_bound.max(leaf.full_read_bound);
            let queueable = full_read_bound.is_some()
                && wave_leaves.len() < wave_batch_size
                && next_charge.saturating_add(next_max_rb) <= READ_BYTES
                && !cache.contains(&key);
            planning_ms += plan_started.elapsed().as_secs_f64() * 1000.;
            if !queueable {
                flush_boundary_wave(
                    source,
                    provider,
                    layout,
                    &bands,
                    options,
                    &mut wave_steps,
                    &mut wave_leaves,
                    &mut wave_cell_bytes,
                    &mut wave_max_read_bound,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut summary_reads,
                    &mut full,
                    &mut nodes,
                    &mut boundary,
                    &mut preparation_ms,
                    &mut preparation_calls,
                )?;
                consume_boundary(
                    source,
                    &bands,
                    options,
                    leaf,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut boundary,
                )?;
                continue;
            }
            let idx = wave_leaves.len();
            wave_cell_bytes = wave_cell_bytes.saturating_add(leaf.cell_bytes());
            wave_max_read_bound = next_max_rb;
            wave_leaves.push(leaf);
            wave_steps.push(WaveStep::Boundary(idx));
            queue_peak_leaves = queue_peak_leaves.max(wave_leaves.len());
            queue_peak_bytes = queue_peak_bytes.max(next_charge);
            if wave_leaves.len() >= wave_batch_size {
                flush_boundary_wave(
                    source,
                    provider,
                    layout,
                    &bands,
                    options,
                    &mut wave_steps,
                    &mut wave_leaves,
                    &mut wave_cell_bytes,
                    &mut wave_max_read_bound,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut summary_reads,
                    &mut full,
                    &mut nodes,
                    &mut boundary,
                    &mut preparation_ms,
                    &mut preparation_calls,
                )?;
            }
            continue;
        }
        let plan_started = Instant::now();
        if let Some(first) = queued.as_ref() {
            // Confirm actual Vec capacities as well as the pre-construction
            // reservation before any read while both leaves are retained.
            ensure!(
                boundary_queue_bytes(first.cell_bytes(), leaf.cell_bytes())
                    .saturating_add(first.full_read_bound.max(leaf.full_read_bound))
                    <= READ_BYTES,
                "source summary boundary queue capacity exceeds read reservation"
            );
        }
        let key = crate::tile_cache::window_key(&cache_identity, leaf.window(), &bands);
        let queueable = full_read_bound.is_some()
            && boundary_queue_bytes(leaf.cell_bytes(), 0).saturating_add(leaf.full_read_bound)
                <= READ_BYTES
            && !cache.contains(&key);
        planning_ms += plan_started.elapsed().as_secs_f64() * 1000.;
        if !queueable {
            if let Some(first) = queued.take() {
                consume_boundary(
                    source,
                    &bands,
                    options,
                    first,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut boundary,
                )?;
            }
            consume_boundary(
                source,
                &bands,
                options,
                leaf,
                &cache_identity,
                cache,
                cancel,
                &mut accumulators,
                &mut selected,
                &mut intersecting,
                &mut boundary,
            )?;
            continue;
        }
        if let Some(first) = queued.take() {
            let plan_started = Instant::now();
            let charge = boundary_queue_bytes(first.cell_bytes(), leaf.cell_bytes());
            let windows = [first.window(), leaf.window()];
            let first_key = crate::tile_cache::window_key(&cache_identity, windows[0], &bands);
            let can_prepare = charge
                .saturating_add(first.full_read_bound.max(leaf.full_read_bound))
                <= READ_BYTES
                && !cache.contains(&first_key)
                && !cache.contains(&key)
                && boundary_pair_quota_fits(&boundary, &windows, bands.len());
            queue_peak_bytes = queue_peak_bytes.max(charge);
            queue_peak_leaves = queue_peak_leaves.max(2);
            planning_ms += plan_started.elapsed().as_secs_f64() * 1000.;
            if can_prepare {
                check_cancel(cancel)?;
                let prepare_started = Instant::now();
                source.prefetch_boundary_windows(&windows, &bands, READ_BYTES - charge, cancel)?;
                preparation_ms += prepare_started.elapsed().as_secs_f64() * 1000.;
                preparation_calls += 1;
                check_cancel(cancel)?;
            }
            // The original compensated selected/summary/raw merge order is
            // preserved regardless of preparation, cache hits or source layout.
            consume_boundary(
                source,
                &bands,
                options,
                first,
                &cache_identity,
                cache,
                cancel,
                &mut accumulators,
                &mut selected,
                &mut intersecting,
                &mut boundary,
            )?;
            consume_boundary(
                source,
                &bands,
                options,
                leaf,
                &cache_identity,
                cache,
                cancel,
                &mut accumulators,
                &mut selected,
                &mut intersecting,
                &mut boundary,
            )?;
        } else {
            queue_peak_bytes = queue_peak_bytes.max(boundary_queue_bytes(leaf.cell_bytes(), 0));
            queue_peak_leaves = queue_peak_leaves.max(1);
            queued = Some(leaf);
        }
    }
    if use_local_parallel && !local_parallel_leaves.is_empty() {
        flush_local_parallel_leaves(
            source,
            &bands,
            options,
            &mut local_parallel_leaves,
            threads,
            &cache_identity,
            cache,
            cancel,
            &mut accumulators,
            &mut selected,
            &mut intersecting,
            &mut boundary,
        )?;
    }
    if use_wave_queue {
        flush_boundary_wave(
            source,
            provider,
            layout,
            &bands,
            options,
            &mut wave_steps,
            &mut wave_leaves,
            &mut wave_cell_bytes,
            &mut wave_max_read_bound,
            &cache_identity,
            cache,
            cancel,
            &mut accumulators,
            &mut selected,
            &mut intersecting,
            &mut summary_reads,
            &mut full,
            &mut nodes,
            &mut boundary,
            &mut preparation_ms,
            &mut preparation_calls,
        )?;
    }
    if let Some(first) = queued.take() {
        consume_boundary(
            source,
            &bands,
            options,
            first,
            &cache_identity,
            cache,
            cancel,
            &mut accumulators,
            &mut selected,
            &mut intersecting,
            &mut boundary,
        )?;
    }
    source.verify_immutable()?;
    let results = accumulators
        .into_iter()
        .zip(&bands)
        .map(|(acc, &bi)| {
            acc.finish_cancellable(
                bi,
                selected.value(),
                predicate.polygon_area(),
                intersecting,
                meta.bands[bi].unit.clone(),
                options,
                cancel,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"bands":results,"grid":meta.grid,"source_id":meta.source_id,"mode":"native_grid_planar","precision":"f64_compensated","strategy":"source_stored_hierarchy","plan_reused":false,
        "work":{"candidate_tiles":candidates,"summary_nodes":nodes,"summary_records_read":summary_reads,"summary_tiles":full,"raw_tiles":boundary.raw_tiles,"boundary_tiles":boundary.raw_tiles,"raw_positive_cells":boundary.raw_cells,"boundary_read_ahead":read_ahead,"boundary_preparation_calls":preparation_calls,"boundary_queue_peak_leaves":queue_peak_leaves,"boundary_queue_peak_capacity_bytes":queue_peak_bytes,"eligible_raw_interior_tiles_avoided":full,"buffer_bound_bytes":memory_bound,"full_resolution_plan":false,"band_groups":bands.len().div_ceil(20)},
        "streaming":{"tiles_read":boundary.raw_reads,"decoded_value_bytes":boundary.decoded,"cache_resident_bytes":cache.bytes(),"cache_budget_bytes":cache.limit(),"tile_size":layout.tile_edge},
        "timing_ms":{"source_open":open_ms,"read_decode":boundary.read_decode_ms,"normalization":boundary.normalization_ms,"boundary_planning":planning_ms,"boundary_preparation":preparation_ms,"total":started.elapsed().as_secs_f64()*1000.+open_ms}}),
    )
}

/// Spatial Interval Order-Statistic Summary Pruning for exact unweighted `median` & `quantiles`
/// (optionally combined with `sum`, `support`, `mean`, `min`, `max`, `count`).
///
/// Uses stored quadtree `(valid_count, min, max)` bounds as an interval order-statistic tree:
/// - Constant interior quadtree nodes (`min == max`) contribute exact mass `valid_count` in O(1)
///   with zero raw reads, even right at the target quantile.
/// - Non-constant interior nodes whose `[min, max]` lies strictly below or strictly above every
///   certified IEEE-754 interval quantile bracket `[x_lo(p), x_hi(p)]` are pruned in O(1) by
///   emitting exact endpoint witnesses `(min, 1)` and `(max, valid_count - 1)` (preserving exact
///   `p = 0`, `p = 1`, total mass, and cumulative rank).
/// - Coarse straddling `level > 0` nodes refine hierarchically via child summary records before
///   touching any raw leaf payload; only `level == 0` leaves straddling `[x_lo(p), x_hi(p)]` are read.
pub(crate) fn measure_order_stats(
    source: &dyn crate::source::WindowSource,
    geometry: &serde_json::Value,
    crs: &str,
    options: &Options,
    cancel: &AtomicBool,
    cache: &mut crate::tile_cache::TileCache,
    open_ms: f64,
) -> Result<serde_json::Value> {
    use crate::{
        aggregate::Acc,
        coverage::Span,
        hierarchy::{GeometryPredicate, Relation},
        model::check_cancel,
    };
    use serde_json::json;
    use std::time::Instant;

    #[inline]
    fn two_sum_f64(a: f64, b: f64) -> (f64, f64) {
        let s = a + b;
        let bb = s - a;
        (s, (a - (s - bb)) + (b - bb))
    }
    #[inline]
    fn next_up_nonneg(x: f64) -> f64 {
        if x == 0.0 {
            f64::from_bits(1)
        } else {
            f64::from_bits(x.to_bits() + 1)
        }
    }
    #[inline]
    fn next_down_nonneg(x: f64) -> f64 {
        if x == 0.0 {
            0.0
        } else {
            f64::from_bits(x.to_bits() - 1)
        }
    }
    #[inline]
    fn add_lo(a: f64, b: f64) -> f64 {
        let (s, err) = two_sum_f64(a, b);
        if err < 0.0 { next_down_nonneg(s) } else { s }
    }
    #[inline]
    fn add_hi(a: f64, b: f64) -> f64 {
        let (s, err) = two_sum_f64(a, b);
        if err > 0.0 { next_up_nonneg(s) } else { s }
    }
    #[inline]
    fn mul_lo(a: f64, b: f64) -> f64 {
        let p = a * b;
        if !p.is_finite() {
            return p;
        }
        if p < 1e-290 {
            return next_down_nonneg(p);
        }
        let err = a.mul_add(b, -p);
        if err < 0.0 { next_down_nonneg(p) } else { p }
    }
    #[inline]
    fn mul_hi(a: f64, b: f64) -> f64 {
        let p = a * b;
        if !p.is_finite() {
            return p;
        }
        if p < 1e-290 {
            return if p == 0.0 && (a == 0.0 || b == 0.0) {
                0.0
            } else {
                next_up_nonneg(p)
            };
        }
        let err = a.mul_add(b, -p);
        if err > 0.0 { next_up_nonneg(p) } else { p }
    }
    #[inline]
    fn canon_zero(x: f64) -> f64 {
        if x == 0.0 { 0.0 } else { x }
    }

    #[derive(Clone, Copy)]
    struct UncertainBox {
        level: usize,
        tx: usize,
        ty: usize,
        min_v: f64,
        max_v: f64,
        count: usize,
    }

    const READ_BYTES: usize = BOUNDARY_READ_BYTES;
    let started = Instant::now();
    check_cancel(cancel)?;
    source.verify_before_query()?;
    ensure!(
        options.summaries_order_stat_eligible(),
        "source order-statistic summaries cannot answer requested statistics"
    );
    let provider = source
        .stored_summaries()
        .context("source has no stored summaries")?;
    let meta = source.metadata();
    let bands = selected_bands(options, meta.bands.len())?;
    let layout = provider.summary_layout();
    layout.validate(&meta.grid)?;
    let predicate = GeometryPredicate::new(&meta.grid, geometry, crs, cancel)?;
    let accumulator_bound = Acc::retained_bytes(options)?
        .checked_mul(bands.len())
        .context("summary accumulator bound overflow")?;
    let memory_bound = accumulator_bound
        .saturating_add(READ_BYTES)
        .saturating_add(4 << 20)
        .saturating_add(predicate.vertices().saturating_mul(8192))
        .saturating_add(source.retained_memory_bound())
        .saturating_add(cache.limit());
    ensure!(
        memory_bound <= crate::model::MAX_BYTES,
        "source summary query memory budget exceeded"
    );

    let mut accumulators: Vec<_> = bands.iter().map(|_| Acc::new(0, options)).collect();
    let mut pending = if layout.levels.len() == 1 {
        let [x0, y0, x1, y1] = predicate.bounds();
        let count = (x1.div_ceil(layout.tile_edge) - x0 / layout.tile_edge)
            .saturating_mul(y1.div_ceil(layout.tile_edge) - y0 / layout.tile_edge);
        ensure!(count <= 16384, "source flat summary task budget exceeded");
        (y0 / layout.tile_edge..y1.div_ceil(layout.tile_edge))
            .rev()
            .flat_map(|y| {
                (x0 / layout.tile_edge..x1.div_ceil(layout.tile_edge))
                    .rev()
                    .map(move |x| (0, x, y))
            })
            .collect::<Vec<_>>()
    } else {
        vec![(layout.levels.len() - 1, 0, 0)]
    };

    let mut selected = Sum::default();
    let (
        mut intersecting,
        mut candidates,
        mut nodes,
        mut summary_reads,
        mut boundary_work,
        mut predicate_work,
    ) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut boundary = BoundaryReadState::default();
    let cache_identity = crate::tile_cache::source_key(source)?;
    let threads = crate::parallel::effective_threads(None);
    let use_local_parallel = threads > 1 && source.native_tile_grid().is_some();
    let mut local_parallel_leaves: Vec<BoundaryLeaf> = Vec::new();
    let mut inside_roots: Vec<(usize, usize, usize, usize, [usize; 4])> = Vec::new();

    while let Some((level, tx, ty)) = pending.pop() {
        check_cancel(cancel)?;
        let record = layout.levels[level].2 + ty * layout.levels[level].0 + tx;
        let bounds = layout.bounds(&meta.grid, record)?;
        candidates += 1;
        let (relation, _, classify_work) = predicate.classify_counted(bounds);
        predicate_work = predicate_work.saturating_add(classify_work);
        ensure!(
            candidates <= 262_144 && predicate_work <= 500_000_000,
            "source summary predicate work budget exceeded"
        );
        if relation == Relation::Outside {
            continue;
        }
        if level > 0 && relation == Relation::Boundary {
            let (nx, ny, _) = layout.levels[level - 1];
            for y in (ty * 2..(ty * 2 + 2).min(ny)).rev() {
                for x in (tx * 2..(tx * 2 + 2).min(nx)).rev() {
                    pending.push((level - 1, x, y));
                }
            }
            continue;
        }
        if relation == Relation::Inside {
            inside_roots.push((level, tx, ty, record, bounds));
            continue;
        }
        let height = bounds[3] - bounds[1];
        boundary_work = boundary_work.saturating_add(height.saturating_mul(predicate.vertices()));
        ensure!(
            boundary_work <= 500_000_000
                && boundary.raw_tiles + local_parallel_leaves.len() < 16384,
            "source summary boundary work budget exceeded"
        );
        let (spans, cells) = predicate.boundary_parts(bounds, cancel)?;
        if spans.is_empty() && cells.is_empty() {
            continue;
        }
        let leaf = BoundaryLeaf {
            bounds,
            spans,
            cells,
            full_read_bound: 0,
        };
        if use_local_parallel {
            local_parallel_leaves.push(leaf);
            if local_parallel_leaves.len() >= 64 {
                flush_local_parallel_leaves(
                    source,
                    &bands,
                    options,
                    &mut local_parallel_leaves,
                    threads,
                    &cache_identity,
                    cache,
                    cancel,
                    &mut accumulators,
                    &mut selected,
                    &mut intersecting,
                    &mut boundary,
                )?;
            }
        } else {
            consume_boundary(
                source,
                &bands,
                options,
                leaf,
                &cache_identity,
                cache,
                cancel,
                &mut accumulators,
                &mut selected,
                &mut intersecting,
                &mut boundary,
            )?;
        }
    }
    if use_local_parallel && !local_parallel_leaves.is_empty() {
        flush_local_parallel_leaves(
            source,
            &bands,
            options,
            &mut local_parallel_leaves,
            threads,
            &cache_identity,
            cache,
            cancel,
            &mut accumulators,
            &mut selected,
            &mut intersecting,
            &mut boundary,
        )?;
    }
    let boundary_only_tiles = boundary.raw_tiles;

    // Read top-level Inside summary nodes and fold their exact scalar summaries (`sum`, `count`,
    // `min`, `max`), while collecting per-band uncertain boxes for hierarchical quantile pruning.
    let mut band_boxes: Vec<Vec<UncertainBox>> = vec![Vec::new(); bands.len()];
    let mut total_inside_leaves = 0usize;
    for &(level, tx, ty, record, bounds) in &inside_roots {
        check_cancel(cancel)?;
        let (width, height) = (bounds[2] - bounds[0], bounds[3] - bounds[1]);
        selected.add((width * height) as f64);
        intersecting += width * height;
        let leaf_equiv = (bounds[2].div_ceil(layout.tile_edge) - bounds[0] / layout.tile_edge)
            * (bounds[3].div_ceil(layout.tile_edge) - bounds[1] / layout.tile_edge);
        total_inside_leaves += leaf_equiv;
        nodes += 1;

        for (gi, group) in bands.chunks(20).enumerate() {
            ensure!(
                provider.summary_read_buffer_bound(group)? <= BOUNDARY_READ_BYTES,
                "source summary read exceeds query budget"
            );
            let states = provider.read_summary(record, group, cancel)?;
            ensure!(
                states.len() == group.len(),
                "source returned incompatible summary band count"
            );
            summary_reads += 1;
            for (offset, state) in states.into_iter().enumerate() {
                let bi = gi * 20 + offset;
                accumulators[bi].merge_summary(state.sum, state.valid_count, state.min, state.max);
                if state.valid_count == 0 {
                    continue;
                }
                let l_v = canon_zero(state.min);
                let u_v = canon_zero(state.max);
                if state.valid_count == 1 || l_v.to_bits() == u_v.to_bits() {
                    if let Some(ext) = &mut accumulators[bi].extensions {
                        ext.push_pruned_quantile_mass(l_v, state.valid_count as u64)?;
                    }
                } else {
                    band_boxes[bi].push(UncertainBox {
                        level,
                        tx,
                        ty,
                        min_v: l_v,
                        max_v: u_v,
                        count: state.valid_count,
                    });
                }
            }
        }
    }

    let probs = options.target_unweighted_probabilities();
    let interior_probs: Vec<f64> = probs.into_iter().filter(|&p| p > 0.0 && p < 1.0).collect();

    // Hierarchical order-statistic pruning per band.
    let mut straddling_leaves_per_band: Vec<Vec<(usize, usize)>> = vec![Vec::new(); bands.len()];
    for bi in 0..bands.len() {
        check_cancel(cancel)?;
        if band_boxes[bi].is_empty() {
            continue;
        }
        // If only p=0.0 and/or p=1.0 were requested, every uncertain box can be pruned immediately!
        if interior_probs.is_empty() {
            let boxes = std::mem::take(&mut band_boxes[bi]);
            if let Some(ext) = &mut accumulators[bi].extensions {
                for b in boxes {
                    ext.push_pruned_quantile_mass(b.min_v, 1)?;
                    ext.push_pruned_quantile_mass(b.max_v, (b.count - 1) as u64)?;
                }
            }
            continue;
        }

        // Fixed known masses: (value, mass_lo, mass_hi).
        let mut fixed: Vec<(f64, f64, f64)> = match &accumulators[bi].extensions {
            Some(ext) => ext
                .samples
                .iter()
                .map(|s| (canon_zero(s.value), s.coverage, s.coverage))
                .collect(),
            None => Vec::new(),
        };
        let mut total_lo = 0.0_f64;
        let mut total_hi = 0.0_f64;
        for &(_, lo, hi) in &fixed {
            total_lo = add_lo(total_lo, lo);
            total_hi = add_hi(total_hi, hi);
        }
        for b in &band_boxes[bi] {
            let cf = b.count as f64;
            total_lo = add_lo(total_lo, cf);
            total_hi = add_hi(total_hi, cf);
        }

        let mut active = std::mem::take(&mut band_boxes[bi]);
        let mut events: Vec<(f64, f64, f64)> = Vec::new();
        // Level-0 straddlers leave `active`, but their mass must stay in every later sweep.
        let mut settled: Vec<UncertainBox> = Vec::new();
        while !active.is_empty() {
            check_cancel(cancel)?;
            if !total_lo.is_finite() || !total_hi.is_finite() || total_hi <= 0.0 {
                // Overflow safety: descend all remaining boxes to leaves without pruning.
                let mut next = Vec::new();
                for b in active {
                    if b.level == 0 {
                        straddling_leaves_per_band[bi].push((b.tx, b.ty));
                    } else {
                        let (nx, ny, base) = layout.levels[b.level - 1];
                        for cy in b.ty * 2..(b.ty * 2 + 2).min(ny) {
                            for cx in b.tx * 2..(b.tx * 2 + 2).min(nx) {
                                let rec = base + cy * nx + cx;
                                let summaries = provider.read_summary(rec, &[bands[bi]], cancel)?;
                                let st = &summaries[0];
                                summary_reads += 1;
                                if st.valid_count > 0 {
                                    let lv = canon_zero(st.min);
                                    let uv = canon_zero(st.max);
                                    if st.valid_count == 1 || lv.to_bits() == uv.to_bits() {
                                        if let Some(ext) = &mut accumulators[bi].extensions {
                                            ext.push_pruned_quantile_mass(
                                                lv,
                                                st.valid_count as u64,
                                            )?;
                                        }
                                    } else {
                                        next.push(UncertainBox {
                                            level: b.level - 1,
                                            tx: cx,
                                            ty: cy,
                                            min_v: lv,
                                            max_v: uv,
                                            count: st.valid_count,
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
                active = next;
                continue;
            }

            // Build event sweep: (val, +upper_hi_delta, +lower_lo_delta).
            events.clear();
            events.reserve(fixed.len() + (active.len() + settled.len()) * 2);
            for &(v, lo, hi) in &fixed {
                events.push((v, hi, lo));
            }
            for b in active.iter().chain(&settled) {
                let cf = b.count as f64;
                events.push((b.min_v, cf, 0.0));
                events.push((b.max_v, 0.0, cf));
            }
            events.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));

            // Compute certified (last_below, first_above) bracket for each p in interior_probs.
            let thresholds: Vec<(f64, f64)> = interior_probs
                .iter()
                .map(|&p| (mul_lo(p, total_lo), mul_hi(p, total_hi)))
                .collect();
            let mut brackets: Vec<(Option<f64>, Option<f64>)> =
                vec![(None, None); thresholds.len()];
            let mut cum_upper = 0.0_f64;
            let mut cum_lower = 0.0_f64;
            let mut idx = 0usize;
            while idx < events.len() {
                let val = events[idx].0;
                let vbits = val.to_bits();
                let mut du = 0.0_f64;
                let mut dl = 0.0_f64;
                while idx < events.len() && events[idx].0.to_bits() == vbits {
                    du = add_hi(du, events[idx].1);
                    dl = add_lo(dl, events[idx].2);
                    idx += 1;
                }
                cum_upper = add_hi(cum_upper, du);
                cum_lower = add_lo(cum_lower, dl);
                for (pi, &(t_lo, t_hi)) in thresholds.iter().enumerate() {
                    if cum_upper < t_lo {
                        brackets[pi].0 = Some(val);
                    }
                    if brackets[pi].1.is_none() && cum_lower >= t_hi {
                        brackets[pi].1 = Some(val);
                    }
                }
            }

            let mut next_level_boxes = Vec::new();
            for b in active {
                let straddles = brackets.iter().any(|&(last_below, first_above)| {
                    let strictly_below = last_below.is_some_and(|lb| b.max_v <= lb);
                    let strictly_above = first_above.is_some_and(|fa| b.min_v > fa);
                    !strictly_below && !strictly_above
                });
                if !straddles {
                    // Certified pruned! Record exact (min_v, 1) and (max_v, count - 1) witnesses.
                    let c_rem = (b.count - 1) as f64;
                    fixed.push((b.min_v, 1.0, 1.0));
                    fixed.push((b.max_v, c_rem, c_rem));
                    if let Some(ext) = &mut accumulators[bi].extensions {
                        ext.push_pruned_quantile_mass(b.min_v, 1)?;
                        ext.push_pruned_quantile_mass(b.max_v, (b.count - 1) as u64)?;
                    }
                } else if b.level == 0 {
                    straddling_leaves_per_band[bi].push((b.tx, b.ty));
                    settled.push(b);
                } else {
                    let (nx, ny, base) = layout.levels[b.level - 1];
                    for cy in b.ty * 2..(b.ty * 2 + 2).min(ny) {
                        for cx in b.tx * 2..(b.tx * 2 + 2).min(nx) {
                            let rec = base + cy * nx + cx;
                            let summaries = provider.read_summary(rec, &[bands[bi]], cancel)?;
                            let st = &summaries[0];
                            summary_reads += 1;
                            if st.valid_count == 0 {
                                continue;
                            }
                            let lv = canon_zero(st.min);
                            let uv = canon_zero(st.max);
                            if st.valid_count == 1 || lv.to_bits() == uv.to_bits() {
                                let cf = st.valid_count as f64;
                                fixed.push((lv, cf, cf));
                                if let Some(ext) = &mut accumulators[bi].extensions {
                                    ext.push_pruned_quantile_mass(lv, st.valid_count as u64)?;
                                }
                            } else {
                                next_level_boxes.push(UncertainBox {
                                    level: b.level - 1,
                                    tx: cx,
                                    ty: cy,
                                    min_v: lv,
                                    max_v: uv,
                                    count: st.valid_count,
                                });
                            }
                        }
                    }
                }
            }
            active = next_level_boxes;
        }
    }

    // Read ONLY straddling non-constant level-0 interior leaves for quantile samples
    // (scalar summaries sum/count/min/max were already folded from Inside roots above).
    let mut interior_leaves_read = 0usize;
    let mut unique_straddling_tiles = std::collections::BTreeSet::new();
    let q_only_opts = Options {
        statistics: Some(vec!["median".into()]),
        bands: vec![0],
        ..Options::default()
    };
    for (bi, &band_id) in bands.iter().enumerate() {
        let mut leaves = std::mem::take(&mut straddling_leaves_per_band[bi]);
        if leaves.is_empty() {
            continue;
        }
        leaves.sort_unstable_by_key(|&(tx, ty)| (ty, tx));
        leaves.dedup();
        ensure!(
            boundary.raw_reads + leaves.len() <= 16384,
            "source summary read budget exceeded"
        );
        interior_leaves_read += leaves.len();
        for &coord in &leaves {
            unique_straddling_tiles.insert(coord);
        }

        let mut tasks = Vec::with_capacity(leaves.len());
        let (nx0, _, base0) = layout.levels[0];
        for &(tx, ty) in &leaves {
            let rec = base0 + ty * nx0 + tx;
            let [x0, y0, x1, y1] = layout.bounds(&meta.grid, rec)?;
            let (w, h) = (x1 - x0, y1 - y0);
            let spans = (0..h)
                .map(|r| Span {
                    row: r,
                    start: 0,
                    end: w,
                })
                .collect();
            tasks.push(crate::source::NativeTileTask {
                tile_y: ty,
                tile_x: tx,
                x: x0,
                y: y0,
                width: w,
                height: h,
                spans,
                cells: Vec::new(),
            });
        }
        if let Some(mut reduction) = source.reduce_native_tiles(
            &tasks,
            &[band_id],
            None,
            &q_only_opts,
            READ_BYTES,
            0,
            threads,
            cancel,
        )? {
            boundary.raw_reads += reduction.tiles_read;
            boundary.raw_tiles += reduction.tiles_read;
            boundary.decoded = boundary.decoded.saturating_add(reduction.decoded_bytes);
            boundary.read_decode_ms += reduction.read_decode_ms;
            if let Some(mut q_acc) = reduction.accumulators.pop() {
                q_acc.check_error()?;
                if let (Some(dst_ext), Some(src_ext)) =
                    (&mut accumulators[bi].extensions, q_acc.extensions.take())
                {
                    dst_ext.samples.extend(src_ext.samples);
                    if dst_ext.samples.len() >= 131_072 {
                        dst_ext.compact_unweighted_samples();
                    }
                }
            }
        } else {
            for t in &tasks {
                check_cancel(cancel)?;
                let (raster, m) = source.read_selected_window_cancellable(
                    t.x,
                    t.y,
                    t.width,
                    t.height,
                    &[band_id],
                    READ_BYTES,
                    cancel,
                )?;
                boundary.raw_reads += 1;
                boundary.raw_tiles += 1;
                boundary.read_decode_ms += m.read_decode_ms;
                if let Some(ext) = &mut accumulators[bi].extensions {
                    let b = &raster.bands[0];
                    for (&v, &ok) in b.values.iter().zip(&b.valid) {
                        if ok {
                            ext.add_unweighted_count(v, 1);
                        }
                    }
                    ext.check_error()?;
                }
            }
        }
    }
    let straddling_spatial_tiles = unique_straddling_tiles.len();
    let avoided_leaves = total_inside_leaves.saturating_sub(straddling_spatial_tiles);
    let avoided_band_leaves = total_inside_leaves
        .saturating_mul(bands.len())
        .saturating_sub(interior_leaves_read);

    source.verify_immutable()?;
    let results = accumulators
        .into_iter()
        .zip(&bands)
        .map(|(acc, &bi)| {
            acc.finish_cancellable(
                bi,
                selected.value(),
                predicate.polygon_area(),
                intersecting,
                meta.bands[bi].unit.clone(),
                options,
                cancel,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"bands":results,"grid":meta.grid,"source_id":meta.source_id,"mode":"native_grid_planar","precision":"f64_compensated","strategy":"source_stored_hierarchy","plan_reused":false,
        "work":{"candidate_tiles":candidates,"summary_nodes":nodes,"summary_records_read":summary_reads,"summary_tiles":avoided_leaves,"raw_tiles":boundary.raw_tiles,"boundary_tiles":boundary_only_tiles,"straddling_interior_tiles":straddling_spatial_tiles,"straddling_interior_band_leaves":interior_leaves_read,"raw_positive_cells":boundary.raw_cells,"boundary_read_ahead":false,"boundary_preparation_calls":0,"boundary_queue_peak_leaves":0,"boundary_queue_peak_capacity_bytes":0,"eligible_raw_interior_tiles_avoided":avoided_leaves,"eligible_raw_band_leaves_avoided":avoided_band_leaves,"buffer_bound_bytes":memory_bound,"full_resolution_plan":false,"band_groups":bands.len().div_ceil(20)},
        "streaming":{"tiles_read":boundary.raw_reads,"decoded_value_bytes":boundary.decoded,"cache_resident_bytes":cache.bytes(),"cache_budget_bytes":cache.limit(),"tile_size":layout.tile_edge},
        "timing_ms":{"source_open":open_ms,"read_decode":boundary.read_decode_ms,"normalization":boundary.normalization_ms,"boundary_planning":0.0,"boundary_preparation":0.0,"total":started.elapsed().as_secs_f64()*1000.+open_ms}}),
    )
}

#[cfg(test)]
mod boundary_queue_tests {
    use super::*;
    #[test]
    fn pair_projection_checks_read_and_decoded_limits_before_prefetch() {
        let windows = [[0, 0, 128, 128], [128, 0, 128, 128]];
        let bytes = 2 * 128 * 128 * 40 * 8;
        let at_limit = BoundaryReadState {
            raw_reads: 16382,
            decoded: (2 << 30) - bytes,
            ..Default::default()
        };
        assert!(boundary_pair_quota_fits(&at_limit, &windows, 40));
        let reads = BoundaryReadState {
            raw_reads: 16383,
            ..Default::default()
        };
        assert!(!boundary_pair_quota_fits(&reads, &windows, 40));
        let decoded = BoundaryReadState {
            decoded: at_limit.decoded + 1,
            ..Default::default()
        };
        assert!(!boundary_pair_quota_fits(&decoded, &windows, 40));
        let overflow = [[0, 0, usize::MAX, usize::MAX], [0, 0, 1, 1]];
        assert!(!boundary_pair_quota_fits(
            &BoundaryReadState::default(),
            &overflow,
            64
        ));
    }
}
