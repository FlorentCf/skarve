//! Native bounded polygon x raster execution. Geometry is reusable; validity is not.
use crate::{
    aggregate::{Acc, BAND_STATUSES, NumericBand, Options, Recipe, band_status},
    coverage::{self, Cell, Span},
    expression::Expr,
    model::{Band, Grid, Raster, Sum, check_cancel},
    persistent::PersistedIndex,
    shared_rows::RowSummary,
    source::{BandMetadata, RasterMetadata, ReadMetrics, SourceSpec, WindowSource},
    tile_cache::TileCache,
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZoneShortcut {
    #[default]
    None,
    Empty,
    Outside,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: String,
    pub version: String,
    pub geometry: Value,
    #[serde(skip)]
    pub wkb: Option<Vec<u8>>,
    #[serde(skip)]
    pub shortcut: ZoneShortcut,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slice {
    pub id: String,
    pub time: Option<String>,
    pub variable: Option<String>,
    /// A registered resident raster or reader handle.
    pub source: Option<String>,
    /// Alternatively a lazily opened native source (one active slice at a time).
    pub spec: Option<SourceSpec>,
    pub index: Option<String>,
    pub expected_build_id: Option<String>,
    pub bands: Option<Vec<usize>>,
}
#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Schedule {
    Feature,
    #[default]
    Tile,
    Mixed,
}
#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum GeometryLayout {
    #[default]
    Auto,
    Csr,
    Compact,
    CompactShared,
    CompactRows,
}
#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    #[default]
    Full,
    Numeric,
}
#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WindowPolicy {
    #[default]
    Fixed,
    SourceLayout,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Budget {
    pub working_bytes: usize,
    pub geometry_bytes: usize,
    pub tile_bytes: usize,
    pub output_bytes: usize,
    pub max_windows: usize,
    pub decoded_bytes: u64,
    pub max_contributions: usize,
    pub workers: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            working_bytes: 512 << 20,
            geometry_bytes: 128 << 20,
            tile_bytes: 64 << 20,
            output_bytes: 16 << 20,
            max_windows: 16384,
            decoded_bytes: 2 << 30,
            max_contributions: 1_000_000_000,
            workers: 1,
        }
    }
}

/// What a slice can still read, including any later passes for exact quantiles.
/// A native reduction tries a copy, committing it only if the reader handles the group.
#[derive(Clone, Copy)]
pub(crate) struct SliceIo {
    windows: usize,
    bytes: u64,
    pub(crate) tile_bytes: usize,
}

impl SliceIo {
    fn new(budget: &Budget) -> Self {
        Self {
            windows: budget.max_windows,
            bytes: budget.decoded_bytes,
            tile_bytes: budget.tile_bytes,
        }
    }

    pub(crate) fn reserve(&mut self, width: usize, height: usize, bands: usize) -> Result<u64> {
        let bytes = (width as u64)
            .checked_mul(height as u64)
            .and_then(|n| n.checked_mul(bands as u64))
            .and_then(|n| n.checked_mul(8))
            .context("decoded byte count overflow")?;
        ensure!(
            self.windows > 0 && bytes <= self.bytes,
            "batch slice IO budget exceeded"
        );
        self.windows -= 1;
        self.bytes -= bytes;
        Ok(bytes)
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobSpec {
    pub zones: Vec<Zone>,
    pub slices: Vec<Slice>,
    pub crs: String,
    #[serde(default)]
    pub reproject: bool,
    #[serde(default)]
    pub options: Options,
    #[serde(default)]
    pub expression: Option<Expr>,
    #[serde(default)]
    pub mask: Option<Expr>,
    #[serde(default)]
    pub schedule: Schedule,
    #[serde(default)]
    pub geometry_layout: GeometryLayout,
    #[serde(default = "default_edge")]
    pub tile_edge: usize,
    #[serde(default)]
    pub window_policy: WindowPolicy,
    #[serde(default)]
    pub output_mode: OutputMode,
    #[serde(default)]
    pub budget: Budget,
}
fn default_edge() -> usize {
    256
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub source_id: String,
    pub grid_id: String,
    pub index_build_id: Option<String>,
}
// Source IDs retain the existing 1024-byte API limit. Grid/build identities
// are native 64-byte digests. Bound supplied pins before retaining any clone.
fn pin_is_bounded(pin: &Pin) -> bool {
    pin.source_id.len() <= 1024
        && pin.grid_id.len() <= 64
        && pin.index_build_id.as_ref().is_none_or(|id| id.len() <= 64)
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Checkpoint {
    pub version: u32,
    pub fingerprint: String,
    pub next_row: usize,
    pub pins: Vec<Option<Pin>>,
}

#[derive(Default)]
struct Selection {
    zone: usize,
    spans: Vec<Span>,
    cells: Vec<Cell>,
    whole: bool,
}
struct Piece {
    row: usize,
    start: usize,
    end: usize,
    fraction: f64,
    zones: Vec<usize>,
}
#[derive(Default)]
struct Tile {
    selections: Vec<Selection>,
    shared: Vec<Piece>,
    rows: BTreeMap<usize, Vec<(usize, usize)>>,
}
#[derive(Clone)]
struct ZoneMeasure {
    selected: f64,
    area: f64,
    intersecting: usize,
}
struct Geometry {
    grid: Grid,
    edge: usize,
    zones: Vec<ZoneMeasure>,
    tiles: BTreeMap<(usize, usize), Tile>,
    bytes: usize,
}

struct QuantileSelection {
    direct_cells: usize,
    probabilities: Vec<f64>,
    share: crate::quantile_select::Share,
}

impl Geometry {
    /// State kept until the results of *all* bands and zones can be returned.
    /// Boundary samples have to survive every pass, including the final sort.
    /// Small zones sharing the reads collect their values on the first pass.
    fn quantile_plan(
        &self,
        source: &dyn WindowSource,
        output_bands: &[usize],
        probabilities: Option<Vec<f64>>,
        sample_limit: Option<usize>,
        available: usize,
        cancel: &AtomicBool,
    ) -> Result<(Option<QuantileSelection>, usize)> {
        use crate::quantile_select::{BatchQuantileEntry, BatchQuantileTile, Share};
        use crate::reducers::Sample;
        let bands = output_bands.len();
        // A sample vector can grow to twice its length. Also allow for the
        // fixed masses kept by Selection and scratch space for the final sort.
        let sample_bytes = |n: usize| {
            n.saturating_mul(4 * size_of::<Sample>())
                .saturating_mul(bands)
        };
        // Weighted quantiles, expressions, masks and explicitly limited
        // queries keep every contribution up to the per-zone sample limit.
        let Some(probabilities) = probabilities else {
            let limit = sample_limit.unwrap_or(usize::MAX);
            let samples = self
                .zones
                .iter()
                .fold(0usize, |n, z| n.saturating_add(z.intersecting.min(limit)));
            let bytes = sample_bytes(samples);
            ensure!(bytes <= available, "batch quantile working budget exceeded");
            return Ok((None, bytes));
        };
        // Small integer types compact well, so prefer a single pass whenever
        // the budget allows it. They can still use selection in a tight job.
        let compact = output_bands.iter().all(|&bi| {
            matches!(
                source.metadata().bands[bi].data_type.as_str(),
                "Byte" | "Int8" | "UInt16" | "Int16"
            )
        });
        // Keep small zones on the single-pass path when they fit. In a
        // mixed batch leave room for the large zones to narrow their ranks.
        let mut direct_cells = if compact {
            self.zones.iter().map(|z| z.intersecting).max().unwrap_or(0)
        } else {
            262_144
        };
        let (large, mut samples) = loop {
            check_cancel(cancel)?;
            let (mut large, mut samples) = (0usize, 0usize);
            for zone in &self.zones {
                if zone.intersecting > direct_cells {
                    large += 1;
                } else {
                    samples = samples.saturating_add(zone.intersecting);
                }
            }
            let bytes = sample_bytes(samples);
            if large == 0 && bytes <= available {
                return Ok((None, bytes));
            }
            if bytes <= available / 2 {
                break (large, samples);
            }
            direct_cells /= 2;
        };
        // The tile list borrows the spans and cells, but owns its references.
        let mut zone_tiles = 0usize;
        let mut index = self
            .tiles
            .len()
            .max(2)
            .saturating_mul(2 * size_of::<BatchQuantileTile>());
        for tile in self.tiles.values() {
            check_cancel(cancel)?;
            index = index.saturating_add(
                tile.selections
                    .len()
                    .saturating_mul(2)
                    .max(8)
                    .saturating_mul(size_of::<BatchQuantileEntry>()),
            );
            for entry in &tile.selections {
                if self.zones[entry.zone].intersecting > direct_cells {
                    zone_tiles += 1;
                    samples = samples.saturating_add(entry.cells.len());
                }
            }
        }
        let extra = sample_bytes(samples).saturating_add(index);
        let (share, state) = Share::for_batch(
            source,
            probabilities.len(),
            large * bands,
            zone_tiles.saturating_mul(bands),
            available.saturating_sub(extra),
        )?;
        let selection = QuantileSelection {
            direct_cells,
            probabilities,
            share,
        };
        Ok((Some(selection), extra + state))
    }
}
#[derive(Default, Serialize)]
pub struct Metrics {
    pub geometry_compilations: usize,
    pub geometry_cache_hits: usize,
    pub source_opens: usize,
    pub source_acquisitions: usize,
    pub lazy_source_cache_hits: usize,
    pub windows_read: usize,
    pub decoded_cache_hits: usize,
    pub decoded_cache_hit_payload_bytes: u64,
    pub decoded_cache_admitted_payload_bytes: u64,
    pub decoded_cache_evictions: u64,
    pub decoded_cache_admission_rejections: u64,
    pub decoded_cache_resident_bytes: usize,
    pub decoded_cache_budget_bytes: usize,
    pub decoded_value_bytes: u64,
    pub raw_band_cell_visits: u64,
    pub shared_range_reductions: usize,
    pub row_prefix_builds: usize,
    pub row_prefix_rejections: usize,
    pub row_prefix_input_visits: u64,
    pub row_prefix_ranges: usize,
    pub row_range_fallbacks: usize,
    pub row_direct_spans: usize,
    pub summary_records_read: usize,
    pub source_summary_records_read: usize,
    pub band_group_reads: usize,
    pub summarized_polygon_tiles: usize,
    pub geometry_bytes: usize,
    pub accumulator_reserved_bytes: usize,
    pub accumulator_states: usize,
    pub reducer_identity_builds: usize,
    pub numeric_results_direct: usize,
    pub checkpoint_reserved_bytes: usize,
    pub peak_tracked_bytes: usize,
    pub output_rows: usize,
    pub network_requests: u64,
    pub network_body_bytes: u64,
    pub network_get_requests: u64,
    pub network_head_requests: u64,
    pub transfer_cache_hits: u64,
    pub job_setup_ms: f64,
    pub source_acquisition_ms: f64,
    pub verification_ms: f64,
    pub grid_hash_ms: f64,
    pub result_assembly_ms: f64,
    pub output_accounting_ms: f64,
    pub checkpoint_ms: f64,
    pub page_assembly_ms: f64,
    pub next_ms: f64,
    pub window_policy_ms: f64,
    pub window_policy_promotions: usize,
    pub window_policy_fallbacks: usize,
    pub last_window_policy: Option<Value>,
    pub geometry_layout_digest: String,
    pub geometry_tasks: usize,
    pub compilation_ms: f64,
    pub io_ms: f64,
    pub read_decode_ms: f64,
    pub normalization_ms: f64,
    pub read_window_validation_ms: f64,
    pub raster_io_calls: usize,
    pub decoded_cache_ms: f64,
    pub expression_ms: f64,
    /// Mask-only work in completed evaluation phases; partial phases excluded.
    /// A later window/query failure does not undo an already completed phase.
    pub mask_expression_cells: u64,
    pub mask_expression_passes: u64,
    pub shared_mask_peak_bytes: usize,
    pub reduction_ms: f64,
}
struct LazyReader {
    // The immutable JobSpec already owns and accounts for the complete key.
    // Indexing it avoids duplicating or serializing transport credentials.
    spec_index: usize,
    source: Box<dyn WindowSource>,
}

#[derive(Serialize)]
struct NumericRow {
    result_id: String,
    zone_id: String,
    zone_version: String,
    slice_id: String,
    bands: Vec<NumericBand>,
    #[serde(skip)]
    selected_cell_equivalents: f64,
    #[serde(skip)]
    polygon_cell_equivalents: f64,
}

enum ReadyRow {
    Json(Value),
    Numeric(NumericRow),
}

impl ReadyRow {
    fn output_charge(&self) -> Result<usize> {
        match self {
            ReadyRow::Json(v) => output_charge(v),
            ReadyRow::Numeric(r) => {
                let retained = std::mem::size_of::<ReadyRow>()
                    .saturating_add(r.result_id.capacity())
                    .saturating_add(r.zone_id.capacity())
                    .saturating_add(r.zone_version.capacity())
                    .saturating_add(r.slice_id.capacity())
                    .saturating_add(
                        r.bands
                            .capacity()
                            .saturating_mul(std::mem::size_of::<NumericBand>()),
                    );
                let wire = 96usize
                    .saturating_add(
                        (r.result_id.len()
                            + r.zone_id.len()
                            + r.zone_version.len()
                            + r.slice_id.len())
                        .saturating_mul(6),
                    )
                    .saturating_add(r.bands.len().saturating_mul(384));
                Ok(retained
                    .saturating_add(wire.saturating_mul(2))
                    .saturating_add(256))
            }
        }
    }

    fn into_value(self) -> Result<Value> {
        match self {
            ReadyRow::Json(v) => Ok(v),
            ReadyRow::Numeric(r) => Ok(serde_json::to_value(r)?),
        }
    }
}

pub struct Job {
    spec: JobSpec,
    fingerprint: String,
    pins: Vec<Option<Pin>>,
    cursor: usize,
    geometries: BTreeMap<String, Geometry>,
    ready: VecDeque<(ReadyRow, usize)>,
    ready_bytes: usize,
    descriptor: Option<Value>,
    descriptor_charge: usize,
    spec_bytes: usize,
    checkpoint_reserve: usize,
    pub metrics: Metrics,
    resume_check: bool,
    lazy_reader: Option<LazyReader>,
}

fn bounded_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 1024
}
impl Job {
    pub fn new(
        spec: JobSpec,
        checkpoint: Option<Checkpoint>,
        spec_bytes: usize,
        available: usize,
    ) -> Result<Self> {
        let setup_start = Instant::now();
        ensure!(
            (1..=1_000_000).contains(&spec.zones.len()) && (1..=4096).contains(&spec.slices.len()),
            "batch requires 1..1000000 zones and 1..4096 slices"
        );
        ensure!(bounded_id(&spec.crs), "invalid batch CRS");
        let mut ids = BTreeSet::new();
        for z in &spec.zones {
            ensure!(
                bounded_id(&z.id) && bounded_id(&z.version) && ids.insert(&z.id),
                "zone IDs must be unique with nonempty version"
            );
        }
        ids.clear();
        for s in &spec.slices {
            ensure!(
                bounded_id(&s.id) && ids.insert(&s.id),
                "slice IDs must be unique"
            );
            ensure!(
                s.source.is_some() != s.spec.is_some(),
                "slice requires exactly one source handle or spec"
            );
            ensure!(
                s.source.as_ref().is_none_or(|v| bounded_id(v))
                    && s.time.as_ref().is_none_or(|v| bounded_id(v))
                    && s.variable.as_ref().is_none_or(|v| bounded_id(v)),
                "slice metadata exceeds budget"
            );
            ensure!(
                s.index.as_ref().is_none_or(|v| v.len() <= 4096),
                "index location too long"
            );
            ensure!(
                s.expected_build_id.is_none() || s.index.is_some(),
                "expected_build_id requires index"
            );
        }
        ensure!(
            [32, 64, 128, 256, 512].contains(&spec.tile_edge),
            "unsupported batch tile edge"
        );
        if spec.output_mode == OutputMode::Numeric {
            let stats: BTreeSet<_> = spec
                .options
                .statistics
                .as_ref()
                .map(|v| v.iter().map(String::as_str).collect())
                .unwrap_or_default();
            ensure!(
                stats == BTreeSet::from(["sum", "support", "mean", "min", "max", "count"])
                    && spec.options.weight_band.is_none()
                    && !spec.options.has_new_reducers()
                    && spec.options.histogram_edges.is_none(),
                "numeric output requires exactly sum/support/mean/min/max/count without weighted or extended reducers"
            );
        }
        let checkpoint_reserve = spec.slices.len().saturating_mul(32 << 10);
        let b = &spec.budget;
        ensure!(
            b.workers == 1,
            "batch currently supports exactly one native worker per job"
        );
        ensure!(
            (1 << 20..=1 << 30).contains(&b.working_bytes) && b.working_bytes <= available,
            "batch working budget exceeds available session memory"
        );
        ensure!(
            b.geometry_bytes > 0
                && b.tile_bytes > 0
                && b.output_bytes > 0
                && b.output_bytes <= 256 << 20
                && b.max_windows > 0
                && b.max_windows <= 1_000_000
                && b.decoded_bytes > 0
                && b.max_contributions > 0
                && b.max_contributions <= 4_000_000_000,
            "invalid batch budget"
        );
        ensure!(
            b.geometry_bytes
                .saturating_add(b.tile_bytes)
                .saturating_add(b.output_bytes)
                .saturating_add(spec_bytes)
                .saturating_add(checkpoint_reserve)
                < b.working_bytes,
            "batch subdivisions exceed working budget"
        );
        // Declared interpretation/content pins belong to the job even before a lazy
        // slice is opened. Transport locations, credentials and verification policy
        // are deliberately excluded; first-use pins still verify actual sources.
        let identity = json!({"zones":spec.zones.iter().map(|z|json!({"id":z.id,"version":z.version,"geometry":z.geometry})).collect::<Vec<_>>(),
            "slices":spec.slices.iter().map(|s| {
                let mut slice = json!({"id":s.id,"time":s.time,"variable":s.variable,"bands":s.bands});
                if let Some(source) = &s.spec {
                    slice["declared_source"] = json!({
                        "format":source.format,"variable":source.variable,"crs":source.crs,
                        "longitude_shift":source.longitude_shift,"bands":source.bands,
                        "identity":source.identity.as_ref().map(|identity| json!({
                            "sha256":identity.sha256.to_ascii_lowercase(),"byte_length":identity.byte_length
                        }))
                    });
                }
                slice
            }).collect::<Vec<_>>(),
            "crs":spec.crs,"options":spec.options,"expression":spec.expression,"mask":spec.mask});
        let mut identity = identity;
        if spec.reproject {
            identity["reproject"] = json!(true);
        }
        let fingerprint = blake3::hash(&serde_json::to_vec(&identity)?)
            .to_hex()
            .to_string();
        let mut pins = vec![None; spec.slices.len()];
        let mut cursor = 0;
        let mut resume_check = false;
        if let Some(c) = checkpoint {
            ensure!(
                c.version == 1
                    && c.fingerprint == fingerprint
                    && c.pins.len() == pins.len()
                    && c.next_row <= spec.zones.len() * spec.slices.len(),
                "checkpoint incompatible with job"
            );
            ensure!(
                c.pins
                    .iter()
                    .take(c.next_row.div_ceil(spec.zones.len()))
                    .all(Option::is_some),
                "checkpoint missing committed source pins"
            );
            ensure!(
                c.pins.iter().flatten().all(pin_is_bounded),
                "checkpoint pin identifier exceeds source or digest bounds"
            );
            pins = c.pins;
            cursor = c.next_row;
            resume_check = true;
        }
        Ok(Self {
            spec,
            fingerprint,
            pins,
            cursor,
            geometries: BTreeMap::new(),
            ready: VecDeque::new(),
            ready_bytes: 0,
            descriptor: None,
            descriptor_charge: 0,
            spec_bytes,
            checkpoint_reserve,
            metrics: Metrics {
                checkpoint_reserved_bytes: checkpoint_reserve,
                job_setup_ms: setup_start.elapsed().as_secs_f64() * 1000.,
                ..Metrics::default()
            },
            resume_check,
            lazy_reader: None,
        })
    }
    pub fn reservation(&self) -> usize {
        self.spec.budget.working_bytes
    }
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            version: 1,
            fingerprint: self.fingerprint.clone(),
            next_row: self.cursor,
            pins: self.pins.clone(),
        }
    }
    pub fn info(&self) -> Value {
        json!({"fingerprint":self.fingerprint,"total_rows":self.spec.zones.len()*self.spec.slices.len(),"next_row":self.cursor,"schedule":self.spec.schedule,"geometry_layout":self.spec.geometry_layout,"budget":self.spec.budget,"checkpoint":self.checkpoint()})
    }

