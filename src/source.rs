//! Native-grid reader contract. Mathematical kernels do not depend on a file
//! format, compression, overviews, tiling, or a prepared value representation.
use crate::{
    http,
    model::{Band, Grid, Raster, check_cancel},
    mosaic_source::MAX_MOSAIC_SHARDS,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    any::Any,
    collections::{BTreeMap, HashSet},
    sync::{Arc, atomic::AtomicBool},
};

#[derive(Clone, Debug, Serialize)]
pub struct BandMetadata {
    pub data_type: String,
    pub nodata: Option<f64>,
    pub scale: f64,
    pub offset: f64,
    pub unit: Option<String>,
    /// Physical access hint only; never defines the mathematical grid.
    pub block_size: (usize, usize),
}
#[derive(Clone, Debug, Serialize)]
pub struct RasterMetadata {
    pub grid: Grid,
    pub bands: Vec<BandMetadata>,
    pub source_id: String,
}

/// Original GDAL scalar values admitted by the numerical reader. Raw access
/// preserves their little-endian bits; it never normalizes invalid samples.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RawScalarType {
    Byte,
    Int8,
    #[serde(alias = "uint16")]
    UInt16,
    Int16,
    #[serde(alias = "uint32")]
    UInt32,
    Int32,
    Float32,
    Float64,
}
impl RawScalarType {
    pub fn byte_width(self) -> usize {
        match self {
            Self::Byte | Self::Int8 => 1,
            Self::UInt16 | Self::Int16 => 2,
            Self::UInt32 | Self::Int32 | Self::Float32 => 4,
            Self::Float64 => 8,
        }
    }
    pub fn from_gdal_name(name: &str) -> Result<Self> {
        Ok(match name {
            "Byte" => Self::Byte,
            "Int8" => Self::Int8,
            "UInt16" => Self::UInt16,
            "Int16" => Self::Int16,
            "UInt32" => Self::UInt32,
            "Int32" => Self::Int32,
            "Float32" => Self::Float32,
            "Float64" => Self::Float64,
            _ => anyhow::bail!("unsupported raw scalar type {name}"),
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RawBandMetadata {
    pub scalar_type: RawScalarType,
    /// Exact bits returned by GDAL's f64 NoData metadata API. TIFF tag lexical
    /// spelling and any NaN payload already canonicalized by GDAL are outside
    /// this contract; typed sample payloads are preserved independently.
    pub nodata_f64_bits: Option<u64>,
    pub scale_f64_bits: u64,
    pub offset_f64_bits: u64,
    pub unit: Option<String>,
    /// GDAL GMF_ALL_VALID/PER_DATASET/ALPHA/NODATA bits. The returned mask is
    /// always preserved independently, including nonbinary alpha mask bytes.
    pub mask_flags: u32,
    pub original_band_index: usize,
    pub description: String,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct RawRasterMetadata {
    pub bands: Vec<RawBandMetadata>,
    pub pixel_convention: String,
    pub source_band_count: usize,
    /// Original explicitly selected TIFF overview (zero-based GDAL index).
    /// The exposed grid is this existing view; no query-time resampling occurs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_overview: Option<usize>,
}
#[derive(Debug)]
pub struct RawBandWindow {
    pub samples_le: Vec<u8>,
    pub mask: Vec<u8>,
}
#[derive(Debug)]
pub struct RawWindow {
    pub width: usize,
    pub height: usize,
    pub bands: Vec<RawBandWindow>,
}
/// Shared interpretation used by both GDAL normalized reads and typed SKV
/// decoding. Keep the finite/raw-mask/NoData predicate before scale and offset.
pub(crate) fn normalize_raw_sample(
    raw: f64,
    mask: u8,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
) -> (f64, bool) {
    let present = mask != 0
        && raw.is_finite()
        && !nodata.is_some_and(|missing| raw == missing || (raw.is_nan() && missing.is_nan()));
    let decoded = raw * scale + offset;
    let valid = present && decoded.is_finite();
    (if valid { decoded } else { 0.0 }, valid)
}
/// The value a sample holds when it is NoData. Sources often declare `-9999.9` or `-3.4028235e+38`
/// for Float32 samples, which hold the nearest Float32 instead. Like GDAL, round once on opening so
/// that every later comparison can be exact.
pub(crate) fn nodata_as_stored(nodata: f64, scalar_type: RawScalarType) -> f64 {
    let stored = nodata as f32;
    // A finite value beyond the Float32 range would round to infinity and hide infinite samples.
    if scalar_type == RawScalarType::Float32 && (stored.is_finite() || !nodata.is_finite()) {
        f64::from(stored)
    } else {
        nodata
    }
}
/// The existing32KiB reserve covers grid/identity and the first20 band records.
/// Wider source windows additionally reserve each cloned unit string and band
/// record; this does not change any reader or query byte limit.
pub(crate) fn source_window_overhead(bands: usize) -> usize {
    32 * 1024 + bands.saturating_sub(20) * 2048
}
impl RawWindow {
    /// Normalize a bounded selected-band group under the ordinary source policy.
    /// `max_bytes` covers this method's new f64/validity output, not the borrowed
    /// raw input, which remains charged to its owner's separate read reservation.
    #[allow(clippy::too_many_arguments)]
    pub fn normalize(
        &self,
        raw_metadata: &RawRasterMetadata,
        metadata: &RasterMetadata,
        x: usize,
        y: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Raster> {
        check_cancel(cancel)?;
        ensure!(
            self.width > 0
                && self.height > 0
                && x.checked_add(self.width)
                    .is_some_and(|n| n <= metadata.grid.width)
                && y.checked_add(self.height)
                    .is_some_and(|n| n <= metadata.grid.height),
            "typed normalization window lies outside raster"
        );
        ensure!(
            !indices.is_empty()
                && indices.len() <= 64
                && indices.len() == self.bands.len()
                && indices
                    .iter()
                    .all(|&i| i < raw_metadata.bands.len() && i < metadata.bands.len()),
            "typed normalization requires 1..64 matching source-window bands"
        );
        let cells = self
            .width
            .checked_mul(self.height)
            .ok_or_else(|| anyhow::anyhow!("typed normalization size overflow"))?;
        let needed = cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(9))
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .ok_or_else(|| anyhow::anyhow!("typed normalization buffer overflow"))?;
        ensure!(
            needed <= max_bytes,
            "typed normalization exceeds output memory budget"
        );
        let mut bands = Vec::with_capacity(indices.len());
        for (&index, input) in indices.iter().zip(&self.bands) {
            let info = &raw_metadata.bands[index];
            let width = info.scalar_type.byte_width();
            ensure!(
                input.mask.len() == cells
                    && input.samples_le.len()
                        == cells
                            .checked_mul(width)
                            .ok_or_else(|| anyhow::anyhow!("typed normalization byte overflow"))?,
                "typed sample or mask length mismatch"
            );
            let scale = f64::from_bits(info.scale_f64_bits);
            let offset = f64::from_bits(info.offset_f64_bits);
            ensure!(
                scale.is_finite() && offset.is_finite(),
                "nonfinite typed scale or offset"
            );
            let nodata = info.nodata_f64_bits.map(f64::from_bits);
            let mut output = Band {
                values: vec![0.; cells],
                valid: vec![false; cells],
                unit: info.unit.clone(),
            };
            for (cell, (bytes, &mask)) in input
                .samples_le
                .chunks_exact(width)
                .zip(&input.mask)
                .enumerate()
            {
                if cell % 4096 == 0 {
                    check_cancel(cancel)?;
                }
                macro_rules! scalar {
                    ($kind:ty) => {
                        <$kind>::from_le_bytes(bytes.try_into().expect("validated scalar width"))
                            as f64
                    };
                }
                let raw = match info.scalar_type {
                    RawScalarType::Byte => scalar!(u8),
                    RawScalarType::Int8 => scalar!(i8),
                    RawScalarType::UInt16 => scalar!(u16),
                    RawScalarType::Int16 => scalar!(i16),
                    RawScalarType::UInt32 => scalar!(u32),
                    RawScalarType::Int32 => scalar!(i32),
                    RawScalarType::Float32 => scalar!(f32),
                    RawScalarType::Float64 => scalar!(f64),
                };
                (output.values[cell], output.valid[cell]) =
                    normalize_raw_sample(raw, mask, nodata, scale, offset);
            }
            bands.push(output);
        }
        let grid = metadata.grid.shifted_window(x, y, self.width, self.height);
        check_cancel(cancel)?;
        Ok(Raster {
            grid,
            bands,
            source_id: metadata.source_id.clone(),
        })
    }
}
#[derive(Default, Serialize)]
pub struct ReadMetrics {
    pub read_decode_ms: f64,
    pub normalization_ms: f64,
    /// Adapter calls, not a claim about physical disk/network reads.
    pub raster_io_calls: usize,
    /// Successful mapped-read footprint transitions plus final cache release.
    pub decoder_cache_flushes: usize,
    pub decoder_cache_reused_chunks: usize,
}

impl ReadMetrics {
    pub(crate) fn add(&mut self, other: Self) {
        self.read_decode_ms += other.read_decode_ms;
        self.normalization_ms += other.normalization_ms;
        self.raster_io_calls += other.raster_io_calls;
        self.decoder_cache_flushes += other.decoder_cache_flushes;
        self.decoder_cache_reused_chunks += other.decoder_cache_reused_chunks;
    }
}

/// A source that several threads can read at the same time, as every built-in one is.
pub type SharedSource = dyn WindowSource + Send + Sync;

/// Something that a query is going to read.
#[derive(Clone, Copy, Debug)]
pub struct Wanted<'a> {
    /// `[x, y, width, height]`
    pub window: [usize; 4],
    pub bands: &'a [usize],
}

/// Keeps what was downloaded in memory.
pub type Held = Vec<Arc<dyn Any + Send + Sync>>;

/// Chunks that somebody is going to download, so that each of them counts once.
#[doc(hidden)]
#[derive(Default)]
pub struct Counted(HashSet<(usize, [usize; 3])>);

impl Counted {
    /// Returns `false` for a chunk of a raster that is there already.
    pub(crate) fn add<S>(&mut self, raster: &S, chunk: [usize; 3]) -> bool {
        self.0.insert((std::ptr::from_ref(raster).addr(), chunk))
    }
}

/// How many of some parts to download at once, so that they have less than `max_bytes` bytes
/// together, and how many these are. The first part is always one of them.
pub(crate) fn enough_for(
    wanted: &[Wanted<'_>],
    max_bytes: usize,
    size: impl Fn(Wanted<'_>, &mut Counted) -> usize,
) -> (usize, usize) {
    let (mut counted, mut bytes) = (Counted::default(), 0usize);
    for (i, &part) in wanted.iter().enumerate() {
        let new = size(part, &mut counted);
        if i > 0 && new > 0 && bytes.saturating_add(new) > max_bytes {
            return (i, bytes);
        }
        bytes = bytes.saturating_add(new);
    }
    (wanted.len(), bytes)
}

/// What was downloaded for the first of some wanted parts.
#[derive(Default)]
pub struct Ahead {
    /// How many of them can be read without more downloads.
    pub enough_for: usize,
    pub bytes: usize,
    pub held: Held,
}

impl Ahead {
    /// So many parts need no downloads.
    pub fn nothing_for(parts: usize) -> Self {
        Self {
            enough_for: parts,
            ..Self::default()
        }
    }

    /// What was downloaded from several sources for the same parts.
    pub(crate) fn of_all(parts: usize, downloads: Vec<Self>) -> Self {
        Self {
            enough_for: parts,
            bytes: downloads.iter().map(|ahead| ahead.bytes).sum(),
            held: downloads.into_iter().flat_map(|ahead| ahead.held).collect(),
        }
    }
}

/// A stable declared source grid with independently normalized band masks.
/// Return bands in requested order, never resample, and reject changes/cancel.
/// `max_bytes` bounds returned values/masks; adapter caches must be separately
/// bounded and reported. Window coordinates address the declared grid, including
/// an explicitly selected existing stored view; the reader never resamples.
pub trait WindowSource {
    fn metadata(&self) -> &RasterMetadata;
    fn verify_immutable(&self) -> Result<()>;
    /// A failed reduction can be the first symptom of changed input. Check
    /// local state even on that path, without making a new remote request.
    fn verify_after_failure(&self) -> Result<()> {
        Ok(())
    }
    /// Pre-query identity check. Defaults to full `verify_immutable()`; readers
    /// opened with explicit `http.fused_open: true` may skip the duplicate
    /// pre-query HEAD on the very first query after open while retaining
    /// `If-Match` on every payload GET and mandatory post-query `verify_immutable()`.
    /// HTTP readers also count the traffic of the query from here, unless it is a
    /// part of a verified query.
    fn verify_before_query(&self) -> Result<()> {
        self.verify_immutable()
    }
    /// Explicit request boundary for a retained source. Local/default readers
    /// only verify; HTTP readers renew the original traffic limits while keeping
    /// cumulative counters and refusing invalidated or cancelled handles.
    fn begin_query_budget(&self) -> Result<()> {
        self.verify_immutable()
    }
    /// Explicit multi-window transaction. Intermediate buffers must not be
    /// published until end_verified_query succeeds. Ordinary reads stay strict.
    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        if renew {
            self.begin_query_budget()?;
        }
        self.verify_immutable()
    }
    fn end_verified_query(&self) -> Result<()> {
        self.verify_immutable()
    }
    /// Check what holds these bands in `[x, y, width, height]`, for a caller that uses values kept
    /// from an earlier read, such as a saved summary, instead of reading the window again. Sources
    /// whose `verify_immutable` covers every sample have nothing left to check.
    fn verify_window(
        &self,
        _window: [usize; 4],
        _bands: &[usize],
        _cancel: &AtomicBool,
    ) -> Result<()> {
        Ok(())
    }
    /// Optional HTTP registration identity. It never asserts freshness alone.
    /// Only successful end_verified_query followed by this record can supply
    /// a final verification receipt for this exact owned source handle.
    fn registered_http_identity(&self) -> Option<crate::io::RemoteIdentity> {
        None
    }
    /// Export a checksummed, credential-free `SKHD` v1 metadata header snapshot for zero-RTT cold
    /// starts on remote GeoTIFF/COG and SKV sources.
    fn export_header(
        &self,
        _max_bytes: usize,
        _include_directory: bool,
        _cancel: &AtomicBool,
    ) -> Result<crate::header_cache::HeaderSnapshot> {
        anyhow::bail!(
            "header cache export is only supported for remote GeoTIFF/COG and SKV sources"
        )
    }
    /// Maximum bands in one transient raw or normalized source read. Ordinary
    /// readers retain20. An implementation may admit up to64 only when its
    /// reported read-buffer bound covers the complete returned window.
    fn max_read_bands(&self) -> usize {
        20
    }
    /// Raw-only admission may be wider than normalized reads. Its complete
    /// typed output and decoder footprint must fit the unchanged read budget.
    fn max_raw_read_bands(&self) -> usize {
        self.max_read_bands()
    }
    /// What [`scan_native_tile`](Self::scan_native_tile) has to decode for a tile.
    fn scan_chunks(&self) -> Chunks {
        Chunks { bands: 1, bytes: 0 }
    }
    /// Optional original typed access for lossless derived-format compilation.
    /// Absence is explicit: normalized values cannot reconstruct invalid bits.
    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        None
    }
    /// Position-aware admission defaults to the conservative shape-only contract.
    fn raw_read_buffer_bound_at(
        &self,
        _x: usize,
        _y: usize,
        w: usize,
        h: usize,
        bands: &[usize],
    ) -> Result<usize> {
        self.raw_read_buffer_bound(w, h, bands)
    }
    fn raw_read_buffer_bound(
        &self,
        _width: usize,
        _height: usize,
        _indices: &[usize],
    ) -> Result<usize> {
        anyhow::bail!("source does not support lossless typed reads")
    }
    #[allow(clippy::too_many_arguments)]
    fn read_raw_selected_window_cancellable(
        &self,
        _x: usize,
        _y: usize,
        _width: usize,
        _height: usize,
        _indices: &[usize],
        _max_bytes: usize,
        _cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        anyhow::bail!("source does not support lossless typed reads")
    }
    /// Optional stored numerical states; eligibility is determined by the
    /// existing kernels and query policy, never by the file suffix.
    fn stored_summaries(&self) -> Option<&dyn crate::stored_summary::StoredSummarySource> {
        None
    }
    /// Sanitized cumulative access diagnostics; never includes locations or auth.
    fn diagnostics(&self) -> Value {
        serde_json::json!({})
    }
    /// Portable analytical identity, when explicitly established by the adapter.
    fn identity_descriptor(&self) -> Option<Value> {
        None
    }
    /// Physical hints are independent of mathematical grid identity.
    fn access_layout(&self) -> Value {
        serde_json::json!({})
    }
    /// Maximum retained adapter/cache capacity, including future cache growth.
    fn retained_memory_bound(&self) -> usize {
        0
    }
    /// Output plus per-read adapter buffers. Persistent execution reserves this
    /// in addition to its geometry, summary and destination buffers.
    fn read_buffer_bound(&self, width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        width
            .checked_mul(height)
            .and_then(|n| n.checked_mul(indices.len()))
            .and_then(|n| n.checked_mul(9))
            .ok_or_else(|| anyhow::anyhow!("source window allocation overflow"))
    }
    #[allow(clippy::too_many_arguments)]
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)>;
    /// Opt-in to bounded boundary-leaf preparation in the stored-summary consumer.
    /// Other consumers and arbitrary readers retain their existing eager reads.
    fn boundary_prefetch_enabled(&self) -> bool {
        false
    }
    /// Maximum positive boundary leaves queued before `prefetch_boundary_wave`.
    /// Defaults to 2 to preserve existing two-leaf implementations.
    fn boundary_prefetch_batch_size(&self, _bands: &[usize]) -> usize {
        2
    }
    /// Prepare only the admitted positive boundary windows and exact band set.
    /// `max_bytes` is scratch remaining after queued coverage capacity; retained
    /// cache allocations must already be included in retained_memory_bound().
    /// Implementations preserve range/identity/cancellation limits and may decline
    /// preparation without reading. This does not return or retain decoded output.
    fn prefetch_boundary_windows(
        &self,
        _windows: &[[usize; 4]],
        _bands: &[usize],
        _max_bytes: usize,
        _cancel: &AtomicBool,
    ) -> Result<()> {
        Ok(())
    }
    /// Prepare a bounded wave of upcoming positive boundary windows and return
    /// the number of leading windows covered by the prefetch admission.
    fn prefetch_boundary_wave(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<usize> {
        self.prefetch_boundary_windows(windows, bands, max_bytes, cancel)?;
        Ok(windows.len())
    }
    /// Optional bounded preparation for multiple upcoming source windows
    /// (such as streamed tiles in a single query). Preserves range, cache,
    /// identity and cancellation bounds; never returns or retains decoded data.
    fn prepare_windows(
        &self,
        _windows: &[[usize; 4]],
        _bands: &[usize],
        _max_bytes: usize,
        _cancel: &AtomicBool,
    ) -> Result<()> {
        Ok(())
    }
    /// How many requests this source can send to a server at the same time, or 0 if it does not need
    /// one.
    fn requests_at_once(&self) -> usize {
        usize::from(self.registered_http_identity().is_some())
    }
    /// Share memory, open files and the limit for requests at the same time with other sources that
    /// are read together with this one. It is called once, before the source is used.
    #[doc(hidden)]
    fn join(&mut self, _others: &crate::together::Together) {}
    /// How many bytes a [`download`](Self::download) of a part brings at most, without those chunks
    /// that are here already or were `counted` before.
    #[doc(hidden)]
    fn bytes_to_download(&self, _part: Wanted<'_>, _counted: &mut Counted) -> usize {
        0
    }
    /// Download what a query reads next, with several requests at the same time: the first of the
    /// `wanted` parts, and more if they have less than `max_bytes` bytes together. Several threads
    /// can do this, and what two of them need is downloaded once.
    ///
    /// It is there as long as the result exists. Reads also work without it, but take longer.
    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        let mut windows: Vec<[usize; 4]> = wanted.iter().map(|part| part.window).collect();
        windows.dedup();
        let mut bands: Vec<usize> = wanted.iter().flat_map(|part| part.bands).copied().collect();
        bands.sort_unstable();
        bands.dedup();
        self.prepare_windows(&windows, &bands, max_bytes, cancel)?;
        Ok(Ahead::nothing_for(wanted.len()))
    }
    /// Physical native tile dimensions `(tile_w, tile_h)` when the source supports
    /// direct zero-copy typed tile execution via `reduce_native_tiles` / `visit_native_tile`.
    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        None
    }
    /// Optional direct zero-copy typed reduction over physical-tile tasks aligned
    /// to `native_tile_grid()`. Preserves exact numerical semantics, immutability,
    /// memory bounds, and deterministic merge order across `threads`.
    #[allow(clippy::too_many_arguments)]
    fn reduce_native_tiles(
        &self,
        _tasks: &[NativeTileTask],
        _bands: &[usize],
        _weight_band: Option<usize>,
        _options: &crate::aggregate::Options,
        _max_bytes: usize,
        _cache_budget_bytes: usize,
        _threads: usize,
        _cancel: &AtomicBool,
    ) -> Result<Option<NativeTileReduction>> {
        Ok(None)
    }
    /// Optional borrowed zero-copy callback over a single physical tile's decoded
    /// typed band views for shared-scan multi-zone batch execution.
    #[allow(clippy::too_many_arguments)]
    fn visit_native_tile(
        &self,
        _tile_y: usize,
        _tile_x: usize,
        _bands: &[usize],
        _max_bytes: usize,
        _cancel: &AtomicBool,
        _visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        Ok(None)
    }
    /// Size of the tiles of [`scan_native_tile`](Self::scan_native_tile). They can be parts of the
    /// physical ones, if these are very large.
    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        self.native_tile_grid()
    }
    /// Like [`visit_native_tile`](Self::visit_native_tile), for a query that reads many tiles from
    /// several threads. It calls `verify_before_query` before the first tile and
    /// `verify_immutable` after the last one, so sources need not check every tile again. In
    /// between it calls `begin_scan` and, also if it fails, `end_scan`.
    ///
    /// The visitor gets the whole tile, but only the pixels in the `wanted` window of the raster
    /// have to be right. Those with one of the stored values in `nodata` are missing as well.
    #[allow(clippy::too_many_arguments)]
    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let visitor = &mut crate::typed_reduce::hiding(nodata, visitor);
        self.visit_native_tile(tile_y, tile_x, wanted.bands, max_bytes, cancel, visitor)
    }
    /// From now on, keep what is useful for other tiles of the same query.
    fn begin_scan(&self) {}
    fn end_scan(&self) {}
    /// Can an arbitrary subset of tiles be revisited inside a scan without
    /// bypassing a read limit? Composite sources check all their members
    /// before beginning any part of the scan.
    fn can_scan_subset(&self) -> bool {
        true
    }
    /// Optional typed access to exactly the requested window during a verified
    /// scan. Its first pixel is at (0, 0) in each view, even inside a tile.
    fn scan_native_window(
        &self,
        _wanted: Wanted<'_>,
        _max_bytes: usize,
        _cancel: &AtomicBool,
        _visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        Ok(None)
    }
    /// Optional multi-zone direct zero-copy typed tile reduction for shared-scan
    /// batch execution (`cleave`). Groups sub-windows by physical tile, executes
    /// across `threads` in bounded waves, and merges into `accumulators` in exact
    /// canonical order for bit-for-bit determinism across thread counts.
    #[allow(clippy::too_many_arguments)]
    fn reduce_native_batch_tiles(
        &self,
        _tiles: &[NativeBatchTile<'_>],
        _bands: &[usize],
        _band_offset: usize,
        _options: &crate::aggregate::Options,
        _max_bytes: usize,
        _threads: usize,
        _accumulators: &mut [Vec<crate::aggregate::Acc>],
        _cancel: &AtomicBool,
    ) -> Result<Option<NativeBatchReduction>> {
        Ok(None)
    }
}

/// A reducer or a cancellation can interrupt a query before its final
/// identity check. Prefer a detected mutation to the resulting error.
pub(crate) fn check_on_failure<T>(
    source: &dyn WindowSource,
    query: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let result = query();
    if result.is_err() {
        source.verify_after_failure()?;
    }
    result
}

/// Check every input, even when an earlier one has already changed. A
/// failed composite query must quarantine all affected pinned buffers.
pub(crate) fn check_failed_inputs<'a>(
    members: impl Iterator<Item = &'a dyn WindowSource>,
) -> Result<()> {
    let mut first = None;
    for member in members {
        if let Err(error) = member.verify_after_failure() {
            first.get_or_insert(error);
        }
    }
    first.map_or(Ok(()), Err)
}

