//! Zero-copy and owned in-memory typed raster `WindowSource` (`MemoryRasterSource`)
//! plus C ABI descriptor structures for NumPy `ndarray`, Xarray `DataArray`,
//! Node.js `TypedArray`/`Buffer`, and native Rust callers.
use crate::{
    aggregate::{Acc, Options, Recipe},
    model::{Band, Grid, MAX_BYTES, Raster, check_cancel},
    parallel,
    source::{
        BandMetadata, MAX_BANDS, NativeBatchReduction, NativeBatchTile, NativeTileReduction,
        NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow, RawRasterMetadata,
        RawScalarType, RawWindow, ReadMetrics, Wanted, WindowSource, nodata_as_stored,
        normalize_raw_sample, source_window_overhead,
    },
    typed_reduce::{TypedBandView, hiding, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ffi::{CStr, c_char},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Instant,
};

/// Virtual native tile edge exposed by [`MemoryRasterSource`].
pub const MEMORY_TILE_EDGE: usize = 256;

/// C ABI registration mode: snapshot-copy external buffers into Rust-owned `Arc<[u8]>`.
pub const SKARVE_MEMORY_MODE_COPY: u32 = 0;
/// C ABI registration mode: zero-copy pinned external buffer with BLAKE3 immutability guard.
pub const SKARVE_MEMORY_MODE_PINNED: u32 = 1;
/// C ABI registration mode: zero-copy synchronous single-call borrowed buffer (no full-buffer BLAKE3 pass).
pub const SKARVE_MEMORY_MODE_BORROWED: u32 = 2;

pub const SKARVE_SCALAR_BYTE: u32 = 0;
pub const SKARVE_SCALAR_INT8: u32 = 1;
pub const SKARVE_SCALAR_UINT16: u32 = 2;
pub const SKARVE_SCALAR_INT16: u32 = 3;
pub const SKARVE_SCALAR_UINT32: u32 = 4;
pub const SKARVE_SCALAR_INT32: u32 = 5;
pub const SKARVE_SCALAR_FLOAT32: u32 = 6;
pub const SKARVE_SCALAR_FLOAT64: u32 = 7;

const HASH_CHUNK_BYTES: usize = 1024 * 1024;
const BATCH_WAVE_JOBS: usize = 64;

/// Map a C ABI scalar type code (`0..=7`) to [`RawScalarType`].
pub fn scalar_type_from_c_code(code: u32) -> Result<RawScalarType> {
    Ok(match code {
        SKARVE_SCALAR_BYTE => RawScalarType::Byte,
        SKARVE_SCALAR_INT8 => RawScalarType::Int8,
        SKARVE_SCALAR_UINT16 => RawScalarType::UInt16,
        SKARVE_SCALAR_INT16 => RawScalarType::Int16,
        SKARVE_SCALAR_UINT32 => RawScalarType::UInt32,
        SKARVE_SCALAR_INT32 => RawScalarType::Int32,
        SKARVE_SCALAR_FLOAT32 => RawScalarType::Float32,
        SKARVE_SCALAR_FLOAT64 => RawScalarType::Float64,
        _ => bail!("unsupported C ABI scalar_type code {code}"),
    })
}

/// Map a [`RawScalarType`] to its C ABI code (`0..=7`).
pub fn scalar_type_to_c_code(scalar_type: RawScalarType) -> u32 {
    match scalar_type {
        RawScalarType::Byte => SKARVE_SCALAR_BYTE,
        RawScalarType::Int8 => SKARVE_SCALAR_INT8,
        RawScalarType::UInt16 => SKARVE_SCALAR_UINT16,
        RawScalarType::Int16 => SKARVE_SCALAR_INT16,
        RawScalarType::UInt32 => SKARVE_SCALAR_UINT32,
        RawScalarType::Int32 => SKARVE_SCALAR_INT32,
        RawScalarType::Float32 => SKARVE_SCALAR_FLOAT32,
        RawScalarType::Float64 => SKARVE_SCALAR_FLOAT64,
    }
}

/// Canonical GDAL scalar type name matching [`RawScalarType::from_gdal_name`].
pub fn scalar_type_gdal_name(scalar_type: RawScalarType) -> &'static str {
    match scalar_type {
        RawScalarType::Byte => "Byte",
        RawScalarType::Int8 => "Int8",
        RawScalarType::UInt16 => "UInt16",
        RawScalarType::Int16 => "Int16",
        RawScalarType::UInt32 => "UInt32",
        RawScalarType::Int32 => "Int32",
        RawScalarType::Float32 => "Float32",
        RawScalarType::Float64 => "Float64",
    }
}

fn validate_raw_slice_bounds(ptr: *const u8, len: usize) -> Result<()> {
    ensure!(!ptr.is_null(), "pinned external buffer pointer is null");
    ensure!(
        len > 0 && len <= MAX_BYTES && len <= isize::MAX as usize,
        "pinned external buffer length {len} is empty or exceeds 2 GiB budget"
    );
    ensure!(
        (ptr as usize).checked_add(len).is_some(),
        "pinned external buffer address range overflows pointer space"
    );
    Ok(())
}

const PARALLEL_HASH_STRIPE_BYTES: usize = 1 << 20;
const PARALLEL_HASH_THRESHOLD_BYTES: usize = 4 << 20;

fn hash_slice_cancellable(bytes: &[u8], cancel: &AtomicBool) -> Result<blake3::Hash> {
    if bytes.len() < PARALLEL_HASH_THRESHOLD_BYTES {
        let mut hasher = blake3::Hasher::new();
        for chunk in bytes.chunks(HASH_CHUNK_BYTES) {
            check_cancel(cancel)?;
            hasher.update(chunk);
        }
        return Ok(hasher.finalize());
    }
    let threads = crate::parallel::effective_threads(None);
    let stripes = bytes.len().div_ceil(PARALLEL_HASH_STRIPE_BYTES);
    let digests: Vec<[u8; 32]> =
        crate::parallel::map_indexed(threads, stripes, cancel, |stripe| {
            let start = stripe * PARALLEL_HASH_STRIPE_BYTES;
            let end = (start + PARALLEL_HASH_STRIPE_BYTES).min(bytes.len());
            Ok(*blake3::hash(&bytes[start..end]).as_bytes())
        })?;
    let mut root = blake3::Hasher::new();
    root.update(b"skarve-parallel-blake3-v1\0");
    root.update(&(bytes.len() as u64).to_le_bytes());
    for d in &digests {
        root.update(d);
    }
    Ok(root.finalize())
}

/// Deterministic logical-pixel BLAKE3 digest over `height` rows of `row_bytes` separated by
/// `stride_bytes`, producing the exact same digest for packed and strided buffers regardless
/// of thread count.
fn hash_logical_2d_cancellable(
    bytes: &[u8],
    row_bytes: usize,
    height: usize,
    stride_bytes: usize,
    cancel: &AtomicBool,
) -> Result<blake3::Hash> {
    let total = row_bytes
        .checked_mul(height)
        .context("logical 2D hash size overflow")?;
    if stride_bytes == row_bytes {
        return hash_slice_cancellable(&bytes[..total], cancel);
    }
    if total < PARALLEL_HASH_THRESHOLD_BYTES {
        let mut hasher = blake3::Hasher::new();
        for row in 0..height {
            if row & 255 == 0 {
                check_cancel(cancel)?;
            }
            let off = row * stride_bytes;
            hasher.update(&bytes[off..off + row_bytes]);
        }
        return Ok(hasher.finalize());
    }
    let threads = crate::parallel::effective_threads(None);
    let stripes = total.div_ceil(PARALLEL_HASH_STRIPE_BYTES);
    let digests: Vec<[u8; 32]> =
        crate::parallel::map_indexed(threads, stripes, cancel, |stripe| {
            let mut logical = stripe * PARALLEL_HASH_STRIPE_BYTES;
            let end = (logical + PARALLEL_HASH_STRIPE_BYTES).min(total);
            let mut h = blake3::Hasher::new();
            while logical < end {
                let row = logical / row_bytes;
                let col = logical % row_bytes;
                let take = (row_bytes - col).min(end - logical);
                let off = row * stride_bytes + col;
                h.update(&bytes[off..off + take]);
                logical += take;
            }
            Ok(*h.finalize().as_bytes())
        })?;
    let mut root = blake3::Hasher::new();
    root.update(b"skarve-parallel-blake3-v1\0");
    root.update(&(total as u64).to_le_bytes());
    for d in &digests {
        root.update(d);
    }
    Ok(root.finalize())
}

/// Backing byte storage for an in-memory raster band or mask plane.
#[derive(Clone, Debug)]
pub enum MemoryStorage {
    /// Immutable Rust-owned contiguous row-major bytes (`row_stride_bytes == width * elem_bytes`).
    Owned(Arc<[u8]>),
    /// Zero-copy borrowed external buffer pinned by the caller until the source is closed/dropped.
    ///
    /// Queries verify [`blake3`] content integrity before returning results so mid-session
    /// mutation by foreign code fails closed and quarantines the source.
    PinnedExternal {
        ptr: *const u8,
        len: usize,
        row_stride_bytes: usize,
        initial_blake3: blake3::Hash,
    },
    /// Zero-copy synchronous single-call borrowed external buffer (no full-buffer BLAKE3 digest).
    ///
    /// Strictly for ephemeral sources closed before returning to caller code (such as
    /// `zonal_stats` / `prepare_zones` on an in-memory NumPy or xarray buffer).
    BorrowedEphemeral {
        ptr: *const u8,
        len: usize,
        row_stride_bytes: usize,
    },
}

// SAFETY: `Owned` holds `Arc<[u8]>` (`Send + Sync`). `PinnedExternal` requires the caller of
// `new_pinned_external` (an `unsafe` constructor) to keep `[ptr .. ptr + len]` pinned, valid
// for shared concurrent reads across threads, and free of concurrent mutation until all clones
// and the enclosing `MemoryRasterSource` are dropped.
unsafe impl Send for MemoryStorage {}
unsafe impl Sync for MemoryStorage {}

impl MemoryStorage {
    /// Wrap an existing `Arc<[u8]>` or `Vec<u8>` without copying when `Arc<[u8]>` is supplied.
    pub fn owned(bytes: impl Into<Arc<[u8]>>) -> Self {
        Self::Owned(bytes.into())
    }

    /// Snapshot-copy a contiguous byte slice into an immutable `Owned` allocation.
    pub fn copy_from_slice(bytes: &[u8]) -> Result<Self> {
        ensure!(
            !bytes.is_empty() && bytes.len() <= MAX_BYTES,
            "owned memory buffer length {} must be 1..={MAX_BYTES}",
            bytes.len()
        );
        Ok(Self::Owned(Arc::from(bytes)))
    }

    /// Construct a zero-copy external buffer descriptor guarded by an initial BLAKE3 digest.
    ///
    /// # Safety
    /// - `ptr` must be non-null and valid for shared concurrent reads (`Sync`) of `len`
    ///   initialized bytes (`[ptr .. ptr + len]`) across worker threads.
    /// - The caller MUST keep the underlying allocation pinned at `ptr` and MUST NOT deallocate
    ///   or mutably alias `[ptr .. ptr + len]` until the [`MemoryRasterSource`] (and all clones
    ///   of this [`MemoryStorage`]) has been closed and dropped.
    pub unsafe fn new_pinned_external(
        ptr: *const u8,
        len: usize,
        row_stride_bytes: usize,
    ) -> Result<Self> {
        unsafe {
            Self::new_pinned_external_cancellable(
                ptr,
                len,
                row_stride_bytes,
                &AtomicBool::new(false),
            )
        }
    }

    /// Cancellable variant of [`MemoryStorage::new_pinned_external`].
    ///
    /// # Safety
    /// Same safety requirements as [`MemoryStorage::new_pinned_external`].
    pub unsafe fn new_pinned_external_cancellable(
        ptr: *const u8,
        len: usize,
        row_stride_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        validate_raw_slice_bounds(ptr, len)?;
        ensure!(
            row_stride_bytes > 0 && row_stride_bytes <= len,
            "pinned external row_stride_bytes {row_stride_bytes} must be in 1..={len}"
        );
        let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
        let initial_blake3 = hash_slice_cancellable(slice, cancel)?;
        Ok(Self::PinnedExternal {
            ptr,
            len,
            row_stride_bytes,
            initial_blake3,
        })
    }

