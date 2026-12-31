//! Native GeoParquet 2.0 and 1.x joint vector-raster zonal statistics engine.
//!
//! Feature-gated behind `--features geoparquet` so default and minimal pure-Rust
//! builds incur zero Parquet/Arrow crate overhead.
//!
//! Reuses [`crate::geoparquet_io`] for metadata/CRS/edge discovery, bounded
//! footer caching, coalesced version-consistent HTTP range reads, row-group and
//! page-level bbox pruning, zero-allocation 2D WKB validation/bbox rejection,
//! and GeoParquet 2.0 writing.

use crate::{
    aggregate::{Acc, Options},
    arrow_abi::ColumnarBatchTable,
    batch::{self, Budget, JobSpec, OutputMode, Schedule, Slice, WindowPolicy, Zone, ZoneShortcut},
    geoparquet_io::{
        Bbox2D, DEFAULT_COALESCE_GAP_BYTES, DEFAULT_MAX_COALESCED_BYTES, DiscoveredGeomColumn,
        GeoParquet2Writer, GeoParquetReaderSource, ResolvedCrs, WkbGeomKind,
        collect_projected_ranges, complement_row_ranges, current_peak_rss_bytes, extract_id_string,
        extract_wkb_slice, leaf_indices_for_roots, load_page_indexes_for_active,
        make_geoarrow_wkb_field, normalize_wkb_array_to_binary, open_geoparquet_dataset,
        prune_pages_for_row_group, prune_row_groups_by_bbox, row_ranges_to_selection,
        select_geometry_column, transform_bbox_conservatively, validate_planar_wkb_column,
        wkb_fast_inspect_2d,
    },
    model::{Grid, check_cancel},
    session::Session,
    source::{SourceSpec, WindowSource},
    tile_cache::TileCache,
};
use anyhow::{Context, Result, ensure};
use arrow_array::{
    Array, ArrayRef, RecordBatch, UInt32Array,
    builder::{Float64Builder, StringBuilder, UInt32Builder, UInt64Builder},
};
use arrow_schema::{DataType, Field, Schema, SchemaRef};
use parquet::{
    arrow::{
        ProjectionMask,
        arrow_reader::{ArrowReaderMetadata, ParquetRecordBatchReaderBuilder},
    },
    file::metadata::ParquetMetaData,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

// Re-export shared inspection & telemetry types so public Rust imports remain stable.
pub use crate::geoparquet_io::{
    GeoParquetInfo, GeometryColumnInfo, RemoteIoTelemetry, inspect_geoparquet,
};

/// Execution strategy for combining GeoParquet vector batches with Skarve's
/// shared-scan raster execution.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStrategy {
    /// Budget-aware automatic planner: selects `SharedScan` (1x tile reads)
    /// when all active zones fit safely inside the declared memory budget, or
    /// bounded `Streaming` with calibrated batch sizing and `TileCache` reuse
    /// otherwise. Never auto-selects experimental `HybridSpatial`.
    #[default]
    Auto,
    /// Materialize all active (non-pruned) zones into one global shared-scan
    /// `batch::Job` so every touched raster tile is read at most once. Falls
    /// back safely by recursive batch splitting if an unexpected pathological
    /// batch exceeds memory budgets.
    SharedScan,
    /// Stream row groups in budget-bounded `batch_size` chunks, reusing the
    /// session `TileCache` across batches to strictly bound peak memory.
    Streaming,
    /// **Experimental**: Order active row groups by Morton (Z-order) centroid
    /// of their spatial bounding boxes to improve raster tile locality across
    /// batches when input row groups are spatially unsorted, while preserving
    /// exact original input row order in the output. Requires holding reordered
    /// row-group results until emission; never selected automatically by `Auto`.
    HybridSpatial,
}

/// Configuration for a direct GeoParquet zonal statistics job.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct GeoParquetJob {
    /// Raster path/URL or full `SourceSpec` JSON.
    pub raster: String,
    /// Path or HTTP(S) URL to input GeoParquet 2.0 or 1.x file.
    pub zones: String,
    /// Explicit geometry column name; auto-discovered when `None`.
    pub geometry_column: Option<String>,
    /// Optional zone identifier column name (falls back to synthetic `z0..zN`).
    pub id_column: Option<String>,
    /// Additional input attribute columns to preserve in the output.
    pub passthrough_columns: Vec<String>,
    /// Statistics to compute (empty uses default sum, support, mean, min, max, count).
    pub statistics: Vec<String>,
    /// Zero-based raster bands (empty selects all bands).
    pub bands: Vec<usize>,
    /// Explicit CRS override (required if input CRS is unknown/`srid:0`/`null`).
    pub crs: Option<String>,
    /// Explicitly opt into CRS reprojection when zone CRS differs from raster CRS.
    pub reproject: bool,
    /// Allow rotated/sheared/south-up raster affine grids.
    pub allow_rotated: bool,
    /// Optional output `.parquet` file path. When `None`, results are returned in memory.
    pub output: Option<String>,
    /// When `true` and `output` is set (or Arrow export requested), retains
    /// the original geometry column with native `GEOMETRY` type +
    /// `GeospatialStatistics` + `geo` v2.0.0 metadata.
    pub include_geometry: bool,
    /// Execution strategy (`auto`, `shared_scan`, `streaming`, `hybrid_spatial`).
    pub strategy: ExecutionStrategy,
    /// Target rows per processing batch in streaming/hybrid modes (automatically
    /// clamped downward when memory budgets require smaller batches).
    pub batch_size: usize,
    /// Enable conservative CRS-aware row-group spatial pruning (default `true`).
    pub prune_row_groups: bool,
    /// Enable conservative page-level bbox pruning via Parquet Page Index when
    /// `covering.bbox` is available (default `true`).
    pub prune_pages: bool,
    /// Gap threshold in bytes for adaptive HTTP range coalescing (default 64 KiB).
    pub coalesce_gap_bytes: u64,
    /// ZSTD compression level for output Parquet files (default 3; 1-22).
    pub zstd_level: i32,
    /// Output Parquet max row group size (default 65_536).
    pub output_row_group_size: usize,
    /// Optional tile cache limit in bytes for streaming/hybrid reuse (default 64 MiB).
    pub tile_cache_bytes: usize,
    /// Bounded memory/work budgets forwarded to Skarve's batch engine.
    pub budget: Budget,
}

impl Default for GeoParquetJob {
    fn default() -> Self {
        Self {
            raster: String::new(),
            zones: String::new(),
            geometry_column: None,
            id_column: None,
            passthrough_columns: Vec::new(),
            statistics: Vec::new(),
            bands: Vec::new(),
            crs: None,
            reproject: false,
            allow_rotated: false,
            output: None,
            include_geometry: false,
            strategy: ExecutionStrategy::Auto,
            batch_size: 16_384,
            prune_row_groups: true,
            prune_pages: true,
            coalesce_gap_bytes: DEFAULT_COALESCE_GAP_BYTES,
            zstd_level: 3,
            output_row_group_size: 65_536,
            tile_cache_bytes: 64 << 20,
            budget: Budget::default(),
        }
    }
}

/// Detailed timing, pruning, budget-planning, and I/O telemetry for a
/// GeoParquet execution.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GeoParquetMetrics {
    pub geoparquet_version: Option<String>,
    pub native_geometry_type: bool,
    pub geometry_column: String,
    pub zone_crs: String,
    pub raster_crs: String,
    pub reprojected: bool,
    pub strategy_requested: ExecutionStrategy,
    pub strategy_used: ExecutionStrategy,
    pub experimental_strategy: bool,
    pub planner_reason: String,
    pub effective_batch_size: usize,
    pub max_safe_shared_zones: usize,
    pub adaptive_fallbacks: usize,
    pub row_groups_total: usize,
    pub row_groups_read: usize,
    pub row_groups_pruned: usize,
    pub pages_total: usize,
    pub pages_pruned: usize,
    pub zones_total: usize,
    pub zones_pruned: usize,
    pub zones_page_pruned: usize,
    pub zones_bbox_rejected: usize,
    pub zones_evaluated: usize,
    pub zones_null_or_empty: usize,
    pub output_rows: usize,
    pub bands_count: usize,
    pub windows_read: usize,
    pub decoded_cache_hits: usize,
    pub summarized_polygon_tiles: usize,
    /// Peak internal working bytes tracked by Skarve's bounded batch engine
    /// (distinct from OS process RSS).
    pub peak_tracked_bytes: usize,
    /// OS-reported process peak RSS (`VmHWM` on Linux / `ru_maxrss` on Unix),
    /// including allocator arenas and runtime libraries.
    pub process_peak_rss_bytes: Option<u64>,
    pub metadata_ms: f64,
    pub planning_ms: f64,
    pub vector_read_ms: f64,
    pub raster_exec_ms: f64,
    pub write_ms: f64,
    pub total_ms: f64,
    pub vector_network_requests: u64,
    pub vector_network_bytes: u64,
    pub vector_remote_io: RemoteIoTelemetry,
    pub raster_network_requests: u64,
    pub raster_network_bytes: u64,
}

/// Output of [`cleave_geoparquet`].
pub struct GeoParquetResult {
    /// Output Arrow schema (including passthrough and geometry fields if requested).
    pub schema: SchemaRef,
    /// Output Arrow `RecordBatch`es (populated when `job.output` is `None` and
    /// full batches are needed).
    pub batches: Vec<RecordBatch>,
    /// Output flat `ColumnarBatchTable` (populated when `job.output` is `None` and
    /// `return_columnar` is requested for Arrow C Data Interface export).
    pub columnar: Option<ColumnarBatchTable>,
    /// Detailed execution, pruning, budget-planning, and I/O telemetry.
    pub metrics: GeoParquetMetrics,
}

// ============================================================================
// Raster Extent Projection & Morton Ordering
// ============================================================================

fn compute_raster_extent_in_zone_crs(
    grid: &Grid,
    zone_crs: &str,
    reproject: bool,
) -> Option<Bbox2D> {
    let w = grid.width as f64;
    let h = grid.height as f64;
    let corners = [
        grid.pixel_to_world(0.0, 0.0),
        grid.pixel_to_world(w, 0.0),
        grid.pixel_to_world(w, h),
        grid.pixel_to_world(0.0, h),
    ];
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for (x, y) in corners {
        xmin = xmin.min(x);
        ymin = ymin.min(y);
        xmax = xmax.max(x);
        ymax = ymax.max(y);
    }
    let raster_bb = Bbox2D {
        xmin,
        ymin,
        xmax,
        ymax,
    };
    if !raster_bb.is_valid() {
        return None;
    }
    if crate::geometry::crs_equivalent(zone_crs, &grid.crs) == Some(true) {
        return Some(raster_bb);
    }
    if !reproject {
        return None;
    }
    transform_bbox_conservatively(raster_bb, &grid.crs, zone_crs)
}