/// A scan within a query that verifies the source before and after the reads.
/// Always end the scan, including on cancellation or a failed read.
pub(crate) struct Scan<'a> {
    pub(crate) source: &'a dyn WindowSource,
    active: bool,
}

impl<'a> Scan<'a> {
    pub(crate) fn new(source: &'a dyn WindowSource) -> Self {
        source.begin_scan();
        Self {
            source,
            active: true,
        }
    }

    pub(crate) fn bounded(source: &'a dyn WindowSource) -> Self {
        if source.can_scan_subset() {
            Self::new(source)
        } else {
            Self {
                source,
                active: false,
            }
        }
    }

    pub(crate) fn visit_window(
        &self,
        wanted: Wanted<'_>,
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        if !self.active {
            return Ok(None);
        }
        self.source
            .scan_native_window(wanted, max_bytes, cancel, visitor)
    }

    /// Visit a physical tile in a verified query. In particular a borrowed array
    /// need not be hashed twice per tile. A reader that splits a physical tile
    /// into smaller scan tiles must still get the physical coordinates here.
    pub(crate) fn visit_physical(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[crate::typed_reduce::TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        if !self.active || self.source.scan_tile_grid() != self.source.native_tile_grid() {
            return self.source.visit_native_tile(
                tile_y,
                tile_x,
                wanted.bands,
                max_bytes,
                cancel,
                visitor,
            );
        }
        self.source
            .scan_native_tile(tile_y, tile_x, wanted, &[], max_bytes, cancel, visitor)
    }
}

impl Drop for Scan<'_> {
    fn drop(&mut self) {
        if self.active {
            self.source.end_scan();
        }
    }
}