    /// Construct a zero-copy synchronous single-call external buffer descriptor without hashing.
    ///
    /// # Safety
    /// Same lifetime and immutability requirements as [`MemoryStorage::new_pinned_external`];
    /// intended strictly for ephemeral single-call scans closed before returning to caller code.
    pub unsafe fn new_borrowed_ephemeral(
        ptr: *const u8,
        len: usize,
        row_stride_bytes: usize,
    ) -> Result<Self> {
        validate_raw_slice_bounds(ptr, len)?;
        ensure!(
            row_stride_bytes > 0 && row_stride_bytes <= len,
            "borrowed external row_stride_bytes {row_stride_bytes} must be in 1..={len}"
        );
        Ok(Self::BorrowedEphemeral {
            ptr,
            len,
            row_stride_bytes,
        })
    }

    /// Snapshot-copy a 2D potentially strided external buffer into a tightly packed `Owned` buffer.
    ///
    /// # Safety
    /// `ptr` must be valid for reads of `len` initialized bytes for the duration of this call.
    pub unsafe fn copy_strided_2d(
        ptr: *const u8,
        len: usize,
        width: usize,
        height: usize,
        elem_bytes: usize,
        row_stride_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        validate_raw_slice_bounds(ptr, len)?;
        let row_bytes = width
            .checked_mul(elem_bytes)
            .context("memory band row byte width overflow")?;
        let stride = if row_stride_bytes == 0 {
            row_bytes
        } else {
            row_stride_bytes
        };
        ensure!(
            row_bytes > 0 && stride >= row_bytes,
            "row_stride_bytes {stride} is smaller than packed row width {row_bytes}"
        );
        let min_len = height
            .saturating_sub(1)
            .checked_mul(stride)
            .and_then(|n| n.checked_add(row_bytes))
            .context("strided 2D buffer size overflow")?;
        ensure!(
            len >= min_len,
            "external buffer length {len} is smaller than required strided span {min_len}"
        );
        let packed_len = row_bytes
            .checked_mul(height)
            .context("packed 2D buffer size overflow")?;
        ensure!(
            packed_len <= MAX_BYTES,
            "packed 2D buffer exceeds 2 GiB MAX_BYTES budget"
        );
        let src = unsafe { std::slice::from_raw_parts(ptr, len) };
        if stride == row_bytes {
            check_cancel(cancel)?;
            return Ok(Self::Owned(Arc::from(&src[..packed_len])));
        }
        let mut out = vec![0u8; packed_len];
        for row in 0..height {
            if row & 255 == 0 {
                check_cancel(cancel)?;
            }
            let s_off = row * stride;
            let d_off = row * row_bytes;
            out[d_off..d_off + row_bytes].copy_from_slice(&src[s_off..s_off + row_bytes]);
        }
        Ok(Self::Owned(Arc::from(out)))
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Owned(b) => b.len(),
            Self::PinnedExternal { len, .. } | Self::BorrowedEphemeral { len, .. } => *len,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn is_pinned_external(&self) -> bool {
        matches!(self, Self::PinnedExternal { .. })
    }

    pub fn is_borrowed_ephemeral(&self) -> bool {
        matches!(self, Self::BorrowedEphemeral { .. })
    }

    fn owned_bytes(&self) -> usize {
        match self {
            Self::Owned(b) => b.len(),
            Self::PinnedExternal { .. } | Self::BorrowedEphemeral { .. } => 0,
        }
    }

    fn as_slice(&self) -> Result<&[u8]> {
        match self {
            Self::Owned(b) => Ok(b.as_ref()),
            Self::PinnedExternal { ptr, len, .. } | Self::BorrowedEphemeral { ptr, len, .. } => {
                validate_raw_slice_bounds(*ptr, *len)?;
                Ok(unsafe { std::slice::from_raw_parts(*ptr, *len) })
            }
        }
    }

    pub fn row_stride_bytes(&self, packed_row_bytes: usize) -> usize {
        match self {
            Self::Owned(_) => packed_row_bytes,
            Self::PinnedExternal {
                row_stride_bytes, ..
            }
            | Self::BorrowedEphemeral {
                row_stride_bytes, ..
            } => *row_stride_bytes,
        }
    }

    /// Re-verify immutability of the underlying storage. `Owned` buffers are immutable by type;
    /// `PinnedExternal` buffers are re-hashed with BLAKE3 and fail closed if any byte changed;
    /// `BorrowedEphemeral` buffers are strictly single-call synchronous views.
    pub fn verify_immutable(&self) -> Result<()> {
        match self {
            Self::Owned(_) | Self::BorrowedEphemeral { .. } => Ok(()),
            Self::PinnedExternal {
                ptr,
                len,
                initial_blake3,
                ..
            } => {
                validate_raw_slice_bounds(*ptr, *len)?;
                let slice = unsafe { std::slice::from_raw_parts(*ptr, *len) };
                let current = hash_slice_cancellable(slice, &AtomicBool::new(false))?;
                ensure!(
                    current == *initial_blake3,
                    "pinned external memory source changed since registration"
                );
                Ok(())
            }
        }
    }
}

/// Typed band input descriptor for [`MemoryRasterSource`].
#[derive(Clone, Debug)]
pub struct MemoryBandInput {
    pub scalar_type: RawScalarType,
    /// Little-endian typed sample bytes (`Owned` or `PinnedExternal`).
    pub samples_le: MemoryStorage,
    /// Optional per-pixel validity mask (`0` = invalid, `!= 0` = valid).
    pub mask: Option<MemoryStorage>,
    pub nodata: Option<f64>,
    pub scale: f64,
    pub offset: f64,
    pub unit: Option<String>,
    pub description: String,
}

impl MemoryBandInput {
    pub fn new(scalar_type: RawScalarType, samples_le: MemoryStorage) -> Self {
        Self {
            scalar_type,
            samples_le,
            mask: None,
            nodata: None,
            scale: 1.0,
            offset: 0.0,
            unit: None,
            description: String::new(),
        }
    }

    pub fn with_mask(mut self, mask: MemoryStorage) -> Self {
        self.mask = Some(mask);
        self
    }

    pub fn with_nodata(mut self, nodata: f64) -> Self {
        self.nodata = Some(nodata);
        self
    }

    pub fn with_scale_offset(mut self, scale: f64, offset: f64) -> Self {
        self.scale = scale;
        self.offset = offset;
        self
    }

    pub fn with_unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

/// C ABI band descriptor for `re_register_memory_source`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkarveMemoryBandC {
    /// Non-null pointer to little-endian typed sample bytes.
    pub data: *const u8,
    /// Total accessible byte length at `data`.
    pub data_len: usize,
    /// Byte stride between consecutive rows (`0` = tightly packed `width * scalar_byte_width`).
    pub row_stride_bytes: usize,
    /// Optional pointer to validity mask bytes (`NULL` = no explicit mask; `0` = invalid, `!= 0` = valid).
    pub mask: *const u8,
    /// Total accessible byte length at `mask` (`0` when `mask` is `NULL`).
    pub mask_len: usize,
    /// Byte stride between consecutive mask rows (`0` = tightly packed `width`).
    pub mask_row_stride_bytes: usize,
    /// Scalar type code (`SKARVE_SCALAR_*`, `0..=7`).
    pub scalar_type: u32,
    /// Non-zero when `nodata` is active; `0` when no NoData sentinel applies.
    pub has_nodata: u32,
    /// NoData value (used iff `has_nodata != 0`).
    pub nodata: f64,
    /// Multiplicative scale factor (finite `f64`, typically `1.0`).
    pub scale: f64,
    /// Additive offset (finite `f64`, typically `0.0`).
    pub offset: f64,
    /// Optional NUL-terminated UTF-8 unit string (`NULL` = `None`).
    pub unit: *const c_char,
    /// Optional NUL-terminated UTF-8 band description (`NULL` = `""`).
    pub description: *const c_char,
}

/// C ABI raster descriptor for `re_register_memory_source`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkarveMemoryRasterC {
    pub width: usize,
    pub height: usize,
    pub transform: [f64; 6],
    /// Required non-null NUL-terminated UTF-8 CRS string.
    pub crs: *const c_char,
    /// Required non-null pointer to `band_count` band descriptors.
    pub bands: *const SkarveMemoryBandC,
    /// Number of bands (`1..=65535`).
    pub band_count: usize,
    /// `0` = snapshot copy (`SKARVE_MEMORY_MODE_COPY`),
    /// `1` = pinned zero-copy with BLAKE3 immutability guard (`SKARVE_MEMORY_MODE_PINNED`).
    pub mode: u32,
    /// `0` = strict north-up `Grid::validate()`, `!= 0` = general invertible affine (`det != 0`).
    pub allow_rotated: u32,
}

/// Validate a [`Grid`] for [`MemoryRasterSource`].
///
/// When `allow_rotated == false`, delegates directly to [`Grid::validate`] (north-up only).
/// When `allow_rotated == true`, enforces all dimension, CRS, finiteness, and resolution bounds
/// while admitting any invertible 2D affine transform (`det = t[1]*t[5] - t[2]*t[4] != 0`).
pub fn validate_memory_grid(grid: &Grid, allow_rotated: bool) -> Result<()> {
    if !allow_rotated {
        return grid.validate();
    }
    ensure!(
        grid.width > 0 && grid.height > 0,
        "grid dimensions must be positive"
    );
    ensure!(
        grid.width <= 10_000_000 && grid.height <= 10_000_000,
        "grid dimension budget exceeded"
    );
    ensure!(
        grid.transform.iter().all(|v| v.is_finite()),
        "nonfinite affine transform"
    );
    let det = grid.transform[1] * grid.transform[5] - grid.transform[2] * grid.transform[4];
    ensure!(
        det.is_finite() && det.abs() > 0.0,
        "affine transform must be invertible (non-zero determinant)"
    );
    ensure!(!grid.crs.trim().is_empty(), "explicit CRS required");
    ensure!(grid.crs.len() <= 4096, "CRS metadata exceeds 4096 bytes");
    let col_resolves = grid.transform[0] + grid.transform[1] != grid.transform[0]
        || grid.transform[3] + grid.transform[4] != grid.transform[3];
    let row_resolves = grid.transform[0] + grid.transform[2] != grid.transform[0]
        || grid.transform[3] + grid.transform[5] != grid.transform[3];
    ensure!(
        col_resolves && row_resolves,
        "grid precision cannot resolve a cell"
    );
    Ok(())
}

struct ValidatedBand {
    input: MemoryBandInput,
    sample_row_stride_bytes: usize,
    mask_row_stride_bytes: usize,
    zero_copy_tile_capable: bool,
}

enum TileScratch {
    Borrowed,
    Copied {
        samples: Vec<u8>,
        mask: Option<Vec<u8>>,
    },
}

/// Zero-copy / owned in-memory typed raster [`WindowSource`].
pub struct MemoryRasterSource {
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    bands: Vec<ValidatedBand>,
    allow_rotated: bool,
    owned_retained_bytes: usize,
    total_referenced_bytes: usize,
    has_pinned_external: bool,
    has_borrowed_ephemeral: bool,
    invalidated: AtomicBool,
    active_scans: AtomicUsize,
}

impl MemoryRasterSource {
    /// Construct a validated [`MemoryRasterSource`] from typed in-memory band buffers.
    pub fn new(grid: Grid, bands: Vec<MemoryBandInput>, allow_rotated: bool) -> Result<Self> {
        Self::new_cancellable(grid, bands, allow_rotated, &AtomicBool::new(false))
    }

    /// Cancellable constructor for [`MemoryRasterSource`].
    pub fn new_cancellable(
        grid: Grid,
        bands: Vec<MemoryBandInput>,
        allow_rotated: bool,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        Self::new_cancellable_inner(grid, bands, allow_rotated, false, cancel)
    }