    /// Compatibility entry point: every page carries a resumable checkpoint.
    pub fn next<'a, F>(&mut self, max_rows: usize, open: F, cancel: &AtomicBool) -> Result<Value>
    where
        F: FnMut(&Slice) -> Result<Box<dyn WindowSource + 'a>>,
    {
        self.next_with_checkpoint(max_rows, true, open, cancel)
    }

    /// Suppression skips cloning/serializing the growing pin vector. Final pages
    /// always include their checkpoint; `info` can snapshot one without IO.
    pub fn next_with_checkpoint<'a, F>(
        &mut self,
        max_rows: usize,
        include_checkpoint: bool,
        open: F,
        cancel: &AtomicBool,
    ) -> Result<Value>
    where
        F: FnMut(&Slice) -> Result<Box<dyn WindowSource + 'a>>,
    {
        self.next_with_cache(
            max_rows,
            include_checkpoint,
            open,
            cancel,
            &mut TileCache::default(),
        )
    }

    /// Session cache capacity is reserved once by the caller outside each job's
    /// working reservation. Exclusive borrowing serializes lookup/read/admission
    /// and supplies single-flight execution without a second worker cache.
    pub fn next_with_cache<'a, F>(
        &mut self,
        max_rows: usize,
        include_checkpoint: bool,
        mut open: F,
        cancel: &AtomicBool,
        cache: &mut TileCache,
    ) -> Result<Value>
    where
        F: FnMut(&Slice) -> Result<Box<dyn WindowSource + 'a>>,
    {
        let next_start = Instant::now();
        ensure!(
            (1..=4096).contains(&max_rows),
            "page rows must be in 1..4096"
        );
        check_cancel(cancel)?;
        if self.resume_check {
            // Every committed pin is still verified, even when its reader reuses
            // the preceding slice's identical source specification.
            for i in 0..self.pins.len() {
                let Some(pin) = self.pins[i].clone() else {
                    continue;
                };
                if self.spec.slices[i].spec.is_some() {
                    let (cached, before) = self.take_lazy_reader(i, cancel)?;
                    let result = self.verify_resume_pin(i, cached.source.as_ref(), &pin, cancel);
                    self.record_source_access(&before, &cached.source.diagnostics());
                    if result.is_ok() {
                        self.lazy_reader = Some(cached);
                    }
                    result?;
                } else {
                    // Avoid retaining an unrelated owned reader alongside a
                    // factory-borrowed resident/registered source.
                    self.lazy_reader = None;
                    let source = open(&self.spec.slices[i])?;
                    self.metrics.source_acquisitions += 1;
                    let before = source.diagnostics();
                    let result = self.verify_resume_pin(i, source.as_ref(), &pin, cancel);
                    self.record_source_access(&before, &source.diagnostics());
                    result?;
                }
            }
            self.resume_check = false;
        }
        if self.ready.is_empty() && self.cursor == self.spec.zones.len() * self.spec.slices.len() {
            // Completed-page polling is idempotent, including accumulated metrics.
            let mut page = json!({"rows":[],"complete":true,"metrics":self.metrics,
                "buffered_rows":0,"buffered_output_bytes":self.ready_bytes,"checkpoint":self.checkpoint()});
            if let Some(descriptor) = &self.descriptor {
                page["descriptor"] = descriptor.clone();
            }
            return Ok(page);
        }
        if self.ready.is_empty() && self.cursor < self.spec.zones.len() * self.spec.slices.len() {
            let slice_index = self.cursor / self.spec.zones.len();
            let skip = self.cursor % self.spec.zones.len();
            let acquisition_start = Instant::now();
            let rows = if self.spec.slices[slice_index].spec.is_some() {
                let (cached, before) = self.take_lazy_reader(slice_index, cancel)?;
                self.metrics.source_acquisition_ms +=
                    acquisition_start.elapsed().as_secs_f64() * 1000.;
                let result = self
                    .run_slice(slice_index, cached.source.as_ref(), cancel, cache)
                    .and_then(|rows| {
                        check_cancel(cancel)?;
                        Ok(rows)
                    });
                self.record_source_access(&before, &cached.source.diagnostics());
                if result.is_ok() {
                    self.lazy_reader = Some(cached);
                }
                result?
            } else {
                self.lazy_reader = None;
                let source = open(&self.spec.slices[slice_index])?;
                self.metrics.source_acquisitions += 1;
                let before = source.diagnostics();
                self.metrics.source_acquisition_ms +=
                    acquisition_start.elapsed().as_secs_f64() * 1000.;
                let result = self.run_slice(slice_index, source.as_ref(), cancel, cache);
                self.record_source_access(&before, &source.diagnostics());
                result?
            };
            // No partial successful slice is published after any reduction/read failure.
            let accounting_start = Instant::now();
            self.ready = rows.into_iter().skip(skip).collect();
            self.ready_bytes = self
                .ready
                .iter()
                .map(|(_, charge)| *charge)
                .sum::<usize>()
                .saturating_add(self.descriptor_charge);
            self.metrics.output_accounting_ms += accounting_start.elapsed().as_secs_f64() * 1000.;
            ensure!(
                self.ready_bytes <= self.spec.budget.output_bytes,
                "batch output slice exceeds output budget"
            );
        }
        let mut rows = Vec::new();
        while rows.len() < max_rows {
            if let Some((row, charge)) = self.ready.pop_front() {
                let accounting_start = Instant::now();
                self.ready_bytes = self.ready_bytes.saturating_sub(charge);
                self.metrics.output_accounting_ms +=
                    accounting_start.elapsed().as_secs_f64() * 1000.;
                rows.push(row.into_value()?);
                self.cursor += 1;
                self.metrics.output_rows += 1;
            } else {
                break;
            }
        }
        let complete = self.cursor == self.spec.zones.len() * self.spec.slices.len();
        let page_start = Instant::now();
        let mut page = json!({"complete":complete,
            "buffered_rows":self.ready.len(),"buffered_output_bytes":self.ready_bytes});
        page["rows"] = Value::Array(rows);
        if let Some(descriptor) = &self.descriptor {
            page["descriptor"] = descriptor.clone();
        }
        self.metrics.page_assembly_ms += page_start.elapsed().as_secs_f64() * 1000.;
        if include_checkpoint || complete {
            let checkpoint_start = Instant::now();
            page["checkpoint"] = serde_json::to_value(self.checkpoint())?;
            self.metrics.checkpoint_ms += checkpoint_start.elapsed().as_secs_f64() * 1000.;
        }
        self.metrics.next_ms += next_start.elapsed().as_secs_f64() * 1000.;
        page["metrics"] = serde_json::to_value(&self.metrics)?;
        Ok(page)
    }

    /// Drain the entire batch job directly into a flat columnar `ColumnarBatchTable`
    /// without materializing intermediate per-row `serde_json::Value` trees on `Numeric` jobs.
    pub fn pull_all_columnar<'a, F>(
        &mut self,
        mut open: F,
        cancel: &AtomicBool,
        cache: &mut TileCache,
    ) -> Result<crate::arrow_abi::ColumnarBatchTable>
    where
        F: FnMut(&Slice) -> Result<Box<dyn WindowSource + 'a>>,
    {
        let est_bands = self.spec.options.bands.len().max(1);
        let total_zone_slices = self.spec.zones.len().saturating_mul(self.spec.slices.len());
        let mut table = crate::arrow_abi::ColumnarBatchTable::with_capacity(
            total_zone_slices.saturating_mul(est_bands).min(1_048_576),
        );
        while self.cursor < total_zone_slices || !self.ready.is_empty() {
            check_cancel(cancel)?;
            if self.ready.is_empty() {
                let slice_index = self.cursor / self.spec.zones.len();
                let skip = self.cursor % self.spec.zones.len();
                let acquisition_start = Instant::now();
                let rows = if self.spec.slices[slice_index].spec.is_some() {
                    let (cached, before) = self.take_lazy_reader(slice_index, cancel)?;
                    self.metrics.source_acquisition_ms +=
                        acquisition_start.elapsed().as_secs_f64() * 1000.;
                    let result = self
                        .run_slice(slice_index, cached.source.as_ref(), cancel, cache)
                        .and_then(|r| {
                            check_cancel(cancel)?;
                            Ok(r)
                        });
                    self.record_source_access(&before, &cached.source.diagnostics());
                    if result.is_ok() {
                        self.lazy_reader = Some(cached);
                    }
                    result?
                } else {
                    self.lazy_reader = None;
                    let source = open(&self.spec.slices[slice_index])?;
                    self.metrics.source_acquisitions += 1;
                    let before = source.diagnostics();
                    self.metrics.source_acquisition_ms +=
                        acquisition_start.elapsed().as_secs_f64() * 1000.;
                    let result = self.run_slice(slice_index, source.as_ref(), cancel, cache);
                    self.record_source_access(&before, &source.diagnostics());
                    result?
                };
                self.ready = rows.into_iter().skip(skip).collect();
                self.ready_bytes = self
                    .ready
                    .iter()
                    .map(|(_, charge)| *charge)
                    .sum::<usize>()
                    .saturating_add(self.descriptor_charge);
                ensure!(
                    self.ready_bytes <= self.spec.budget.output_bytes,
                    "batch output slice exceeds output budget"
                );
            }
            while let Some((row, charge)) = self.ready.pop_front() {
                self.ready_bytes = self.ready_bytes.saturating_sub(charge);
                self.cursor += 1;
                self.metrics.output_rows += 1;
                match row {
                    ReadyRow::Numeric(nr) => {
                        for b in nr.bands {
                            let status = band_status(
                                nr.polygon_cell_equivalents,
                                nr.selected_cell_equivalents,
                                b.covered_cell_equivalents,
                            );
                            table.zone_ids.push(nr.zone_id.clone());
                            table.slice_ids.push(nr.slice_id.clone());
                            table.bands.push(b.band as u32);
                            table.status.push(status);
                            table.fractional_sum.push(b.fractional_sum);
                            table
                                .covered_cell_equivalents
                                .push(b.covered_cell_equivalents);
                            table
                                .selected_cell_equivalents
                                .push(nr.selected_cell_equivalents);
                            table.valid_cell_count.push(b.valid_cell_count as u64);
                            table.coverage_weighted_mean.push(b.coverage_weighted_mean);
                            table.min.push(b.min);
                            table.max.push(b.max);
                            table.variance.push(None);
                            table.stddev.push(None);
                            table.median.push(None);
                        }
                    }
                    ReadyRow::Json(val) => {
                        let zone_id = val["zone_id"].as_str().unwrap_or("").to_string();
                        let slice_id = val["slice_id"].as_str().unwrap_or("").to_string();
                        if let Some(bands) = val["bands"].as_array() {
                            for b in bands {
                                // A missing value must not look like a real 0 or "ok".
                                let number = |key: &str| {
                                    b[key]
                                        .as_f64()
                                        .with_context(|| format!("batch result without {key}"))
                                };
                                let status = BAND_STATUSES
                                    .into_iter()
                                    .find(|status| b["status"] == *status)
                                    .context("batch result with an unknown status")?;
                                table.zone_ids.push(zone_id.clone());
                                table.slice_ids.push(slice_id.clone());
                                table.bands.push(b["band"].as_u64().unwrap_or(0) as u32);
                                table.status.push(status);
                                table.fractional_sum.push(number("fractional_sum")?);
                                table
                                    .covered_cell_equivalents
                                    .push(number("covered_cell_equivalents")?);
                                table
                                    .selected_cell_equivalents
                                    .push(number("selected_cell_equivalents")?);
                                table
                                    .valid_cell_count
                                    .push(number("valid_cell_count")? as u64);
                                table
                                    .coverage_weighted_mean
                                    .push(b["coverage_weighted_mean"].as_f64());
                                table.min.push(b["min"].as_f64());
                                table.max.push(b["max"].as_f64());
                                table.variance.push(b["variance"].as_f64());
                                table.stddev.push(b["stddev"].as_f64());
                                table.median.push(b["median"].as_f64());
                            }
                        }
                    }
                }
            }
        }
        Ok(table)
    }

    fn take_lazy_reader(&mut self, si: usize, cancel: &AtomicBool) -> Result<(LazyReader, Value)> {
        check_cancel(cancel)?;
        if let Some(cached) = self.lazy_reader.take() {
            if self.spec.slices[cached.spec_index].spec == self.spec.slices[si].spec {
                self.metrics.source_acquisitions += 1;
                self.metrics.lazy_source_cache_hits += 1;
                let before = cached.source.diagnostics();
                return Ok((cached, before));
            }
            // `cached` is dropped here, before another original-source open.
        }
        let reserved = self
            .spec_bytes
            .checked_add(self.metrics.geometry_bytes)
            .and_then(|n| n.checked_add(self.spec.budget.tile_bytes))
            .and_then(|n| {
                self.spec
                    .budget
                    .output_bytes
                    .checked_mul(3)
                    .and_then(|o| n.checked_add(o))
            })
            .and_then(|n| n.checked_add(crate::source::NATIVE_SOURCE_RETAINED_BYTES))
            .and_then(|n| n.checked_add(std::mem::size_of::<LazyReader>()))
            .ok_or_else(|| anyhow::anyhow!("lazy source reader reservation overflow"))?;
        ensure!(
            reserved <= self.spec.budget.working_bytes,
            "lazy source reader exceeds working budget"
        );
        self.metrics.peak_tracked_bytes = self.metrics.peak_tracked_bytes.max(reserved);
        let source = crate::io::open_source(
            self.spec.slices[si].spec.as_ref().expect("lazy source"),
            cancel,
        )?;
        self.metrics.source_acquisitions += 1;
        self.metrics.source_opens += 1;
        let checked = (|| -> Result<()> {
            ensure!(
                source.retained_memory_bound() <= crate::source::NATIVE_SOURCE_RETAINED_BYTES,
                "lazy source reader exceeds its reserved capacity"
            );
            // Eviction or a failed cached verification must not allow reopening
            // the identical declaration as a different source generation.
            for (prior, pin) in self.pins.iter().enumerate() {
                if self.spec.slices[prior].spec == self.spec.slices[si].spec {
                    if let Some(pin) = pin {
                        ensure!(
                            source.metadata().source_id == pin.source_id
                                && source.metadata().grid.identity() == pin.grid_id,
                            "lazy source version changed after an earlier slice"
                        );
                    }
                }
            }
            Ok(())
        })();
        if let Err(error) = checked {
            self.record_source_access(&json!({}), &source.diagnostics());
            return Err(error);
        }
        Ok((
            LazyReader {
                spec_index: si,
                source,
            },
            json!({}),
        ))
    }

    fn verify_resume_pin(
        &self,
        si: usize,
        source: &dyn WindowSource,
        pin: &Pin,
        cancel: &AtomicBool,
    ) -> Result<()> {
        check_cancel(cancel)?;
        source.verify_immutable()?;
        ensure!(
            source.metadata().source_id == pin.source_id
                && source.metadata().grid.identity() == pin.grid_id,
            "checkpoint source version changed"
        );
        if let Some(path) = &self.spec.slices[si].index {
            let ix = PersistedIndex::open(
                path,
                pin.index_build_id.as_deref(),
                self.spec.budget.tile_bytes,
                cancel,
            )?;
            ix.verify_source_metadata(source)?;
        }
        check_cancel(cancel)
    }

    fn record_source_access(&mut self, before: &Value, after: &Value) {
        let delta = |key: &str| {
            after["remote"][key]
                .as_u64()
                .unwrap_or(0)
                .saturating_sub(before["remote"][key].as_u64().unwrap_or(0))
        };
        self.metrics.network_requests += delta("requests");
        self.metrics.network_body_bytes += delta("received_bytes");
        self.metrics.network_get_requests += delta("get_requests");
        self.metrics.network_head_requests += delta("head_requests");
        self.metrics.transfer_cache_hits += delta("cache_hits");
    }

    fn run_slice(
        &mut self,
        si: usize,
        source: &dyn WindowSource,
        cancel: &AtomicBool,
        cache: &mut TileCache,
    ) -> Result<Vec<(ReadyRow, usize)>> {
        crate::source::check_on_failure(source, || self.measure_slice(si, source, cancel, cache))
    }

    fn measure_slice(
        &mut self,
        si: usize,
        source: &dyn WindowSource,
        cancel: &AtomicBool,
        cache: &mut TileCache,
    ) -> Result<Vec<(ReadyRow, usize)>> {
        let verification_start = Instant::now();
        source.verify_before_query()?;
        let meta = source.metadata();
        meta.grid.validate()?;
        let cache_identity = crate::tile_cache::source_key(source)?;
        let cache_before = cache.stats();
        self.metrics.decoded_cache_budget_bytes = cache.limit();
        let mut index = if self.spec.schedule == Schedule::Mixed {
            self.spec.slices[si]
                .index
                .as_ref()
                .map(|path| {
                    PersistedIndex::open(
                        path,
                        self.spec.slices[si].expected_build_id.as_deref(),
                        self.spec.budget.tile_bytes,
                        cancel,
                    )
                })
                .transpose()?
        } else {
            None
        };
        if let Some(ix) = &index {
            ix.verify_source_metadata(source)?;
        }
        self.metrics.verification_ms += verification_start.elapsed().as_secs_f64() * 1000.;
        let hash_start = Instant::now();
        let grid_id = meta.grid.identity();
        self.metrics.grid_hash_ms += hash_start.elapsed().as_secs_f64() * 1000.;
        let pin = Pin {
            source_id: meta.source_id.clone(),
            grid_id,
            index_build_id: index.as_ref().map(|i| i.header().build_id.clone()),
        };
        if let Some(old) = &self.pins[si] {
            ensure!(
                old.source_id == pin.source_id
                    && old.grid_id == pin.grid_id
                    && old.index_build_id == pin.index_build_id,
                "batch source or index version changed"
            );
        }
        ensure!(
            pin_is_bounded(&pin),
            "batch pin identifier exceeds source or digest bounds"
        );
        self.pins[si] = Some(pin.clone());
        let stored = source.stored_summaries();
        if let Some(provider) = stored {
            provider.summary_layout().validate(&meta.grid)?;
        }
        let edge = index.as_ref().map_or_else(
            || stored.map_or(self.spec.tile_edge, |p| p.summary_layout().tile_edge),
            |i| i.header().tile_edge,
        );
        let mut key = format!("{}:{edge}", pin.grid_id);
        let mut options = self.spec.options.clone();
        if let Some(bands) = &self.spec.slices[si].bands {
            options.bands = bands.clone();
        }
        let output_bands = if self.spec.expression.is_some() {
            vec![0]
        } else {
            options.selected_bands(meta.bands.len())
        };
        if self.spec.expression.is_some() {
            ensure!(
                options.bands.is_empty() || options.bands == [0],
                "derived expression exposes one output band"
            );
            ensure!(
                options.weight_band.is_none(),
                "derived expressions currently require explicit separate weight-free reductions"
            );
            options.bands = vec![0];
            options.validate(1)?;
        } else {
            crate::stored_summary::selected_bands(&options, meta.bands.len())?;
        }
        let mut read_bands = BTreeSet::new();
        if let Some(e) = &self.spec.expression {
            read_bands.extend(e.validate(meta.bands.len())?);
        } else {
            read_bands.extend(output_bands.iter().copied());
        }
        if let Some(m) = &self.spec.mask {
            read_bands.extend(m.validate(meta.bands.len())?);
        }
        if let Some(w) = options.weight_band {
            read_bands.insert(w);
        }
        // Constants still require a native tile to establish shape; no validity inherited from this band.
        if read_bands.is_empty() {
            read_bands.insert(0);
        }
        let read_bands: Vec<_> = read_bands.into_iter().collect();
        ensure!(
            output_bands.len() <= 20
                || (self.spec.expression.is_none()
                    && self.spec.mask.is_none()
                    && options.weight_band.is_none()),
            "more than20 batch output bands require direct unweighted bands without expression or query mask"
        );
        if self.spec.window_policy == WindowPolicy::SourceLayout
            && index.is_none()
            && stored.is_none()
            && read_bands.len() <= source.max_read_bands().min(64)
        {
            // Same mathematical grid does not imply identical decoder/mask state.
            // Bounds for every allowed edge include custom-reader and mask layouts.
            // Band ordinal is not a physical fact: identical selected layouts and
            // bounds may reuse geometry across dates. Values/masks are read anew.
            let bounds: Vec<_> = [32usize, 64, 128, 256, 512]
                .into_iter()
                .map(|edge| {
                    let mut shapes = BTreeSet::new();
                    for w in [edge.min(meta.grid.width), meta.grid.width % edge] {
                        for h in [edge.min(meta.grid.height), meta.grid.height % edge] {
                            if w > 0 && h > 0 {
                                shapes.insert((w, h));
                            }
                        }
                    }
                    shapes
                        .into_iter()
                        .map(|(w, h)| (w, h, source.read_buffer_bound(w, h, &read_bands).ok()))
                        .collect::<Vec<_>>()
                })
                .collect();
            let blocks: Vec<_> = read_bands
                .iter()
                .map(|&bi| meta.bands[bi].block_size)
                .collect();
            key.push_str(
                &blake3::hash(&serde_json::to_vec(&(
                    source.access_layout(),
                    bounds,
                    blocks,
                    output_bands.len(),
                ))?)
                .to_hex(),
            );
        }
        // Charge the samples after geometry compilation. A one-pixel zone
        // and a million-pixel zone should not both reserve 65,536 samples.
        let acc_bytes = Acc::retained_bytes_with_samples(&options, 0)?
            .checked_mul(output_bands.len())
            .and_then(|n| n.checked_mul(self.spec.zones.len()))
            .and_then(|n| n.checked_add(Acc::transient_bytes(&options)))
            .ok_or_else(|| anyhow::anyhow!("batch accumulator overflow"))?;
        let fixed = acc_bytes
            .saturating_add(self.spec.budget.tile_bytes)
            .saturating_add(self.spec.budget.output_bytes.saturating_mul(3))
            .saturating_add(self.spec_bytes)
            .saturating_add(self.checkpoint_reserve)
            .saturating_add(source.retained_memory_bound())
            .saturating_add(if self.spec.slices[si].spec.is_some() {
                std::mem::size_of::<LazyReader>()
            } else {
                0
            });
        ensure!(
            fixed <= self.spec.budget.working_bytes,
            "batch accumulator/source/output working budget exceeded before geometry compilation"
        );
        let geometry_limit = self
            .spec
            .budget
            .geometry_bytes
            .min(self.spec.budget.working_bytes - fixed);
        let used: usize = self.geometries.values().map(|g| g.bytes).sum();
        ensure!(
            used <= geometry_limit,
            "retained geometry exceeds remaining working budget"
        );
        if !self.geometries.contains_key(&key) {
            let start = Instant::now();
            let mut g =
                compile_geometry(&self.spec, &meta.grid, edge, geometry_limit - used, cancel)?;
            self.metrics.compilation_ms += start.elapsed().as_secs_f64() * 1000.;
            self.metrics.geometry_compilations += self.spec.zones.len();
            if self.spec.window_policy == WindowPolicy::SourceLayout
                && index.is_none()
                && stored.is_none()
                && read_bands.len() <= source.max_read_bands().min(64)
            {
                let policy_start = Instant::now();
                let planner = g.tiles.len().saturating_mul(192).saturating_add(4096);
                let remaining = geometry_limit.saturating_sub(used).saturating_sub(g.bytes);
                if planner <= remaining && g.tiles.len() <= 16384 {
                    let occupied: Vec<_> = g.tiles.keys().copied().collect();
                    let mut decision = crate::source::select_window_edge(
                        source,
                        edge,
                        &read_bands,
                        &occupied,
                        self.spec.budget.tile_bytes,
                    )?;
                    decision.selected_edge = decision
                        .candidates
                        .iter()
                        .rev()
                        .find(|candidate| {
                            let extra = candidate
                                .edge
                                .saturating_mul(candidate.edge)
                                .saturating_mul(output_bands.len())
                                .saturating_mul(9)
                                .saturating_add(
                                    RowSummary::estimate_bytes(candidate.edge, &options)
                                        .unwrap_or(0),
                                );
                            candidate.eligible
                                && candidate.read_buffer_bound_bytes.saturating_add(extra)
                                    <= self.spec.budget.tile_bytes
                                && candidate.windows <= self.spec.budget.max_windows
                                && candidate
                                    .decoded_cells
                                    .saturating_mul(read_bands.len() as u64)
                                    .saturating_mul(8)
                                    <= self.spec.budget.decoded_bytes
                        })
                        .map_or(edge, |candidate| candidate.edge);
                    self.metrics.last_window_policy = Some(serde_json::to_value(&decision)?);
                    self.metrics.peak_tracked_bytes = self.metrics.peak_tracked_bytes.max(
                        fixed
                            .saturating_add(used)
                            .saturating_add(g.bytes)
                            .saturating_add(planner),
                    );
                    self.metrics.window_policy_ms += policy_start.elapsed().as_secs_f64() * 1000.;
                    if decision.selected_edge != edge {
                        let compile_start = Instant::now();
                        // Both geometries coexist only inside an explicitly reduced
                        // budget. Optional rejection preserves the valid base plan.
                        let promoted = if decision.selected_edge > edge
                            && decision.selected_edge % edge == 0
                        {
                            rebucket_geometry(
                                &g,
                                &self.spec,
                                &meta.grid,
                                decision.selected_edge,
                                remaining.saturating_sub(planner),
                                cancel,
                            )
                        } else {
                            compile_geometry(
                                &self.spec,
                                &meta.grid,
                                decision.selected_edge,
                                remaining.saturating_sub(planner),
                                cancel,
                            )
                        };
                        match promoted {
                            Ok(replacement) => {
                                self.metrics.peak_tracked_bytes =
                                    self.metrics.peak_tracked_bytes.max(
                                        fixed
                                            .saturating_add(used)
                                            .saturating_add(g.bytes)
                                            .saturating_add(planner)
                                            .saturating_add(replacement.bytes),
                                    );
                                g = replacement;
                                self.metrics.window_policy_promotions += 1;
                                self.metrics.geometry_compilations += self.spec.zones.len();
                            }
                            Err(_) => {
                                check_cancel(cancel)?;
                                self.metrics.window_policy_fallbacks += 1;
                            }
                        }
                        self.metrics.compilation_ms +=
                            compile_start.elapsed().as_secs_f64() * 1000.;
                    }
                } else {
                    self.metrics.window_policy_fallbacks += 1;
                    self.metrics.window_policy_ms += policy_start.elapsed().as_secs_f64() * 1000.;
                }
            }
            if let Some(decision) = self.metrics.last_window_policy.as_mut() {
                decision["executed_edge"] = json!(g.edge);
                decision["replacement_accepted"] = json!(g.edge != edge);
            }
            let digest_start = Instant::now();
            let mut digest = blake3::Hasher::new();
            digest.update(self.metrics.geometry_layout_digest.as_bytes());
            let mut buf = [0u8; 4096];
            let mut pos = 0usize;
            let flush = |d: &mut blake3::Hasher, b: &[u8; 4096], p: &mut usize| {
                if *p > 0 {
                    d.update(&b[..*p]);
                    *p = 0;
                }
            };
            let push_usize =
                |d: &mut blake3::Hasher, b: &mut [u8; 4096], p: &mut usize, v: usize| {
                    let bytes = v.to_le_bytes();
                    if *p + bytes.len() > b.len() {
                        d.update(&b[..*p]);
                        *p = 0;
                    }
                    b[*p..*p + bytes.len()].copy_from_slice(&bytes);
                    *p += bytes.len();
                };
            let push_u64 = |d: &mut blake3::Hasher, b: &mut [u8; 4096], p: &mut usize, v: u64| {
                let bytes = v.to_le_bytes();
                if *p + bytes.len() > b.len() {
                    d.update(&b[..*p]);
                    *p = 0;
                }
                b[*p..*p + bytes.len()].copy_from_slice(&bytes);
                *p += bytes.len();
            };
            push_usize(&mut digest, &mut buf, &mut pos, g.edge);
            for ((ty, tx), tile) in &g.tiles {
                push_usize(&mut digest, &mut buf, &mut pos, *ty);
                push_usize(&mut digest, &mut buf, &mut pos, *tx);
                for selection in &tile.selections {
                    push_usize(&mut digest, &mut buf, &mut pos, selection.zone);
                    for span in &selection.spans {
                        push_usize(&mut digest, &mut buf, &mut pos, span.row);
                        push_usize(&mut digest, &mut buf, &mut pos, span.start);
                        push_usize(&mut digest, &mut buf, &mut pos, span.end);
                    }
                    for cell in &selection.cells {
                        push_usize(&mut digest, &mut buf, &mut pos, cell.row);
                        push_usize(&mut digest, &mut buf, &mut pos, cell.col);
                        push_u64(&mut digest, &mut buf, &mut pos, cell.fraction.to_bits());
                    }
                }
            }
            flush(&mut digest, &buf, &mut pos);
            self.metrics.geometry_layout_digest = digest.finalize().to_hex().to_string();
            self.metrics.geometry_tasks += g.tiles.len();
            self.metrics.compilation_ms += digest_start.elapsed().as_secs_f64() * 1000.;
            self.geometries.insert(key.clone(), g);
        } else {
            self.metrics.geometry_cache_hits += self.spec.zones.len();
        }
        self.metrics.geometry_bytes = self.geometries.values().map(|g| g.bytes).sum();
        let geometry = &self.geometries[&key];
        let tracked = fixed.saturating_add(self.metrics.geometry_bytes);
        ensure!(
            tracked <= self.spec.budget.working_bytes,
            "batch accumulator/geometry/output working budget exceeded"
        );
        let (selection, extra) = if options.needs_quantiles() {
            let can_select = options.quantile_max_samples.is_none()
                && options.weight_band.is_none()
                && !options.wants_new("weighted_median")
                && !options.wants_new("weighted_quantiles")
                && self.spec.expression.is_none()
                && self.spec.mask.is_none();
            geometry.quantile_plan(
                source,
                &output_bands,
                can_select.then(|| options.target_unweighted_probabilities()),
                options.quantile_max_samples,
                self.spec.budget.working_bytes - tracked,
                cancel,
            )?
        } else {
            (None, 0)
        };
        self.metrics.accumulator_reserved_bytes = acc_bytes + extra;
        self.metrics.peak_tracked_bytes = self.metrics.peak_tracked_bytes.max(tracked + extra);
        let select_batch_quantiles = selection.is_some();
        let exec_options = if select_batch_quantiles {
            options.without_unweighted_quantiles()
        } else {
            options.clone()
        };
        let full_recipe = Recipe::new(&options);
        let recipe = if select_batch_quantiles {
            Recipe::new(&exec_options)
        } else {
            Arc::clone(&full_recipe)
        };
        self.metrics.reducer_identity_builds += 1;
        self.metrics.accumulator_states += self.spec.zones.len() * output_bands.len();
        let mut accumulators: Vec<Vec<Acc>> = (0..self.spec.zones.len())
            .map(|_| output_bands.iter().map(|_| Acc::new(&recipe)).collect())
            .collect();
        let mut io = SliceIo::new(&self.spec.budget);
        let mut contributions = 0usize;
        let eligible = exec_options.summaries_eligible()
            && self.spec.expression.is_none()
            && self.spec.mask.is_none();
        // Direct zero-copy physical-tile grouped multi-core batch fast path.
        // Handles whole-tile summaries first, then batches all eligible unsummarized
        // tiles into `source.reduce_native_batch_tiles` with exact budget enforcement
        // and canonical deterministic merge order. Any remaining tiles (e.g. heavy
        // row-prefix overlap or cross-tile spans) fall through cleanly below.
        let mut handled_native_tiles: BTreeSet<(usize, usize)> = BTreeSet::new();
        let mut pre_summarized: BTreeMap<(usize, usize), BTreeSet<usize>> = BTreeMap::new();
        if self.spec.schedule != Schedule::Feature
            && self.spec.expression.is_none()
            && self.spec.mask.is_none()
            && options.weight_band.is_none()
            && self.spec.geometry_layout != GeometryLayout::CompactShared
            && cache.limit() == 0
        {
            if let Some((phys_tw, phys_th)) = source.native_tile_grid() {
                let mut native_tiles: Vec<crate::source::NativeBatchTile<'_>> = Vec::new();
                let mut native_keys: Vec<(usize, usize)> = Vec::new();
                for (&(ty, tx), tile) in &geometry.tiles {
                    check_cancel(cancel)?;
                    if tile.selections.is_empty() {
                        continue;
                    }
                    let (x, y) = (tx * geometry.edge, ty * geometry.edge);
                    let (width, height) = (
                        geometry.edge.min(geometry.grid.width - x),
                        geometry.edge.min(geometry.grid.height - y),
                    );
                    let ptx = x / phys_tw;
                    let pty = y / phys_th;
                    if !tile.rows.is_empty()
                        || (x + width - 1) / phys_tw != ptx
                        || (y + height - 1) / phys_th != pty
                    {
                        continue;
                    }
                    let mut summarized = BTreeSet::new();
                    if eligible {
                        if let Some(ix) = &mut index {
                            let whole: Vec<_> =
                                tile.selections.iter().filter(|s| s.whole).collect();
                            if !whole.is_empty() {
                                let summaries =
                                    ix.read_leaf_summary(ty * ix.header().tiles_x() + tx, cancel)?;
                                self.metrics.summary_records_read += 1;
                                for s in whole {
                                    for (oi, &bi) in output_bands.iter().enumerate() {
                                        work(
                                            &mut contributions,
                                            self.spec.budget.max_contributions,
                                            cancel,
                                        )?;
                                        let sum = &summaries[bi];
                                        accumulators[s.zone][oi].merge_summary(
                                            sum.sum,
                                            sum.valid_count,
                                            sum.min,
                                            sum.max,
                                        );
                                    }
                                    summarized.insert(s.zone);
                                    self.metrics.summarized_polygon_tiles += 1;
                                }
                            }
                        } else if let Some(provider) = stored {
                            let whole: Vec<_> =
                                tile.selections.iter().filter(|s| s.whole).collect();
                            if !whole.is_empty() {
                                let record = ty * provider.summary_layout().levels[0].0 + tx;
                                for (group_number, group) in output_bands.chunks(20).enumerate() {
                                    ensure!(
                                        provider.summary_read_buffer_bound(group)?
                                            <= self.spec.budget.tile_bytes,
                                        "batch source summary read exceeds tile budget"
                                    );
                                    let states = provider.read_summary(record, group, cancel)?;
                                    ensure!(
                                        states.len() == group.len(),
                                        "source returned incompatible summary band count"
                                    );
                                    self.metrics.summary_records_read += 1;
                                    self.metrics.source_summary_records_read += 1;
                                    for selection in &whole {
                                        for (offset, state) in states.iter().enumerate() {
                                            work(
                                                &mut contributions,
                                                self.spec.budget.max_contributions,
                                                cancel,
                                            )?;
                                            accumulators[selection.zone]
                                                [group_number * 20 + offset]
                                                .merge_summary(
                                                    state.sum,
                                                    state.valid_count,
                                                    state.min,
                                                    state.max,
                                                );
                                        }
                                    }
                                }
                                for selection in whole {
                                    summarized.insert(selection.zone);
                                    self.metrics.summarized_polygon_tiles += 1;
                                }
                            }
                        }
                    }
                    let remaining: Vec<crate::source::NativeBatchSelection<'_>> = tile
                        .selections
                        .iter()
                        .filter(|s| !summarized.contains(&s.zone))
                        .map(|s| crate::source::NativeBatchSelection {
                            zone: s.zone,
                            spans: &s.spans,
                            cells: &s.cells,
                        })
                        .collect();
                    if remaining.is_empty() {
                        handled_native_tiles.insert((ty, tx));
                    } else {
                        if !summarized.is_empty() {
                            pre_summarized.insert((ty, tx), summarized);
                        }
                        native_keys.push((ty, tx));
                        native_tiles.push(crate::source::NativeBatchTile {
                            phys_tile_y: pty,
                            phys_tile_x: ptx,
                            local_y: y - pty * phys_th,
                            local_x: x - ptx * phys_tw,
                            width,
                            height,
                            selections: remaining,
                        });
                    }
                }
                if !native_tiles.is_empty() {
                    let read_band_limit = source.max_read_bands();
                    ensure!(
                        (20..=64).contains(&read_band_limit),
                        "invalid source read band capability"
                    );
                    let threads = crate::parallel::effective_threads(None);
                    let max_w = native_tiles.iter().map(|t| t.width).max().unwrap_or(1);
                    let max_h = native_tiles.iter().map(|t| t.height).max().unwrap_or(1);
                    let mut group_start = 0usize;
                    let mut all_handled = true;
                    while group_start < output_bands.len() {
                        let mut group_end = (group_start + read_band_limit).min(output_bands.len());
                        while source.read_buffer_bound(
                            max_w,
                            max_h,
                            &output_bands[group_start..group_end],
                        )? > self.spec.budget.tile_bytes
                        {
                            ensure!(
                                group_end > group_start + 1,
                                "batch tile allocation budget exceeded even for one band"
                            );
                            group_end -= 1;
                        }
                        let output_group = &output_bands[group_start..group_end];
                        let mut trial_io = io;
                        let mut trial_contrib = contributions;
                        for tile in &native_tiles {
                            ensure!(
                                source.read_buffer_bound(tile.width, tile.height, output_group)?
                                    <= self.spec.budget.tile_bytes,
                                "batch tile allocation budget exceeded"
                            );
                            trial_io.reserve(tile.width, tile.height, output_group.len())?;
                            for sel in &tile.selections {
                                let cells =
                                    sel.spans.iter().map(|s| s.end - s.start).sum::<usize>()
                                        + sel.cells.len();
                                work_n(
                                    &mut trial_contrib,
                                    cells.saturating_mul(output_group.len()),
                                    self.spec.budget.max_contributions,
                                    cancel,
                                )?;
                            }
                        }
                        let native_res = {
                            let _scan = crate::source::Scan::bounded(source);
                            source.reduce_native_batch_tiles(
                                &native_tiles,
                                output_group,
                                group_start,
                                &exec_options,
                                self.spec.budget.tile_bytes,
                                threads,
                                &mut accumulators,
                                cancel,
                            )?
                        };
                        if let Some(res) = native_res {
                            self.metrics.decoded_value_bytes += io.bytes - trial_io.bytes;
                            io = trial_io;
                            contributions = trial_contrib;
                            self.metrics.band_group_reads += native_tiles.len();
                            self.metrics.windows_read += native_tiles.len();
                            self.metrics.raster_io_calls += res.raster_io_calls;
                            self.metrics.read_decode_ms += res.read_decode_ms;
                            self.metrics.io_ms += res.read_decode_ms;
                            self.metrics.reduction_ms += res.reduction_ms;
                            self.metrics.raw_band_cell_visits += res.raw_band_cell_visits;
                            if options.has_new_reducers() {
                                for tile in &native_tiles {
                                    for sel in &tile.selections {
                                        for acc in &accumulators[sel.zone][group_start..group_end] {
                                            acc.check_error()?;
                                        }
                                    }
                                }
                            }
                        } else {
                            all_handled = false;
                            break;
                        }
                        group_start = group_end;
                    }
                    if all_handled {
                        handled_native_tiles.extend(native_keys);
                    }
                }
            }
        }
        // Feature baseline deliberately rereads each polygon's tiles; shared modes process a tile once.
        let passes = if self.spec.schedule == Schedule::Feature {
            self.spec.zones.len()
        } else {
            1
        };
        for pass in 0..passes {
            for (&(ty, tx), tile) in &geometry.tiles {
                if handled_native_tiles.contains(&(ty, tx)) {
                    continue;
                }
                check_cancel(cancel)?;
                let selected: Vec<_> = tile
                    .selections
                    .iter()
                    .filter(|s| self.spec.schedule != Schedule::Feature || s.zone == pass)
                    .collect();
                if selected.is_empty() {
                    continue;
                }
                let mut summarized = pre_summarized.remove(&(ty, tx)).unwrap_or_default();
                if eligible && summarized.is_empty() {
                    if let Some(ix) = &mut index {
                        let whole: Vec<_> = selected.iter().filter(|s| s.whole).collect();
                        if !whole.is_empty() {
                            let summaries =
                                ix.read_leaf_summary(ty * ix.header().tiles_x() + tx, cancel)?;
                            self.metrics.summary_records_read += 1;
                            for s in whole {
                                for (oi, &bi) in output_bands.iter().enumerate() {
                                    work(
                                        &mut contributions,
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    let sum = &summaries[bi];
                                    accumulators[s.zone][oi].merge_summary(
                                        sum.sum,
                                        sum.valid_count,
                                        sum.min,
                                        sum.max,
                                    );
                                }
                                summarized.insert(s.zone);
                                self.metrics.summarized_polygon_tiles += 1;
                            }
                        }
                    } else if let Some(provider) = stored {
                        let whole: Vec<_> = selected.iter().filter(|s| s.whole).collect();
                        if !whole.is_empty() {
                            let record = ty * provider.summary_layout().levels[0].0 + tx;
                            for (group_number, group) in output_bands.chunks(20).enumerate() {
                                ensure!(
                                    provider.summary_read_buffer_bound(group)?
                                        <= self.spec.budget.tile_bytes,
                                    "batch source summary read exceeds tile budget"
                                );
                                let states = provider.read_summary(record, group, cancel)?;
                                ensure!(
                                    states.len() == group.len(),
                                    "source returned incompatible summary band count"
                                );
                                self.metrics.summary_records_read += 1;
                                self.metrics.source_summary_records_read += 1;
                                for selection in &whole {
                                    for (offset, state) in states.iter().enumerate() {
                                        work(
                                            &mut contributions,
                                            self.spec.budget.max_contributions,
                                            cancel,
                                        )?;
                                        accumulators[selection.zone][group_number * 20 + offset]
                                            .merge_summary(
                                                state.sum,
                                                state.valid_count,
                                                state.min,
                                                state.max,
                                            );
                                    }
                                }
                            }
                            for selection in whole {
                                summarized.insert(selection.zone);
                                self.metrics.summarized_polygon_tiles += 1;
                            }
                        }
                    }
                }
                if selected.iter().all(|s| summarized.contains(&s.zone)) {
                    continue;
                }
                let (x, y) = (tx * geometry.edge, ty * geometry.edge);
                let (width, height) = (
                    geometry.edge.min(geometry.grid.width - x),
                    geometry.edge.min(geometry.grid.height - y),
                );
                // Read width follows the source capability and actual live
                // buffers. Geometry, consumers and per-band reduction order
                // remain shared across the complete tile.
                let read_band_limit = source.max_read_bands();
                ensure!(
                    (20..=64).contains(&read_band_limit),
                    "invalid source read band capability"
                );
                let mut group_start = 0;
                while group_start < output_bands.len() {
                    let mut group_end = (group_start + read_band_limit).min(output_bands.len());
                    // Direct bands borrow the source window and allocate no
                    // derived raster. Charge that buffer only when constructed.
                    let derived_per_band =
                        if self.spec.expression.is_some() || self.spec.mask.is_some() {
                            width.saturating_mul(height).saturating_mul(9)
                        } else {
                            0
                        };
                    let adaptive_direct = self.spec.expression.is_none()
                        && self.spec.mask.is_none()
                        && options.weight_band.is_none();
                    let mut split_direct = output_bands.len() > 20;
                    if adaptive_direct {
                        while source
                            .read_buffer_bound(
                                width,
                                height,
                                &output_bands[group_start..group_end],
                            )?
                            .saturating_add(
                                derived_per_band.saturating_mul(group_end - group_start),
                            )
                            > self.spec.budget.tile_bytes
                        {
                            ensure!(
                                group_end > group_start + 1,
                                "batch tile allocation budget exceeded even for one band"
                            );
                            group_end -= 1;
                            split_direct = true;
                        }
                    }
                    let output_group = &output_bands[group_start..group_end];
                    let group_read;
                    let read_bands = if !split_direct {
                        &read_bands
                    } else {
                        group_read = output_group.to_vec();
                        &group_read
                    };
                    let input_bound = source.read_buffer_bound(width, height, &read_bands)?;
                    let derived_bound = derived_per_band.saturating_mul(output_group.len());
                    // A separate quantile pass can leave a simpler recipe that
                    // builds row summaries. Charge that recipe, and use direct
                    // spans if the window leaves no room for the row scratch.
                    let row_bound = if eligible
                        && self.spec.schedule != Schedule::Feature
                        && !tile.rows.is_empty()
                    {
                        RowSummary::estimate_bytes(width, &exec_options)
                            .filter(|&bytes| {
                                input_bound.saturating_add(bytes) <= self.spec.budget.tile_bytes
                            })
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    // Optional tile-local mask reuse never changes admission. If
                    // the extra byte mask/header cannot coexist with the same
                    // source and derived windows, retain the original path.
                    let mask_scratch = width
                        .saturating_mul(height)
                        .saturating_add(std::mem::size_of::<Vec<u8>>());
                    let shared_mask_bound = if self.spec.expression.is_none()
                        && self.spec.mask.is_some()
                        && output_group.len() > 1
                        && input_bound
                            .saturating_add(derived_bound)
                            .saturating_add(row_bound)
                            .saturating_add(mask_scratch)
                            <= self.spec.budget.tile_bytes
                    {
                        mask_scratch
                    } else {
                        0
                    };
                    ensure!(
                        input_bound
                            .saturating_add(derived_bound)
                            .saturating_add(row_bound)
                            .saturating_add(shared_mask_bound)
                            <= self.spec.budget.tile_bytes,
                        "batch tile allocation budget exceeded"
                    );
                    let decoded = io.reserve(width, height, read_bands.len())?;
                    self.metrics.band_group_reads += 1;
                    let start = Instant::now();
                    let cache_started = Instant::now();
                    let cache_key = crate::tile_cache::window_key(
                        &cache_identity,
                        [x, y, width, height],
                        &read_bands,
                    );
                    let cached = cache.get(&cache_key);
                    self.metrics.decoded_cache_ms += cache_started.elapsed().as_secs_f64() * 1000.;
                    let raster = if let Some(raster) = cached {
                        source.verify_window([x, y, width, height], &read_bands, cancel)?;
                        self.metrics.decoded_cache_hits += 1;
                        raster
                    } else {
                        let (raster, read_metrics) = source.read_selected_window_cancellable(
                            x,
                            y,
                            width,
                            height,
                            &read_bands,
                            self.spec.budget.tile_bytes
                                - derived_bound
                                - row_bound
                                - shared_mask_bound,
                            cancel,
                        )?;
                        let validation_started = Instant::now();
                        crate::source::validate_window(
                            meta,
                            &raster,
                            [x, y, width, height],
                            &read_bands,
                        )?;
                        self.metrics.read_window_validation_ms +=
                            validation_started.elapsed().as_secs_f64() * 1000.;
                        self.metrics.read_decode_ms += read_metrics.read_decode_ms;
                        self.metrics.normalization_ms += read_metrics.normalization_ms;
                        self.metrics.raster_io_calls += read_metrics.raster_io_calls;
                        self.metrics.windows_read += 1;
                        self.metrics.decoded_value_bytes += decoded;
                        let raster = Arc::new(raster);
                        let cache_started = Instant::now();
                        cache.insert(cache_key, Arc::clone(&raster));
                        self.metrics.decoded_cache_ms +=
                            cache_started.elapsed().as_secs_f64() * 1000.;
                        raster
                    };
                    check_cancel(cancel)?;
                    self.metrics.io_ms += start.elapsed().as_secs_f64() * 1000.;
                    let expr_start = Instant::now();
                    let derived = if let Some(e) = &self.spec.expression {
                        Some(vec![e.evaluate(
                            self.spec.mask.as_ref(),
                            &raster,
                            &read_bands,
                            cancel,
                        )?])
                    } else if shared_mask_bound > 0 {
                        let mask = self.spec.mask.as_ref().unwrap().evaluate_mask(
                            &raster,
                            &read_bands,
                            cancel,
                        )?;
                        self.metrics.mask_expression_cells += mask.len() as u64;
                        self.metrics.mask_expression_passes += 1;
                        self.metrics.shared_mask_peak_bytes =
                            self.metrics.shared_mask_peak_bytes.max(shared_mask_bound);
                        let mut bands = Vec::with_capacity(output_bands.len());
                        for &band in &output_bands {
                            let input = &raster.bands
                                [read_bands.iter().position(|&index| index == band).unwrap()];
                            let mut values = Vec::with_capacity(mask.len());
                            let mut valid = Vec::with_capacity(mask.len());
                            for (i, &admitted) in mask.iter().enumerate() {
                                if i % 4096 == 0 {
                                    check_cancel(cancel)?;
                                }
                                let keep = admitted != 0 && input.valid[i];
                                values.push(if keep { input.values[i] } else { 0. });
                                valid.push(keep);
                            }
                            bands.push(Band {
                                values,
                                valid,
                                unit: None,
                            });
                        }
                        Some(bands)
                    } else if self.spec.mask.is_some() {
                        let bands = output_bands
                            .iter()
                            .map(|&band| {
                                Expr::Band { band }.evaluate(
                                    self.spec.mask.as_ref(),
                                    &raster,
                                    &read_bands,
                                    cancel,
                                )
                            })
                            .collect::<Result<Vec<_>>>()?;
                        self.metrics.mask_expression_cells +=
                            (raster.grid.cells()? as u64) * (output_bands.len() as u64);
                        self.metrics.mask_expression_passes += output_bands.len() as u64;
                        Some(bands)
                    } else {
                        None
                    };
                    self.metrics.expression_ms += expr_start.elapsed().as_secs_f64() * 1000.;
                    let weights = options
                        .weight_band
                        .map(|b| &raster.bands[read_bands.iter().position(|v| *v == b).unwrap()]);
                    let reduction_start = Instant::now();
                    if matches!(
                        self.spec.geometry_layout,
                        GeometryLayout::CompactRows | GeometryLayout::Auto
                    ) && eligible
                        && self.spec.schedule != Schedule::Feature
                    {
                        for (oi, &bi) in output_bands
                            .iter()
                            .enumerate()
                            .filter(|(_, bi)| output_group.contains(bi))
                        {
                            let band =
                                &raster.bands[read_bands.iter().position(|v| *v == bi).unwrap()];
                            let rows = (row_bound > 0).then_some(&tile.rows);
                            for (&row, queries) in rows.into_iter().flatten() {
                                check_cancel(cancel)?;
                                if queries
                                    .iter()
                                    .all(|&(si, _)| summarized.contains(&tile.selections[si].zone))
                                {
                                    continue;
                                }
                                // Preflight the worst-case two input scans before any row allocation.
                                contributions = contributions
                                    .saturating_add(width * (1 + usize::from(options.needs_sum())));
                                ensure!(
                                    contributions <= self.spec.budget.max_contributions,
                                    "batch contribution budget exceeded"
                                );
                                let mut visits = 0;
                                let prefix = RowSummary::build_counted(
                                    band,
                                    row,
                                    width,
                                    &exec_options,
                                    &mut visits,
                                );
                                self.metrics.raw_band_cell_visits += visits;
                                self.metrics.row_prefix_input_visits += visits;
                                self.metrics.row_prefix_builds += usize::from(prefix.is_some());
                                self.metrics.row_prefix_rejections += usize::from(prefix.is_none());
                                for &(si, qi) in queries {
                                    let selection = &tile.selections[si];
                                    if summarized.contains(&selection.zone) {
                                        continue;
                                    }
                                    let span = &selection.spans[qi];
                                    work(
                                        &mut contributions,
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    let acc = &mut accumulators[selection.zone][oi];
                                    if let Some((sum, count, min, max)) =
                                        prefix.as_ref().and_then(|p| p.range(span.start, span.end))
                                    {
                                        acc.merge_summary(sum, count, min, max);
                                        self.metrics.row_prefix_ranges += 1;
                                    } else {
                                        self.metrics.row_range_fallbacks += 1;
                                        for col in span.start..span.end {
                                            work(
                                                &mut contributions,
                                                self.spec.budget.max_contributions,
                                                cancel,
                                            )?;
                                            acc.cell(band, row * width + col, 1., None);
                                            self.metrics.raw_band_cell_visits += 1;
                                        }
                                    }
                                }
                            }
                            for selection in &selected {
                                if summarized.contains(&selection.zone) {
                                    continue;
                                }
                                // Auto also leaves unprofitable rows in the ordinary compact path.
                                let acc = &mut accumulators[selection.zone][oi];
                                for span in &selection.spans {
                                    if rows.is_some_and(|rows| rows.contains_key(&span.row)) {
                                        continue;
                                    }
                                    self.metrics.row_direct_spans += 1;
                                    let len = span.end - span.start;
                                    work_n(
                                        &mut contributions,
                                        len,
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    let base = span.row * width;
                                    for col in span.start..span.end {
                                        acc.cell(band, base + col, 1., None);
                                    }
                                    self.metrics.raw_band_cell_visits += len as u64;
                                }
                                if !selection.cells.is_empty() {
                                    work_n(
                                        &mut contributions,
                                        selection.cells.len(),
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    for cell in &selection.cells {
                                        acc.cell(
                                            band,
                                            cell.row * width + cell.col,
                                            cell.fraction,
                                            None,
                                        );
                                    }
                                    self.metrics.raw_band_cell_visits +=
                                        selection.cells.len() as u64;
                                }
                            }
                        }
                    } else if self.spec.geometry_layout == GeometryLayout::CompactShared
                        && eligible
                        && self.spec.schedule != Schedule::Feature
                    {
                        for p in &tile.shared {
                            let consumers: Vec<_> = p
                                .zones
                                .iter()
                                .copied()
                                .filter(|z| !summarized.contains(z))
                                .collect();
                            if consumers.is_empty() {
                                continue;
                            }
                            for (oi, &bi) in output_bands
                                .iter()
                                .enumerate()
                                .filter(|(_, bi)| output_group.contains(bi))
                            {
                                let band = &raster.bands
                                    [read_bands.iter().position(|v| *v == bi).unwrap()];
                                if p.fraction == 1. {
                                    let mut sum = Sum::default();
                                    let mut count = 0;
                                    let mut min = f64::INFINITY;
                                    let mut max = f64::NEG_INFINITY;
                                    let len = p.end - p.start;
                                    work_n(
                                        &mut contributions,
                                        len,
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    for col in p.start..p.end {
                                        let i = p.row * width + col;
                                        if band.valid[i] {
                                            if options.needs_sum() {
                                                sum.add(band.values[i]);
                                            }
                                            count += 1;
                                            if options.needs_min() {
                                                min = min.min(band.values[i]);
                                            }
                                            if options.needs_max() {
                                                max = max.max(band.values[i]);
                                            }
                                        }
                                    }
                                    work_n(
                                        &mut contributions,
                                        consumers.len(),
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    for &z in &consumers {
                                        accumulators[z][oi].merge_summary(sum, count, min, max);
                                    }
                                    self.metrics.shared_range_reductions += 1;
                                } else {
                                    work_n(
                                        &mut contributions,
                                        consumers.len(),
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    for &z in &consumers {
                                        accumulators[z][oi].cell(
                                            band,
                                            p.row * width + p.start,
                                            p.fraction,
                                            None,
                                        );
                                    }
                                }
                                self.metrics.raw_band_cell_visits += if p.fraction == 1. {
                                    (p.end - p.start) as u64
                                } else {
                                    consumers.len() as u64
                                };
                            }
                        }
                    } else {
                        for selection in &selected {
                            if summarized.contains(&selection.zone) {
                                continue;
                            }
                            for (oi, &bi) in output_bands
                                .iter()
                                .enumerate()
                                .filter(|(_, bi)| output_group.contains(bi))
                            {
                                let band = derived.as_ref().map_or_else(
                                    || {
                                        &raster.bands
                                            [read_bands.iter().position(|v| *v == bi).unwrap()]
                                    },
                                    |d| &d[oi],
                                );
                                let acc = &mut accumulators[selection.zone][oi];
                                for span in &selection.spans {
                                    let len = span.end - span.start;
                                    work_n(
                                        &mut contributions,
                                        len,
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    let base = span.row * width;
                                    for col in span.start..span.end {
                                        acc.cell(band, base + col, 1., weights);
                                    }
                                    self.metrics.raw_band_cell_visits += len as u64;
                                }
                                if !selection.cells.is_empty() {
                                    work_n(
                                        &mut contributions,
                                        selection.cells.len(),
                                        self.spec.budget.max_contributions,
                                        cancel,
                                    )?;
                                    for cell in &selection.cells {
                                        acc.cell(
                                            band,
                                            cell.row * width + cell.col,
                                            cell.fraction,
                                            weights,
                                        );
                                    }
                                    self.metrics.raw_band_cell_visits +=
                                        selection.cells.len() as u64;
                                }
                            }
                        }
                    }
                    if options.has_new_reducers() {
                        for selection in &tile.selections {
                            if self.spec.schedule != Schedule::Feature || selection.zone == pass {
                                for acc in &accumulators[selection.zone] {
                                    acc.check_error()?;
                                }
                            }
                        }
                    }
                    self.metrics.reduction_ms += reduction_start.elapsed().as_secs_f64() * 1000.;
                    group_start = group_end;
                }
            }
        }
        if let Some(QuantileSelection {
            direct_cells,
            probabilities,
            share,
        }) = selection
        {
            use crate::quantile_select::{
                BatchQuantileEntry, BatchQuantileTile, Selection, run_batch,
            };
            let q_start = Instant::now();
            let scan = crate::source::Scan::bounded(source);
            let large_zones: Vec<usize> = geometry
                .zones
                .iter()
                .enumerate()
                .filter_map(|(zi, z)| (z.intersecting > direct_cells).then_some(zi))
                .collect();
            let is_large: Vec<bool> = geometry
                .zones
                .iter()
                .map(|z| z.intersecting > direct_cells)
                .collect();
            // Ensure every small zone (even outside/empty ones) has its quantile reducer ready.
            for (zi, &large) in is_large.iter().enumerate() {
                if !large {
                    for acc in &mut accumulators[zi] {
                        acc.add_unweighted_quantiles(&full_recipe);
                    }
                }
            }
            let phys_grid = source.native_tile_grid();
            let max_selections = share.bands.max(1);
            let bands_per_chunk = output_bands.len().min(max_selections).max(1);
            let zones_per_chunk = (max_selections / bands_per_chunk).max(1);
            for (band_chunk_idx, band_chunk) in output_bands.chunks(bands_per_chunk).enumerate() {
                let band_base = band_chunk_idx * bands_per_chunk;
                for (zone_chunk_idx, zone_chunk) in large_zones.chunks(zones_per_chunk).enumerate()
                {
                    let include_small = zone_chunk_idx == 0;
                    let mut zone_slot: Vec<Option<usize>> = vec![None; self.spec.zones.len()];
                    for (slot, &zi) in zone_chunk.iter().enumerate() {
                        zone_slot[zi] = Some(slot);
                    }
                    let mut tile_counts = vec![0; zone_chunk.len()];
                    let mut q_tiles: Vec<BatchQuantileTile<'_>> = Vec::new();
                    for (&(ty, tx), tile) in &geometry.tiles {
                        check_cancel(cancel)?;
                        let mut large_entries = Vec::new();
                        let mut small_entries = Vec::new();
                        for sel in &tile.selections {
                            if let Some(slot) = zone_slot[sel.zone] {
                                large_entries.push(BatchQuantileEntry {
                                    slot,
                                    zone_tile: tile_counts[slot],
                                    spans: &sel.spans,
                                    cells: &sel.cells,
                                });
                                tile_counts[slot] += 1;
                            } else if include_small && !is_large[sel.zone] {
                                small_entries.push((sel.zone, &sel.spans[..], &sel.cells[..]));
                            }
                        }
                        if large_entries.is_empty() && small_entries.is_empty() {
                            continue;
                        }
                        let (x, y) = (tx * geometry.edge, ty * geometry.edge);
                        let (width, height) = (
                            geometry.edge.min(geometry.grid.width - x),
                            geometry.edge.min(geometry.grid.height - y),
                        );
                        let phys_tile = phys_grid.and_then(|(ptw, pth)| {
                            let (ptx, pty) = (x / ptw, y / pth);
                            ((x + width - 1) / ptw == ptx && (y + height - 1) / pth == pty)
                                .then_some((pty, ptx, y - pty * pth, x - ptx * ptw))
                        });
                        q_tiles.push(BatchQuantileTile {
                            x,
                            y,
                            width,
                            height,
                            phys_tile,
                            large_entries,
                            small_entries,
                        });
                    }
                    if q_tiles.is_empty() {
                        for &zi in zone_chunk {
                            for bi in 0..band_chunk.len() {
                                accumulators[zi][band_base + bi]
                                    .add_unweighted_quantiles(&full_recipe);
                            }
                        }
                        continue;
                    }
                    let mut selections = Vec::with_capacity(zone_chunk.len() * band_chunk.len());
                    for tiles in tile_counts {
                        for _ in band_chunk {
                            selections.push(Selection::survey(&probabilities, tiles, share));
                        }
                    }
                    let reads = run_batch(
                        &scan,
                        &q_tiles,
                        band_chunk,
                        zone_chunk.len(),
                        &mut selections,
                        &mut io,
                        cancel,
                        |zone_idx, bi, values, frac| {
                            let reducers = accumulators[zone_idx][band_base + bi]
                                .add_unweighted_quantiles(&full_recipe);
                            if frac == 1. {
                                return reducers.push_whole(values);
                            }
                            let mut values = values.iter();
                            values.try_for_each(|&v| reducers.push_quantile_sample(v, frac, None))
                        },
                    )?;
                    self.metrics.band_group_reads += reads.tiles;
                    self.metrics.windows_read += reads.tiles;
                    self.metrics.decoded_value_bytes += reads.pixels * 8;
                    self.metrics.raster_io_calls += reads.metrics.raster_io_calls;
                    self.metrics.read_decode_ms += reads.metrics.read_decode_ms;
                    self.metrics.io_ms += reads.metrics.read_decode_ms;
                    let mut iter = selections.into_iter();
                    for &zi in zone_chunk {
                        for bi in 0..band_chunk.len() {
                            let sel = iter.next().expect("matching selection count");
                            sel.finish(
                                accumulators[zi][band_base + bi]
                                    .add_unweighted_quantiles(&full_recipe),
                            )?;
                        }
                    }
                }
            }
            self.metrics.reduction_ms += q_start.elapsed().as_secs_f64() * 1000.;
        }
        let verification_start = Instant::now();
        source.verify_immutable()?;
        let cache_after = cache.stats();
        self.metrics.decoded_cache_hit_payload_bytes +=
            cache_after.hit_payload_bytes - cache_before.hit_payload_bytes;
        self.metrics.decoded_cache_admitted_payload_bytes +=
            cache_after.admitted_payload_bytes - cache_before.admitted_payload_bytes;
        self.metrics.decoded_cache_evictions += cache_after.evictions - cache_before.evictions;
        self.metrics.decoded_cache_admission_rejections +=
            cache_after.admission_rejections - cache_before.admission_rejections;
        self.metrics.decoded_cache_resident_bytes = cache.bytes();
        if let Some(ix) = &index {
            ix.verify()?;
        }
        self.metrics.verification_ms += verification_start.elapsed().as_secs_f64() * 1000.;
        let assembly_start = Instant::now();
        let assembly_accounting_before = self.metrics.output_accounting_ms;
        let mut rows = Vec::with_capacity(self.spec.zones.len());
        self.descriptor = if self.spec.output_mode == OutputMode::Numeric {
            Some(
                json!({"schema":"skarve_numeric_six_v1","mode":"native_grid_planar", "fingerprint":self.fingerprint,
                "source_id":pin.source_id,"grid_id":pin.grid_id,"slice_id":self.spec.slices[si].id,
                "time":self.spec.slices[si].time,"variable":self.spec.slices[si].variable,
                "statistics":options.statistics,"bands":output_bands.iter().map(|&bi| json!({"band":bi,"unit":if self.spec.expression.is_some(){None}else{meta.bands[bi].unit.clone()}})).collect::<Vec<_>>() }),
            )
        } else {
            None
        };
        self.descriptor_charge = self
            .descriptor
            .as_ref()
            .map(output_charge)
            .transpose()?
            .unwrap_or(0);
        let mut bytes = self.descriptor_charge;
        let mut num_buf = [0u8; 32];
        for (zi, accs) in accumulators.into_iter().enumerate() {
            check_cancel(cancel)?;
            let z = &self.spec.zones[zi];
            let measure = &geometry.zones[zi];
            let result_id = {
                use std::io::Write as _;
                let mut h = blake3::Hasher::new();
                h.update(self.fingerprint.as_bytes());
                h.update(b":");
                let mut cursor = std::io::Cursor::new(&mut num_buf[..]);
                write!(cursor, "{zi}:{si}:").expect("usize formatting fits in 32 bytes");
                let pos = cursor.position() as usize;
                h.update(&num_buf[..pos]);
                h.update(pin.source_id.as_bytes());
                h.finalize().to_hex().to_string()
            };
            let row = if self.spec.output_mode == OutputMode::Numeric {
                // Allocate an exact-capacity Vec<NumericBand> rather than collecting
                // `accs.into_iter()` directly, because Rust's `InPlaceIterable`
                // specialization would otherwise reuse the oversized `Vec<Acc>` buffer
                // (size_of::<Acc>() >> size_of::<NumericBand>()) and retain ~11x slack.
                let mut numeric = Vec::with_capacity(accs.len());
                for (i, a) in accs.into_iter().enumerate() {
                    numeric.push(a.finish_numeric(output_bands[i], cancel)?);
                }
                self.metrics.numeric_results_direct += numeric.len();
                ReadyRow::Numeric(NumericRow {
                    result_id,
                    zone_id: z.id.clone(),
                    zone_version: z.version.clone(),
                    slice_id: self.spec.slices[si].id.clone(),
                    bands: numeric,
                    selected_cell_equivalents: measure.selected,
                    polygon_cell_equivalents: measure.area,
                })
            } else {
                let bands = accs
                    .into_iter()
                    .enumerate()
                    .map(|(i, a)| {
                        a.finish_cancellable(
                            output_bands[i],
                            measure.selected,
                            measure.area,
                            measure.intersecting,
                            if self.spec.expression.is_some() {
                                None
                            } else {
                                meta.bands[output_bands[i]].unit.clone()
                            },
                            &options,
                            cancel,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut row = json!({"result_id":result_id,"zone_id":z.id,"zone_version":z.version,"slice_id":self.spec.slices[si].id,
                    "time":self.spec.slices[si].time,"variable":self.spec.slices[si].variable,"source_id":pin.source_id,"grid_id":pin.grid_id,
                    "mode":"native_grid_planar","bands":bands});
                options.project(&mut row);
                ReadyRow::Json(row)
            };
            let accounting_start = Instant::now();
            let charge = row.output_charge()?;
            bytes += charge;
            self.metrics.output_accounting_ms += accounting_start.elapsed().as_secs_f64() * 1000.;
            ensure!(
                bytes <= self.spec.budget.output_bytes,
                "batch output slice exceeds output budget"
            );
            rows.push((row, charge));
        }
        self.metrics.result_assembly_ms += assembly_start.elapsed().as_secs_f64() * 1000.
            - (self.metrics.output_accounting_ms - assembly_accounting_before);
        Ok(rows)
    }
}

fn retained_json(v: &Value) -> usize {
    let base = std::mem::size_of::<Value>();
    base.saturating_add(match v {
        Value::String(s) => s.capacity(),
        Value::Array(a) => a
            .capacity()
            .saturating_mul(base)
            .saturating_add(a.iter().map(retained_json).sum::<usize>()),
        Value::Object(o) => o
            .len()
            .saturating_mul(128)
            .saturating_add(1024)
            .saturating_add(
                o.iter()
                    .map(|(k, v)| k.capacity().saturating_add(retained_json(v)))
                    .sum::<usize>(),
            ),
        _ => 0,
    })
}
// Conservative JSON wire bound without rendering a row solely to measure it.
// A UTF-8 byte needs at most six bytes (\\u00XX); numbers at most32 bytes.
// This covers keys, delimiters, commas and both serialization/copy scratch.
fn json_wire_bound(v: &Value) -> usize {
    match v {
        Value::Null => 4,
        Value::Bool(_) => 5,
        Value::Number(_) => 32,
        Value::String(s) => s.len().saturating_mul(6).saturating_add(2),
        Value::Array(a) => a.iter().fold(2usize, |n, v| {
            n.saturating_add(1).saturating_add(json_wire_bound(v))
        }),
        Value::Object(o) => o.iter().fold(2usize, |n, (k, v)| {
            n.saturating_add(k.len().saturating_mul(6))
                .saturating_add(4)
                .saturating_add(json_wire_bound(v))
        }),
    }
}
fn output_charge(v: &Value) -> Result<usize> {
    Ok(retained_json(v)
        .saturating_add(json_wire_bound(v).saturating_mul(2))
        .saturating_add(256))
}

fn work(count: &mut usize, limit: usize, cancel: &AtomicBool) -> Result<()> {
    *count = count.saturating_add(1);
    ensure!(*count <= limit, "batch contribution budget exceeded");
    if *count % 4096 == 1 {
        check_cancel(cancel)?;
    }
    Ok(())
}

#[inline]
fn work_n(count: &mut usize, n: usize, limit: usize, cancel: &AtomicBool) -> Result<()> {
    if n == 0 {
        return Ok(());
    }
    let prev = *count;
    let next = prev.saturating_add(n);
    ensure!(next <= limit, "batch contribution budget exceeded");
    *count = next;
    if prev / 4096 != next / 4096 || prev == 0 {
        check_cancel(cancel)?;
    }
    Ok(())
}

fn compile_one_zone(
    spec: &JobSpec,
    grid: &Grid,
    edge: usize,
    zi: usize,
    zone: &Zone,
    remaining_budget: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<((usize, usize), Selection)>, ZoneMeasure, usize, usize)> {
    match zone.shortcut {
        ZoneShortcut::Empty => {
            return Ok((
                Vec::new(),
                ZoneMeasure {
                    selected: 0.0,
                    area: 0.0,
                    intersecting: 0,
                },
                0,
                0,
            ));
        }
        ZoneShortcut::Outside => {
            return Ok((
                Vec::new(),
                ZoneMeasure {
                    selected: 0.0,
                    area: 1.0,
                    intersecting: 0,
                },
                0,
                0,
            ));
        }
        ZoneShortcut::None => {}
    }
    let plan = if let Some(wkb) = &zone.wkb {
        coverage::compile_for_batch_wkb(
            grid,
            wkb,
            &spec.crs,
            spec.reproject,
            cancel,
            remaining_budget,
        )?
    } else {
        let prepared = if spec.crs == grid.crs {
            std::borrow::Cow::Borrowed(&zone.geometry)
        } else {
            crate::geometry::prepare_geometry(
                &zone.geometry,
                &spec.crs,
                grid,
                spec.reproject,
                cancel,
            )?
            .0
        };
        coverage::compile_for_batch(grid, &prepared, &grid.crs, cancel, remaining_budget)?
    };
    let temporary = plan.bytes();
    ensure!(
        temporary <= remaining_budget,
        "batch geometry budget exceeded"
    );
    let measure = ZoneMeasure {
        selected: plan.selected,
        area: plan.polygon_area,
        intersecting: plan.intersecting,
    };
    let mut min_ty = usize::MAX;
    let mut max_ty = 0usize;
    let mut min_tx = usize::MAX;
    let mut max_tx = 0usize;
    for s in &plan.spans {
        if s.start >= s.end {
            continue;
        }
        let ty = s.row / edge;
        let tx0 = s.start / edge;
        let tx1 = (s.end - 1) / edge;
        min_ty = min_ty.min(ty);
        max_ty = max_ty.max(ty);
        min_tx = min_tx.min(tx0);
        max_tx = max_tx.max(tx1);
    }
    for c in &plan.cells {
        let ty = c.row / edge;
        let tx = c.col / edge;
        min_ty = min_ty.min(ty);
        max_ty = max_ty.max(ty);
        min_tx = min_tx.min(tx);
        max_tx = max_tx.max(tx);
    }
    if min_ty == usize::MAX {
        return Ok((Vec::new(), measure, 0, temporary));
    }

    let mut delta = 0usize;
    let grid_h = max_ty - min_ty + 1;
    let grid_w = max_tx - min_tx + 1;
    let grid_len = grid_h.saturating_mul(grid_w);

    let out = if grid_len <= 4096 {
        let mut slots: Vec<Option<Selection>> = Vec::with_capacity(grid_len);
        slots.resize_with(grid_len, || None);
        for s in &plan.spans {
            check_cancel(cancel)?;
            let ty = s.row / edge;
            let local_row = s.row % edge;
            let row_base = (ty - min_ty) * grid_w;
            let mut col = s.start;
            while col < s.end {
                let tx = col / edge;
                let end = s.end.min((tx + 1) * edge);
                let slot = &mut slots[row_base + (tx - min_tx)];
                let selection = if let Some(existing) = slot.as_mut() {
                    existing
                } else {
                    delta = delta.saturating_add(1024);
                    ensure!(
                        delta.saturating_add(temporary) <= remaining_budget,
                        "batch selection allocation budget exceeded"
                    );
                    slot.insert(Selection {
                        zone: zi,
                        ..Default::default()
                    })
                };
                if spec.geometry_layout == GeometryLayout::Csr {
                    delta = delta.saturating_add((end - col).saturating_mul(48));
                    ensure!(
                        delta.saturating_add(temporary) <= remaining_budget,
                        "batch CSR allocation budget exceeded"
                    );
                    for c in col..end {
                        selection.cells.push(Cell {
                            row: local_row,
                            col: c % edge,
                            fraction: 1.,
                        });
                    }
                } else {
                    selection.spans.push(Span {
                        row: local_row,
                        start: col % edge,
                        end: end - tx * edge,
                    });
                    delta = delta.saturating_add(48);
                }
                ensure!(
                    delta.saturating_add(temporary) <= remaining_budget,
                    "batch geometry budget exceeded"
                );
                col = end;
            }
        }
        for c in &plan.cells {
            let ty = c.row / edge;
            let tx = c.col / edge;
            let slot = &mut slots[(ty - min_ty) * grid_w + (tx - min_tx)];
            let selection = if let Some(existing) = slot.as_mut() {
                existing
            } else {
                delta = delta.saturating_add(1024);
                ensure!(
                    delta.saturating_add(temporary) <= remaining_budget,
                    "batch selection allocation budget exceeded"
                );
                slot.insert(Selection {
                    zone: zi,
                    ..Default::default()
                })
            };
            selection.cells.push(Cell {
                row: c.row % edge,
                col: c.col % edge,
                fraction: c.fraction,
            });
            delta = delta.saturating_add(48);
            ensure!(
                delta.saturating_add(temporary) <= remaining_budget,
                "batch geometry budget exceeded"
            );
        }
        let mut out = Vec::new();
        for (idx, slot) in slots.into_iter().enumerate() {
            let Some(mut s) = slot else {
                continue;
            };
            let key = (min_ty + idx / grid_w, min_tx + idx % grid_w);
            let full = edge.min(grid.width - key.1 * edge) * edge.min(grid.height - key.0 * edge);
            s.whole = s.cells.is_empty()
                && s.spans.iter().map(|s| s.end - s.start).sum::<usize>() == full;
            // CSR is an expanded representation of the same exact full-cell plan.
            if spec.geometry_layout == GeometryLayout::Csr {
                s.whole = s.cells.len() == full && s.cells.iter().all(|c| c.fraction == 1.);
            }
            delta = delta.saturating_add(512);
            ensure!(
                delta.saturating_add(temporary) <= remaining_budget,
                "batch geometry budget exceeded"
            );
            out.push((key, s));
        }
        out
    } else {
        let mut selections: BTreeMap<(usize, usize), Selection> = BTreeMap::new();
        for s in &plan.spans {
            check_cancel(cancel)?;
            let mut col = s.start;
            while col < s.end {
                let key = (s.row / edge, col / edge);
                let end = s.end.min((key.1 + 1) * edge);
                if !selections.contains_key(&key) {
                    delta = delta.saturating_add(1024);
                    ensure!(
                        delta.saturating_add(temporary) <= remaining_budget,
                        "batch selection allocation budget exceeded"
                    );
                }
                let selection = selections.entry(key).or_insert_with(|| Selection {
                    zone: zi,
                    ..Default::default()
                });
                if spec.geometry_layout == GeometryLayout::Csr {
                    delta = delta.saturating_add((end - col).saturating_mul(48));
                    ensure!(
                        delta.saturating_add(temporary) <= remaining_budget,
                        "batch CSR allocation budget exceeded"
                    );
                    for c in col..end {
                        selection.cells.push(Cell {
                            row: s.row % edge,
                            col: c % edge,
                            fraction: 1.,
                        });
                    }
                } else {
                    selection.spans.push(Span {
                        row: s.row % edge,
                        start: col % edge,
                        end: end - key.1 * edge,
                    });
                    delta = delta.saturating_add(48);
                }
                ensure!(
                    delta.saturating_add(temporary) <= remaining_budget,
                    "batch geometry budget exceeded"
                );
                col = end;
            }
        }
        for c in &plan.cells {
            let key = (c.row / edge, c.col / edge);
            if !selections.contains_key(&key) {
                delta = delta.saturating_add(1024);
                ensure!(
                    delta.saturating_add(temporary) <= remaining_budget,
                    "batch selection allocation budget exceeded"
                );
            }
            selections
                .entry(key)
                .or_insert_with(|| Selection {
                    zone: zi,
                    ..Default::default()
                })
                .cells
                .push(Cell {
                    row: c.row % edge,
                    col: c.col % edge,
                    fraction: c.fraction,
                });
            delta = delta.saturating_add(48);
            ensure!(
                delta.saturating_add(temporary) <= remaining_budget,
                "batch geometry budget exceeded"
            );
        }
        let mut out = Vec::with_capacity(selections.len());
        for (key, mut s) in selections {
            let full = edge.min(grid.width - key.1 * edge) * edge.min(grid.height - key.0 * edge);
            s.whole = s.cells.is_empty()
                && s.spans.iter().map(|s| s.end - s.start).sum::<usize>() == full;
            if spec.geometry_layout == GeometryLayout::Csr {
                s.whole = s.cells.len() == full && s.cells.iter().all(|c| c.fraction == 1.);
            }
            delta = delta.saturating_add(512);
            ensure!(
                delta.saturating_add(temporary) <= remaining_budget,
                "batch geometry budget exceeded"
            );
            out.push((key, s));
        }
        out
    };
    Ok((out, measure, delta, temporary))
}

fn compile_geometry(
    spec: &JobSpec,
    grid: &Grid,
    edge: usize,
    budget: usize,
    cancel: &AtomicBool,
) -> Result<Geometry> {
    let mut tiles: BTreeMap<(usize, usize), Tile> = BTreeMap::new();
    let mut zones = Vec::with_capacity(spec.zones.len());
    let mut bytes = 4096usize;
    let threads = crate::parallel::effective_threads(None);
    if threads > 1 && spec.zones.len() >= 16 {
        let wave_size = (threads * 32).max(64);
        let mut start = 0usize;
        while start < spec.zones.len() {
            let end = (start + wave_size).min(spec.zones.len());
            let remaining = budget.saturating_sub(bytes);
            let per_worker = remaining / threads.max(1);
            if per_worker >= (2 << 20) {
                match crate::parallel::map_indexed(threads, end - start, cancel, |offset| {
                    let zi = start + offset;
                    compile_one_zone(spec, grid, edge, zi, &spec.zones[zi], per_worker, cancel)
                }) {
                    Ok(compiled) => {
                        for (selections, measure, delta, temporary) in compiled {
                            ensure!(
                                bytes.saturating_add(delta).saturating_add(temporary) <= budget,
                                "batch geometry budget exceeded"
                            );
                            bytes = bytes.saturating_add(delta);
                            for (key, s) in selections {
                                tiles.entry(key).or_default().selections.push(s);
                            }
                            zones.push(measure);
                        }
                        start = end;
                        continue;
                    }
                    Err(_) => {
                        check_cancel(cancel)?;
                    }
                }
            }
            for zi in start..end {
                let rem = budget.saturating_sub(bytes);
                let (selections, measure, delta, temporary) =
                    compile_one_zone(spec, grid, edge, zi, &spec.zones[zi], rem, cancel)?;
                ensure!(
                    bytes.saturating_add(delta).saturating_add(temporary) <= budget,
                    "batch geometry budget exceeded"
                );
                bytes = bytes.saturating_add(delta);
                for (key, s) in selections {
                    tiles.entry(key).or_default().selections.push(s);
                }
                zones.push(measure);
            }
            start = end;
        }
    } else {
        for (zi, zone) in spec.zones.iter().enumerate() {
            let rem = budget.saturating_sub(bytes);
            let (selections, measure, delta, temporary) =
                compile_one_zone(spec, grid, edge, zi, zone, rem, cancel)?;
            ensure!(
                bytes.saturating_add(delta).saturating_add(temporary) <= budget,
                "batch geometry budget exceeded"
            );
            bytes = bytes.saturating_add(delta);
            for (key, s) in selections {
                tiles.entry(key).or_default().selections.push(s);
            }
            zones.push(measure);
        }
    }
    finalize_geometry_tiles(spec, grid, edge, zones, tiles, bytes, budget, cancel)
}

fn finalize_geometry_tiles(
    spec: &JobSpec,
    grid: &Grid,
    edge: usize,
    zones: Vec<ZoneMeasure>,
    mut tiles: BTreeMap<(usize, usize), Tile>,
    mut bytes: usize,
    budget: usize,
    cancel: &AtomicBool,
) -> Result<Geometry> {
    if spec.geometry_layout == GeometryLayout::CompactRows
        || (spec.geometry_layout == GeometryLayout::Auto
            && spec.options.summaries_eligible()
            && spec.expression.is_none()
            && spec.mask.is_none()
            && spec.schedule != Schedule::Feature)
    {
        for (&(_, tx), tile) in &mut tiles {
            check_cancel(cancel)?;
            let row_width = edge.min(grid.width - tx * edge);
            let scratch = edge.saturating_mul(24);
            if bytes.saturating_add(scratch) > budget
                && spec.geometry_layout == GeometryLayout::Auto
            {
                continue;
            }
            ensure!(
                bytes.saturating_add(scratch) <= budget,
                "row cost scratch budget exceeded"
            );
            let mut costs = vec![(0usize, 0usize); edge];
            for selection in &tile.selections {
                for span in &selection.spans {
                    costs[span.row].0 = costs[span.row].0.saturating_add(span.end - span.start);
                    costs[span.row].1 += 1;
                }
            }
            let mut accepted = vec![false; edge];
            for (row, &(visits, count)) in costs.iter().enumerate() {
                if count == 0
                    || (spec.geometry_layout == GeometryLayout::Auto
                        && visits
                            <= row_width
                                .saturating_mul(8)
                                .saturating_add(count.saturating_mul(8)))
                {
                    continue;
                }
                let charge = count.saturating_mul(32).saturating_add(128);
                if bytes.saturating_add(scratch).saturating_add(charge) > budget
                    && spec.geometry_layout == GeometryLayout::Auto
                {
                    continue;
                }
                ensure!(
                    bytes.saturating_add(scratch).saturating_add(charge) <= budget,
                    "row incidence allocation budget exceeded"
                );
                bytes = bytes.saturating_add(charge);
                accepted[row] = true;
            }
            // All incidence for a row is accepted atomically; partial incidence
            // would omit unlisted spans when the reducer selects the row helper.
            for (si, selection) in tile.selections.iter().enumerate() {
                for (qi, span) in selection.spans.iter().enumerate() {
                    if accepted[span.row] {
                        tile.rows.entry(span.row).or_default().push((si, qi));
                    }
                }
            }
        }
    }

    if spec.geometry_layout == GeometryLayout::CompactShared {
        for tile in tiles.values_mut() {
            check_cancel(cancel)?;
            let scratch = tile
                .selections
                .iter()
                .map(|s| {
                    s.spans
                        .len()
                        .saturating_mul(224)
                        .saturating_add(s.cells.len().saturating_mul(192))
                })
                .sum::<usize>()
                .saturating_add(spec.zones.len() * 128 + 4096);
            ensure!(
                bytes.saturating_add(scratch) <= budget,
                "shared incidence scratch budget exceeded"
            );
            // Split row spans at endpoints. Each value run has one exact set of consumers.
            let mut rows: BTreeMap<usize, Vec<(usize, usize, bool)>> = BTreeMap::new();
            let mut cells: BTreeMap<(usize, usize, u64), Vec<usize>> = BTreeMap::new();
            for s in &tile.selections {
                for span in &s.spans {
                    rows.entry(span.row)
                        .or_default()
                        .extend([(span.start, s.zone, true), (span.end, s.zone, false)]);
                }
                for c in &s.cells {
                    cells
                        .entry((c.row, c.col, c.fraction.to_bits()))
                        .or_default()
                        .push(s.zone);
                }
            }
            for (row, mut events) in rows {
                events.sort_unstable();
                let mut active = BTreeSet::new();
                let mut prev = 0;
                let mut i = 0;
                while i < events.len() {
                    let x = events[i].0;
                    if x > prev && !active.is_empty() {
                        bytes += 128 + active.len() * 16;
                        ensure!(
                            bytes.saturating_add(scratch) <= budget,
                            "shared incidence budget exceeded"
                        );
                        tile.shared.push(Piece {
                            row,
                            start: prev,
                            end: x,
                            fraction: 1.,
                            zones: active.iter().copied().collect(),
                        });
                    }
                    // Handle all ends and starts together, so touching intervals do not overlap.
                    while i < events.len() && events[i].0 == x {
                        let (_, z, start) = events[i];
                        if start {
                            active.insert(z);
                        } else {
                            active.remove(&z);
                        }
                        i += 1;
                    }
                    prev = x;
                }
            }
            for ((row, col, f), zones) in cells {
                bytes += 128 + zones.len() * 16;
                ensure!(
                    bytes.saturating_add(scratch) <= budget,
                    "shared incidence budget exceeded"
                );
                tile.shared.push(Piece {
                    row,
                    start: col,
                    end: col + 1,
                    fraction: f64::from_bits(f),
                    zones,
                });
            }
        }
    }
    ensure!(bytes <= budget, "batch geometry budget exceeded");
    Ok(Geometry {
        grid: grid.clone(),
        edge,
        zones,
        tiles,
        bytes,
    })
}

fn rebucket_one_tile(
    key: (usize, usize),
    sources: &[(usize, usize, &Tile)],
    spec: &JobSpec,
    grid: &Grid,
    new_edge: usize,
    tile_budget: usize,
    cancel: &AtomicBool,
) -> Result<(Tile, usize)> {
    check_cancel(cancel)?;
    let tile_w = new_edge.min(grid.width - key.1 * new_edge);
    let tile_h = new_edge.min(grid.height - key.0 * new_edge);
    let full = tile_w * tile_h;
    let mut tile_bytes = 0usize;
    let selections = if sources.len() == 1 {
        let (dy, dx, old_tile) = sources[0];
        let mut sels = Vec::with_capacity(old_tile.selections.len());
        for sel in &old_tile.selections {
            tile_bytes = tile_bytes.saturating_add(1536).saturating_add(
                sel.spans
                    .len()
                    .saturating_add(sel.cells.len())
                    .saturating_mul(48),
            );
            ensure!(tile_bytes <= tile_budget, "batch geometry budget exceeded");
            let mut spans = Vec::with_capacity(sel.spans.len());
            for s in &sel.spans {
                spans.push(Span {
                    row: s.row + dy,
                    start: s.start + dx,
                    end: s.end + dx,
                });
            }
            let mut cells = Vec::with_capacity(sel.cells.len());
            for c in &sel.cells {
                cells.push(Cell {
                    row: c.row + dy,
                    col: c.col + dx,
                    fraction: c.fraction,
                });
            }
            let whole = if spec.geometry_layout == GeometryLayout::Csr {
                cells.len() == full && cells.iter().all(|c| c.fraction == 1.)
            } else {
                cells.is_empty() && spans.iter().map(|sp| sp.end - sp.start).sum::<usize>() == full
            };
            sels.push(Selection {
                zone: sel.zone,
                whole,
                spans,
                cells,
            });
        }
        sels
    } else {
        let mut zone_map: BTreeMap<usize, Selection> = BTreeMap::new();
        for &(dy, dx, old_tile) in sources {
            check_cancel(cancel)?;
            for sel in &old_tile.selections {
                let entry = zone_map.entry(sel.zone).or_insert_with(|| {
                    tile_bytes = tile_bytes.saturating_add(1536);
                    Selection {
                        zone: sel.zone,
                        ..Default::default()
                    }
                });
                entry.spans.reserve(sel.spans.len());
                for s in &sel.spans {
                    entry.spans.push(Span {
                        row: s.row + dy,
                        start: s.start + dx,
                        end: s.end + dx,
                    });
                }
                entry.cells.reserve(sel.cells.len());
                for c in &sel.cells {
                    entry.cells.push(Cell {
                        row: c.row + dy,
                        col: c.col + dx,
                        fraction: c.fraction,
                    });
                }
                tile_bytes = tile_bytes.saturating_add(
                    sel.spans
                        .len()
                        .saturating_add(sel.cells.len())
                        .saturating_mul(48),
                );
                ensure!(tile_bytes <= tile_budget, "batch geometry budget exceeded");
            }
        }
        let mut sels = Vec::with_capacity(zone_map.len());
        for (_, mut s) in zone_map {
            if s.spans.len() > 1 {
                s.spans.sort_unstable_by_key(|sp| (sp.row, sp.start));
                let mut write = 0usize;
                for read in 1..s.spans.len() {
                    if s.spans[write].row == s.spans[read].row
                        && s.spans[write].end == s.spans[read].start
                    {
                        s.spans[write].end = s.spans[read].end;
                    } else {
                        write += 1;
                        s.spans.swap(write, read);
                    }
                }
                s.spans.truncate(write + 1);
            }
            if s.cells.len() > 1 {
                s.cells.sort_unstable_by_key(|c| (c.row, c.col));
            }
            s.whole = s.cells.is_empty()
                && s.spans.iter().map(|sp| sp.end - sp.start).sum::<usize>() == full;
            if spec.geometry_layout == GeometryLayout::Csr {
                s.whole = s.cells.len() == full && s.cells.iter().all(|c| c.fraction == 1.);
            }
            sels.push(s);
        }
        sels
    };
    Ok((
        Tile {
            selections,
            shared: Vec::new(),
            rows: BTreeMap::new(),
        },
        tile_bytes,
    ))
}

/// Re-bucket an already-compiled `Geometry` into a coarser multiple tile edge
/// (`new_edge = base.edge * factor`) in O(spans + cells) without re-parsing
/// geometries or re-running polygon scanlines.
fn rebucket_geometry(
    base: &Geometry,
    spec: &JobSpec,
    grid: &Grid,
    new_edge: usize,
    budget: usize,
    cancel: &AtomicBool,
) -> Result<Geometry> {
    let old_edge = base.edge;
    let factor = new_edge / old_edge;
    let mut target_sources: BTreeMap<(usize, usize), Vec<(usize, usize, &Tile)>> = BTreeMap::new();
    for (&(old_ty, old_tx), old_tile) in &base.tiles {
        check_cancel(cancel)?;
        let new_key = (old_ty / factor, old_tx / factor);
        let dy = (old_ty % factor) * old_edge;
        let dx = (old_tx % factor) * old_edge;
        target_sources
            .entry(new_key)
            .or_default()
            .push((dy, dx, old_tile));
    }
    let targets: Vec<((usize, usize), Vec<(usize, usize, &Tile)>)> =
        target_sources.into_iter().collect();
    let mut bytes = 4096usize;
    let mut tiles: BTreeMap<(usize, usize), Tile> = BTreeMap::new();
    let threads = crate::parallel::effective_threads(None);
    let per_worker = budget.saturating_sub(bytes) / threads.max(1);
    if threads > 1 && targets.len() >= 4 && per_worker >= (1 << 20) {
        match crate::parallel::map_indexed(threads, targets.len(), cancel, |idx| {
            let (key, ref sources) = targets[idx];
            rebucket_one_tile(key, sources, spec, grid, new_edge, per_worker, cancel)
        }) {
            Ok(built) => {
                for ((key, _), (tile, tile_bytes)) in targets.into_iter().zip(built) {
                    bytes = bytes.saturating_add(tile_bytes);
                    ensure!(bytes <= budget, "batch geometry budget exceeded");
                    tiles.insert(key, tile);
                }
                return finalize_geometry_tiles(
                    spec,
                    grid,
                    new_edge,
                    base.zones.clone(),
                    tiles,
                    bytes,
                    budget,
                    cancel,
                );
            }
            Err(_) => {
                check_cancel(cancel)?;
            }
        }
    }
    for (key, sources) in targets {
        let rem = budget.saturating_sub(bytes);
        let (tile, tile_bytes) =
            rebucket_one_tile(key, &sources, spec, grid, new_edge, rem, cancel)?;
        bytes = bytes.saturating_add(tile_bytes);
        ensure!(bytes <= budget, "batch geometry budget exceeded");
        tiles.insert(key, tile);
    }
    finalize_geometry_tiles(
        spec,
        grid,
        new_edge,
        base.zones.clone(),
        tiles,
        bytes,
        budget,
        cancel,
    )
}

/// Zero-copy source ownership with bounded copied windows; useful for resident arrays.
pub struct ResidentSource<'a> {
    raster: &'a Raster,
    metadata: RasterMetadata,
}
impl<'a> ResidentSource<'a> {
    pub fn new(r: &'a Raster) -> Self {
        Self {
            raster: r,
            metadata: RasterMetadata {
                grid: r.grid.clone(),
                source_id: r.source_id.clone(),
                bands: r
                    .bands
                    .iter()
                    .map(|b| BandMetadata {
                        data_type: "Float64".into(),
                        nodata: None,
                        scale: 1.,
                        offset: 0.,
                        unit: b.unit.clone(),
                        block_size: (256, 256),
                    })
                    .collect(),
            },
        }
    }
}
impl WindowSource for ResidentSource<'_> {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }
    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|v| v <= self.raster.grid.width)
                && y.checked_add(height)
                    .is_some_and(|v| v <= self.raster.grid.height),
            "resident window outside grid"
        );
        ensure!(
            self.read_buffer_bound(width, height, indices)? <= max_bytes
                && indices.iter().all(|b| *b < self.raster.bands.len()),
            "resident window budget or band invalid"
        );
        let grid = self.raster.grid.shifted_window(x, y, width, height);
        let mut bands = Vec::new();
        for &b in indices {
            let input = &self.raster.bands[b];
            let mut values = Vec::with_capacity(width * height);
            let mut valid = Vec::with_capacity(width * height);
            for row in y..y + height {
                check_cancel(cancel)?;
                let from = row * self.raster.grid.width + x;
                values.extend_from_slice(&input.values[from..from + width]);
                valid.extend_from_slice(&input.valid[from..from + width]);
            }
            bands.push(Band {
                values,
                valid,
                unit: input.unit.clone(),
            });
        }
        Ok((
            Raster {
                grid,
                bands,
                source_id: self.raster.source_id.clone(),
            },
            ReadMetrics::default(),
        ))
    }
}
pub struct BorrowedSource<'a>(pub &'a dyn WindowSource);
impl WindowSource for BorrowedSource<'_> {
    fn registered_http_identity(&self) -> Option<crate::io::RemoteIdentity> {
        self.0.registered_http_identity()
    }
    fn scan_native_window(
        &self,
        wanted: crate::source::Wanted<'_>,
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.0
            .scan_native_window(wanted, max_bytes, cancel, visitor)
    }
    fn boundary_prefetch_enabled(&self) -> bool {
        self.0.boundary_prefetch_enabled()
    }
    fn boundary_prefetch_batch_size(&self, bands: &[usize]) -> usize {
        self.0.boundary_prefetch_batch_size(bands)
    }
    fn prefetch_boundary_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.0
            .prefetch_boundary_windows(windows, bands, max_bytes, cancel)
    }
    fn prefetch_boundary_wave(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<usize> {
        self.0
            .prefetch_boundary_wave(windows, bands, max_bytes, cancel)
    }
    fn max_read_bands(&self) -> usize {
        self.0.max_read_bands()
    }
    fn stored_summaries(&self) -> Option<&dyn crate::stored_summary::StoredSummarySource> {
        self.0.stored_summaries()
    }
    fn metadata(&self) -> &RasterMetadata {
        self.0.metadata()
    }
    fn raw_metadata(&self) -> Option<&crate::source::RawRasterMetadata> {
        self.0.raw_metadata()
    }
    fn raw_read_buffer_bound(&self, w: usize, h: usize, b: &[usize]) -> Result<usize> {
        self.0.raw_read_buffer_bound(w, h, b)
    }
    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        b: &[usize],
        m: usize,
        c: &AtomicBool,
    ) -> Result<(crate::source::RawWindow, ReadMetrics)> {
        self.0
            .read_raw_selected_window_cancellable(x, y, w, h, b, m, c)
    }
    fn verify_immutable(&self) -> Result<()> {
        self.0.verify_immutable()
    }
    fn verify_after_failure(&self) -> Result<()> {
        self.0.verify_after_failure()
    }
    fn verify_before_query(&self) -> Result<()> {
        self.0.verify_before_query()
    }
    fn verify_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.0.verify_window(window, bands, cancel)
    }
    fn diagnostics(&self) -> Value {
        self.0.diagnostics()
    }
    fn identity_descriptor(&self) -> Option<Value> {
        self.0.identity_descriptor()
    }
    fn access_layout(&self) -> Value {
        self.0.access_layout()
    }
    fn retained_memory_bound(&self) -> usize {
        self.0.retained_memory_bound()
    }
    fn read_buffer_bound(&self, w: usize, h: usize, b: &[usize]) -> Result<usize> {
        self.0.read_buffer_bound(w, h, b)
    }
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        b: &[usize],
        m: usize,
        c: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        self.0.read_selected_window_cancellable(x, y, w, h, b, m, c)
    }
    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.0.prepare_windows(windows, bands, max_bytes, cancel)
    }
    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        self.0.native_tile_grid()
    }
    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        self.0.scan_tile_grid()
    }
    fn begin_scan(&self) {
        self.0.begin_scan();
    }
    fn can_scan_subset(&self) -> bool {
        self.0.can_scan_subset()
    }
    fn end_scan(&self) {
        self.0.end_scan();
    }
    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: crate::source::Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.0
            .scan_native_tile(tile_y, tile_x, wanted, nodata, max_bytes, cancel, visitor)
    }
    fn reduce_native_tiles(
        &self,
        tasks: &[crate::source::NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &Options,
        max_bytes: usize,
        cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<crate::source::NativeTileReduction>> {
        self.0.reduce_native_tiles(
            tasks,
            bands,
            weight_band,
            options,
            max_bytes,
            cache_budget_bytes,
            threads,
            cancel,
        )
    }
    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.0
            .visit_native_tile(tile_y, tile_x, bands, max_bytes, cancel, visitor)
    }
    fn reduce_native_batch_tiles(
        &self,
        tiles: &[crate::source::NativeBatchTile<'_>],
        bands: &[usize],
        band_offset: usize,
        options: &Options,
        max_bytes: usize,
        threads: usize,
        accumulators: &mut [Vec<Acc>],
        cancel: &AtomicBool,
    ) -> Result<Option<crate::source::NativeBatchReduction>> {
        self.0.reduce_native_batch_tiles(
            tiles,
            bands,
            band_offset,
            options,
            max_bytes,
            threads,
            accumulators,
            cancel,
        )
    }
}

#[cfg(test)]
mod output_accounting_tests {
    use super::*;
    #[test]
    fn structural_wire_bound_covers_json_escaping_and_extreme_numbers() {
        let strings = ["plain", "\0\n\r\t\u{0008}\u{001f}\\\"", "é🗺️", ""];
        let numbers = [
            0.,
            -0.,
            f64::MIN,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            -1e-100,
        ];
        for name in strings {
            for number in numbers {
                let row = json!({name: [number, u64::MAX, i64::MIN, null, true, false, {"inner":name.repeat(1024)}]});
                let actual = serde_json::to_vec(&row).unwrap().len();
                assert!(json_wire_bound(&row) >= actual);
                assert!(output_charge(&row).unwrap() >= retained_json(&row) + 2 * actual + 256);
            }
        }
    }

    #[test]
    fn numeric_row_output_charge_matches_bounds() {
        for nb in [1usize, 10, 20] {
            let bands: Vec<NumericBand> = (0..nb)
                .map(|i| NumericBand {
                    band: i,
                    fractional_sum: 1234.5,
                    covered_cell_equivalents: 16.0,
                    valid_cell_count: 16,
                    coverage_weighted_mean: Some(77.15625),
                    min: Some(1.0),
                    max: Some(99.5),
                })
                .collect();
            let row = ReadyRow::Numeric(NumericRow {
                result_id: "a".repeat(64),
                zone_id: "hex_0000".into(),
                zone_version: "1".into(),
                slice_id: "s0".into(),
                selected_cell_equivalents: 16.0,
                polygon_cell_equivalents: 16.0,
                bands,
            });
            let charge = row.output_charge().unwrap();
            let actual = serde_json::to_vec(&row.into_value().unwrap())
                .unwrap()
                .len();
            eprintln!("nb={nb}: charge={charge} actual_json={actual}");
            assert!(charge >= 2 * actual + 256);
        }
    }
}