/// One physical-tile coverage selection aligned to `WindowSource::native_tile_grid()`.
pub struct NativeTileTask {
    pub tile_y: usize,
    pub tile_x: usize,
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    pub spans: Vec<crate::coverage::Span>,
    pub cells: Vec<crate::coverage::Cell>,
}

/// Output of direct zero-copy typed native-tile reduction.
pub struct NativeTileReduction {
    pub(crate) accumulators: Vec<crate::aggregate::Acc>,
    pub tiles_read: usize,
    pub cache_hits: usize,
    pub cache_misses: usize,
    pub decoded_bytes: u64,
    pub raster_io_calls: usize,
    pub read_decode_ms: f64,
    pub aggregation_ms: f64,
    pub max_tile_resident_bytes: usize,
}
impl NativeTileReduction {
    /// The result without any tiles.
    pub(crate) fn empty(recipe: &std::sync::Arc<crate::aggregate::Recipe>, bands: usize) -> Self {
        Self {
            accumulators: (0..bands)
                .map(|_| crate::aggregate::Acc::new(recipe))
                .collect(),
            tiles_read: 0,
            cache_hits: 0,
            cache_misses: 0,
            decoded_bytes: 0,
            raster_io_calls: 0,
            read_decode_ms: 0.0,
            aggregation_ms: 0.0,
            max_tile_resident_bytes: 0,
        }
    }
}