    fn new_cancellable_inner(
        grid: Grid,
        bands: Vec<MemoryBandInput>,
        allow_rotated: bool,
        freshly_hashed: bool,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        validate_memory_grid(&grid, allow_rotated)?;
        let cells = grid.cells()?;
        ensure!(
            (1..=MAX_BANDS).contains(&bands.len()),
            "memory raster requires 1..={MAX_BANDS} bands"
        );

        let has_borrowed_ephemeral = bands.iter().any(|b| {
            b.samples_le.is_borrowed_ephemeral()
                || b.mask
                    .as_ref()
                    .is_some_and(MemoryStorage::is_borrowed_ephemeral)
        });

        let mut total_referenced_bytes: usize = 0;
        let mut owned_retained_bytes: usize = 65_536;
        let mut has_pinned_external = false;
        let mut band_metas = Vec::with_capacity(bands.len());
        let mut raw_bands = Vec::with_capacity(bands.len());
        let mut validated_bands = Vec::with_capacity(bands.len());

        let mut id_hasher = (!has_borrowed_ephemeral).then(|| {
            let mut h = blake3::Hasher::new();
            h.update(b"skarve-memory-raster-v1\0");
            h
        });
        if let Some(h) = &mut id_hasher {
            h.update(&serde_json::to_vec(&grid)?);
            h.update(&[u8::from(allow_rotated)]);
        }

        for (bi, mut band) in bands.into_iter().enumerate() {
            band.nodata = band
                .nodata
                .map(|value| nodata_as_stored(value, band.scalar_type));
            check_cancel(cancel)?;
            ensure!(
                band.scale.is_finite() && band.offset.is_finite(),
                "nonfinite scale or offset in memory band {bi}"
            );
            ensure!(
                band.unit.as_ref().is_none_or(|u| u.len() <= 1024),
                "memory band {bi} unit exceeds 1024 bytes"
            );
            ensure!(
                band.description.len() <= 4096,
                "memory band {bi} description exceeds 4096 bytes"
            );

            let bw = band.scalar_type.byte_width();
            let packed_sample_row = grid
                .width
                .checked_mul(bw)
                .context("memory band sample row byte overflow")?;
            let packed_sample_total = cells
                .checked_mul(bw)
                .context("memory band sample total byte overflow")?;

            let mut precomputed_sample_digest: Option<blake3::Hash> = None;
            let sample_row_stride_bytes = match &band.samples_le {
                MemoryStorage::Owned(bytes) => {
                    ensure!(
                        bytes.len() == packed_sample_total,
                        "memory band {bi} owned sample length {} does not match {}x{} * {} ({packed_sample_total})",
                        bytes.len(),
                        grid.width,
                        grid.height,
                        bw
                    );
                    packed_sample_row
                }
                MemoryStorage::PinnedExternal {
                    ptr,
                    len,
                    row_stride_bytes,
                    initial_blake3,
                } => {
                    has_pinned_external = true;
                    validate_raw_slice_bounds(*ptr, *len)?;
                    ensure!(
                        *row_stride_bytes >= packed_sample_row,
                        "memory band {bi} row_stride_bytes {row_stride_bytes} < packed row {packed_sample_row}"
                    );
                    let min_len = grid
                        .height
                        .saturating_sub(1)
                        .checked_mul(*row_stride_bytes)
                        .and_then(|n| n.checked_add(packed_sample_row))
                        .context("memory band strided span overflow")?;
                    ensure!(
                        *len >= min_len,
                        "memory band {bi} pinned sample length {len} < required span {min_len}"
                    );
                    if !freshly_hashed {
                        band.samples_le.verify_immutable()?;
                    }
                    if *row_stride_bytes == packed_sample_row && *len == packed_sample_total {
                        precomputed_sample_digest = Some(*initial_blake3);
                    }
                    *row_stride_bytes
                }
                MemoryStorage::BorrowedEphemeral {
                    ptr,
                    len,
                    row_stride_bytes,
                } => {
                    validate_raw_slice_bounds(*ptr, *len)?;
                    ensure!(
                        *row_stride_bytes >= packed_sample_row,
                        "memory band {bi} row_stride_bytes {row_stride_bytes} < packed row {packed_sample_row}"
                    );
                    let min_len = grid
                        .height
                        .saturating_sub(1)
                        .checked_mul(*row_stride_bytes)
                        .and_then(|n| n.checked_add(packed_sample_row))
                        .context("memory band strided span overflow")?;
                    ensure!(
                        *len >= min_len,
                        "memory band {bi} borrowed sample length {len} < required span {min_len}"
                    );
                    *row_stride_bytes
                }
            };

            total_referenced_bytes = total_referenced_bytes
                .checked_add(band.samples_le.len())
                .context("memory source total byte overflow")?;
            ensure!(
                total_referenced_bytes <= MAX_BYTES,
                "memory raster exceeds 2 GiB MAX_BYTES budget"
            );
            owned_retained_bytes =
                owned_retained_bytes.saturating_add(band.samples_le.owned_bytes());

            let mut precomputed_mask_digest: Option<blake3::Hash> = None;
            let mask_row_stride_bytes = if let Some(mask) = &band.mask {
                let stride = match mask {
                    MemoryStorage::Owned(bytes) => {
                        ensure!(
                            bytes.len() == cells,
                            "memory band {bi} owned mask length {} does not match grid cell count {cells}",
                            bytes.len()
                        );
                        grid.width
                    }
                    MemoryStorage::PinnedExternal {
                        ptr,
                        len,
                        row_stride_bytes,
                        initial_blake3,
                    } => {
                        has_pinned_external = true;
                        validate_raw_slice_bounds(*ptr, *len)?;
                        ensure!(
                            *row_stride_bytes >= grid.width,
                            "memory band {bi} mask row_stride_bytes {row_stride_bytes} < grid width {}",
                            grid.width
                        );
                        let min_len = grid
                            .height
                            .saturating_sub(1)
                            .checked_mul(*row_stride_bytes)
                            .and_then(|n| n.checked_add(grid.width))
                            .context("memory band mask strided span overflow")?;
                        ensure!(
                            *len >= min_len,
                            "memory band {bi} pinned mask length {len} < required span {min_len}"
                        );
                        if !freshly_hashed {
                            mask.verify_immutable()?;
                        }
                        if *row_stride_bytes == grid.width && *len == cells {
                            precomputed_mask_digest = Some(*initial_blake3);
                        }
                        *row_stride_bytes
                    }
                    MemoryStorage::BorrowedEphemeral {
                        ptr,
                        len,
                        row_stride_bytes,
                    } => {
                        validate_raw_slice_bounds(*ptr, *len)?;
                        ensure!(
                            *row_stride_bytes >= grid.width,
                            "memory band {bi} mask row_stride_bytes {row_stride_bytes} < grid width {}",
                            grid.width
                        );
                        let min_len = grid
                            .height
                            .saturating_sub(1)
                            .checked_mul(*row_stride_bytes)
                            .and_then(|n| n.checked_add(grid.width))
                            .context("memory band mask strided span overflow")?;
                        ensure!(
                            *len >= min_len,
                            "memory band {bi} borrowed mask length {len} < required span {min_len}"
                        );
                        *row_stride_bytes
                    }
                };
                total_referenced_bytes = total_referenced_bytes
                    .checked_add(mask.len())
                    .context("memory source total byte overflow")?;
                ensure!(
                    total_referenced_bytes <= MAX_BYTES,
                    "memory raster exceeds 2 GiB MAX_BYTES budget"
                );
                owned_retained_bytes = owned_retained_bytes.saturating_add(mask.owned_bytes());
                stride
            } else {
                0
            };

            let zero_copy_tile_capable = sample_row_stride_bytes % bw == 0
                && (band.mask.is_none() || mask_row_stride_bytes == sample_row_stride_bytes / bw);

            if let Some(id_hasher) = &mut id_hasher {
                // Hash logical active pixels + interpretation for deterministic analytical `source_id`.
                id_hasher.update(&[scalar_type_to_c_code(band.scalar_type) as u8]);
                id_hasher.update(&[u8::from(band.nodata.is_some())]);
                id_hasher.update(&band.nodata.unwrap_or(0.0).to_bits().to_le_bytes());
                id_hasher.update(&band.scale.to_bits().to_le_bytes());
                id_hasher.update(&band.offset.to_bits().to_le_bytes());
                id_hasher.update(serde_json::to_string(&band.unit)?.as_bytes());
                let sample_digest = match precomputed_sample_digest {
                    Some(digest) => digest,
                    None => hash_logical_2d_cancellable(
                        band.samples_le.as_slice()?,
                        packed_sample_row,
                        grid.height,
                        sample_row_stride_bytes,
                        cancel,
                    )?,
                };
                id_hasher.update(sample_digest.as_bytes());
                if let Some(mask) = &band.mask {
                    id_hasher.update(&[1u8]);
                    let mask_digest = match precomputed_mask_digest {
                        Some(digest) => digest,
                        None => hash_logical_2d_cancellable(
                            mask.as_slice()?,
                            grid.width,
                            grid.height,
                            mask_row_stride_bytes,
                            cancel,
                        )?,
                    };
                    id_hasher.update(mask_digest.as_bytes());
                } else {
                    id_hasher.update(&[0u8]);
                }
            }

            let mask_flags = if band.mask.is_some() {
                0
            } else if band.nodata.is_some() {
                8
            } else {
                1
            };

            band_metas.push(BandMetadata {
                data_type: scalar_type_gdal_name(band.scalar_type).to_owned(),
                nodata: band.nodata,
                scale: band.scale,
                offset: band.offset,
                unit: band.unit.clone(),
                block_size: (MEMORY_TILE_EDGE, MEMORY_TILE_EDGE),
            });
            raw_bands.push(RawBandMetadata {
                scalar_type: band.scalar_type,
                nodata_f64_bits: band.nodata.map(f64::to_bits),
                scale_f64_bits: band.scale.to_bits(),
                offset_f64_bits: band.offset.to_bits(),
                unit: band.unit.clone(),
                mask_flags,
                original_band_index: bi,
                description: band.description.clone(),
            });
            validated_bands.push(ValidatedBand {
                input: band,
                sample_row_stride_bytes,
                mask_row_stride_bytes,
                zero_copy_tile_capable,
            });
        }

        ensure!(
            owned_retained_bytes <= MAX_BYTES,
            "memory raster retained allocation exceeds 2 GiB MAX_BYTES budget"
        );

        let source_id = match id_hasher {
            Some(h) => format!("memory-blake3:{}", h.finalize().to_hex()),
            None => {
                static BORROWED_COUNT: AtomicU64 = AtomicU64::new(0);
                format!(
                    "memory-borrowed:{}",
                    BORROWED_COUNT.fetch_add(1, Ordering::Relaxed)
                )
            }
        };
        let source_band_count = validated_bands.len();
        let metadata = RasterMetadata {
            grid,
            bands: band_metas,
            source_id,
        };
        let raw_metadata = RawRasterMetadata {
            bands: raw_bands,
            pixel_convention: "Area".to_owned(),
            source_band_count,
            source_overview: None,
        };

        Ok(Self {
            metadata,
            raw_metadata,
            bands: validated_bands,
            allow_rotated,
            owned_retained_bytes,
            total_referenced_bytes,
            has_pinned_external,
            has_borrowed_ephemeral,
            invalidated: AtomicBool::new(false),
            active_scans: AtomicUsize::new(0),
        })
    }