fn morton_code_u32(x_norm: f64, y_norm: f64) -> u64 {
    fn spread(mut v: u64) -> u64 {
        v &= 0x0000_0000_ffff_ffff;
        v = (v | (v << 16)) & 0x0000_ffff_0000_ffff;
        v = (v | (v << 8)) & 0x00ff_00ff_00ff_00ff;
        v = (v | (v << 4)) & 0x0f0f_0f0f_0f0f_0f0f;
        v = (v | (v << 2)) & 0x3333_3333_3333_3333;
        v = (v | (v << 1)) & 0x5555_5555_5555_5555;
        v
    }
    let ix = (x_norm.clamp(0.0, 1.0) * 65535.0) as u64;
    let iy = (y_norm.clamp(0.0, 1.0) * 65535.0) as u64;
    spread(ix) | (spread(iy) << 1)
}

// ============================================================================
// Priority 1 & 5: Budget-Aware Execution Planner & Safe Calibrated Budgets
// ============================================================================

struct ExecutionPlan {
    strategy_used: ExecutionStrategy,
    effective_batch_size: usize,
    max_safe_shared_zones: usize,
    reason: String,
    effective_tile_cache_bytes: usize,
}

fn prepare_exec_options(options: &Options) -> (Options, OutputMode) {
    let mut exec_options = options.clone();
    let is_numeric_eligible = exec_options.weight_band.is_none()
        && !exec_options.has_new_reducers()
        && exec_options.histogram_edges.is_none();
    let output_mode = if is_numeric_eligible {
        exec_options.statistics = Some(
            ["sum", "support", "mean", "min", "max", "count"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        OutputMode::Numeric
    } else {
        OutputMode::Full
    };
    (exec_options, output_mode)
}

fn estimate_output_row_charge(num_bands: usize, output_mode: OutputMode) -> usize {
    match output_mode {
        // Matches ReadyRow::Numeric::output_charge in src/batch.rs (~1,720 B base + ~930 B/band)
        // with ~30% safety headroom so calibrated batches never trigger spurious adaptive splits.
        OutputMode::Numeric => 2304usize.saturating_add(num_bands.saturating_mul(1280)),
        // JSON Value mode holds significantly larger per-zone objects.
        OutputMode::Full => 4608usize.saturating_add(num_bands.saturating_mul(3072)),
    }
}

/// Inspect active Parquet row-group byte statistics, raster tile layout,
/// selected reducers, attribute sizes, concurrency, and caller memory budgets
/// to derive a provably safe shared-scan capacity and bounded streaming batch
/// size.
#[allow(clippy::too_many_arguments)]
fn plan_execution(
    job: &GeoParquetJob,
    parquet_meta: &ParquetMetaData,
    geom_col: &DiscoveredGeomColumn,
    active_rgs: &[usize],
    active_rows_total: usize,
    active_leaves: &[usize],
    raster_source: &dyn WindowSource,
    options: &Options,
    num_bands: usize,
    session_available: usize,
) -> Result<ExecutionPlan> {
    let (exec_options, output_mode) = prepare_exec_options(options);
    let working_bytes = job.budget.working_bytes.min(session_available).max(4 << 20);
    let source_retained = raster_source.retained_memory_bound();
    let acc_per_zone = Acc::retained_bytes(&exec_options)?
        .saturating_mul(num_bands.max(1))
        .max(512);
    let acc_transient = Acc::transient_bytes(&exec_options);
    let output_per_zone = estimate_output_row_charge(num_bands.max(1), output_mode);

    // Measure actual average uncompressed WKB and projected attribute bytes per active zone.
    let mut total_geom_uncompressed = 0u64;
    let mut total_attr_uncompressed = 0u64;
    for &rg_idx in active_rgs {
        let rg = parquet_meta.row_group(rg_idx);
        total_geom_uncompressed = total_geom_uncompressed
            .saturating_add(rg.column(geom_col.leaf_index).uncompressed_size().max(0) as u64);
        for &leaf in active_leaves {
            if leaf != geom_col.leaf_index {
                total_attr_uncompressed = total_attr_uncompressed
                    .saturating_add(rg.column(leaf).uncompressed_size().max(0) as u64);
            }
        }
    }
    let denom = (active_rows_total.max(1)) as u64;
    let avg_wkb_bytes = (total_geom_uncompressed / denom).max(96) as usize;
    let avg_attr_bytes = (total_attr_uncompressed / denom) as usize;

    // Estimate compiled geometry footprint per zone from WKB vertex complexity
    // (16 bytes per 2D vertex) and raster tile overlap.
    let est_vertices = (avg_wkb_bytes / 16).max(4);
    let grid = &raster_source.metadata().grid;
    let raster_tiles_total = grid
        .width
        .div_ceil(256)
        .saturating_mul(grid.height.div_ceil(256))
        .max(1);
    let est_tiles_touched = (2usize.saturating_add(est_vertices / 48))
        .min(raster_tiles_total)
        .min(128);
    // Each touched tile charges ~1024 B selection + 512 B tile map + ~48 B per boundary cell/span.
    let est_compiled_geom_per_zone = avg_wkb_bytes
        .saturating_add(est_tiles_touched.saturating_mul(1536))
        .saturating_add(est_vertices.saturating_mul(32))
        .max(2048);

    // Parallel compilation wave scratch overhead (compile_geometry requires >=2 MiB/worker).
    let threads = crate::parallel::effective_threads(None).max(1);
    let parallel_headroom = threads.saturating_sub(1).saturating_mul(2 << 20);

    // Fixed budget terms required by batch::Job::ensure_geometry.
    let effective_tile_bytes = job.budget.tile_bytes.min(working_bytes / 4).max(512 * 1024);
    let fixed_base = effective_tile_bytes
        .saturating_add(source_retained)
        .saturating_add(acc_transient)
        .saturating_add(131_072);
    let min_feasible_working = fixed_base.saturating_add(1 << 20);
    ensure!(
        working_bytes >= min_feasible_working,
        "working_bytes ({working_bytes}) is below minimum feasible budget ({min_feasible_working}) required for raster source retained memory ({source_retained}) plus tile and output buffers"
    );
    let usable_working = working_bytes.saturating_sub(fixed_base);

    // Limit 1: Total batch working memory (acc + 3*output + compiled_geom <= 75% usable_working).
    let per_zone_working = acc_per_zone
        .saturating_add(output_per_zone.saturating_mul(3))
        .saturating_add(est_compiled_geom_per_zone);
    let max_by_working = usable_working
        .saturating_mul(75)
        .checked_div(100)
        .unwrap_or(0)
        .checked_div(per_zone_working.max(1))
        .unwrap_or(1);

    // Limit 2: Compiled geometry budget (accounting for parallel wave headroom).
    let effective_geom_cap = job
        .budget
        .geometry_bytes
        .min(usable_working / 2)
        .saturating_sub(parallel_headroom.min(usable_working / 8));
    let max_by_geom = effective_geom_cap
        .saturating_mul(75)
        .checked_div(100)
        .unwrap_or(0)
        .checked_div(est_compiled_geom_per_zone.max(1))
        .unwrap_or(1);

    // Limit 3: Output ring buffer budget (batch::Job caps output_bytes at 256 MiB and
    // charges 3*output_bytes against working_bytes).
    let max_output_cap = (128usize << 20).min(usable_working / 4).max(256 * 1024);
    let max_by_output = max_output_cap
        .saturating_mul(85)
        .checked_div(100)
        .unwrap_or(0)
        .checked_div(output_per_zone.max(1))
        .unwrap_or(1);

    // Limit 4: Arrow RecordBatch + attribute + raw WKB retention outside batch::Job
    // (especially important when attributes are large, e.g., 16 KiB/row, or include_geometry=true).
    let retained_input_per_zone = avg_wkb_bytes
        .saturating_add(avg_attr_bytes)
        .saturating_add(if job.include_geometry {
            avg_wkb_bytes
        } else {
            0
        })
        .saturating_add(128);
    let max_by_input = (working_bytes / 4)
        .checked_div(retained_input_per_zone.max(1))
        .unwrap_or(1);

    let max_safe_shared_zones = max_by_working
        .min(max_by_geom)
        .min(max_by_output)
        .min(max_by_input)
        .max(1);

    let (strategy_used, reason) = match job.strategy {
        ExecutionStrategy::Auto => {
            if active_rows_total == 0 {
                (
                    ExecutionStrategy::SharedScan,
                    "all row groups pruned; zero active zones".to_owned(),
                )
            } else if active_rows_total <= max_safe_shared_zones {
                (
                    ExecutionStrategy::SharedScan,
                    format!(
                        "active_zones={active_rows_total} <= max_safe_shared={max_safe_shared_zones} \
                         (working={working_bytes}B, avg_wkb={avg_wkb_bytes}B, avg_attr={avg_attr_bytes}B, \
                         bands={num_bands}, threads={threads}); preserves 1x tile reads"
                    ),
                )
            } else {
                (
                    ExecutionStrategy::Streaming,
                    format!(
                        "active_zones={active_rows_total} > max_safe_shared={max_safe_shared_zones} \
                         (working={working_bytes}B, avg_wkb={avg_wkb_bytes}B, avg_attr={avg_attr_bytes}B, \
                         bands={num_bands}, threads={threads}); switching to bounded streaming with TileCache reuse"
                    ),
                )
            }
        }
        ExecutionStrategy::SharedScan => (
            ExecutionStrategy::SharedScan,
            format!(
                "explicit shared_scan (estimated safe capacity={max_safe_shared_zones}; adaptive split armed)"
            ),
        ),
        ExecutionStrategy::Streaming => (
            ExecutionStrategy::Streaming,
            format!(
                "explicit streaming (batch clamped to safe budget capacity={max_safe_shared_zones})"
            ),
        ),
        ExecutionStrategy::HybridSpatial => (
            ExecutionStrategy::HybridSpatial,
            format!(
                "explicit experimental hybrid_spatial (Morton row-group order; batch clamped to {max_safe_shared_zones})"
            ),
        ),
    };

    // Always clamp streaming/hybrid batch size to max_safe_shared_zones so user-supplied
    // batch_size cannot blow a constrained working_bytes budget.
    let effective_batch_size = job.batch_size.min(max_safe_shared_zones).max(1);

    // Calibrate tile_cache_bytes so it stays bounded relative to working_bytes and session limits.
    let effective_tile_cache_bytes = job
        .tile_cache_bytes
        .min(crate::tile_cache::MAX_CACHE_BYTES)
        .min(working_bytes / 2);

    Ok(ExecutionPlan {
        strategy_used,
        effective_batch_size,
        max_safe_shared_zones,
        reason,
        effective_tile_cache_bytes,
    })
}

/// Calibrate `batch::Budget` for a concrete batch of `n_zones` so `batch::Job::new`
/// and `batch::Job::ensure_geometry` invariants always hold within the caller's
/// `working_bytes` ceiling.
fn calibrate_batch_budget(
    raw: &Budget,
    n_zones: usize,
    num_bands: usize,
    exec_options: &Options,
    output_mode: OutputMode,
    source_retained: usize,
) -> Result<Budget> {
    let mut b = raw.clone();
    ensure!(
        b.working_bytes >= (2 << 20),
        "working_bytes ({}) is below minimum 2 MiB required for bounded batch execution",
        b.working_bytes
    );
    let acc_bytes = Acc::retained_bytes(exec_options)?
        .saturating_mul(num_bands.max(1))
        .saturating_mul(n_zones.max(1))
        .saturating_add(Acc::transient_bytes(exec_options));
    let output_needed = estimate_output_row_charge(num_bands.max(1), output_mode)
        .saturating_mul(n_zones.max(1))
        .saturating_add(65_536) // descriptor_charge headroom
        .max(256 * 1024);

    // Respect caller ceilings while guaranteeing subdivisions satisfy:
    //   tile + output + geometry + spec(4096) + reserve(32 KiB) < working_bytes
    //   acc + tile + 3*output + spec + reserve + source_retained <= working_bytes
    let fixed_small = 65_536usize;
    b.tile_bytes = b.tile_bytes.min(b.working_bytes / 4).max(512 * 1024);
    let rem_for_out = b
        .working_bytes
        .saturating_sub(acc_bytes)
        .saturating_sub(b.tile_bytes)
        .saturating_sub(source_retained)
        .saturating_sub(fixed_small)
        .saturating_sub(512 * 1024); // leave room for compiled geometry
    let max_out = (rem_for_out / 3).min(256 << 20).max(65_536);
    b.output_bytes = output_needed.min(max_out).max(65_536);

    let max_geom = b
        .working_bytes
        .saturating_sub(b.tile_bytes)
        .saturating_sub(b.output_bytes)
        .saturating_sub(fixed_small);
    b.geometry_bytes = b
        .geometry_bytes
        .min(max_geom.saturating_sub(65_536))
        .max(128 * 1024);
    Ok(b)
}

fn is_budget_error(err: &anyhow::Error) -> bool {
    let msg = format!("{err:#}").to_ascii_lowercase();
    msg.contains("budget")
        || msg.contains("exceeds remaining")
        || msg.contains("exceed working")
        || msg.contains("output buffer")
        || msg.contains("selection allocation")
}

// ============================================================================
// Output Schema & Batch Construction
// ============================================================================

fn build_output_schema(
    input_schema: &SchemaRef,
    geom_col: &DiscoveredGeomColumn,
    zone_crs: &ResolvedCrs,
    id_column: Option<&str>,
    passthrough_columns: &[String],
    include_geometry: bool,
) -> Result<SchemaRef> {
    let mut fields: Vec<Field> = Vec::new();
    let id_in_passthrough = id_column.is_some_and(|id| passthrough_columns.iter().any(|p| p == id));
    if !id_in_passthrough {
        fields.push(Field::new("zone_id", DataType::Utf8, false));
    }
    for col in passthrough_columns {
        let f = input_schema.field_with_name(col).with_context(|| {
            format!("passthrough column '{col}' not found in GeoParquet schema")
        })?;
        fields.push(f.clone());
    }
    if include_geometry {
        fields.push(make_geoarrow_wkb_field(&geom_col.name, zone_crs));
    }
    fields.push(Field::new("band", DataType::UInt32, false));
    fields.push(Field::new("status", DataType::Utf8, false));
    fields.push(Field::new("fractional_sum", DataType::Float64, true));
    fields.push(Field::new(
        "covered_cell_equivalents",
        DataType::Float64,
        false,
    ));
    fields.push(Field::new(
        "selected_cell_equivalents",
        DataType::Float64,
        false,
    ));
    fields.push(Field::new("valid_cell_count", DataType::UInt64, false));
    fields.push(Field::new(
        "coverage_weighted_mean",
        DataType::Float64,
        true,
    ));
    fields.push(Field::new("min", DataType::Float64, true));
    fields.push(Field::new("max", DataType::Float64, true));
    fields.push(Field::new("variance", DataType::Float64, true));
    fields.push(Field::new("stddev", DataType::Float64, true));
    fields.push(Field::new("median", DataType::Float64, true));

    Ok(Arc::new(Schema::new(fields)))
}

fn repeat_array_per_band(array: &ArrayRef, bands_count: usize) -> Result<ArrayRef> {
    if bands_count == 1 {
        return Ok(Arc::clone(array));
    }
    let n = array.len();
    let mut indices = Vec::with_capacity(n * bands_count);
    for r in 0..n {
        for _ in 0..bands_count {
            indices.push(r as u32);
        }
    }
    let idx_arr = UInt32Array::from(indices);
    arrow_select::take::take(array.as_ref(), &idx_arr, None)
        .context("failed to repeat passthrough column across bands")
}

fn build_status_table(
    entries: &[(String, &'static str)],
    output_bands: &[usize],
) -> ColumnarBatchTable {
    let total = entries.len() * output_bands.len();
    let mut table = ColumnarBatchTable::with_capacity(total);
    for (zid, status) in entries {
        for &b in output_bands {
            table.zone_ids.push(zid.clone());
            table.slice_ids.push("s0".to_owned());
            table.bands.push(b as u32);
            table.status.push(status);
            table.fractional_sum.push(0.0);
            table.covered_cell_equivalents.push(0.0);
            table.selected_cell_equivalents.push(0.0);
            table.valid_cell_count.push(0);
            table.coverage_weighted_mean.push(None);
            table.min.push(None);
            table.max.push(None);
            table.variance.push(None);
            table.stddev.push(None);
            table.median.push(None);
        }
    }
    table
}

fn build_outside_table(zone_ids: &[String], output_bands: &[usize]) -> ColumnarBatchTable {
    let entries: Vec<(String, &'static str)> =
        zone_ids.iter().map(|z| (z.clone(), "outside")).collect();
    build_status_table(&entries, output_bands)
}

#[allow(clippy::too_many_arguments)]
fn combine_batch_and_stats(
    out_schema: &SchemaRef,
    input_batch: &RecordBatch,
    geom_col_name: &str,
    id_column: Option<&str>,
    passthrough_columns: &[String],
    include_geometry: bool,
    bands_count: usize,
    stats: &ColumnarBatchTable,
) -> Result<RecordBatch> {
    let mut cols: Vec<ArrayRef> = Vec::with_capacity(out_schema.fields().len());
    let id_in_passthrough = id_column.is_some_and(|id| passthrough_columns.iter().any(|p| p == id));
    if !id_in_passthrough {
        let mut b = StringBuilder::with_capacity(stats.len(), stats.len() * 12);
        for zid in &stats.zone_ids {
            b.append_value(zid);
        }
        cols.push(Arc::new(b.finish()));
    }
    for col in passthrough_columns {
        let idx = input_batch
            .schema()
            .index_of(col)
            .with_context(|| format!("missing projected passthrough column '{col}'"))?;
        cols.push(repeat_array_per_band(input_batch.column(idx), bands_count)?);
    }
    if include_geometry {
        let idx = input_batch
            .schema()
            .index_of(geom_col_name)
            .with_context(|| format!("missing projected geometry column '{geom_col_name}'"))?;
        let norm = normalize_wkb_array_to_binary(input_batch.column(idx))?;
        cols.push(repeat_array_per_band(&norm, bands_count)?);
    }
    let mut band_b = UInt32Builder::with_capacity(stats.len());
    let mut status_b = StringBuilder::with_capacity(stats.len(), stats.len() * 8);
    let mut sum_b = Float64Builder::with_capacity(stats.len());
    let mut cov_b = Float64Builder::with_capacity(stats.len());
    let mut sel_b = Float64Builder::with_capacity(stats.len());
    let mut cnt_b = UInt64Builder::with_capacity(stats.len());
    let mut mean_b = Float64Builder::with_capacity(stats.len());
    let mut min_b = Float64Builder::with_capacity(stats.len());
    let mut max_b = Float64Builder::with_capacity(stats.len());
    let mut var_b = Float64Builder::with_capacity(stats.len());
    let mut std_b = Float64Builder::with_capacity(stats.len());
    let mut med_b = Float64Builder::with_capacity(stats.len());

    for i in 0..stats.len() {
        band_b.append_value(stats.bands[i]);
        status_b.append_value(stats.status[i]);
        sum_b.append_value(stats.fractional_sum[i]);
        cov_b.append_value(stats.covered_cell_equivalents[i]);
        sel_b.append_value(stats.selected_cell_equivalents[i]);
        cnt_b.append_value(stats.valid_cell_count[i]);
        mean_b.append_option(stats.coverage_weighted_mean[i]);
        min_b.append_option(stats.min[i]);
        max_b.append_option(stats.max[i]);
        var_b.append_option(stats.variance[i]);
        std_b.append_option(stats.stddev[i]);
        med_b.append_option(stats.median[i]);
    }
    cols.push(Arc::new(band_b.finish()));
    cols.push(Arc::new(status_b.finish()));
    cols.push(Arc::new(sum_b.finish()));
    cols.push(Arc::new(cov_b.finish()));
    cols.push(Arc::new(sel_b.finish()));
    cols.push(Arc::new(cnt_b.finish()));
    cols.push(Arc::new(mean_b.finish()));
    cols.push(Arc::new(min_b.finish()));
    cols.push(Arc::new(max_b.finish()));
    cols.push(Arc::new(var_b.finish()));
    cols.push(Arc::new(std_b.finish()));
    cols.push(Arc::new(med_b.finish()));

    RecordBatch::try_new(Arc::clone(out_schema), cols)
        .context("failed to assemble output Arrow RecordBatch")
}

// ============================================================================
// Core Joint Vector-Raster Batch Execution (With Safe Adaptive Fallback)
// ============================================================================

#[allow(clippy::too_many_arguments)]
fn execute_zones_batch_once(
    zones: Vec<Zone>,
    source: &dyn WindowSource,
    zone_crs: &str,
    reproject: bool,
    options: &Options,
    num_bands: usize,
    budget: &Budget,
    tile_cache: &mut TileCache,
    cancel: &AtomicBool,
) -> Result<(ColumnarBatchTable, batch::Metrics)> {
    if zones.is_empty() {
        return Ok((
            ColumnarBatchTable::with_capacity(0),
            batch::Metrics::default(),
        ));
    }
    let (exec_options, output_mode) = prepare_exec_options(options);
    let original_ids: Vec<String> = zones.iter().map(|z| z.id.clone()).collect();
    let mut internal_zones = zones;
    for (i, z) in internal_zones.iter_mut().enumerate() {
        z.id = format!("__gp_{i}");
    }
    let calibrated = calibrate_batch_budget(
        budget,
        internal_zones.len(),
        num_bands,
        &exec_options,
        output_mode,
        source.retained_memory_bound(),
    )?;
    let spec = JobSpec {
        zones: internal_zones,
        slices: vec![Slice {
            id: "s0".to_owned(),
            time: None,
            variable: None,
            source: Some("raster".to_owned()),
            spec: None,
            index: None,
            expected_build_id: None,
            bands: if exec_options.bands.is_empty() {
                None
            } else {
                Some(exec_options.bands.clone())
            },
        }],
        crs: zone_crs.to_owned(),
        reproject,
        options: exec_options,
        expression: None,
        mask: None,
        schedule: Schedule::Tile,
        geometry_layout: batch::GeometryLayout::Auto,
        tile_edge: 256,
        window_policy: WindowPolicy::SourceLayout,
        output_mode,
        budget: calibrated,
    };
    let mut job = batch::Job::new(spec, None, 4096, crate::model::MAX_BYTES)?;
    let mut table = job.pull_all_columnar(
        |_slice| Ok(Box::new(batch::BorrowedSource(source)) as Box<dyn WindowSource + '_>),
        cancel,
        tile_cache,
    )?;
    for zid in &mut table.zone_ids {
        if let Some(idx_str) = zid.strip_prefix("__gp_")
            && let Ok(idx) = idx_str.parse::<usize>()
            && let Some(orig) = original_ids.get(idx)
        {
            *zid = orig.clone();
        }
    }
    Ok((table, job.metrics))
}

/// Bounded execution with safe recursive fallback: if a batch (such as an
/// unexpectedly complex or massively overlapping set of polygons) exceeds
/// working/geometry/output budgets, splits the batch in half and retries
/// recursively down to 1 zone while reusing `TileCache` and preserving exact
/// deterministic output and row order.
#[allow(clippy::too_many_arguments)]
fn execute_zones_bounded(
    zones: Vec<Zone>,
    source: &dyn WindowSource,
    zone_crs: &str,
    reproject: bool,
    options: &Options,
    num_bands: usize,
    budget: &Budget,
    tile_cache: &mut TileCache,
    fallback_cache_limit: usize,
    cancel: &AtomicBool,
    adaptive_fallbacks: &mut usize,
) -> Result<(ColumnarBatchTable, batch::Metrics)> {
    if zones.is_empty() {
        return Ok((
            ColumnarBatchTable::with_capacity(0),
            batch::Metrics::default(),
        ));
    }
    // Fast short-circuit: if every zone in this batch was rejected/empty, skip batch::Job!
    if zones.iter().all(|z| z.shortcut != ZoneShortcut::None) {
        let output_bands = options.selected_bands(source.metadata().bands.len());
        let entries: Vec<(String, &'static str)> = zones
            .into_iter()
            .map(|z| {
                let status = if z.shortcut == ZoneShortcut::Empty {
                    "empty"
                } else {
                    "outside"
                };
                (z.id, status)
            })
            .collect();
        return Ok((
            build_status_table(&entries, &output_bands),
            batch::Metrics::default(),
        ));
    }
    let attempt = execute_zones_batch_once(
        zones.clone(),
        source,
        zone_crs,
        reproject,
        options,
        num_bands,
        budget,
        tile_cache,
        cancel,
    );
    match attempt {
        Ok(res) => Ok(res),
        Err(err) if zones.len() > 1 && is_budget_error(&err) => {
            check_cancel(cancel)?;
            *adaptive_fallbacks += 1;
            if tile_cache.limit() == 0 && fallback_cache_limit > 0 {
                let _ = tile_cache.set_limit(fallback_cache_limit);
            }
            let mid = zones.len() / 2;
            let right = zones[mid..].to_vec();
            let left = zones[..mid].to_vec();
            let (mut l_tbl, l_met) = execute_zones_bounded(
                left,
                source,
                zone_crs,
                reproject,
                options,
                num_bands,
                budget,
                tile_cache,
                fallback_cache_limit,
                cancel,
                adaptive_fallbacks,
            )?;
            let (r_tbl, r_met) = execute_zones_bounded(
                right,
                source,
                zone_crs,
                reproject,
                options,
                num_bands,
                budget,
                tile_cache,
                fallback_cache_limit,
                cancel,
                adaptive_fallbacks,
            )?;
            append_columnar_table(&mut l_tbl, r_tbl);
            let mut merged = l_met;
            merged.windows_read += r_met.windows_read;
            merged.decoded_cache_hits += r_met.decoded_cache_hits;
            merged.summarized_polygon_tiles += r_met.summarized_polygon_tiles;
            merged.peak_tracked_bytes = merged.peak_tracked_bytes.max(r_met.peak_tracked_bytes);
            Ok((l_tbl, merged))
        }
        Err(err) => Err(err),
    }
}

fn append_columnar_table(dst: &mut ColumnarBatchTable, src: ColumnarBatchTable) {
    dst.zone_ids.extend(src.zone_ids);
    dst.slice_ids.extend(src.slice_ids);
    dst.bands.extend(src.bands);
    dst.status.extend(src.status);
    dst.fractional_sum.extend(src.fractional_sum);
    dst.covered_cell_equivalents
        .extend(src.covered_cell_equivalents);
    dst.selected_cell_equivalents
        .extend(src.selected_cell_equivalents);
    dst.valid_cell_count.extend(src.valid_cell_count);
    dst.coverage_weighted_mean
        .extend(src.coverage_weighted_mean);
    dst.min.extend(src.min);
    dst.max.extend(src.max);
    dst.variance.extend(src.variance);
    dst.stddev.extend(src.stddev);
    dst.median.extend(src.median);
}

fn slice_columnar_table(
    src: &ColumnarBatchTable,
    range: std::ops::Range<usize>,
) -> ColumnarBatchTable {
    ColumnarBatchTable {
        zone_ids: src.zone_ids[range.clone()].to_vec(),
        slice_ids: src.slice_ids[range.clone()].to_vec(),
        bands: src.bands[range.clone()].to_vec(),
        status: src.status[range.clone()].to_vec(),
        fractional_sum: src.fractional_sum[range.clone()].to_vec(),
        covered_cell_equivalents: src.covered_cell_equivalents[range.clone()].to_vec(),
        selected_cell_equivalents: src.selected_cell_equivalents[range.clone()].to_vec(),
        valid_cell_count: src.valid_cell_count[range.clone()].to_vec(),
        coverage_weighted_mean: src.coverage_weighted_mean[range.clone()].to_vec(),
        min: src.min[range.clone()].to_vec(),
        max: src.max[range.clone()].to_vec(),
        variance: src.variance[range.clone()].to_vec(),
        stddev: src.stddev[range.clone()].to_vec(),
        median: src.median[range].to_vec(),
    }
}

#[derive(Default)]
struct ZoneExtractCounts {
    evaluated: usize,
    null_or_empty: usize,
    bbox_rejected: usize,
    page_pruned: usize,
}

/// Convert a single RecordBatch's geometry/ID columns into Skarve `Zone`s,
/// applying conservative per-zone zero-allocation 2D WKB bbox rejection when
/// `raster_extent` is available (while still failing closed on non-polygon,
/// non-2D, or malformed WKB).
#[allow(clippy::too_many_arguments)]
fn extract_zones_from_batch(
    rb: &RecordBatch,
    geom_col_name: &str,
    id_column: Option<&str>,
    base_row: usize,
    raster_extent: Option<Bbox2D>,
    skip_page_row_mask: Option<&[bool]>,
) -> Result<(Vec<Zone>, ZoneExtractCounts)> {
    let g_idx = rb.schema().index_of(geom_col_name)?;
    let g_arr = rb.column(g_idx);
    let id_arr = id_column
        .and_then(|c| rb.schema().index_of(c).ok())
        .map(|i| rb.column(i));
    let mut zones = Vec::with_capacity(rb.num_rows());
    let mut counts = ZoneExtractCounts::default();
    for r in 0..rb.num_rows() {
        let local_row = base_row + r;
        let zid = match id_arr {
            Some(a) => extract_id_string(a, r, local_row),
            None => format!("z{local_row}"),
        };
        if skip_page_row_mask.is_some_and(|m| m.get(r).copied().unwrap_or(false)) {
            counts.page_pruned += 1;
            zones.push(Zone {
                id: zid,
                version: "v1".into(),
                geometry: Value::Null,
                wkb: None,
                shortcut: ZoneShortcut::Outside,
            });
            continue;
        }
        match extract_wkb_slice(g_arr, r)? {
            Some(bytes) if !bytes.is_empty() => {
                let wmeta = wkb_fast_inspect_2d(bytes)?;
                ensure!(
                    matches!(wmeta.kind, WkbGeomKind::Polygon | WkbGeomKind::MultiPolygon),
                    "unsupported WKB geometry type {:?} for zonal statistics (expected Polygon or MultiPolygon)",
                    wmeta.kind
                );
                if wmeta.is_empty {
                    counts.null_or_empty += 1;
                    zones.push(Zone {
                        id: zid,
                        version: "v1".into(),
                        geometry: Value::Null,
                        wkb: None,
                        shortcut: ZoneShortcut::Empty,
                    });
                    continue;
                }
                if let Some(rext) = raster_extent
                    && let Some(bb) = wmeta.bbox
                    && !bb.intersects(&rext)
                    && bb.xmin < bb.xmax
                    && bb.ymin < bb.ymax
                {
                    counts.bbox_rejected += 1;
                    zones.push(Zone {
                        id: zid,
                        version: "v1".into(),
                        geometry: Value::Null,
                        wkb: None,
                        shortcut: ZoneShortcut::Outside,
                    });
                    continue;
                }
                counts.evaluated += 1;
                zones.push(Zone {
                    id: zid,
                    version: "v1".into(),
                    geometry: Value::Null,
                    wkb: Some(bytes.to_vec()),
                    shortcut: ZoneShortcut::None,
                });
            }
            _ => {
                counts.null_or_empty += 1;
                zones.push(Zone {
                    id: zid,
                    version: "v1".into(),
                    geometry: Value::Null,
                    wkb: None,
                    shortcut: ZoneShortcut::Empty,
                });
            }
        }
    }
    Ok((zones, counts))
}

/// Read an active row group that has partial page-level pruning when
/// `!include_geometry`: skips geometry I/O on pruned page ranges while reading
/// only `id`/`passthrough` (if any) on pruned ranges, and returns ordered
/// `(is_pruned_segment, RecordBatch, row_offset, row_count)` pieces.
#[allow(clippy::too_many_arguments)]
fn read_page_pruned_active_rg(
    pq_source: &GeoParquetReaderSource,
    arrow_meta: &ArrowReaderMetadata,
    rg_idx: usize,
    base_row: usize,
    surviving_ranges: &[(usize, usize)],
    active_projection: &ProjectionMask,
    active_leaves: &[usize],
    pruned_projection: &ProjectionMask,
    pruned_leaves: &[usize],
    batch_size: usize,
    coalesce_gap_bytes: u64,
    cancel: &AtomicBool,
) -> Result<Vec<(bool, Option<RecordBatch>, usize, usize)>> {
    let rg_rows = arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
    let pruned_ranges = complement_row_ranges(rg_rows, surviving_ranges);

    // Coalesce prefetch: surviving pages for active_leaves + pruned ranges for pruned_leaves.
    pq_source.clear_prefetched();
    let mut all_ranges: Vec<(u64, u64)> = Vec::new();
    if !surviving_ranges.is_empty() {
        let mut surv_map = HashMap::new();
        surv_map.insert(rg_idx, surviving_ranges.to_vec());
        all_ranges.extend(collect_projected_ranges(
            arrow_meta.metadata(),
            &[rg_idx],
            active_leaves,
            Some(&surv_map),
        ));
    }
    if !pruned_ranges.is_empty() && !pruned_leaves.is_empty() {
        let mut pr_map = HashMap::new();
        pr_map.insert(rg_idx, pruned_ranges.clone());
        all_ranges.extend(collect_projected_ranges(
            arrow_meta.metadata(),
            &[rg_idx],
            pruned_leaves,
            Some(&pr_map),
        ));
    }
    pq_source.prefetch_ranges(
        &all_ranges,
        coalesce_gap_bytes,
        DEFAULT_MAX_COALESCED_BYTES,
        false,
        cancel,
    )?;

    // Build ordered segment list `(start_row, end_row, is_pruned)`.
    let mut segments: Vec<(usize, usize, bool)> =
        Vec::with_capacity(surviving_ranges.len() + pruned_ranges.len());
    for &(s, e) in surviving_ranges {
        segments.push((s, e, false));
    }
    for &(s, e) in &pruned_ranges {
        segments.push((s, e, true));
    }
    segments.sort_unstable_by_key(|t| t.0);

    let mut out = Vec::new();
    for (s, e, is_pruned) in segments {
        let seg_len = e - s;
        if seg_len == 0 {
            continue;
        }
        if is_pruned {
            if pruned_leaves.is_empty() {
                out.push((true, None, base_row + s, seg_len));
            } else {
                let sel = row_ranges_to_selection(rg_rows, &[(s, e)]);
                let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                    pq_source.clone(),
                    arrow_meta.clone(),
                )
                .with_row_groups(vec![rg_idx])
                .with_projection(pruned_projection.clone())
                .with_row_selection(sel)
                .with_batch_size(batch_size)
                .build()?;
                let mut cur = base_row + s;
                for rb_res in reader {
                    let rb = rb_res?;
                    let n = rb.num_rows();
                    out.push((true, Some(rb), cur, n));
                    cur += n;
                }
            }
        } else {
            let sel = row_ranges_to_selection(rg_rows, &[(s, e)]);
            let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                pq_source.clone(),
                arrow_meta.clone(),
            )
            .with_row_groups(vec![rg_idx])
            .with_projection(active_projection.clone())
            .with_row_selection(sel)
            .with_batch_size(batch_size)
            .build()?;
            let mut cur = base_row + s;
            for rb_res in reader {
                let rb = rb_res?;
                let n = rb.num_rows();
                out.push((false, Some(rb), cur, n));
                cur += n;
            }
        }
    }
    Ok(out)
}

/// Execute a direct GeoParquet 2.0 / 1.x zonal statistics job against a local or
/// remote raster (GeoTIFF, COG, SKV, Zarr).
pub fn cleave_geoparquet(
    session: &mut Session,
    job: &GeoParquetJob,
    return_columnar: bool,
    cancel: &AtomicBool,
) -> Result<GeoParquetResult> {
    let total_start = Instant::now();
    check_cancel(cancel)?;
    ensure!(!job.raster.trim().is_empty(), "raster path/URL is required");
    ensure!(
        !job.zones.trim().is_empty(),
        "zones GeoParquet path/URL is required"
    );
    ensure!(job.batch_size >= 1, "batch_size must be >= 1");

    // 1. Open GeoParquet metadata (with session footer cache reuse when validator matches).
    let meta_start = Instant::now();
    let (pq_source, cached_meta) =
        open_geoparquet_dataset(&job.zones, Some(session.geoparquet_metadata_cache_mut()))?;
    let mut arrow_meta = cached_meta.arrow_meta.clone();
    let input_schema = Arc::clone(arrow_meta.schema());
    let geom_col = select_geometry_column(
        &cached_meta.discovered,
        cached_meta.primary_from_meta.as_deref(),
        job.geometry_column.as_deref(),
    )?
    .clone();
    let resolved_crs = validate_planar_wkb_column(&geom_col, job.crs.as_deref())?;

    // Open raster source.
    let raster_spec: SourceSpec = serde_json::from_value(json!({
        "location": job.raster,
        "allow_rotated": job.allow_rotated,
    }))?;
    let raster_source = crate::io::open_source(&raster_spec, cancel)
        .with_context(|| format!("failed to open raster source {}", job.raster))?;
    let raster_before_diag = raster_source.diagnostics();
    let raster_meta = raster_source.metadata();
    let grid = &raster_meta.grid;
    grid.validate_with_rotation(job.allow_rotated)?;

    // Validate CRS compatibility early before decoding any geometries.
    let crs_same = crate::geometry::crs_equivalent(&resolved_crs.code, &grid.crs) == Some(true);
    let effective_zone_crs = if crs_same {
        grid.crs.clone()
    } else {
        ensure!(
            job.reproject,
            "GeoParquet CRS '{}' does not match raster CRS '{}'; reprojection is not implicit (pass reproject=true to explicitly reproject)",
            resolved_crs.code,
            grid.crs
        );
        resolved_crs.code.clone()
    };

    let options = Options {
        bands: job.bands.clone(),
        statistics: if job.statistics.is_empty() {
            Some(
                ["sum", "support", "mean", "min", "max", "count"]
                    .into_iter()
                    .map(String::from)
                    .collect(),
            )
        } else {
            Some(job.statistics.clone())
        },
        ..Default::default()
    };
    let output_bands = options.selected_bands(raster_meta.bands.len());
    options.validate(raster_meta.bands.len())?;

    // Validate id_column and passthrough_columns exist in schema.
    if let Some(id_col) = &job.id_column {
        input_schema
            .index_of(id_col)
            .with_context(|| format!("id_column '{id_col}' not found in GeoParquet schema"))?;
    }
    for p in &job.passthrough_columns {
        input_schema
            .index_of(p)
            .with_context(|| format!("passthrough column '{p}' not found in GeoParquet schema"))?;
    }

    let out_schema = build_output_schema(
        &input_schema,
        &geom_col,
        &resolved_crs,
        job.id_column.as_deref(),
        &job.passthrough_columns,
        job.include_geometry,
    )?;

    let metadata_ms = meta_start.elapsed().as_secs_f64() * 1000.0;

    // 2. Plan row-group pruning, page-level pruning, projections, and budget-aware strategy.
    let plan_start = Instant::now();
    let num_rgs = arrow_meta.metadata().num_row_groups();
    let raster_extent = if job.prune_row_groups {
        compute_raster_extent_in_zone_crs(grid, &effective_zone_crs, job.reproject)
    } else {
        None
    };

    let (rg_is_pruned, active_rgs, active_rows_total, pruned_rows_total) =
        prune_row_groups_by_bbox(arrow_meta.metadata(), &geom_col, raster_extent, true);

    // Build ProjectionMasks & leaf index sets:
    // - Active row groups: geometry + id_column + passthrough_columns
    // - Pruned row groups: id_column + passthrough_columns (+ geometry ONLY if include_geometry)
    let mut active_roots: BTreeSet<usize> = BTreeSet::new();
    active_roots.insert(geom_col.root_index);
    if let Some(id_col) = &job.id_column {
        active_roots.insert(input_schema.index_of(id_col)?);
    }
    for p in &job.passthrough_columns {
        active_roots.insert(input_schema.index_of(p)?);
    }
    let active_leaves = leaf_indices_for_roots(arrow_meta.metadata(), &active_roots);
    let active_projection = ProjectionMask::roots(
        arrow_meta.metadata().file_metadata().schema_descr(),
        active_roots.iter().copied(),
    );

    let mut pruned_roots: BTreeSet<usize> = BTreeSet::new();
    if let Some(id_col) = &job.id_column {
        pruned_roots.insert(input_schema.index_of(id_col)?);
    }
    for p in &job.passthrough_columns {
        pruned_roots.insert(input_schema.index_of(p)?);
    }
    if job.include_geometry {
        pruned_roots.insert(geom_col.root_index);
    }
    let pruned_leaves = leaf_indices_for_roots(arrow_meta.metadata(), &pruned_roots);
    let pruned_projection = ProjectionMask::roots(
        arrow_meta.metadata().file_metadata().schema_descr(),
        pruned_roots.iter().copied(),
    );

    // Optional page-level bbox pruning for active row groups when covering.bbox + Page Index exist.
    let mut per_rg_surviving: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let mut pages_total = 0usize;
    let mut pages_pruned = 0usize;
    if job.prune_pages
        && !active_rgs.is_empty()
        && let (Some(rext), Some(bbox_leaves)) = (raster_extent, geom_col.covering_bbox_leaves)
    {
        if let Some(updated_meta) = load_page_indexes_for_active(
            &pq_source,
            &arrow_meta,
            &active_rgs,
            bbox_leaves,
            &active_leaves,
            job.coalesce_gap_bytes,
            cancel,
        )? {
            arrow_meta = updated_meta;
            for &rg_idx in &active_rgs {
                if let Some(plan) = prune_pages_for_row_group(
                    arrow_meta.metadata(),
                    rg_idx,
                    bbox_leaves,
                    rext,
                    true,
                ) {
                    pages_total += plan.pages_total;
                    pages_pruned += plan.pages_pruned;
                    if plan.pages_pruned > 0 {
                        per_rg_surviving.insert(rg_idx, plan.surviving_ranges);
                    }
                }
            }
        }
    }

    // Budget-aware strategy & batch-size planning.
    let plan = plan_execution(
        job,
        arrow_meta.metadata(),
        &geom_col,
        &active_rgs,
        active_rows_total,
        &active_leaves,
        raster_source.as_ref(),
        &options,
        output_bands.len(),
        session.available(),
    )?;
    let strategy_used = plan.strategy_used;
    let effective_batch_size = plan.effective_batch_size;

    // Enable session TileCache for multi-batch Streaming/HybridSpatial reuse.
    // Single-pass SharedScan intentionally uses a zero-limit cache on the first
    // pass so `batch::Job` unlocks its direct zero-copy multi-core SIMD
    // `reduce_native_batch_tiles` fast path, lazily enabling a TileCache only
    // if an adaptive fallback split actually occurs.
    if strategy_used != ExecutionStrategy::SharedScan
        && session.tile_cache_limit() < plan.effective_tile_cache_bytes
        && plan.effective_tile_cache_bytes > 0
    {
        let _ = session.set_tile_cache_limit(plan.effective_tile_cache_bytes);
    }

    let planning_ms = plan_start.elapsed().as_secs_f64() * 1000.0;

    // Optional GeoParquet 2.0 / plain Parquet streaming writer sink.
    let mut writer: Option<GeoParquet2Writer> = if let Some(out_path) = &job.output {
        let geom_meta = if job.include_geometry {
            Some((geom_col.name.clone(), resolved_crs.clone()))
        } else {
            None
        };
        Some(GeoParquet2Writer::try_new(
            out_path,
            Arc::clone(&out_schema),
            geom_meta,
            job.zstd_level,
            job.output_row_group_size,
        )?)
    } else {
        None
    };

    let need_full_batches = writer.is_some()
        || !return_columnar
        || !job.passthrough_columns.is_empty()
        || job.include_geometry;

    let mut metrics = GeoParquetMetrics {
        geoparquet_version: cached_meta.gp_version.clone(),
        native_geometry_type: geom_col.native_type.is_some(),
        geometry_column: geom_col.name.clone(),
        zone_crs: resolved_crs.code.clone(),
        raster_crs: grid.crs.clone(),
        reprojected: !crs_same && job.reproject,
        strategy_requested: job.strategy,
        strategy_used,
        experimental_strategy: strategy_used == ExecutionStrategy::HybridSpatial,
        planner_reason: plan.reason,
        effective_batch_size,
        max_safe_shared_zones: plan.max_safe_shared_zones,
        adaptive_fallbacks: 0,
        row_groups_total: num_rgs,
        row_groups_read: active_rgs.len(),
        row_groups_pruned: num_rgs - active_rgs.len(),
        pages_total,
        pages_pruned,
        zones_total: active_rows_total + pruned_rows_total,
        zones_pruned: pruned_rows_total,
        output_rows: 0,
        bands_count: output_bands.len(),
        metadata_ms,
        planning_ms,
        ..Default::default()
    };

    let mut out_batches: Vec<RecordBatch> = Vec::new();
    let mut out_columnar: Option<ColumnarBatchTable> = if return_columnar && !need_full_batches {
        Some(ColumnarBatchTable::with_capacity(
            metrics.zones_total * output_bands.len(),
        ))
    } else {
        None
    };

    let mut emit_output = |input_batch: &RecordBatch, stats: ColumnarBatchTable| -> Result<()> {
        metrics.output_rows += stats.len();
        if need_full_batches {
            let w_start = Instant::now();
            let rb = combine_batch_and_stats(
                &out_schema,
                input_batch,
                &geom_col.name,
                job.id_column.as_deref(),
                &job.passthrough_columns,
                job.include_geometry,
                output_bands.len(),
                &stats,
            )?;
            if let Some(w) = writer.as_mut() {
                w.write_batch(&rb)?;
            } else {
                out_batches.push(rb);
            }
            metrics.write_ms += w_start.elapsed().as_secs_f64() * 1000.0;
        }
        if let Some(col_tbl) = out_columnar.as_mut() {
            append_columnar_table(col_tbl, stats);
        }
        Ok(())
    };

    // Precompute row offsets for synthetic zone IDs ("z0".."z{N-1}").
    let mut rg_row_offsets = Vec::with_capacity(num_rgs);
    let mut running_offset = 0usize;
    for rg_idx in 0..num_rgs {
        rg_row_offsets.push(running_offset);
        running_offset += arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
    }

    // Batched remote prefetch helper for pruned row groups (coalesces ALL pruned
    // row groups' ID / passthrough chunks into minimal HTTP range requests).
    let pruned_rgs: Vec<usize> = (0..num_rgs).filter(|&i| rg_is_pruned[i]).collect();

    match strategy_used {
        ExecutionStrategy::SharedScan | ExecutionStrategy::Auto => {
            // Coalesce & prefetch projected chunks for all active + pruned row groups in one pass!
            let v_start = Instant::now();
            pq_source.clear_prefetched();
            let mut planned_ranges = Vec::new();
            if !pruned_rgs.is_empty() && !pruned_leaves.is_empty() {
                planned_ranges.extend(collect_projected_ranges(
                    arrow_meta.metadata(),
                    &pruned_rgs,
                    &pruned_leaves,
                    None,
                ));
            }
            if !active_rgs.is_empty() {
                if job.include_geometry {
                    planned_ranges.extend(collect_projected_ranges(
                        arrow_meta.metadata(),
                        &active_rgs,
                        &active_leaves,
                        None,
                    ));
                } else {
                    for &rg_idx in &active_rgs {
                        if let Some(surviving) = per_rg_surviving.get(&rg_idx) {
                            let mut sm = HashMap::new();
                            sm.insert(rg_idx, surviving.clone());
                            planned_ranges.extend(collect_projected_ranges(
                                arrow_meta.metadata(),
                                &[rg_idx],
                                &active_leaves,
                                Some(&sm),
                            ));
                            let rg_rows =
                                arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
                            let pr_ranges = complement_row_ranges(rg_rows, surviving);
                            if !pr_ranges.is_empty() && !pruned_leaves.is_empty() {
                                let mut pm = HashMap::new();
                                pm.insert(rg_idx, pr_ranges);
                                planned_ranges.extend(collect_projected_ranges(
                                    arrow_meta.metadata(),
                                    &[rg_idx],
                                    &pruned_leaves,
                                    Some(&pm),
                                ));
                            }
                        } else {
                            planned_ranges.extend(collect_projected_ranges(
                                arrow_meta.metadata(),
                                &[rg_idx],
                                &active_leaves,
                                None,
                            ));
                        }
                    }
                }
            }
            pq_source.prefetch_ranges(
                &planned_ranges,
                job.coalesce_gap_bytes,
                DEFAULT_MAX_COALESCED_BYTES,
                false,
                cancel,
            )?;

            enum ChunkPiece {
                PrunedSynthetic {
                    base_row: usize,
                    rows: usize,
                },
                PrunedBatch {
                    rb: RecordBatch,
                    base_row: usize,
                },
                ActiveBatch {
                    rb: RecordBatch,
                    zone_range: std::ops::Range<usize>,
                },
            }
            let mut pieces: Vec<ChunkPiece> = Vec::with_capacity(num_rgs);
            let mut all_active_zones: Vec<Zone> = Vec::with_capacity(active_rows_total);

            // Batch-read ALL pruned row groups in ONE reader when pruned_leaves is non-empty!
            let mut pruned_batches_by_rg: HashMap<usize, Vec<(RecordBatch, usize)>> =
                HashMap::new();
            if !pruned_rgs.is_empty() && !pruned_leaves.is_empty() {
                for &rg_idx in &pruned_rgs {
                    check_cancel(cancel)?;
                    let rg_rows =
                        arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
                    let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                        pq_source.clone(),
                        arrow_meta.clone(),
                    )
                    .with_row_groups(vec![rg_idx])
                    .with_projection(pruned_projection.clone())
                    .with_batch_size(rg_rows.max(1))
                    .build()?;
                    let mut local_row = rg_row_offsets[rg_idx];
                    let mut vec_b = Vec::new();
                    for rb_res in reader {
                        let rb = rb_res?;
                        let n = rb.num_rows();
                        vec_b.push((rb, local_row));
                        local_row += n;
                    }
                    pruned_batches_by_rg.insert(rg_idx, vec_b);
                }
            }

            for rg_idx in 0..num_rgs {
                check_cancel(cancel)?;
                let rg_rows = arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
                let base_row = rg_row_offsets[rg_idx];
                if rg_is_pruned[rg_idx] {
                    if let Some(vec_b) = pruned_batches_by_rg.remove(&rg_idx) {
                        for (rb, row_off) in vec_b {
                            pieces.push(ChunkPiece::PrunedBatch {
                                rb,
                                base_row: row_off,
                            });
                        }
                    } else {
                        pieces.push(ChunkPiece::PrunedSynthetic {
                            base_row,
                            rows: rg_rows,
                        });
                    }
                    continue;
                }

                // Active row group — check page-level pruning plan.
                if let Some(surviving) = per_rg_surviving.get(&rg_idx)
                    && !job.include_geometry
                {
                    let segs = read_page_pruned_active_rg(
                        &pq_source,
                        &arrow_meta,
                        rg_idx,
                        base_row,
                        surviving,
                        &active_projection,
                        &active_leaves,
                        &pruned_projection,
                        &pruned_leaves,
                        effective_batch_size.max(rg_rows).max(1),
                        job.coalesce_gap_bytes,
                        cancel,
                    )?;
                    for (is_pruned_seg, rb_opt, row_off, seg_rows) in segs {
                        if is_pruned_seg {
                            metrics.zones_page_pruned += seg_rows;
                            match rb_opt {
                                Some(rb) => pieces.push(ChunkPiece::PrunedBatch {
                                    rb,
                                    base_row: row_off,
                                }),
                                None => pieces.push(ChunkPiece::PrunedSynthetic {
                                    base_row: row_off,
                                    rows: seg_rows,
                                }),
                            }
                        } else if let Some(rb) = rb_opt {
                            let z_start = all_active_zones.len();
                            let (zones, counts) = extract_zones_from_batch(
                                &rb,
                                &geom_col.name,
                                job.id_column.as_deref(),
                                row_off,
                                raster_extent,
                                None,
                            )?;
                            metrics.zones_evaluated += counts.evaluated;
                            metrics.zones_null_or_empty += counts.null_or_empty;
                            metrics.zones_bbox_rejected += counts.bbox_rejected;
                            metrics.zones_page_pruned += counts.page_pruned;
                            all_active_zones.extend(zones);
                            let z_end = all_active_zones.len();
                            pieces.push(ChunkPiece::ActiveBatch {
                                rb,
                                zone_range: z_start..z_end,
                            });
                        }
                    }
                    continue;
                }

                let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                    pq_source.clone(),
                    arrow_meta.clone(),
                )
                .with_row_groups(vec![rg_idx])
                .with_projection(active_projection.clone())
                .with_batch_size(effective_batch_size.max(rg_rows).max(1))
                .build()?;
                let skip_mask_full: Option<Vec<bool>> =
                    per_rg_surviving.get(&rg_idx).map(|surviving| {
                        let mut m = vec![true; rg_rows];
                        for &(s, e) in surviving {
                            for slot in &mut m[s.min(rg_rows)..e.min(rg_rows)] {
                                *slot = false;
                            }
                        }
                        m
                    });
                let mut local_row = base_row;
                for rb_res in reader {
                    let rb = rb_res?;
                    let n = rb.num_rows();
                    let rel_start = local_row - base_row;
                    let mask_slice = skip_mask_full
                        .as_deref()
                        .map(|m| &m[rel_start..(rel_start + n).min(m.len())]);
                    let z_start = all_active_zones.len();
                    let (zones, counts) = extract_zones_from_batch(
                        &rb,
                        &geom_col.name,
                        job.id_column.as_deref(),
                        local_row,
                        raster_extent,
                        mask_slice,
                    )?;
                    metrics.zones_evaluated += counts.evaluated;
                    metrics.zones_null_or_empty += counts.null_or_empty;
                    metrics.zones_bbox_rejected += counts.bbox_rejected;
                    metrics.zones_page_pruned += counts.page_pruned;
                    all_active_zones.extend(zones);
                    let z_end = all_active_zones.len();
                    pieces.push(ChunkPiece::ActiveBatch {
                        rb,
                        zone_range: z_start..z_end,
                    });
                    local_row += n;
                }
            }
            metrics.vector_read_ms += v_start.elapsed().as_secs_f64() * 1000.0;

            let r_start = Instant::now();
            let mut shared_cache = TileCache::default();
            let (all_stats, bmetrics) = execute_zones_bounded(
                all_active_zones,
                raster_source.as_ref(),
                &effective_zone_crs,
                job.reproject,
                &options,
                output_bands.len(),
                &job.budget,
                &mut shared_cache,
                plan.effective_tile_cache_bytes,
                cancel,
                &mut metrics.adaptive_fallbacks,
            )?;
            metrics.raster_exec_ms += r_start.elapsed().as_secs_f64() * 1000.0;
            metrics.windows_read += bmetrics.windows_read;
            metrics.decoded_cache_hits += bmetrics.decoded_cache_hits;
            metrics.summarized_polygon_tiles += bmetrics.summarized_polygon_tiles;
            metrics.peak_tracked_bytes =
                metrics.peak_tracked_bytes.max(bmetrics.peak_tracked_bytes);

            // Emit every piece in exact deterministic input order.
            let nb = output_bands.len();
            for piece in pieces {
                match piece {
                    ChunkPiece::PrunedSynthetic { base_row, rows } => {
                        let zids: Vec<String> =
                            (0..rows).map(|i| format!("z{}", base_row + i)).collect();
                        let empty_rb = RecordBatch::new_empty(Arc::new(Schema::empty()));
                        let tbl = build_outside_table(&zids, &output_bands);
                        emit_output(&empty_rb, tbl)?;
                    }
                    ChunkPiece::PrunedBatch { rb, base_row } => {
                        let id_arr = job
                            .id_column
                            .as_deref()
                            .and_then(|c| rb.schema().index_of(c).ok())
                            .map(|i| rb.column(i));
                        let mut zids = Vec::with_capacity(rb.num_rows());
                        for r in 0..rb.num_rows() {
                            zids.push(match id_arr {
                                Some(a) => extract_id_string(a, r, base_row + r),
                                None => format!("z{}", base_row + r),
                            });
                        }
                        let tbl = build_outside_table(&zids, &output_bands);
                        emit_output(&rb, tbl)?;
                    }
                    ChunkPiece::ActiveBatch { rb, zone_range } => {
                        let sub = slice_columnar_table(
                            &all_stats,
                            (zone_range.start * nb)..(zone_range.end * nb),
                        );
                        emit_output(&rb, sub)?;
                    }
                }
            }
        }
        ExecutionStrategy::Streaming => {
            // Bounded-memory streaming: process one row group (in budget-calibrated
            // effective_batch_size chunks) at a time, reusing session.tile_cache_mut(),
            // and batching consecutive pruned row groups' HTTP ranges!
            let mut rg_idx = 0usize;
            while rg_idx < num_rgs {
                check_cancel(cancel)?;
                if rg_is_pruned[rg_idx] {
                    // Coalesce consecutive pruned row groups into one HTTP prefetch!
                    let run_start = rg_idx;
                    while rg_idx < num_rgs && rg_is_pruned[rg_idx] {
                        rg_idx += 1;
                    }
                    let pruned_run: Vec<usize> = (run_start..rg_idx).collect();
                    if pruned_leaves.is_empty() {
                        for pr_rg in pruned_run {
                            let base_row = rg_row_offsets[pr_rg];
                            let rg_rows =
                                arrow_meta.metadata().row_group(pr_rg).num_rows().max(0) as usize;
                            let zids: Vec<String> =
                                (0..rg_rows).map(|i| format!("z{}", base_row + i)).collect();
                            let empty_rb = RecordBatch::new_empty(Arc::new(Schema::empty()));
                            let tbl = build_outside_table(&zids, &output_bands);
                            emit_output(&empty_rb, tbl)?;
                        }
                    } else {
                        let v_start = Instant::now();
                        pq_source.clear_prefetched();
                        let ranges = collect_projected_ranges(
                            arrow_meta.metadata(),
                            &pruned_run,
                            &pruned_leaves,
                            None,
                        );
                        pq_source.prefetch_ranges(
                            &ranges,
                            job.coalesce_gap_bytes,
                            DEFAULT_MAX_COALESCED_BYTES,
                            false,
                            cancel,
                        )?;
                        let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                            pq_source.clone(),
                            arrow_meta.clone(),
                        )
                        .with_row_groups(pruned_run.clone())
                        .with_projection(pruned_projection.clone())
                        .with_batch_size(effective_batch_size)
                        .build()?;
                        metrics.vector_read_ms += v_start.elapsed().as_secs_f64() * 1000.0;
                        let mut local_row = rg_row_offsets[run_start];
                        for rb_res in reader {
                            check_cancel(cancel)?;
                            let rb = rb_res?;
                            let id_arr = job
                                .id_column
                                .as_deref()
                                .and_then(|c| rb.schema().index_of(c).ok())
                                .map(|i| rb.column(i));
                            let mut zids = Vec::with_capacity(rb.num_rows());
                            for r in 0..rb.num_rows() {
                                zids.push(match id_arr {
                                    Some(a) => extract_id_string(a, r, local_row),
                                    None => format!("z{local_row}"),
                                });
                                local_row += 1;
                            }
                            let tbl = build_outside_table(&zids, &output_bands);
                            emit_output(&rb, tbl)?;
                        }
                    }
                    continue;
                }

                let base_row = rg_row_offsets[rg_idx];
                let rg_rows = arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
                if let Some(surviving) = per_rg_surviving.get(&rg_idx)
                    && !job.include_geometry
                {
                    let v_start = Instant::now();
                    let segs = read_page_pruned_active_rg(
                        &pq_source,
                        &arrow_meta,
                        rg_idx,
                        base_row,
                        surviving,
                        &active_projection,
                        &active_leaves,
                        &pruned_projection,
                        &pruned_leaves,
                        effective_batch_size,
                        job.coalesce_gap_bytes,
                        cancel,
                    )?;
                    metrics.vector_read_ms += v_start.elapsed().as_secs_f64() * 1000.0;
                    for (is_pruned_seg, rb_opt, row_off, seg_rows) in segs {
                        if is_pruned_seg {
                            metrics.zones_page_pruned += seg_rows;
                            match rb_opt {
                                Some(rb) => {
                                    let id_arr = job
                                        .id_column
                                        .as_deref()
                                        .and_then(|c| rb.schema().index_of(c).ok())
                                        .map(|i| rb.column(i));
                                    let mut zids = Vec::with_capacity(rb.num_rows());
                                    for r in 0..rb.num_rows() {
                                        zids.push(match id_arr {
                                            Some(a) => extract_id_string(a, r, row_off + r),
                                            None => format!("z{}", row_off + r),
                                        });
                                    }
                                    let tbl = build_outside_table(&zids, &output_bands);
                                    emit_output(&rb, tbl)?;
                                }
                                None => {
                                    let zids: Vec<String> = (0..seg_rows)
                                        .map(|i| format!("z{}", row_off + i))
                                        .collect();
                                    let empty_rb =
                                        RecordBatch::new_empty(Arc::new(Schema::empty()));
                                    let tbl = build_outside_table(&zids, &output_bands);
                                    emit_output(&empty_rb, tbl)?;
                                }
                            }
                        } else if let Some(rb) = rb_opt {
                            let v2 = Instant::now();
                            let (zones, counts) = extract_zones_from_batch(
                                &rb,
                                &geom_col.name,
                                job.id_column.as_deref(),
                                row_off,
                                raster_extent,
                                None,
                            )?;
                            metrics.zones_evaluated += counts.evaluated;
                            metrics.zones_null_or_empty += counts.null_or_empty;
                            metrics.zones_bbox_rejected += counts.bbox_rejected;
                            metrics.zones_page_pruned += counts.page_pruned;
                            metrics.vector_read_ms += v2.elapsed().as_secs_f64() * 1000.0;
                            let r_start = Instant::now();
                            let (tbl, bmetrics) = execute_zones_bounded(
                                zones,
                                raster_source.as_ref(),
                                &effective_zone_crs,
                                job.reproject,
                                &options,
                                output_bands.len(),
                                &job.budget,
                                session.tile_cache_mut(),
                                plan.effective_tile_cache_bytes,
                                cancel,
                                &mut metrics.adaptive_fallbacks,
                            )?;
                            metrics.raster_exec_ms += r_start.elapsed().as_secs_f64() * 1000.0;
                            metrics.windows_read += bmetrics.windows_read;
                            metrics.decoded_cache_hits += bmetrics.decoded_cache_hits;
                            metrics.summarized_polygon_tiles += bmetrics.summarized_polygon_tiles;
                            metrics.peak_tracked_bytes =
                                metrics.peak_tracked_bytes.max(bmetrics.peak_tracked_bytes);
                            emit_output(&rb, tbl)?;
                        }
                    }
                    rg_idx += 1;
                    continue;
                }

                // Active row group without page-level split: prefetch projected chunks once for this RG.
                let v_pref = Instant::now();
                pq_source.clear_prefetched();
                let ranges = collect_projected_ranges(
                    arrow_meta.metadata(),
                    &[rg_idx],
                    &active_leaves,
                    None,
                );
                pq_source.prefetch_ranges(
                    &ranges,
                    job.coalesce_gap_bytes,
                    DEFAULT_MAX_COALESCED_BYTES,
                    false,
                    cancel,
                )?;
                let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                    pq_source.clone(),
                    arrow_meta.clone(),
                )
                .with_row_groups(vec![rg_idx])
                .with_projection(active_projection.clone())
                .with_batch_size(effective_batch_size)
                .build()?;
                metrics.vector_read_ms += v_pref.elapsed().as_secs_f64() * 1000.0;

                let skip_mask_full: Option<Vec<bool>> =
                    per_rg_surviving.get(&rg_idx).map(|surviving| {
                        let mut m = vec![true; rg_rows];
                        for &(s, e) in surviving {
                            for slot in &mut m[s.min(rg_rows)..e.min(rg_rows)] {
                                *slot = false;
                            }
                        }
                        m
                    });
                let mut local_row = base_row;
                for rb_res in reader {
                    check_cancel(cancel)?;
                    let v_start = Instant::now();
                    let rb = rb_res?;
                    let n = rb.num_rows();
                    let rel_start = local_row - base_row;
                    let mask_slice = skip_mask_full
                        .as_deref()
                        .map(|m| &m[rel_start..(rel_start + n).min(m.len())]);
                    let (zones, counts) = extract_zones_from_batch(
                        &rb,
                        &geom_col.name,
                        job.id_column.as_deref(),
                        local_row,
                        raster_extent,
                        mask_slice,
                    )?;
                    metrics.zones_evaluated += counts.evaluated;
                    metrics.zones_null_or_empty += counts.null_or_empty;
                    metrics.zones_bbox_rejected += counts.bbox_rejected;
                    metrics.zones_page_pruned += counts.page_pruned;
                    local_row += n;
                    metrics.vector_read_ms += v_start.elapsed().as_secs_f64() * 1000.0;

                    let r_start = Instant::now();
                    let (tbl, bmetrics) = execute_zones_bounded(
                        zones,
                        raster_source.as_ref(),
                        &effective_zone_crs,
                        job.reproject,
                        &options,
                        output_bands.len(),
                        &job.budget,
                        session.tile_cache_mut(),
                        plan.effective_tile_cache_bytes,
                        cancel,
                        &mut metrics.adaptive_fallbacks,
                    )?;
                    metrics.raster_exec_ms += r_start.elapsed().as_secs_f64() * 1000.0;
                    metrics.windows_read += bmetrics.windows_read;
                    metrics.decoded_cache_hits += bmetrics.decoded_cache_hits;
                    metrics.summarized_polygon_tiles += bmetrics.summarized_polygon_tiles;
                    metrics.peak_tracked_bytes =
                        metrics.peak_tracked_bytes.max(bmetrics.peak_tracked_bytes);

                    emit_output(&rb, tbl)?;
                }
                rg_idx += 1;
            }
        }
        ExecutionStrategy::HybridSpatial => {
            // EXPERIMENTAL: Morton-order active row groups by GeospatialStatistics
            // centroid for cross-batch TileCache locality, emitting results in exact
            // original input row order.
            let mut global_min_x = f64::INFINITY;
            let mut global_min_y = f64::INFINITY;
            let mut global_max_x = f64::NEG_INFINITY;
            let mut global_max_y = f64::NEG_INFINITY;
            for &rg_idx in &active_rgs {
                if let Some(bb) = geom_col.row_group_bboxes[rg_idx] {
                    let (cx, cy) = bb.centroid();
                    global_min_x = global_min_x.min(cx);
                    global_min_y = global_min_y.min(cy);
                    global_max_x = global_max_x.max(cx);
                    global_max_y = global_max_y.max(cy);
                }
            }
            let span_x = (global_max_x - global_min_x).max(1e-12);
            let span_y = (global_max_y - global_min_y).max(1e-12);
            let mut ordered_active: Vec<(u64, usize)> = active_rgs
                .iter()
                .map(|&rg_idx| {
                    let key = if let Some(bb) = geom_col.row_group_bboxes[rg_idx] {
                        let (cx, cy) = bb.centroid();
                        morton_code_u32((cx - global_min_x) / span_x, (cy - global_min_y) / span_y)
                    } else {
                        u64::MAX
                    };
                    (key, rg_idx)
                })
                .collect();
            ordered_active.sort_unstable();

            let mut rg_results: Vec<Option<Vec<(RecordBatch, ColumnarBatchTable)>>> =
                vec![None; num_rgs];

            for (_morton, rg_idx) in ordered_active {
                check_cancel(cancel)?;
                let base_row = rg_row_offsets[rg_idx];
                let v_pref = Instant::now();
                pq_source.clear_prefetched();
                let ranges = collect_projected_ranges(
                    arrow_meta.metadata(),
                    &[rg_idx],
                    &active_leaves,
                    None,
                );
                pq_source.prefetch_ranges(
                    &ranges,
                    job.coalesce_gap_bytes,
                    DEFAULT_MAX_COALESCED_BYTES,
                    false,
                    cancel,
                )?;
                let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                    pq_source.clone(),
                    arrow_meta.clone(),
                )
                .with_row_groups(vec![rg_idx])
                .with_projection(active_projection.clone())
                .with_batch_size(effective_batch_size)
                .build()?;
                metrics.vector_read_ms += v_pref.elapsed().as_secs_f64() * 1000.0;
                let mut local_row = base_row;
                let mut pairs = Vec::new();
                for rb_res in reader {
                    check_cancel(cancel)?;
                    let v_start = Instant::now();
                    let rb = rb_res?;
                    let n = rb.num_rows();
                    let (zones, counts) = extract_zones_from_batch(
                        &rb,
                        &geom_col.name,
                        job.id_column.as_deref(),
                        local_row,
                        raster_extent,
                        None,
                    )?;
                    metrics.zones_evaluated += counts.evaluated;
                    metrics.zones_null_or_empty += counts.null_or_empty;
                    metrics.zones_bbox_rejected += counts.bbox_rejected;
                    metrics.zones_page_pruned += counts.page_pruned;
                    local_row += n;
                    metrics.vector_read_ms += v_start.elapsed().as_secs_f64() * 1000.0;

                    let r_start = Instant::now();
                    let (tbl, bmetrics) = execute_zones_bounded(
                        zones,
                        raster_source.as_ref(),
                        &effective_zone_crs,
                        job.reproject,
                        &options,
                        output_bands.len(),
                        &job.budget,
                        session.tile_cache_mut(),
                        plan.effective_tile_cache_bytes,
                        cancel,
                        &mut metrics.adaptive_fallbacks,
                    )?;
                    metrics.raster_exec_ms += r_start.elapsed().as_secs_f64() * 1000.0;
                    metrics.windows_read += bmetrics.windows_read;
                    metrics.decoded_cache_hits += bmetrics.decoded_cache_hits;
                    metrics.summarized_polygon_tiles += bmetrics.summarized_polygon_tiles;
                    metrics.peak_tracked_bytes =
                        metrics.peak_tracked_bytes.max(bmetrics.peak_tracked_bytes);
                    pairs.push((rb, tbl));
                }
                rg_results[rg_idx] = Some(pairs);
            }

            // Prefetch all pruned row groups together if needed.
            if !pruned_rgs.is_empty() && !pruned_leaves.is_empty() {
                pq_source.clear_prefetched();
                let ranges = collect_projected_ranges(
                    arrow_meta.metadata(),
                    &pruned_rgs,
                    &pruned_leaves,
                    None,
                );
                pq_source.prefetch_ranges(
                    &ranges,
                    job.coalesce_gap_bytes,
                    DEFAULT_MAX_COALESCED_BYTES,
                    false,
                    cancel,
                )?;
            }

            // Emit all row groups in exact deterministic input order.
            for (rg_idx, slot) in rg_results.into_iter().enumerate() {
                if let Some(pairs) = slot {
                    for (rb, tbl) in pairs {
                        emit_output(&rb, tbl)?;
                    }
                } else {
                    let base_row = rg_row_offsets[rg_idx];
                    let rg_rows =
                        arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
                    if pruned_leaves.is_empty() {
                        let zids: Vec<String> =
                            (0..rg_rows).map(|i| format!("z{}", base_row + i)).collect();
                        let empty_rb = RecordBatch::new_empty(Arc::new(Schema::empty()));
                        let tbl = build_outside_table(&zids, &output_bands);
                        emit_output(&empty_rb, tbl)?;
                    } else {
                        let reader = ParquetRecordBatchReaderBuilder::new_with_metadata(
                            pq_source.clone(),
                            arrow_meta.clone(),
                        )
                        .with_row_groups(vec![rg_idx])
                        .with_projection(pruned_projection.clone())
                        .with_batch_size(effective_batch_size)
                        .build()?;
                        let mut local_row = base_row;
                        for rb_res in reader {
                            let rb = rb_res?;
                            let id_arr = job
                                .id_column
                                .as_deref()
                                .and_then(|c| rb.schema().index_of(c).ok())
                                .map(|i| rb.column(i));
                            let mut zids = Vec::with_capacity(rb.num_rows());
                            for r in 0..rb.num_rows() {
                                zids.push(match id_arr {
                                    Some(a) => extract_id_string(a, r, local_row),
                                    None => format!("z{local_row}"),
                                });
                                local_row += 1;
                            }
                            let tbl = build_outside_table(&zids, &output_bands);
                            emit_output(&rb, tbl)?;
                        }
                    }
                }
            }
        }
    }

    if let Some(w) = writer {
        let w_start = Instant::now();
        w.close()?;
        metrics.write_ms += w_start.elapsed().as_secs_f64() * 1000.0;
    }

    let remote_io = pq_source.telemetry();
    metrics.vector_network_requests = remote_io.total_requests();
    metrics.vector_network_bytes = remote_io.total_bytes();
    metrics.vector_remote_io = remote_io;
    let raster_after_diag = raster_source.diagnostics();
    metrics.raster_network_requests = raster_after_diag["remote"]["requests"]
        .as_u64()
        .unwrap_or(0)
        .saturating_sub(
            raster_before_diag["remote"]["requests"]
                .as_u64()
                .unwrap_or(0),
        );
    metrics.raster_network_bytes = raster_after_diag["remote"]["received_bytes"]
        .as_u64()
        .unwrap_or(0)
        .saturating_sub(
            raster_before_diag["remote"]["received_bytes"]
                .as_u64()
                .unwrap_or(0),
        );
    metrics.process_peak_rss_bytes = current_peak_rss_bytes();
    metrics.total_ms = total_start.elapsed().as_secs_f64() * 1000.0;

    Ok(GeoParquetResult {
        schema: out_schema,
        batches: out_batches,
        columnar: out_columnar,
        metrics,
    })
}