/// Borrowed per-zone spans and boundary cells within one batch window.
pub struct NativeBatchSelection<'a> {
    pub zone: usize,
    pub spans: &'a [crate::coverage::Span],
    pub cells: &'a [crate::coverage::Cell],
}

/// One batch window contained inside a single physical source tile `(phys_tile_y, phys_tile_x)`
/// at sub-window offset `(local_y, local_x)`.
pub struct NativeBatchTile<'a> {
    pub phys_tile_y: usize,
    pub phys_tile_x: usize,
    pub local_y: usize,
    pub local_x: usize,
    pub width: usize,
    pub height: usize,
    pub selections: Vec<NativeBatchSelection<'a>>,
}

/// Timing and I/O receipt for `WindowSource::reduce_native_batch_tiles`.
#[derive(Default)]
pub struct NativeBatchReduction {
    pub raster_io_calls: usize,
    pub read_decode_ms: f64,
    pub reduction_ms: f64,
    pub raw_band_cell_visits: u64,
}

/// Physical-window policy receipt. Incidents count native data-block/window
/// intersections, not codec calls or physical byte transfers.
#[derive(Clone, Debug, Serialize)]
pub struct WindowPolicyCandidate {
    pub edge: usize,
    pub windows: usize,
    pub decoded_cells: u64,
    pub data_block_incidents: u64,
    pub read_buffer_bound_bytes: usize,
    pub eligible: bool,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct WindowPolicyDecision {
    pub requested_edge: usize,
    pub selected_edge: usize,
    pub planner_capacity_bound_bytes: usize,
    pub candidates: Vec<WindowPolicyCandidate>,
}
/// Select a direct-execution I/O edge from actual occupied base tiles (ty, tx).
/// This never changes the native grid, coverage weights or prepared index edge.
/// At most 16,384 input tiles and five candidate edges are examined. Promotion
/// requires a selected square physical-block layout, <=2x logical decode cells,
/// fewer windows, no increase in data-block incidents, and a fitting read bound.
/// Caller owns geometry recompilation and any expression/reducer scratch bound.
pub fn select_window_edge(
    source: &dyn WindowSource,
    requested_edge: usize,
    indices: &[usize],
    occupied_tiles: &[(usize, usize)],
    max_bytes: usize,
) -> Result<WindowPolicyDecision> {
    use std::collections::BTreeSet;
    ensure!(
        [32, 64, 128, 256, 512].contains(&requested_edge),
        "unsupported source-window base edge"
    );
    ensure!(
        occupied_tiles.len() <= 16384
            && !indices.is_empty()
            && indices.len() <= source.max_read_bands().min(64),
        "source-window policy input exceeds budget"
    );
    let meta = source.metadata();
    let grid = &meta.grid;
    let mut physical_edge = requested_edge;
    let mut square_layout = true;
    for &i in indices {
        let band = meta
            .bands
            .get(i)
            .ok_or_else(|| anyhow::anyhow!("source-window band out of range"))?;
        let (w, h) = band.block_size;
        ensure!(w > 0 && h > 0, "invalid source-window block dimensions");
        square_layout &= w == h && w.is_power_of_two();
        physical_edge = physical_edge.max(w.min(512));
    }
    for &(ty, tx) in occupied_tiles {
        ensure!(
            tx < grid.width.div_ceil(requested_edge) && ty < grid.height.div_ceil(requested_edge),
            "source-window tile out of bounds"
        );
    }
    let mut decision = WindowPolicyDecision {
        requested_edge,
        selected_edge: requested_edge,
        // Conservatively covers input-copy/tree nodes plus candidate receipts;
        // source.read_buffer_bound does not allocate or read native values.
        planner_capacity_bound_bytes: occupied_tiles
            .len()
            .saturating_mul(192)
            .saturating_add(4096),
        candidates: Vec::new(),
    };
    for edge in [32, 64, 128, 256, 512]
        .into_iter()
        .filter(|&edge| edge >= requested_edge)
    {
        if edge != requested_edge && (!square_layout || edge > physical_edge) {
            continue;
        }
        let tiles = occupied_tiles
            .iter()
            .map(|&(ty, tx)| (ty * requested_edge / edge, tx * requested_edge / edge))
            .collect::<BTreeSet<_>>();
        let mut cells = 0u64;
        let mut incidents = 0u64;
        let mut bound = 0usize;
        let mut bound_refused = false;
        for &(ty, tx) in &tiles {
            let (x, y) = (tx * edge, ty * edge);
            let (w, h) = (edge.min(grid.width - x), edge.min(grid.height - y));
            cells = cells
                .checked_add((w * h) as u64)
                .ok_or_else(|| anyhow::anyhow!("window cell estimate overflow"))?;
            match source.read_buffer_bound(w, h, indices) {
                Ok(bytes) => bound = bound.max(bytes),
                Err(error) if edge == requested_edge => return Err(error),
                Err(_) => {
                    bound_refused = true;
                    bound = usize::MAX;
                }
            }
            for &i in indices {
                let (bw, bh) = meta.bands[i].block_size;
                let count =
                    ((x + w - 1) / bw - x / bw + 1) as u64 * ((y + h - 1) / bh - y / bh + 1) as u64;
                incidents = incidents
                    .checked_add(count)
                    .ok_or_else(|| anyhow::anyhow!("physical incident estimate overflow"))?;
            }
        }
        let (eligible, reason) = if edge == requested_edge {
            (bound <= max_bytes, "requested_baseline")
        } else {
            let base = &decision.candidates[0];
            if bound_refused {
                (false, "optional_read_bound_refused")
            } else if bound > max_bytes {
                (false, "read_buffer_budget")
            } else if cells > base.decoded_cells.saturating_mul(2) {
                (false, "sparse_logical_overread")
            } else if incidents > base.data_block_incidents {
                (false, "physical_block_incident_increase")
            } else if tiles.len() >= base.windows {
                (false, "no_window_reduction")
            } else {
                (true, "bounded_physical_coalescing")
            }
        };
        if eligible {
            decision.selected_edge = edge;
        }
        decision.candidates.push(WindowPolicyCandidate {
            edge,
            windows: tiles.len(),
            decoded_cells: cells,
            data_block_incidents: incidents,
            read_buffer_bound_bytes: bound,
            eligible,
            reason: reason.into(),
        });
    }
    Ok(decision)
}

/// Conservative retained capacity of the built-in original-source adapter.
/// Callers reserve this before opening; window decode buffers are additional.
pub const NATIVE_SOURCE_RETAINED_BYTES: usize = 16 * 1024 * 1024;

/// Explicit trusted SDK input. Applications resolve their own source allowlist.
/// Intentionally not Serialize/Debug: locations and headers may contain secrets.
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SourceSpec {
    /// A path, or an address such as `https://example.com/dem.tif` or `s3://bucket/dem.tif`. A pattern
    /// such as `tiles/*.tif` stands for a mosaic of the files that match.
    #[serde(default)]
    pub location: String,
    /// The files of a mosaic, which are on the same pixel grid. The first ones come first where
    /// several have the same pixel. With `format: "stack"`, the rasters whose bands follow each
    /// other.
    #[serde(default)]
    pub locations: Option<Vec<String>>,
    #[serde(default)]
    pub format: SourceFormat,
    #[serde(default)]
    pub variable: Option<String>,
    /// Explicit existing TIFF overview, zero-based (0 is the first reduced
    /// image). Omission always means native resolution. Never selected from
    /// query size, and never synthesized by resampling.
    #[serde(default)]
    pub overview: Option<usize>,
    /// Explicit interpretation for a source lacking CRS. Existing conflicting
    /// CRS metadata is rejected; this never reprojects coordinates or pixels.
    #[serde(default)]
    pub crs: Option<String>,
    /// Explicit whole-axis longitude representation translation for NetCDF.
    /// Only -360,0,+360 degrees; no rotation/reordering or antimeridian repair.
    #[serde(default)]
    pub longitude_shift: i32,
    /// Zero-based native band mapping, in exposed order.
    #[serde(default)]
    pub bands: Option<Vec<usize>>,
    /// Disable optional embedded summaries while retaining the same source data
    /// and interpretation. This is an execution ablation, not a new dataset.
    #[serde(default = "source_summaries_enabled")]
    pub use_summaries: bool,
    /// Explicit opt-in for general invertible 2D affine grids (rotated, sheared,
    /// or south-up rasters) using exact analytical affine pullback without resampling.
    /// Default `false` strictly enforces north-up grids.
    #[serde(default)]
    pub allow_rotated: bool,
    #[serde(default)]
    pub identity: Option<ContentIdentity>,
    #[serde(default)]
    pub http: HttpOptions,
}
fn source_summaries_enabled() -> bool {
    true
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SourceFormat {
    #[default]
    Geotiff,
    Netcdf,
    Skv,
    Zarr,
    Mosaic,
    Stack,
}

/// The chunks in which a raster is stored.
#[derive(Clone, Copy, Debug)]
pub struct Chunks {
    /// Bands in a chunk, so bands `n * bands..(n + 1) * bands` are decoded together.
    pub bands: usize,
    /// Decoded bytes, or 0 if nothing has to be decoded.
    pub bytes: usize,
}

/// Most bands of a raster, which is what a GeoTIFF can have. One read returns up to 64 of them.
pub const MAX_BANDS: usize = 65_535;

/// CRS of coordinates that belong to no known place on Earth. It equals only itself.
pub(crate) const LOCAL_CRS: &str = "LOCAL";
pub(crate) const MISSING_POSITION: &str = "the raster does not say where its pixels are";
pub(crate) const MISSING_CRS: &str =
    "the raster does not say its CRS; pass it as `crs` in the source specification";

/// The largest limits that a caller can set for reading a raster over HTTP.
pub(crate) const MAX_HTTP_REQUESTS: u64 = 1 << 32;
pub(crate) const MAX_HTTP_DOWNLOAD_BYTES: u64 = 1 << 50;

/// Memory for what is known about a raster.
pub(crate) fn described_bytes(metadata: &RasterMetadata, raw: &RawRasterMetadata) -> usize {
    let unit = |unit: &Option<String>| unit.as_ref().map_or(0, String::len);
    let bands = metadata.bands.iter();
    let bands = bands.map(|band| band.data_type.len() + unit(&band.unit));
    let raw_bands = raw.bands.iter();
    let raw_bands = raw_bands.map(|band| band.description.len() + unit(&band.unit));
    let texts = bands.chain(raw_bands).sum::<usize>();
    let texts = texts + metadata.grid.crs.len() + metadata.source_id.len();
    texts
        + metadata.bands.len() * size_of::<BandMetadata>()
        + raw.bands.len() * size_of::<RawBandMetadata>()
}

/// Whether no band is there twice.
pub(crate) fn are_distinct(bands: &[usize]) -> bool {
    let mut sorted = bands.to_vec();
    sorted.sort_unstable();
    sorted.windows(2).all(|pair| pair[0] != pair[1])
}

/// Shared source admission, including callers that open SKV directly for full
/// verification instead of registering an ordinary source handle first.
pub(crate) fn validate_source_spec(spec: &SourceSpec) -> Result<()> {
    let remote = if matches!(spec.format, SourceFormat::Mosaic | SourceFormat::Stack) {
        let (label, most) = if spec.format == SourceFormat::Mosaic {
            ("mosaic", MAX_MOSAIC_SHARDS)
        } else {
            ("stack", crate::stack_source::MAX_STACK_SOURCES)
        };
        let locs = spec
            .locations
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("{label} source requires 'locations' array"))?;
        ensure!(
            (1..=most).contains(&locs.len()) && spec.location.is_empty(),
            "{label} requires 1..={most} entries in 'locations' and empty 'location'"
        );
        let mut any_remote = false;
        for loc in locs {
            ensure!(
                !loc.is_empty() && loc.len() <= 16384,
                "source location exceeds budget"
            );
            ensure!(!loc.contains(['\0', '\n', '\r']), "invalid source location");
            let r = http::is_url(loc);
            ensure!(
                r || (!loc.contains("://") && !loc.starts_with("/vsi")),
                "unsupported source transport"
            );
            any_remote |= r;
        }
        any_remote
    } else {
        ensure!(
            spec.locations.is_none(),
            "locations list requires format 'mosaic' or 'stack'"
        );
        ensure!(
            !spec.location.is_empty() && spec.location.len() <= 16384,
            "source location exceeds budget"
        );
        ensure!(
            !spec.location.contains(['\0', '\n', '\r']),
            "invalid source location"
        );
        let r = http::is_url(&spec.location);
        ensure!(
            r || (!spec.location.contains("://") && !spec.location.starts_with("/vsi")),
            "unsupported source transport"
        );
        r
    };
    ensure!(
        !spec.allow_rotated || spec.format != SourceFormat::Skv,
        "SKV v0 requires north-up grids"
    );
    ensure!(
        spec.overview
            .is_none_or(|level| level < 64 && spec.format == SourceFormat::Geotiff),
        "overview requires a GeoTIFF source and a zero-based index below64"
    );
    ensure!(
        [-360, 0, 360].contains(&spec.longitude_shift)
            && (spec.longitude_shift == 0 || spec.format == SourceFormat::Netcdf),
        "longitude shift requires NetCDF and0 or plus/minus360 degrees"
    );
    let is_remote = remote && spec.format != SourceFormat::Netcdf;
    ensure!(
        (1..=MAX_HTTP_REQUESTS).contains(&spec.http.max_requests)
            && (1..=MAX_HTTP_DOWNLOAD_BYTES).contains(&spec.http.max_download_bytes)
            && spec.http.max_range_bytes > 0
            && (spec.http.max_range_bytes <= 4 * 1024 * 1024
                || (is_remote && spec.http.max_range_bytes <= 8 * 1024 * 1024))
            && spec.http.timeout_seconds > 0
            && spec.http.timeout_seconds <= 30
            && spec.http.retries <= http::MAX_RETRIES
            && spec.http.redirects <= http::MAX_REDIRECTS
            && (1..=http::MAX_CONCURRENCY).contains(&spec.http.max_concurrency)
            && (spec.http.cache_bytes <= 8 * 1024 * 1024
                || (is_remote && spec.http.cache_bytes <= 16 * 1024 * 1024))
            && (!spec.http.fused_open || is_remote),
        "source transport limits exceed supported budget"
    );
    ensure!(
        spec.http.metadata_prefetch_bytes <= 512 * 1024
            && (spec.http.metadata_prefetch_bytes == 0
                || (remote
                    && matches!(
                        spec.format,
                        SourceFormat::Geotiff | SourceFormat::Mosaic | SourceFormat::Stack
                    ))),
        "metadata prefetch requires an HTTP original TIFF source and at most512KiB"
    );
    ensure!(
        spec.http.coalesce_gap_bytes <= 256 * 1024
            && (spec.http.coalesce_gap_bytes == 0
                || (is_remote && spec.format != SourceFormat::Skv)),
        "HTTP gap coalescing requires remote GeoTIFF/Zarr/Mosaic/Stack and at most 256KiB (strictly 0 on SKV)"
    );
    ensure!(
        spec.http.small_read_page_bytes == 0
            || (remote
                && spec.format == SourceFormat::Geotiff
                && spec.http.small_read_page_bytes.is_power_of_two()
                && (4096..=65536).contains(&spec.http.small_read_page_bytes)
                && spec.http.small_read_page_bytes as u64 <= spec.http.max_range_bytes
                && spec.http.small_read_page_bytes + 128 <= spec.http.cache_bytes),
        "small-read pages require HTTP TIFF and4-64KiB within existing range/cache budgets"
    );
    ensure!(
        !(spec.http.header_cache_base64.is_some() && spec.http.header_cache_path.is_some()),
        "specify at most one of http.header_cache_base64 or http.header_cache_path"
    );
    if spec.http.has_header_cache() {
        ensure!(
            remote && matches!(spec.format, SourceFormat::Geotiff | SourceFormat::Skv),
            "http header cache requires a remote GeoTIFF/COG or SKV source"
        );
        ensure!(
            spec.identity
                .as_ref()
                .is_none_or(|id| id.policy != VerificationPolicy::Verify),
            "http header cache cannot be combined with whole-file identity verification"
        );
        if let Some(b64) = &spec.http.header_cache_base64 {
            let max_b64 = (crate::header_cache::MAX_HEADER_CACHE_BYTES / 3 + 1) * 4 + 16;
            ensure!(
                !b64.is_empty() && b64.len() <= max_b64,
                "http.header_cache_base64 exceeds supported size limit"
            );
        }
        if let Some(path) = &spec.http.header_cache_path {
            ensure!(
                !path.is_empty() && path.len() <= 4096,
                "http.header_cache_path must be a non-empty path"
            );
        }
    }
    if spec.http.assume_immutable {
        ensure!(
            is_remote,
            "http.assume_immutable requires a remote HTTP or bucket source"
        );
        ensure!(
            spec.http.require_strong_etag,
            "http.assume_immutable requires http.require_strong_etag=true (strong ETag)"
        );
        ensure!(
            spec.identity
                .as_ref()
                .is_none_or(|id| id.policy != VerificationPolicy::Verify),
            "http.assume_immutable cannot be combined with whole-file identity verification"
        );
    }
    if let Some(ids) = &spec.bands {
        ensure!(
            (1..=MAX_BANDS).contains(&ids.len()) && are_distinct(ids),
            "a selection of bands needs 1 to {MAX_BANDS} different ones"
        );
    }
    if let Some(identity) = &spec.identity {
        ensure!(
            identity.sha256.len() == 64
                && identity.sha256.bytes().all(|b| b.is_ascii_hexdigit())
                && identity.byte_length > 0,
            "invalid content identity"
        );
    }
    if let Some(crs) = &spec.crs {
        ensure!(
            !crs.is_empty() && crs.len() <= 4096,
            "explicit source CRS exceeds budget"
        );
    }
    Ok(())
}
#[derive(Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VerificationPolicy {
    Verify,
    TrustedManifest,
}
#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ContentIdentity {
    pub sha256: String,
    pub byte_length: u64,
    pub policy: VerificationPolicy,
    /// Object-scoped expected strong ETag for a trusted remote manifest.
    #[serde(default)]
    pub etag: Option<String>,
}
#[derive(Clone, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct HttpOptions {
    pub headers: BTreeMap<String, String>,
    /// HTTP header -> environment variable name. Resolved only when opening.
    pub header_env: BTreeMap<String, String>,
    pub max_requests: u64,
    pub max_download_bytes: u64,
    pub max_range_bytes: u64,
    pub timeout_seconds: u64,
    /// Explicit opt-in for controlled local HTTP fixtures; HTTPS is ordinary.
    pub allow_http: bool,
    pub cache_bytes: usize,
    /// Opt-in original TIFF metadata prefix seed into the existing HTTP cache.
    /// Zero preserves exact-demand reads; maximum512KiB, counted as physical I/O.
    /// This opt-in seed must fit the existing range, download and cache bounds.
    pub metadata_prefetch_bytes: usize,
    /// Opt-in pages for TIFF VSI reads<=4KiB, including out-of-line metadata.
    /// Ordinary overread is bounded and reported; SKV exact reads are unaffected.
    pub small_read_page_bytes: usize,
    /// Enable eligible SKV summary-HTTP boundary preparation; false is an eager ablation.
    pub boundary_read_ahead: bool,
    /// How many requests to send at the same time (1 to 64). With 1, `SKARVE_HTTP_CONCURRENCY`
    /// can name another number.
    pub max_concurrency: usize,
    /// Opt-in single-request fused open (GET 0..metadata_prefetch_bytes) for
    /// public HTTP/HTTPS COGs without a separate opening HEAD roundtrip.
    /// Still requires strong ETag + 206 Partial Content + If-Match on every
    /// payload GET + mandatory post-query HEAD verification.
    pub fused_open: bool,
    /// Opt-in maximum byte gap bridged when coalescing adjacent remote COG/Zarr
    /// tile HTTP range requests (0..=262144; default 0; strictly 0 on SKV).
    pub coalesce_gap_bytes: usize,
    /// How often to try again after a failure that can pass (0 to 10): a lost connection, no
    /// answer in time, or a server that is busy. The pauses in between grow up to 8 seconds, or
    /// to what the server asks for. Each try counts as a request.
    pub retries: u32,
    /// How many redirects to follow (0 to 10). The headers above are only sent to the server in
    /// the location, and nothing goes to plain HTTP without `allow_http`.
    pub redirects: usize,
    /// Refuse a file without a strong ETag. Otherwise, a weak one or the time of the last change
    /// has to stay the same, which may not tell two changes within a second apart.
    pub require_strong_etag: bool,
    /// Optional inline base64-encoded `SKHD` v1 remote metadata header snapshot for zero-RTT open.
    /// Still pins strong ETag + `If-Match` on every payload GET + mandatory post-query verify.
    pub header_cache_base64: Option<String>,
    /// Optional path to a persisted `SKHD` v1 `.skhd` metadata header snapshot for zero-RTT open.
    pub header_cache_path: Option<String>,
    /// Strictly opt-in (default `false`): declare that this remote URL/object version is
    /// immutable (e.g. content-addressed or version-pinned). Skips trailing `HEAD` / `bytes=0-0`
    /// verification probes on ordinary queries while still requiring a strong `ETag` and sending
    /// `If-Match` on every uncached payload `GET` (failing closed with HTTP 412 if mutated).
    /// Explicit `with_verified_query` transactions still verify physically.
    pub assume_immutable: bool,
}
impl HttpOptions {
    pub fn has_header_cache(&self) -> bool {
        self.header_cache_base64.is_some() || self.header_cache_path.is_some()
    }