    /// Construct a [`MemoryRasterSource`] from a C ABI [`SkarveMemoryRasterC`] descriptor.
    ///
    /// - `mode == 0` ([`SKARVE_MEMORY_MODE_COPY`]): snapshot-copies active pixels into compact
    ///   Rust-owned `Arc<[u8]>` buffers; subsequent caller buffer mutations cannot affect Skarve.
    /// - `mode == 1` ([`SKARVE_MEMORY_MODE_PINNED`]): zero-copy pinned external view guarded by
    ///   BLAKE3 immutability verification on every query.
    /// - `mode == 2` ([`SKARVE_MEMORY_MODE_BORROWED`]): zero-copy synchronous single-call view
    ///   without full-buffer BLAKE3 hashing (strictly for ephemeral sources closed before
    ///   returning to caller code).
    ///
    /// # Safety
    /// - `desc` must be a valid non-null pointer to an initialized [`SkarveMemoryRasterC`].
    /// - All non-null pointers inside `desc` (`crs`, `bands`, and per-band `data`, `mask`,
    ///   `unit`, `description`) must be valid for reads for the duration of this call, and
    ///   when `mode` is `SKARVE_MEMORY_MODE_PINNED` or `SKARVE_MEMORY_MODE_BORROWED`, `data`
    ///   and `mask` buffers must remain pinned and unmutated until the returned
    ///   [`MemoryRasterSource`] is dropped.
    pub unsafe fn from_c_descriptor(
        desc: *const SkarveMemoryRasterC,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        ensure!(
            !desc.is_null(),
            "SkarveMemoryRasterC descriptor pointer is null"
        );
        let raw = unsafe { &*desc };
        ensure!(
            raw.mode == SKARVE_MEMORY_MODE_COPY
                || raw.mode == SKARVE_MEMORY_MODE_PINNED
                || raw.mode == SKARVE_MEMORY_MODE_BORROWED,
            "unsupported memory raster mode {} (expected 0=copy, 1=pinned, or 2=borrowed)",
            raw.mode
        );
        ensure!(!raw.crs.is_null(), "SkarveMemoryRasterC.crs is null");
        let crs = unsafe { CStr::from_ptr(raw.crs) }
            .to_str()
            .context("SkarveMemoryRasterC.crs is not valid UTF-8")?
            .to_owned();
        let allow_rotated = raw.allow_rotated != 0;
        let grid = Grid {
            width: raw.width,
            height: raw.height,
            transform: raw.transform,
            crs,
        };
        validate_memory_grid(&grid, allow_rotated)?;
        let cells = grid.cells()?;
        ensure!(
            (1..=MAX_BANDS).contains(&raw.band_count) && !raw.bands.is_null(),
            "SkarveMemoryRasterC requires 1..={MAX_BANDS} non-null bands"
        );
        let c_bands = unsafe { std::slice::from_raw_parts(raw.bands, raw.band_count) };

        // Pre-flight total byte budget BEFORE allocating or hashing.
        let mut budget_check: usize = 0;
        for (bi, cb) in c_bands.iter().enumerate() {
            let st = scalar_type_from_c_code(cb.scalar_type)?;
            let bw = st.byte_width();
            let sample_charge = if raw.mode == SKARVE_MEMORY_MODE_COPY {
                cells.checked_mul(bw).context("band sample byte overflow")?
            } else {
                cb.data_len
            };
            budget_check = budget_check
                .checked_add(sample_charge)
                .context("memory raster byte budget overflow")?;
            if !cb.mask.is_null() {
                let mask_charge = if raw.mode == SKARVE_MEMORY_MODE_COPY {
                    cells
                } else {
                    cb.mask_len
                };
                budget_check = budget_check
                    .checked_add(mask_charge)
                    .context("memory raster byte budget overflow")?;
            }
            ensure!(
                budget_check <= MAX_BYTES,
                "memory raster band {bi} exceeds 2 GiB MAX_BYTES budget"
            );
        }

        let mut bands = Vec::with_capacity(c_bands.len());
        for cb in c_bands {
            check_cancel(cancel)?;
            let scalar_type = scalar_type_from_c_code(cb.scalar_type)?;
            let bw = scalar_type.byte_width();
            let packed_row = grid
                .width
                .checked_mul(bw)
                .context("band row byte overflow")?;
            let sample_stride = if cb.row_stride_bytes == 0 {
                packed_row
            } else {
                cb.row_stride_bytes
            };
            let samples_le = match raw.mode {
                SKARVE_MEMORY_MODE_COPY => unsafe {
                    MemoryStorage::copy_strided_2d(
                        cb.data,
                        cb.data_len,
                        grid.width,
                        grid.height,
                        bw,
                        sample_stride,
                        cancel,
                    )?
                },
                SKARVE_MEMORY_MODE_PINNED => unsafe {
                    MemoryStorage::new_pinned_external_cancellable(
                        cb.data,
                        cb.data_len,
                        sample_stride,
                        cancel,
                    )?
                },
                SKARVE_MEMORY_MODE_BORROWED => unsafe {
                    MemoryStorage::new_borrowed_ephemeral(cb.data, cb.data_len, sample_stride)?
                },
                _ => unreachable!("mode validated above"),
            };

            let mask = if cb.mask.is_null() {
                ensure!(
                    cb.mask_len == 0,
                    "null mask pointer must have mask_len == 0"
                );
                None
            } else {
                let mask_stride = if cb.mask_row_stride_bytes == 0 {
                    grid.width
                } else {
                    cb.mask_row_stride_bytes
                };
                Some(match raw.mode {
                    SKARVE_MEMORY_MODE_COPY => unsafe {
                        MemoryStorage::copy_strided_2d(
                            cb.mask,
                            cb.mask_len,
                            grid.width,
                            grid.height,
                            1,
                            mask_stride,
                            cancel,
                        )?
                    },
                    SKARVE_MEMORY_MODE_PINNED => unsafe {
                        MemoryStorage::new_pinned_external_cancellable(
                            cb.mask,
                            cb.mask_len,
                            mask_stride,
                            cancel,
                        )?
                    },
                    SKARVE_MEMORY_MODE_BORROWED => unsafe {
                        MemoryStorage::new_borrowed_ephemeral(cb.mask, cb.mask_len, mask_stride)?
                    },
                    _ => unreachable!("mode validated above"),
                })
            };

            let unit = if cb.unit.is_null() {
                None
            } else {
                Some(
                    unsafe { CStr::from_ptr(cb.unit) }
                        .to_str()
                        .context("band unit is not valid UTF-8")?
                        .to_owned(),
                )
            };
            let description = if cb.description.is_null() {
                String::new()
            } else {
                unsafe { CStr::from_ptr(cb.description) }
                    .to_str()
                    .context("band description is not valid UTF-8")?
                    .to_owned()
            };
            let nodata = (cb.has_nodata != 0).then_some(cb.nodata);

            bands.push(MemoryBandInput {
                scalar_type,
                samples_le,
                mask,
                nodata,
                scale: cb.scale,
                offset: cb.offset,
                unit,
                description,
            });
        }

        Self::new_cancellable_inner(grid, bands, allow_rotated, true, cancel)
    }

    pub fn allow_rotated(&self) -> bool {
        self.allow_rotated
    }

    pub fn is_quarantined(&self) -> bool {
        self.invalidated.load(Ordering::Acquire)
    }

    fn tile_bounds(&self, tile_y: usize, tile_x: usize) -> Result<(usize, usize, usize, usize)> {
        let gw = self.metadata.grid.width;
        let gh = self.metadata.grid.height;
        let x0 = tile_x
            .checked_mul(MEMORY_TILE_EDGE)
            .context("tile_x coordinate overflow")?;
        let y0 = tile_y
            .checked_mul(MEMORY_TILE_EDGE)
            .context("tile_y coordinate overflow")?;
        ensure!(
            x0 < gw && y0 < gh,
            "native tile ({tile_y}, {tile_x}) out of bounds"
        );
        let tw = MEMORY_TILE_EDGE.min(gw - x0);
        let th = MEMORY_TILE_EDGE.min(gh - y0);
        Ok((x0, y0, tw, th))
    }

    fn prepare_band_tile_scratch(
        &self,
        band_idx: usize,
        x0: usize,
        y0: usize,
        tw: usize,
        th: usize,
    ) -> Result<TileScratch> {
        let vb = &self.bands[band_idx];
        if vb.zero_copy_tile_capable {
            return Ok(TileScratch::Borrowed);
        }
        let bw = vb.input.scalar_type.byte_width();
        let row_bytes = tw * bw;
        let src_samples = vb.input.samples_le.as_slice()?;
        let mut samples = vec![0u8; row_bytes * th];
        for r in 0..th {
            let s_off = (y0 + r) * vb.sample_row_stride_bytes + x0 * bw;
            let d_off = r * row_bytes;
            samples[d_off..d_off + row_bytes]
                .copy_from_slice(&src_samples[s_off..s_off + row_bytes]);
        }
        let mask = if let Some(m_store) = &vb.input.mask {
            let src_mask = m_store.as_slice()?;
            let mut packed_mask = vec![0u8; tw * th];
            for r in 0..th {
                let s_off = (y0 + r) * vb.mask_row_stride_bytes + x0;
                let d_off = r * tw;
                packed_mask[d_off..d_off + tw].copy_from_slice(&src_mask[s_off..s_off + tw]);
            }
            Some(packed_mask)
        } else {
            None
        };
        Ok(TileScratch::Copied { samples, mask })
    }

    fn make_tile_view<'a>(
        &'a self,
        band_idx: usize,
        x0: usize,
        y0: usize,
        tw: usize,
        th: usize,
        scratch: &'a TileScratch,
    ) -> Result<TypedBandView<'a>> {
        let vb = &self.bands[band_idx];
        let bw = vb.input.scalar_type.byte_width();
        match scratch {
            TileScratch::Borrowed => {
                let stride_elems = vb.sample_row_stride_bytes / bw;
                let start_elem = y0 * stride_elems + x0;
                let end_elem = (y0 + th - 1) * stride_elems + (x0 + tw);
                let sample_bytes = vb.input.samples_le.as_slice()?;
                let samples_le = &sample_bytes[start_elem * bw..end_elem * bw];
                let mask = match &vb.input.mask {
                    Some(m) => Some(&m.as_slice()?[start_elem..end_elem]),
                    None => None,
                };
                Ok(TypedBandView {
                    samples_le,
                    mask,
                    width: stride_elems,
                    height: th,
                    scalar_type: vb.input.scalar_type,
                    pixel_stride_bytes: bw,
                    band_offset_bytes: 0,
                    nodata: vb.input.nodata,
                    scale: vb.input.scale,
                    offset: vb.input.offset,
                })
            }
            TileScratch::Copied { samples, mask } => Ok(TypedBandView {
                samples_le: samples.as_slice(),
                mask: mask.as_deref(),
                width: tw,
                height: th,
                scalar_type: vb.input.scalar_type,
                pixel_stride_bytes: bw,
                band_offset_bytes: 0,
                nodata: vb.input.nodata,
                scale: vb.input.scale,
                offset: vb.input.offset,
            }),
        }
    }

    fn per_worker_scratch_bound(&self, indices: &[usize], options: &Options) -> usize {
        let mut copy_bytes = 0usize;
        for &bi in indices {
            if let Some(vb) = self.bands.get(bi) {
                if !vb.zero_copy_tile_capable {
                    let per_cell =
                        vb.input.scalar_type.byte_width() + usize::from(vb.input.mask.is_some());
                    copy_bytes =
                        copy_bytes.saturating_add(MEMORY_TILE_EDGE * MEMORY_TILE_EDGE * per_cell);
                }
            }
        }
        let acc_bytes = Acc::retained_bytes(options)
            .unwrap_or(16_384)
            .saturating_add(Acc::transient_bytes(options));
        copy_bytes.saturating_add(acc_bytes).max(4096)
    }

    #[inline]
    fn ensure_not_quarantined(&self) -> Result<()> {
        if self.invalidated.load(Ordering::Acquire) {
            bail!("memory source quarantined after external buffer mutation");
        }
        Ok(())
    }

    #[inline]
    fn verify_if_standalone(&self) -> Result<()> {
        if self.active_scans.load(Ordering::Acquire) > 0 {
            self.ensure_not_quarantined()
        } else {
            self.verify_immutable()
        }
    }
}

#[inline]
fn decode_raw_scalar(bytes: &[u8], scalar_type: RawScalarType) -> f64 {
    match scalar_type {
        RawScalarType::Byte => bytes[0] as f64,
        RawScalarType::Int8 => (bytes[0] as i8) as f64,
        RawScalarType::UInt16 => u16::from_le_bytes([bytes[0], bytes[1]]) as f64,
        RawScalarType::Int16 => i16::from_le_bytes([bytes[0], bytes[1]]) as f64,
        RawScalarType::UInt32 => {
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64
        }
        RawScalarType::Int32 => i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64,
        RawScalarType::Float32 => {
            f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64
        }
        RawScalarType::Float64 => f64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]),
    }
}

#[inline]
fn is_nodata_raw(raw: f64, nodata: f64) -> bool {
    raw == nodata || (raw.is_nan() && nodata.is_nan())
}