    pub fn load_header_cache(&self) -> Result<Option<crate::header_cache::HeaderSnapshot>> {
        if let Some(b64) = &self.header_cache_base64 {
            use base64::Engine as _;
            let max_b64 = (crate::header_cache::MAX_HEADER_CACHE_BYTES / 3 + 1) * 4 + 16;
            ensure!(
                !b64.is_empty() && b64.len() <= max_b64,
                "http.header_cache_base64 exceeds supported size limit"
            );
            let raw = base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .map_err(|err| {
                    anyhow::anyhow!("invalid base64 in http.header_cache_base64: {err}")
                })?;
            return Ok(Some(crate::header_cache::HeaderSnapshot::decode(&raw)?));
        }
        if let Some(path) = &self.header_cache_path {
            return Ok(Some(crate::header_cache::HeaderSnapshot::load_from_path(
                std::path::Path::new(path),
            )?));
        }
        Ok(None)
    }
}
impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            headers: BTreeMap::new(),
            header_env: BTreeMap::new(),
            max_requests: 4096,
            max_download_bytes: 128 * 1024 * 1024,
            max_range_bytes: 4 * 1024 * 1024,
            timeout_seconds: 30,
            allow_http: false,
            cache_bytes: 4 * 1024 * 1024,
            metadata_prefetch_bytes: 0,
            small_read_page_bytes: 0,
            boundary_read_ahead: true,
            max_concurrency: 1,
            fused_open: false,
            coalesce_gap_bytes: 0,
            retries: http::RETRIES,
            redirects: 0,
            require_strong_etag: true,
            header_cache_base64: None,
            header_cache_path: None,
            assume_immutable: false,
        }
    }
}

/// Read a normalized window when a reader could not supply a native tile.
/// No samples may reach a reducer before checking which window came back.
pub(crate) fn read_checked_window(
    source: &dyn WindowSource,
    Wanted { window, bands }: Wanted<'_>,
    max_bytes: usize,
    cancel: &AtomicBool,
) -> Result<(Raster, ReadMetrics)> {
    check_cancel(cancel)?;
    let [x, y, width, height] = window;
    ensure!(
        source.read_buffer_bound(width, height, bands)? <= max_bytes,
        "source window allocation budget exceeded"
    );
    let (raster, metrics) =
        source.read_selected_window_cancellable(x, y, width, height, bands, max_bytes, cancel)?;
    check_cancel(cancel)?;
    validate_window(source.metadata(), &raster, window, bands)?;
    Ok((raster, metrics))
}

/// Enforce the reader contract before caching, reducing, or persisting a window.
/// A valid raster alone does not prove its position or requested band ordering.
pub(crate) fn validate_window(
    metadata: &RasterMetadata,
    raster: &Raster,
    window: [usize; 4],
    indices: &[usize],
) -> Result<()> {
    validate_window_with(
        metadata,
        raster,
        window,
        indices,
        Raster::validate_source_window,
    )
}

/// Structural postcondition only for SKV values made finite/invalid by its
/// normalizer. Never use this in place of full validation at consumer boundaries.
/// It still validates the shifted grid, allocation bounds, identity and bands.
pub(crate) fn validate_window_structure(
    metadata: &RasterMetadata,
    raster: &Raster,
    window: [usize; 4],
    indices: &[usize],
) -> Result<()> {
    validate_window_with(
        metadata,
        raster,
        window,
        indices,
        Raster::validate_source_window_structure,
    )
}