impl WindowSource for MemoryRasterSource {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        Some(&self.raw_metadata)
    }

    fn max_read_bands(&self) -> usize {
        64
    }

    fn max_raw_read_bands(&self) -> usize {
        64
    }

    fn verify_before_query(&self) -> Result<()> {
        // Post-query `verify_immutable()` and `verify_after_failure()` always run the
        // authoritative full-buffer BLAKE3 check before returning or propagating errors,
        // avoiding redundant full-buffer hashes before reading.
        self.ensure_not_quarantined()
    }

    fn verify_immutable(&self) -> Result<()> {
        self.ensure_not_quarantined()?;
        if !self.has_pinned_external {
            return Ok(());
        }
        for vb in &self.bands {
            if let Err(err) = vb.input.samples_le.verify_immutable() {
                self.invalidated.store(true, Ordering::Release);
                return Err(err);
            }
            if let Some(mask) = &vb.input.mask {
                if let Err(err) = mask.verify_immutable() {
                    self.invalidated.store(true, Ordering::Release);
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    fn verify_after_failure(&self) -> Result<()> {
        // Preserve the original mutation error if verification already failed.
        if self.is_quarantined() {
            return Ok(());
        }
        self.verify_immutable()
    }

    fn begin_scan(&self) {
        self.active_scans.fetch_add(1, Ordering::AcqRel);
    }

    fn end_scan(&self) {
        self.active_scans.fetch_sub(1, Ordering::AcqRel);
    }

    fn access_layout(&self) -> Value {
        json!({
            "reader": "skarve_memory_source",
            "tiled": true,
            "tile_size": [MEMORY_TILE_EDGE, MEMORY_TILE_EDGE],
            "allow_rotated": self.allow_rotated,
            "pinned_external": self.has_pinned_external,
            "borrowed_ephemeral": self.has_borrowed_ephemeral,
            "zero_copy_bands": self.bands.iter().filter(|b| b.zero_copy_tile_capable).count(),
        })
    }

    fn diagnostics(&self) -> Value {
        json!({
            "kind": if self.has_pinned_external {
                "memory_pinned"
            } else if self.has_borrowed_ephemeral {
                "memory_borrowed"
            } else {
                "memory_owned"
            },
            "reader": "skarve_memory_source",
            "identity_policy": if self.has_pinned_external {
                "blake3_pinned_guard"
            } else if self.has_borrowed_ephemeral {
                "ephemeral_single_call"
            } else {
                "immutable_owned_arc"
            },
            "adapter_retained_capacity_bytes": self.retained_memory_bound(),
            "referenced_payload_bytes": self.total_referenced_bytes,
            "quarantined": self.is_quarantined(),
            "physical_bytes_known": true,
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        self.owned_retained_bytes
    }

    fn read_buffer_bound(&self, width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        ensure!(
            !indices.is_empty()
                && indices.len() <= 64
                && indices.iter().all(|&i| i < self.bands.len()),
            "band index out of range"
        );
        let cells = width.checked_mul(height).context("window size overflow")?;
        cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(9))
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .context("window buffer bound overflow")
    }

    fn raw_read_buffer_bound(
        &self,
        width: usize,
        height: usize,
        indices: &[usize],
    ) -> Result<usize> {
        ensure!(
            !indices.is_empty()
                && indices.len() <= 64
                && indices.iter().all(|&i| i < self.bands.len()),
            "band index out of range"
        );
        let cells = width.checked_mul(height).context("window size overflow")?;
        let mut total = source_window_overhead(indices.len());
        for &bi in indices {
            let per_cell = self.bands[bi].input.scalar_type.byte_width() + 1;
            let band_bytes = cells
                .checked_mul(per_cell)
                .context("raw window buffer overflow")?;
            total = total
                .checked_add(band_bytes)
                .context("raw window buffer bound overflow")?;
        }
        Ok(total)
    }

    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        check_cancel(cancel)?;
        self.ensure_not_quarantined()?;
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|end| end <= self.metadata.grid.width)
                && y.checked_add(height)
                    .is_some_and(|end| end <= self.metadata.grid.height),
            "window lies outside raster"
        );
        ensure!(
            self.raw_read_buffer_bound(width, height, indices)? <= max_bytes,
            "raw window exceeds memory budget"
        );

        let started = Instant::now();
        let cells = width * height;
        let mut out_bands = Vec::with_capacity(indices.len());

        for &bi in indices {
            check_cancel(cancel)?;
            let vb = &self.bands[bi];
            let bw = vb.input.scalar_type.byte_width();
            let row_bytes = width * bw;
            let src_samples = vb.input.samples_le.as_slice()?;
            let mut samples_le = vec![0u8; cells * bw];
            for r in 0..height {
                if r & 255 == 0 {
                    check_cancel(cancel)?;
                }
                let s_off = (y + r) * vb.sample_row_stride_bytes + x * bw;
                let d_off = r * row_bytes;
                samples_le[d_off..d_off + row_bytes]
                    .copy_from_slice(&src_samples[s_off..s_off + row_bytes]);
            }

            let mask = if let Some(m_store) = &vb.input.mask {
                let src_mask = m_store.as_slice()?;
                let mut m = vec![0u8; cells];
                for r in 0..height {
                    if r & 255 == 0 {
                        check_cancel(cancel)?;
                    }
                    let s_off = (y + r) * vb.mask_row_stride_bytes + x;
                    let d_off = r * width;
                    m[d_off..d_off + width].copy_from_slice(&src_mask[s_off..s_off + width]);
                }
                m
            } else if let Some(nd) = vb.input.nodata {
                let mut m = vec![255u8; cells];
                for (cell, chunk) in samples_le.chunks_exact(bw).enumerate() {
                    if cell & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    if is_nodata_raw(decode_raw_scalar(chunk, vb.input.scalar_type), nd) {
                        m[cell] = 0;
                    }
                }
                m
            } else {
                vec![255u8; cells]
            };

            out_bands.push(RawBandWindow { samples_le, mask });
        }

        self.verify_if_standalone()?;
        Ok((
            RawWindow {
                width,
                height,
                bands: out_bands,
            },
            ReadMetrics {
                read_decode_ms: started.elapsed().as_secs_f64() * 1000.0,
                normalization_ms: 0.0,
                raster_io_calls: 0,
                decoder_cache_flushes: 0,
                decoder_cache_reused_chunks: 0,
            },
        ))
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
        check_cancel(cancel)?;
        self.ensure_not_quarantined()?;
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|end| end <= self.metadata.grid.width)
                && y.checked_add(height)
                    .is_some_and(|end| end <= self.metadata.grid.height),
            "window lies outside raster"
        );
        ensure!(
            self.read_buffer_bound(width, height, indices)? <= max_bytes,
            "window exceeds output memory budget"
        );

        let started = Instant::now();
        let cells = width * height;
        let mut out_bands = Vec::with_capacity(indices.len());

        for &bi in indices {
            check_cancel(cancel)?;
            let vb = &self.bands[bi];
            let bw = vb.input.scalar_type.byte_width();
            let src_samples = vb.input.samples_le.as_slice()?;
            let src_mask = match &vb.input.mask {
                Some(m) => Some(m.as_slice()?),
                None => None,
            };
            let nodata = vb.input.nodata;
            let scale = vb.input.scale;
            let offset = vb.input.offset;

            let mut values = vec![0.0f64; cells];
            let mut valid = vec![false; cells];

            for r in 0..height {
                if r & 63 == 0 {
                    check_cancel(cancel)?;
                }
                let s_row_base = (y + r) * vb.sample_row_stride_bytes + x * bw;
                let m_row_base = (y + r) * vb.mask_row_stride_bytes + x;
                let dst_row_base = r * width;
                for c in 0..width {
                    let mask_byte = src_mask.map_or(255u8, |m| m[m_row_base + c]);
                    if mask_byte == 0 {
                        continue;
                    }
                    let s_off = s_row_base + c * bw;
                    let raw =
                        decode_raw_scalar(&src_samples[s_off..s_off + bw], vb.input.scalar_type);
                    let (val, ok) = normalize_raw_sample(raw, mask_byte, nodata, scale, offset);
                    values[dst_row_base + c] = val;
                    valid[dst_row_base + c] = ok;
                }
            }

            out_bands.push(Band {
                values,
                valid,
                unit: vb.input.unit.clone(),
            });
        }

        let mut grid = self.metadata.grid.clone();
        grid.width = width;
        grid.height = height;
        grid.transform[0] += x as f64 * self.metadata.grid.transform[1];
        if self.metadata.grid.transform[2] != 0.0 {
            grid.transform[0] += y as f64 * self.metadata.grid.transform[2];
        }
        if self.metadata.grid.transform[4] != 0.0 {
            grid.transform[3] += x as f64 * self.metadata.grid.transform[4];
        }
        grid.transform[3] += y as f64 * self.metadata.grid.transform[5];

        self.verify_if_standalone()?;
        let norm_ms = started.elapsed().as_secs_f64() * 1000.0;
        Ok((
            Raster {
                grid,
                bands: out_bands,
                source_id: self.metadata.source_id.clone(),
            },
            ReadMetrics {
                read_decode_ms: 0.0,
                normalization_ms: norm_ms,
                raster_io_calls: 0,
                decoder_cache_flushes: 0,
                decoder_cache_reused_chunks: 0,
            },
        ))
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((MEMORY_TILE_EDGE, MEMORY_TILE_EDGE))
    }

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.ensure_not_quarantined()?;
        let grid = &self.metadata.grid;
        let wanted = Wanted {
            window: [0, 0, grid.width, grid.height],
            bands,
        };
        let metrics =
            self.scan_native_tile(tile_y, tile_x, wanted, &[], max_bytes, cancel, visitor)?;
        self.verify_if_standalone()?;
        Ok(metrics)
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let (x, y, w, h) = self.tile_bounds(tile_y, tile_x)?;
        let tile = Wanted {
            window: [x, y, w, h],
            ..wanted
        };
        self.scan_native_window(tile, max_bytes, cancel, &mut hiding(nodata, visitor))
    }

    fn scan_native_window(
        &self,
        wanted: Wanted<'_>,
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let bands = wanted.bands;
        check_cancel(cancel)?;
        ensure!(
            !bands.is_empty() && bands.len() <= 64 && bands.iter().all(|&b| b < self.bands.len()),
            "band index out of range"
        );
        let [x0, y0, tw, th] = wanted.window;
        let grid = &self.metadata.grid;
        ensure!(
            tw > 0
                && th > 0
                && x0.checked_add(tw).is_some_and(|end| end <= grid.width)
                && y0.checked_add(th).is_some_and(|end| end <= grid.height),
            "window lies outside raster"
        );

        if bands.len() == 1 && self.bands[bands[0]].zero_copy_tile_capable {
            let view = self.make_tile_view(bands[0], x0, y0, tw, th, &TileScratch::Borrowed)?;
            visitor(&[view])?;
            return Ok(Some(ReadMetrics::default()));
        }

        let started = Instant::now();
        let mut scratch_bytes = 0usize;
        for &bi in bands {
            if !self.bands[bi].zero_copy_tile_capable {
                let per_cell = self.bands[bi].input.scalar_type.byte_width()
                    + usize::from(self.bands[bi].input.mask.is_some());
                scratch_bytes = tw
                    .checked_mul(th)
                    .and_then(|n| n.checked_mul(per_cell))
                    .and_then(|n| n.checked_add(scratch_bytes))
                    .context("tile scratch size overflow")?;
            }
        }
        ensure!(
            scratch_bytes <= max_bytes,
            "memory tile scratch exceeds memory budget"
        );

        let mut scratches = Vec::with_capacity(bands.len());
        for &bi in bands {
            scratches.push(self.prepare_band_tile_scratch(bi, x0, y0, tw, th)?);
        }
        let mut views = Vec::with_capacity(bands.len());
        for (&bi, sc) in bands.iter().zip(&scratches) {
            views.push(self.make_tile_view(bi, x0, y0, tw, th, sc)?);
        }
        let prep_ms = started.elapsed().as_secs_f64() * 1000.0;
        visitor(&views)?;
        Ok(Some(ReadMetrics {
            read_decode_ms: prep_ms,
            normalization_ms: 0.0,
            raster_io_calls: 0,
            decoder_cache_flushes: 0,
            decoder_cache_reused_chunks: 0,
        }))
    }

    fn reduce_native_tiles(
        &self,
        tasks: &[NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &Options,
        max_bytes: usize,
        _cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<NativeTileReduction>> {
        check_cancel(cancel)?;
        self.ensure_not_quarantined()?;
        ensure!(
            !bands.is_empty()
                && bands.len() <= 64
                && bands.iter().all(|&b| b < self.bands.len())
                && weight_band.is_none_or(|wb| wb < self.bands.len()),
            "band index out of range"
        );

        let waves = crate::streaming::TileWaves::new(tasks, bands.len(), options, max_bytes)?;
        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            self.verify_if_standalone()?;
            return Ok(Some(NativeTileReduction::empty(&recipe, bands.len())));
        }

        let mut check_indices = bands.to_vec();
        if let Some(wb) = weight_band {
            if !check_indices.contains(&wb) {
                check_indices.push(wb);
            }
        }
        let worker_scratch = self.per_worker_scratch_bound(&check_indices, options);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);

        if weight_band.is_none() {
            let reduce = |job: usize| {
                let task_idx = job / bands.len();
                let band_pos = job % bands.len();
                let task = &tasks[task_idx];
                let bi = bands[band_pos];
                let (x0, y0, tw, th) = self.tile_bounds(task.tile_y, task.tile_x)?;
                let t0 = Instant::now();
                let scratch = self.prepare_band_tile_scratch(bi, x0, y0, tw, th)?;
                let resident = match &scratch {
                    TileScratch::Borrowed => 0,
                    TileScratch::Copied { samples, mask } => {
                        samples.len() + mask.as_ref().map_or(0, Vec::len)
                    }
                };
                let view = self.make_tile_view(bi, x0, y0, tw, th, &scratch)?;
                let prep_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let t1 = Instant::now();
                let mut acc = Acc::new(&recipe);
                reduce_typed_tile_into(&mut acc, &view, &task.spans, &task.cells, None, cancel)?;
                let agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                Ok((band_pos, acc, prep_ms, agg_ms, resident))
            };

            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut read_decode_ms = 0.0f64;
            let mut aggregation_ms = 0.0f64;
            let mut decoded_bytes = 0u64;
            let mut max_res = 0usize;
            waves.run(
                bands.len(),
                effective_workers,
                cancel,
                reduce,
                |(band_pos, acc, pms, ams, res)| {
                    accumulators[band_pos].merge_acc(acc)?;
                    read_decode_ms += pms;
                    aggregation_ms += ams;
                    decoded_bytes += res as u64;
                    max_res = max_res.max(res);
                    Ok(())
                },
            )?;
            self.verify_if_standalone()?;
            return Ok(Some(NativeTileReduction {
                accumulators,
                tiles_read: tasks.len(),
                cache_hits: 0,
                cache_misses: tasks.len(),
                decoded_bytes,
                raster_io_calls: 0,
                read_decode_ms,
                aggregation_ms,
                max_tile_resident_bytes: max_res,
            }));
        }

        let wb = weight_band.expect("unweighted handled above");
        let reduce = |task_idx: usize| {
            let task = &tasks[task_idx];
            let (x0, y0, tw, th) = self.tile_bounds(task.tile_y, task.tile_x)?;
            let t0 = Instant::now();
            let w_scratch = self.prepare_band_tile_scratch(wb, x0, y0, tw, th)?;
            let mut resident = match &w_scratch {
                TileScratch::Borrowed => 0,
                TileScratch::Copied { samples, mask } => {
                    samples.len() + mask.as_ref().map_or(0, Vec::len)
                }
            };
            let w_view = self.make_tile_view(wb, x0, y0, tw, th, &w_scratch)?;
            let mut prep_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let mut agg_ms = 0.0f64;
            let mut band_accs: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();

            for (pos, &bi) in bands.iter().enumerate() {
                if bi == wb {
                    let t1 = Instant::now();
                    reduce_typed_tile_into(
                        &mut band_accs[pos],
                        &w_view,
                        &task.spans,
                        &task.cells,
                        Some(&w_view),
                        cancel,
                    )?;
                    agg_ms += t1.elapsed().as_secs_f64() * 1000.0;
                } else {
                    let tb = Instant::now();
                    let b_scratch = self.prepare_band_tile_scratch(bi, x0, y0, tw, th)?;
                    let b_res = match &b_scratch {
                        TileScratch::Borrowed => 0,
                        TileScratch::Copied { samples, mask } => {
                            samples.len() + mask.as_ref().map_or(0, Vec::len)
                        }
                    };
                    resident = resident.max(b_res);
                    let b_view = self.make_tile_view(bi, x0, y0, tw, th, &b_scratch)?;
                    prep_ms += tb.elapsed().as_secs_f64() * 1000.0;
                    let t1 = Instant::now();
                    reduce_typed_tile_into(
                        &mut band_accs[pos],
                        &b_view,
                        &task.spans,
                        &task.cells,
                        Some(&w_view),
                        cancel,
                    )?;
                    agg_ms += t1.elapsed().as_secs_f64() * 1000.0;
                }
            }
            Ok((band_accs, prep_ms, agg_ms, resident))
        };

        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut read_decode_ms = 0.0f64;
        let mut aggregation_ms = 0.0f64;
        let mut decoded_bytes = 0u64;
        let mut max_res = 0usize;
        waves.run(
            1,
            effective_workers,
            cancel,
            reduce,
            |(band_accs, pms, ams, res)| {
                for (dst, src) in accumulators.iter_mut().zip(band_accs) {
                    dst.merge_acc(src)?;
                }
                read_decode_ms += pms;
                aggregation_ms += ams;
                decoded_bytes += res as u64;
                max_res = max_res.max(res);
                Ok(())
            },
        )?;
        self.verify_if_standalone()?;
        Ok(Some(NativeTileReduction {
            accumulators,
            tiles_read: tasks.len(),
            cache_hits: 0,
            cache_misses: tasks.len(),
            decoded_bytes,
            raster_io_calls: 0,
            read_decode_ms,
            aggregation_ms,
            max_tile_resident_bytes: max_res,
        }))
    }

    fn reduce_native_batch_tiles(
        &self,
        tiles: &[NativeBatchTile<'_>],
        bands: &[usize],
        band_offset: usize,
        options: &Options,
        max_bytes: usize,
        threads: usize,
        accumulators: &mut [Vec<Acc>],
        cancel: &AtomicBool,
    ) -> Result<Option<NativeBatchReduction>> {
        check_cancel(cancel)?;
        self.ensure_not_quarantined()?;
        if tiles.is_empty() || bands.is_empty() {
            self.verify_if_standalone()?;
            return Ok(Some(NativeBatchReduction::default()));
        }
        ensure!(
            bands.len() <= 64 && bands.iter().all(|&b| b < self.bands.len()),
            "band index out of range"
        );

        let mut by_phys: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        let mut visits_per_band = 0u64;
        for (ti, tile) in tiles.iter().enumerate() {
            by_phys
                .entry((tile.phys_tile_y, tile.phys_tile_x))
                .or_default()
                .push(ti);
            for sel in &tile.selections {
                for s in sel.spans {
                    visits_per_band += (s.end - s.start) as u64;
                }
                visits_per_band += sel.cells.len() as u64;
            }
        }
        let groups: Vec<((usize, usize), Vec<usize>)> = by_phys.into_iter().collect();

        let worker_scratch = self.per_worker_scratch_bound(bands, options);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);
        let recipe = Recipe::new(options);

        let total_jobs = groups.len() * bands.len();
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;

        // Fixed thread-independent wave decomposition guarantees exact 0.00e+00 bit-for-bit
        // merge parity between `threads = 1` and `threads = N`.
        let mut job_start = 0usize;
        while job_start < total_jobs {
            let wave_len = (total_jobs - job_start).min(BATCH_WAVE_JOBS);
            let partial = parallel::map_indexed(effective_workers, wave_len, cancel, |offset| {
                let job = job_start + offset;
                let gi = job / bands.len();
                let bp = job % bands.len();
                let ((pty, ptx), ref win_indices) = groups[gi];
                let bi = bands[bp];
                let (x0, y0, tw, th) = self.tile_bounds(pty, ptx)?;
                let t0 = Instant::now();
                let scratch = self.prepare_band_tile_scratch(bi, x0, y0, tw, th)?;
                let view = self.make_tile_view(bi, x0, y0, tw, th, &scratch)?;
                let rms = t0.elapsed().as_secs_f64() * 1000.0;

                let sel_cap: usize = win_indices
                    .iter()
                    .map(|&wi| tiles[wi].selections.len())
                    .sum();
                let mut zone_accs: Vec<(usize, Acc)> = Vec::with_capacity(sel_cap);
                let t1 = Instant::now();
                for &wi in win_indices {
                    let w = &tiles[wi];
                    for sel in &w.selections {
                        let mut acc = Acc::new(&recipe);
                        reduce_typed_tile_into_offset(
                            &mut acc, &view, sel.spans, sel.cells, w.local_y, w.local_x, None,
                            cancel,
                        )?;
                        zone_accs.push((sel.zone, acc));
                    }
                }
                let ams = t1.elapsed().as_secs_f64() * 1000.0;
                Ok((bp, zone_accs, rms, ams))
            })?;

            for (bp, zone_accs, rms, ams) in partial {
                for (zone, acc) in zone_accs {
                    accumulators[zone][band_offset + bp].merge_acc(acc)?;
                }
                total_read_ms += rms;
                total_red_ms += ams;
            }
            job_start += wave_len;
        }

        self.verify_if_standalone()?;
        Ok(Some(NativeBatchReduction {
            raster_io_calls: 0,
            read_decode_ms: total_read_ms,
            reduction_ms: total_red_ms,
            raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        coverage::{Cell, Span},
        source::{NativeBatchSelection, validate_window},
    };
    use std::ffi::CString;

    fn sample_grid(width: usize, height: usize) -> Grid {
        Grid {
            width,
            height,
            transform: [10.0, 2.0, 0.0, 500.0, 0.0, -2.0],
            crs: "EPSG:3857".to_owned(),
        }
    }

    #[test]
    fn zero_copy_visit_and_window_reads_match_across_owned_and_pinned() {
        let (w, h) = (300usize, 280usize);
        let cells = w * h;
        let mut raw_f32 = Vec::with_capacity(cells * 4);
        for i in 0..cells {
            let v: f32 = if i % 17 == 0 {
                -9999.0
            } else {
                (i as f32) * 0.25 - 50.0
            };
            raw_f32.extend_from_slice(&v.to_le_bytes());
        }
        let mask_bytes: Vec<u8> = (0..cells)
            .map(|i| if i % 23 == 0 { 0 } else { 255 })
            .collect();

        let owned_band = MemoryBandInput::new(
            RawScalarType::Float32,
            MemoryStorage::copy_from_slice(&raw_f32).unwrap(),
        )
        .with_mask(MemoryStorage::copy_from_slice(&mask_bytes).unwrap())
        .with_nodata(-9999.0)
        .with_scale_offset(0.5, 10.0)
        .with_unit("meters");

        let pinned_samples =
            unsafe { MemoryStorage::new_pinned_external(raw_f32.as_ptr(), raw_f32.len(), w * 4) }
                .unwrap();
        let pinned_mask =
            unsafe { MemoryStorage::new_pinned_external(mask_bytes.as_ptr(), mask_bytes.len(), w) }
                .unwrap();
        let pinned_band = MemoryBandInput::new(RawScalarType::Float32, pinned_samples)
            .with_mask(pinned_mask)
            .with_nodata(-9999.0)
            .with_scale_offset(0.5, 10.0)
            .with_unit("meters");

        let owned_src =
            MemoryRasterSource::new(sample_grid(w, h), vec![owned_band], false).unwrap();
        let pinned_src =
            MemoryRasterSource::new(sample_grid(w, h), vec![pinned_band], false).unwrap();
        assert_eq!(
            owned_src.metadata().source_id,
            pinned_src.metadata().source_id
        );

        let cancel = AtomicBool::new(false);
        // Verify true zero-copy pointer inside `visit_native_tile` on tile (1, 1)!
        let base_addr = raw_f32.as_ptr() as usize;
        let end_addr = base_addr + raw_f32.len();
        pinned_src
            .visit_native_tile(1, 1, &[0], 16 << 20, &cancel, &mut |views| {
                let ptr = views[0].samples_le.as_ptr() as usize;
                assert!(
                    ptr >= base_addr && ptr < end_addr,
                    "expected zero-copy slice directly into caller buffer"
                );
                let (v_owned, ok_owned) = {
                    let mut out = (0.0, false);
                    owned_src
                        .visit_native_tile(1, 1, &[0], 16 << 20, &cancel, &mut |ov| {
                            out = ov[0].sample_normalized(5, 7);
                            Ok(())
                        })
                        .unwrap();
                    out
                };
                assert_eq!(views[0].sample_normalized(5, 7), (v_owned, ok_owned));
                Ok(())
            })
            .unwrap();

        let (r1, _) = owned_src
            .read_selected_window_cancellable(240, 250, 60, 30, &[0], 16 << 20, &cancel)
            .unwrap();
        validate_window(owned_src.metadata(), &r1, [240, 250, 60, 30], &[0]).unwrap();
        let (r2, _) = pinned_src
            .read_selected_window_cancellable(240, 250, 60, 30, &[0], 16 << 20, &cancel)
            .unwrap();
        assert_eq!(r1.bands[0].values, r2.bands[0].values);
        assert_eq!(r1.bands[0].valid, r2.bands[0].valid);
    }

    #[test]
    fn non_multiple_row_stride_falls_back_to_scratch_copy_accurately() {
        let (w, h) = (19usize, 13usize);
        let odd_stride = w * 2 + 3; // Non-multiple of UInt16 byte_width (2)!
        let mut strided = vec![0xAAu8; odd_stride * h];
        let mut packed = Vec::with_capacity(w * h * 2);
        for r in 0..h {
            for c in 0..w {
                let val = ((r * 100 + c) as u16) + 1;
                let le = val.to_le_bytes();
                let off = r * odd_stride + c * 2;
                strided[off..off + 2].copy_from_slice(&le);
                packed.extend_from_slice(&le);
            }
        }

        let src_packed = MemoryRasterSource::new(
            sample_grid(w, h),
            vec![MemoryBandInput::new(
                RawScalarType::UInt16,
                MemoryStorage::copy_from_slice(&packed).unwrap(),
            )],
            false,
        )
        .unwrap();
        let pinned_strided = unsafe {
            MemoryStorage::new_pinned_external(strided.as_ptr(), strided.len(), odd_stride)
        }
        .unwrap();
        let src_strided = MemoryRasterSource::new(
            sample_grid(w, h),
            vec![MemoryBandInput::new(RawScalarType::UInt16, pinned_strided)],
            false,
        )
        .unwrap();

        assert_eq!(
            src_packed.metadata().source_id,
            src_strided.metadata().source_id
        );
        let cancel = AtomicBool::new(false);
        let task = NativeTileTask {
            tile_y: 0,
            tile_x: 0,
            x: 0,
            y: 0,
            width: w,
            height: h,
            spans: vec![Span {
                row: 3,
                start: 2,
                end: 17,
            }],
            cells: vec![Cell {
                row: 11,
                col: 18,
                fraction: 0.5,
            }],
        };
        let opts = Options::default();
        let red_a = src_packed
            .reduce_native_tiles(&[task], &[0], None, &opts, 16 << 20, 0, 1, &cancel)
            .unwrap()
            .unwrap();
        let task_b = NativeTileTask {
            tile_y: 0,
            tile_x: 0,
            x: 0,
            y: 0,
            width: w,
            height: h,
            spans: vec![Span {
                row: 3,
                start: 2,
                end: 17,
            }],
            cells: vec![Cell {
                row: 11,
                col: 18,
                fraction: 0.5,
            }],
        };
        let red_b = src_strided
            .reduce_native_tiles(&[task_b], &[0], None, &opts, 16 << 20, 0, 2, &cancel)
            .unwrap()
            .unwrap();
        let res_a = red_a
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 15.5, 15.5, 16, None, &opts)
            .unwrap();
        let res_b = red_b
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 15.5, 15.5, 16, None, &opts)
            .unwrap();
        assert_eq!(
            res_a.fractional_sum.to_bits(),
            res_b.fractional_sum.to_bits()
        );
        assert_eq!(res_a.min, res_b.min);
        assert_eq!(res_a.max, res_b.max);
    }

    #[test]
    fn a_failed_query_also_quarantines_changed_pinned_memory() {
        let mut buffer = vec![10u8; 64 * 64];
        let storage =
            unsafe { MemoryStorage::new_pinned_external(buffer.as_ptr(), buffer.len(), 64) }
                .unwrap();
        let source = MemoryRasterSource::new(
            sample_grid(64, 64),
            vec![MemoryBandInput::new(RawScalarType::Byte, storage)],
            false,
        )
        .unwrap();
        let reader = crate::batch::BorrowedSource(&source);
        let fail = || anyhow::bail!("unexpected tile count");
        let error = crate::source::check_on_failure::<()>(&reader, fail).unwrap_err();
        assert_eq!(error.to_string(), "unexpected tile count");
        assert!(!source.is_quarantined());
        // Change a byte between reads on this thread. The reducer fails
        // before the ordinary success-path check can run.
        let error = crate::source::check_on_failure::<()>(&reader, || {
            reader.verify_before_query()?;
            buffer[1024] = 11;
            fail()
        })
        .unwrap_err();
        assert!(
            error.to_string().contains("changed since registration"),
            "{error:#}"
        );
        buffer[1024] = 10;
        assert!(source.is_quarantined());
        assert!(source.verify_immutable().is_err());
    }

    #[test]
    fn a_failed_stack_query_checks_the_pinned_buffers_it_read() {
        let cancel = AtomicBool::new(false);
        let mut buffer = vec![10u8; 64 * 64];
        let storage =
            unsafe { MemoryStorage::new_pinned_external(buffer.as_ptr(), buffer.len(), 64) }
                .unwrap();
        let source = MemoryRasterSource::new(
            sample_grid(64, 64),
            vec![MemoryBandInput::new(RawScalarType::Byte, storage)],
            false,
        )
        .unwrap();
        let stack = crate::stack_source::StackSource::new(vec![Box::new(source)]).unwrap();
        let error = crate::source::check_on_failure::<()>(&stack, || {
            stack.verify_before_query()?;
            stack.visit_native_tile(0, 0, &[0], 16 << 20, &cancel, &mut |_| Ok(()))?;
            // Simulate a change between reads, without concurrent writes.
            buffer[1024] = 11;
            anyhow::bail!("unexpected tile count")
        })
        .unwrap_err();
        assert!(
            format!("{error:#}").contains("changed since registration"),
            "{error:#}"
        );
        buffer[1024] = 10;
        assert!(stack.verify_immutable().is_err());
    }

    #[test]
    fn mid_session_mutation_fails_closed_and_quarantines_source() {
        let mut buffer = vec![10u8; 64 * 64];
        let storage =
            unsafe { MemoryStorage::new_pinned_external(buffer.as_ptr(), buffer.len(), 64) }
                .unwrap();
        let src = MemoryRasterSource::new(
            sample_grid(64, 64),
            vec![MemoryBandInput::new(RawScalarType::Byte, storage)],
            false,
        )
        .unwrap();
        src.verify_immutable().unwrap();

        // Simulate caller mutating buffer mid-session and even restoring it afterward.
        let orig = buffer[1024];
        buffer[1024] = orig.wrapping_add(1);
        assert!(src.verify_immutable().is_err());
        assert!(src.is_quarantined());

        // Even after restoring original bytes, quarantined source must stay fail-closed.
        buffer[1024] = orig;
        assert!(src.verify_immutable().is_err());
        let cancel = AtomicBool::new(false);
        assert!(
            src.read_selected_window_cancellable(0, 0, 8, 8, &[0], 1 << 20, &cancel)
                .is_err()
        );
    }

    #[test]
    fn multi_core_1_vs_8_threads_exact_bit_parity_single_and_batch() {
        let (w, h) = (540usize, 530usize);
        let cells = w * h;
        let mut b0 = Vec::with_capacity(cells * 8);
        let mut b1 = Vec::with_capacity(cells * 8);
        for i in 0..cells {
            let v0 = match i % 4 {
                0 => 1e12 + (i as f64) * 0.125,
                1 => -1e12 + (i as f64) * 0.375,
                2 => (i % 97) as f64 * 0.015625,
                _ => -42.5,
            };
            let v1 = ((i % 53) as f64) + 0.5;
            b0.extend_from_slice(&v0.to_le_bytes());
            b1.extend_from_slice(&v1.to_le_bytes());
        }
        let src = MemoryRasterSource::new(
            sample_grid(w, h),
            vec![
                MemoryBandInput::new(
                    RawScalarType::Float64,
                    MemoryStorage::copy_from_slice(&b0).unwrap(),
                ),
                MemoryBandInput::new(
                    RawScalarType::Float64,
                    MemoryStorage::copy_from_slice(&b1).unwrap(),
                ),
            ],
            false,
        )
        .unwrap();

        let make_tasks = || {
            let mut tasks = Vec::new();
            for ty in 0..3 {
                for tx in 0..3 {
                    let x = tx * 256;
                    let y = ty * 256;
                    let tw = 256.min(w - x);
                    let th = 256.min(h - y);
                    tasks.push(NativeTileTask {
                        tile_y: ty,
                        tile_x: tx,
                        x,
                        y,
                        width: tw,
                        height: th,
                        spans: vec![
                            Span {
                                row: 0,
                                start: 0,
                                end: tw,
                            },
                            Span {
                                row: th / 2,
                                start: 1,
                                end: tw.saturating_sub(1).max(1),
                            },
                        ],
                        cells: vec![Cell {
                            row: th - 1,
                            col: tw - 1,
                            fraction: 0.375,
                        }],
                    });
                }
            }
            tasks
        };

        let opts = Options {
            statistics: Some(vec![
                "sum".into(),
                "mean".into(),
                "min".into(),
                "max".into(),
                "variance".into(),
                "stddev".into(),
                "median".into(),
            ]),
            ..Options::default()
        };
        let cancel = AtomicBool::new(false);
        let r1 = src
            .reduce_native_tiles(&make_tasks(), &[0, 1], None, &opts, 64 << 20, 0, 1, &cancel)
            .unwrap()
            .unwrap();
        let r8 = src
            .reduce_native_tiles(&make_tasks(), &[0, 1], None, &opts, 64 << 20, 0, 8, &cancel)
            .unwrap()
            .unwrap();

        for (bi, (a1, a8)) in r1.accumulators.into_iter().zip(r8.accumulators).enumerate() {
            let f1 = a1.finish(bi, 1000.0, 1000.0, 1000, None, &opts).unwrap();
            let f8 = a8.finish(bi, 1000.0, 1000.0, 1000, None, &opts).unwrap();
            assert_eq!(f1.fractional_sum.to_bits(), f8.fractional_sum.to_bits());
            assert_eq!(
                f1.coverage_weighted_mean.map(f64::to_bits),
                f8.coverage_weighted_mean.map(f64::to_bits)
            );
            assert_eq!(
                f1.extensions.variance.flatten().map(f64::to_bits),
                f8.extensions.variance.flatten().map(f64::to_bits)
            );
            assert_eq!(
                f1.extensions.median.flatten().map(f64::to_bits),
                f8.extensions.median.flatten().map(f64::to_bits)
            );
        }

        // Also verify batch reduction 0.00e+00 parity across 1 vs 8 threads!
        let spans_a = [Span {
            row: 2,
            start: 0,
            end: 20,
        }];
        let cells_a = [Cell {
            row: 4,
            col: 5,
            fraction: 0.625,
        }];
        let mut batch_tiles: Vec<NativeBatchTile<'_>> = Vec::with_capacity(4);
        for ty in 0..2 {
            for tx in 0..2 {
                batch_tiles.push(NativeBatchTile {
                    phys_tile_y: ty,
                    phys_tile_x: tx,
                    local_y: 0,
                    local_x: 0,
                    width: 64,
                    height: 64,
                    selections: vec![
                        NativeBatchSelection {
                            zone: 0,
                            spans: &spans_a,
                            cells: &cells_a,
                        },
                        NativeBatchSelection {
                            zone: 1,
                            spans: &spans_a,
                            cells: &[],
                        },
                    ],
                });
            }
        }

        let recipe = Recipe::new(&opts);
        let mut accs_1: Vec<Vec<Acc>> = (0..2)
            .map(|_| (0..2).map(|_| Acc::new(&recipe)).collect())
            .collect();
        let mut accs_8: Vec<Vec<Acc>> = (0..2)
            .map(|_| (0..2).map(|_| Acc::new(&recipe)).collect())
            .collect();

        src.reduce_native_batch_tiles(
            &batch_tiles,
            &[0, 1],
            0,
            &opts,
            64 << 20,
            1,
            &mut accs_1,
            &cancel,
        )
        .unwrap()
        .unwrap();
        src.reduce_native_batch_tiles(
            &batch_tiles,
            &[0, 1],
            0,
            &opts,
            64 << 20,
            8,
            &mut accs_8,
            &cancel,
        )
        .unwrap()
        .unwrap();

        for (z1, z8) in accs_1.into_iter().zip(accs_8) {
            for (bi, (a1, a8)) in z1.into_iter().zip(z8).enumerate() {
                let f1 = a1.finish(bi, 100.0, 100.0, 100, None, &opts).unwrap();
                let f8 = a8.finish(bi, 100.0, 100.0, 100, None, &opts).unwrap();
                assert_eq!(f1.fractional_sum.to_bits(), f8.fractional_sum.to_bits());
                assert_eq!(
                    f1.extensions.variance.flatten().map(f64::to_bits),
                    f8.extensions.variance.flatten().map(f64::to_bits)
                );
            }
        }
    }

    #[test]
    fn rotated_grid_admission_and_c_descriptor_modes() {
        let rotated = Grid {
            width: 8,
            height: 8,
            transform: [0.0, 1.0, 0.25, 10.0, 0.25, -1.0],
            crs: "EPSG:32631".into(),
        };
        let mut data = vec![5u8; 64];
        let band = MemoryBandInput::new(
            RawScalarType::Byte,
            MemoryStorage::copy_from_slice(&data).unwrap(),
        );
        assert!(MemoryRasterSource::new(rotated.clone(), vec![band.clone()], false).is_err());
        let ok_rot = MemoryRasterSource::new(rotated.clone(), vec![band], true).unwrap();
        assert!(ok_rot.allow_rotated());

        let singular = Grid {
            width: 8,
            height: 8,
            transform: [0.0, 2.0, 4.0, 10.0, 1.0, 2.0], // det = 4 - 4 = 0
            crs: "EPSG:32631".into(),
        };
        assert!(
            MemoryRasterSource::new(
                singular,
                vec![MemoryBandInput::new(
                    RawScalarType::Byte,
                    MemoryStorage::copy_from_slice(&data).unwrap(),
                )],
                true,
            )
            .is_err()
        );

        let crs_c = CString::new("EPSG:32631").unwrap();
        let unit_c = CString::new("kg").unwrap();
        let c_band = SkarveMemoryBandC {
            data: data.as_ptr(),
            data_len: data.len(),
            row_stride_bytes: 0,
            mask: std::ptr::null(),
            mask_len: 0,
            mask_row_stride_bytes: 0,
            scalar_type: SKARVE_SCALAR_BYTE,
            has_nodata: 1,
            nodata: 255.0,
            scale: 1.0,
            offset: 0.0,
            unit: unit_c.as_ptr(),
            description: std::ptr::null(),
        };
        let desc_copy = SkarveMemoryRasterC {
            width: 8,
            height: 8,
            transform: rotated.transform,
            crs: crs_c.as_ptr(),
            bands: &c_band,
            band_count: 1,
            mode: SKARVE_MEMORY_MODE_COPY,
            allow_rotated: 1,
        };
        let cancel = AtomicBool::new(false);
        let copied_src =
            unsafe { MemoryRasterSource::from_c_descriptor(&desc_copy, &cancel) }.unwrap();

        let mut desc_pinned = desc_copy;
        desc_pinned.mode = SKARVE_MEMORY_MODE_PINNED;
        let pinned_src =
            unsafe { MemoryRasterSource::from_c_descriptor(&desc_pinned, &cancel) }.unwrap();

        // Mutating `data` leaves `copied_src` valid, while `pinned_src` fails closed!
        data[0] = 99;
        copied_src.verify_immutable().unwrap();
        assert!(pinned_src.verify_immutable().is_err());
    }

    #[test]
    fn parallel_blake3_hashing_matches_owned_packed_and_strided_over_4mib() {
        // 1024 x 1200 Float32 = 4.9152 MiB (> 4 MiB parallel stripe threshold).
        let (w, h) = (1024usize, 1200usize);
        let row_bytes = w * 4;
        let mut packed = vec![0u8; row_bytes * h];
        for (i, chunk) in packed.chunks_exact_mut(4).enumerate() {
            let v = ((i as u32).wrapping_mul(2654435761) >> 8) as f32 * 0.01;
            chunk.copy_from_slice(&v.to_le_bytes());
        }

        // Build a strided copy with 16 bytes of non-zero padding at the end of every row.
        let pad = 16usize;
        let strided_stride = row_bytes + pad;
        let mut strided = vec![0x5Au8; strided_stride * h];
        for r in 0..h {
            strided[r * strided_stride..r * strided_stride + row_bytes]
                .copy_from_slice(&packed[r * row_bytes..(r + 1) * row_bytes]);
        }

        let grid = sample_grid(w, h);
        let cancel = AtomicBool::new(false);

        let owned = MemoryRasterSource::new_cancellable(
            grid.clone(),
            vec![MemoryBandInput::new(
                RawScalarType::Float32,
                MemoryStorage::copy_from_slice(&packed).unwrap(),
            )],
            false,
            &cancel,
        )
        .unwrap();

        let crs_c = CString::new(grid.crs.as_str()).unwrap();
        let band_packed = SkarveMemoryBandC {
            data: packed.as_ptr(),
            data_len: packed.len(),
            row_stride_bytes: 0,
            mask: std::ptr::null(),
            mask_len: 0,
            mask_row_stride_bytes: 0,
            scalar_type: SKARVE_SCALAR_FLOAT32,
            has_nodata: 0,
            nodata: 0.0,
            scale: 1.0,
            offset: 0.0,
            unit: std::ptr::null(),
            description: std::ptr::null(),
        };
        let desc_packed = SkarveMemoryRasterC {
            width: w,
            height: h,
            transform: grid.transform,
            crs: crs_c.as_ptr(),
            bands: &band_packed,
            band_count: 1,
            mode: SKARVE_MEMORY_MODE_PINNED,
            allow_rotated: 0,
        };
        let pinned_packed =
            unsafe { MemoryRasterSource::from_c_descriptor(&desc_packed, &cancel) }.unwrap();

        let band_strided = SkarveMemoryBandC {
            data: strided.as_ptr(),
            data_len: strided.len(),
            row_stride_bytes: strided_stride,
            ..band_packed
        };
        let desc_strided = SkarveMemoryRasterC {
            bands: &band_strided,
            ..desc_packed
        };
        let pinned_strided =
            unsafe { MemoryRasterSource::from_c_descriptor(&desc_strided, &cancel) }.unwrap();

        assert_eq!(
            owned.metadata().source_id,
            pinned_packed.metadata().source_id
        );
        assert_eq!(
            owned.metadata().source_id,
            pinned_strided.metadata().source_id
        );
        pinned_packed.verify_immutable().unwrap();
        pinned_strided.verify_immutable().unwrap();

        // Mutating a byte deep inside a later stripe (> 3 MiB in) must fail verify_immutable!
        packed[3 * 1024 * 1024 + 17] ^= 0x01;
        assert!(pinned_packed.verify_immutable().is_err());

        // Mutating a logical pixel deep inside the strided buffer must fail verify_immutable!
        strided[900 * strided_stride + 12] ^= 0x01;
        assert!(pinned_strided.verify_immutable().is_err());
    }

    #[test]
    fn borrowed_ephemeral_matches_owned_bit_exact_and_validates_bounds() {
        let (w, h) = (300usize, 280usize);
        let row_bytes = w * 4;
        let stride = row_bytes + 16; // strided row multiple of 4
        let mut strided = vec![0u8; stride * h];
        let mut packed = Vec::with_capacity(w * h * 4);
        for r in 0..h {
            for c in 0..w {
                let v = ((r * 31 + c * 7) as f32) * 0.125 - 10.0;
                let le = v.to_le_bytes();
                let off = r * stride + c * 4;
                strided[off..off + 4].copy_from_slice(&le);
                packed.extend_from_slice(&le);
            }
        }
        let grid = sample_grid(w, h);
        let cancel = AtomicBool::new(false);
        let owned = MemoryRasterSource::new(
            grid.clone(),
            vec![
                MemoryBandInput::new(
                    RawScalarType::Float32,
                    MemoryStorage::copy_from_slice(&packed).unwrap(),
                )
                .with_scale_offset(2.0, -5.0),
            ],
            false,
        )
        .unwrap();

        let crs_c = CString::new(grid.crs.as_str()).unwrap();
        let band_c = SkarveMemoryBandC {
            data: strided.as_ptr(),
            data_len: strided.len(),
            row_stride_bytes: stride,
            mask: std::ptr::null(),
            mask_len: 0,
            mask_row_stride_bytes: 0,
            scalar_type: SKARVE_SCALAR_FLOAT32,
            has_nodata: 0,
            nodata: 0.0,
            scale: 2.0,
            offset: -5.0,
            unit: std::ptr::null(),
            description: std::ptr::null(),
        };
        let desc = SkarveMemoryRasterC {
            width: w,
            height: h,
            transform: grid.transform,
            crs: crs_c.as_ptr(),
            bands: &band_c,
            band_count: 1,
            mode: SKARVE_MEMORY_MODE_BORROWED,
            allow_rotated: 1,
        };
        let borrowed = unsafe { MemoryRasterSource::from_c_descriptor(&desc, &cancel) }.unwrap();
        assert!(
            borrowed
                .metadata()
                .source_id
                .starts_with("memory-borrowed:")
        );
        assert_eq!(borrowed.diagnostics()["kind"], "memory_borrowed");

        let task = NativeTileTask {
            tile_y: 1,
            tile_x: 1,
            x: 256,
            y: 256,
            width: w - 256,
            height: h - 256,
            spans: vec![Span {
                row: 4,
                start: 1,
                end: 30,
            }],
            cells: vec![Cell {
                row: 10,
                col: 12,
                fraction: 0.375,
            }],
        };
        let opts = Options::default();
        let r_owned = owned
            .reduce_native_tiles(
                std::slice::from_ref(&task),
                &[0],
                None,
                &opts,
                16 << 20,
                0,
                1,
                &cancel,
            )
            .unwrap()
            .unwrap();
        let r_borrowed = borrowed
            .reduce_native_tiles(&[task], &[0], None, &opts, 16 << 20, 0, 2, &cancel)
            .unwrap()
            .unwrap();
        let a = r_owned
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 29.375, 29.375, 30, None, &opts)
            .unwrap();
        let b = r_borrowed
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 29.375, 29.375, 30, None, &opts)
            .unwrap();
        assert_eq!(a.fractional_sum.to_bits(), b.fractional_sum.to_bits());
        assert_eq!(a.min, b.min);
        assert_eq!(a.max, b.max);

        // Short buffer length must fail closed even in borrowed mode.
        let bad_band = SkarveMemoryBandC {
            data_len: stride * (h - 1),
            ..band_c
        };
        let bad_desc = SkarveMemoryRasterC {
            bands: &bad_band,
            ..desc
        };
        assert!(unsafe { MemoryRasterSource::from_c_descriptor(&bad_desc, &cancel) }.is_err());
    }

    #[test]
    fn pinned_mutation_still_fails_closed_under_streaming_measure() {
        let (w, h) = (64usize, 64usize);
        let mut buf: Vec<u8> = (0..w * h)
            .flat_map(|i| ((i as f32) * 0.5).to_le_bytes())
            .collect();
        let storage =
            unsafe { MemoryStorage::new_pinned_external(buf.as_ptr(), buf.len(), w * 4) }.unwrap();
        let src = MemoryRasterSource::new(
            sample_grid(w, h),
            vec![MemoryBandInput::new(RawScalarType::Float32, storage)],
            false,
        )
        .unwrap();
        let geom = serde_json::json!({
            "type": "Polygon",
            "coordinates": [[[14.0, 480.0], [26.0, 480.0], [26.0, 492.0], [14.0, 492.0], [14.0, 480.0]]]
        });
        let cancel = AtomicBool::new(false);
        let mut cache = crate::tile_cache::TileCache::default();
        // Clean query succeeds.
        crate::streaming::measure_cached_source(
            &src,
            &geom,
            "EPSG:3857",
            &Options::default(),
            &cancel,
            &mut cache,
            0.0,
        )
        .unwrap();
        assert!(!src.is_quarantined());

        // Mutate an untouched pixel far outside the query polygon!
        let last = buf.len() - 4;
        buf[last] ^= 0x01;
        let err = crate::streaming::measure_cached_source(
            &src,
            &geom,
            "EPSG:3857",
            &Options::default(),
            &cancel,
            &mut cache,
            0.0,
        )
        .unwrap_err();
        assert!(
            format!("{err:#}").contains("changed since registration"),
            "{err:#}"
        );
        assert!(src.is_quarantined());
        // Restoring the byte keeps the source quarantined on subsequent calls.
        buf[last] ^= 0x01;
        let err2 = crate::streaming::measure_cached_source(
            &src,
            &geom,
            "EPSG:3857",
            &Options::default(),
            &cancel,
            &mut cache,
            0.0,
        )
        .unwrap_err();
        assert!(format!("{err2:#}").contains("quarantined"), "{err2:#}");
    }
}