fn validate_window_with(
    metadata: &RasterMetadata,
    raster: &Raster,
    window: [usize; 4],
    indices: &[usize],
    validate_raster: impl FnOnce(&Raster) -> Result<()>,
) -> Result<()> {
    let [x, y, width, height] = window;
    ensure!(
        x.checked_add(width)
            .is_some_and(|end| end <= metadata.grid.width)
            && y.checked_add(height)
                .is_some_and(|end| end <= metadata.grid.height),
        "source returned out-of-bounds native window"
    );
    let expected_grid = metadata.grid.shifted_window(x, y, width, height);
    ensure!(
        raster.grid == expected_grid,
        "source changed native window alignment"
    );
    ensure!(
        raster.source_id == metadata.source_id && raster.bands.len() == indices.len(),
        "source returned incompatible window identity or bands"
    );
    validate_raster(raster)?;
    for (band, &index) in raster.bands.iter().zip(indices) {
        ensure!(
            metadata
                .bands
                .get(index)
                .is_some_and(|expected| band.unit == expected.unit),
            "source returned incompatible band unit"
        );
    }
    Ok(())
}

#[cfg(test)]
mod nodata_tests {
    use super::{RawScalarType::*, nodata_as_stored};

    #[test]
    fn nodata_is_rounded_to_the_stored_type_once() {
        assert_eq!(nodata_as_stored(-9999.9, Float32), f64::from(-9999.9f32));
        assert_eq!(
            nodata_as_stored(-3.4028235e38, Float32),
            f64::from(f32::MIN)
        );
        assert_eq!(nodata_as_stored(-9999.9, Float64), -9999.9);
        assert_eq!(nodata_as_stored(-32768.0, Int16), -32768.0);
        // No Float32 sample can hold this value. It must not turn into "infinite samples".
        assert_eq!(nodata_as_stored(1e39, Float32), 1e39);
        assert_eq!(nodata_as_stored(f64::INFINITY, Float32), f64::INFINITY);
        assert!(nodata_as_stored(f64::NAN, Float32).is_nan());
    }
}

#[cfg(test)]
mod window_structure_tests {
    use super::*;
    use crate::model::Band;

    fn fixture() -> (RasterMetadata, Raster) {
        let grid = Grid {
            width: 1,
            height: 1,
            transform: [0., 1., 0., 1., 0., -1.],
            crs: "LOCAL".into(),
        };
        (
            RasterMetadata {
                grid: grid.clone(),
                bands: vec![BandMetadata {
                    data_type: "Float64".into(),
                    nodata: None,
                    scale: 1.,
                    offset: 0.,
                    unit: Some("people".into()),
                    block_size: (64, 64),
                }],
                source_id: "structure-fixture".into(),
            },
            Raster {
                grid,
                bands: vec![Band {
                    values: vec![1.],
                    valid: vec![true],
                    unit: Some("people".into()),
                }],
                source_id: "structure-fixture".into(),
            },
        )
    }

    #[test]
    fn shifted_grid_precision_remains_a_structural_error() {
        let (mut metadata, mut raster) = fixture();
        metadata.grid.width = 2;
        metadata.grid.transform[0] = ((1u64 << 53) - 1) as f64;
        metadata.grid.validate().unwrap();
        raster.grid.transform[0] = metadata.grid.transform[0] + 1.;
        let error = validate_window_structure(&metadata, &raster, [1, 0, 1, 1], &[0]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("precision cannot resolve a cell")
        );
        assert!(validate_window(&metadata, &raster, [1, 0, 1, 1], &[0]).is_err());
    }

    #[test]
    fn finite_parent_grid_does_not_admit_an_overflowed_shift() {
        let (mut metadata, mut raster) = fixture();
        metadata.grid.width = 3;
        metadata.grid.transform[0] = f64::MAX / 2.;
        metadata.grid.transform[1] = f64::MAX / 2.;
        metadata.grid.validate().unwrap();
        raster.grid.transform[0] = metadata.grid.transform[0] + 2. * metadata.grid.transform[1];
        raster.grid.transform[1] = metadata.grid.transform[1];
        assert!(raster.grid.transform[0].is_infinite());
        assert!(
            validate_window_structure(&metadata, &raster, [2, 0, 1, 1], &[0])
                .unwrap_err()
                .to_string()
                .contains("nonfinite affine")
        );
    }

    #[test]
    fn structure_keeps_unit_metadata_identity_and_shape_guards() {
        for fault in ["unit_cap", "unit_mapping", "identity", "mask", "crs_cap"] {
            let (mut metadata, mut raster) = fixture();
            match fault {
                "unit_cap" => {
                    metadata.bands[0].unit = Some("u".repeat(1025));
                    raster.bands[0].unit = metadata.bands[0].unit.clone();
                }
                "unit_mapping" => raster.bands[0].unit = Some("wrong".into()),
                "identity" => raster.source_id.push_str("-changed"),
                "mask" => raster.bands[0].valid.clear(),
                "crs_cap" => {
                    metadata.grid.crs = "c".repeat(4097);
                    raster.grid.crs = metadata.grid.crs.clone();
                }
                _ => unreachable!(),
            }
            assert!(
                validate_window_structure(&metadata, &raster, [0, 0, 1, 1], &[0]).is_err(),
                "{fault}"
            );
            assert!(
                validate_window(&metadata, &raster, [0, 0, 1, 1], &[0]).is_err(),
                "{fault}"
            );
        }
    }

    #[test]
    fn full_consumer_contract_still_rejects_valid_nonfinite_samples() {
        let (metadata, mut raster) = fixture();
        for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            raster.bands[0].values[0] = value;
            raster.bands[0].valid[0] = true;
            validate_window_structure(&metadata, &raster, [0, 0, 1, 1], &[0]).unwrap();
            assert!(
                validate_window(&metadata, &raster, [0, 0, 1, 1], &[0])
                    .unwrap_err()
                    .to_string()
                    .contains("valid values must be finite")
            );
            raster.bands[0].valid[0] = false;
            validate_window(&metadata, &raster, [0, 0, 1, 1], &[0]).unwrap();
        }
    }
}
