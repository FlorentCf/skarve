//! Reusable GeoParquet 2.0 / 1.x vector I/O, spatial pruning, coalesced HTTP
//! range transport, fast 2D WKB geometry parsing, and GeoParquet 2.0 writer.
//!
//! Shared internally by both raster-vector [`crate::geoparquet::cleave_geoparquet`]
//! and standalone vector extraction [`crate::vector_query::query_geoparquet`].
//! Feature-gated behind `--features geoparquet`.

use crate::{
    arrow_abi::{ArrowArray, ArrowSchema},
    model::check_cancel,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use arrow_array::{
    Array, ArrayRef, BinaryArray, BinaryViewArray, Int8Array, Int16Array, Int32Array, Int64Array,
    LargeBinaryArray, LargeStringArray, RecordBatch, StringArray, StringViewArray, StructArray,
    UInt8Array, UInt16Array, UInt32Array, UInt64Array,
    ffi::{FFI_ArrowArray, FFI_ArrowSchema},
};
use arrow_schema::{DataType, Field, SchemaRef};
use bytes::Bytes;
use parquet::{
    arrow::{
        ArrowWriter,
        arrow_reader::{ArrowReaderMetadata, ArrowReaderOptions, RowSelection, RowSelector},
    },
    basic::{Compression, LogicalType, ZstdLevel},
    file::{
        metadata::{
            ColumnChunkMask, KeyValue, PageIndexPolicy, ParquetMetaData, ParquetMetaDataReader,
        },
        page_index::column_index::ColumnIndexMetaData,
        properties::WriterProperties,
        reader::{ChunkReader, Length},
        statistics::Statistics,
    },
};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    fs::File,
    io::{self, Read},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::UNIX_EPOCH,
};

pub const MAX_REMOTE_PARQUET_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_REMOTE_PARQUET_REQUESTS: u64 = 4096;
pub const DEFAULT_COALESCE_GAP_BYTES: u64 = 64 * 1024;
pub const DEFAULT_MAX_COALESCED_BYTES: u64 = 4 * 1024 * 1024;
const STREAM_FALLBACK_CHUNK_BYTES: usize = 64 * 1024;
const METADATA_CACHE_CAPACITY: usize = 16;

// Compile-time verification that arrow-rs C Data Interface structs have
// identical size and alignment to Skarve's C ABI ArrowArray/ArrowSchema.
const _: () = {
    assert!(std::mem::size_of::<FFI_ArrowArray>() == std::mem::size_of::<ArrowArray>());
    assert!(std::mem::align_of::<FFI_ArrowArray>() == std::mem::align_of::<ArrowArray>());
    assert!(std::mem::size_of::<FFI_ArrowSchema>() == std::mem::size_of::<ArrowSchema>());
    assert!(std::mem::align_of::<FFI_ArrowSchema>() == std::mem::align_of::<ArrowSchema>());
};

// ============================================================================
// Core Spatial & Metadata Types
// ============================================================================

/// Summary metadata returned by [`inspect_geoparquet`].
#[derive(Clone, Debug, Serialize)]
pub struct GeoParquetInfo {
    pub num_rows: i64,
    pub num_row_groups: usize,
    pub geoparquet_version: Option<String>,
    pub primary_column: String,
    pub geometry_columns: Vec<GeometryColumnInfo>,
    pub columns: Vec<String>,
    pub has_native_geospatial_stats: bool,
    pub has_bbox_covering: bool,
    pub has_page_index: bool,
}

/// Metadata for a single discovered geometry column.
#[derive(Clone, Debug, Serialize)]
pub struct GeometryColumnInfo {
    pub name: String,
    pub native_logical_type: Option<String>,
    pub edges: String,
    pub crs: Option<String>,
    pub is_crs84: bool,
    pub has_projjson: bool,
    pub encoding: String,
    pub row_groups_with_bbox: usize,
}

/// Granular remote I/O accounting separating HEAD/metadata discovery from data
/// reads and tracking coalesced range merging and metadata cache reuse.
#[derive(Clone, Debug, Default, Serialize)]
pub struct RemoteIoTelemetry {
    pub head_requests: u64,
    pub metadata_requests: u64,
    pub metadata_bytes: u64,
    pub data_requests: u64,
    pub data_bytes: u64,
    pub coalesced_ranges: u64,
    pub raw_column_chunks: u64,
    pub metadata_cache_hits: u64,
}

impl RemoteIoTelemetry {
    pub fn total_requests(&self) -> u64 {
        self.head_requests + self.metadata_requests + self.data_requests
    }

    pub fn total_bytes(&self) -> u64 {
        self.metadata_bytes + self.data_bytes
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedCrs {
    pub code: String,
    pub projjson: Option<Value>,
    pub is_crs84: bool,
}

#[derive(Clone, Debug)]
pub(crate) enum CrsResolution {
    Known(ResolvedCrs),
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bbox2D {
    pub xmin: f64,
    pub ymin: f64,
    pub xmax: f64,
    pub ymax: f64,
}

impl Bbox2D {
    pub fn is_valid(&self) -> bool {
        self.xmin.is_finite()
            && self.ymin.is_finite()
            && self.xmax.is_finite()
            && self.ymax.is_finite()
            && self.xmin <= self.xmax
            && self.ymin <= self.ymax
    }

    pub fn intersects(&self, other: &Self) -> bool {
        self.xmin <= other.xmax
            && self.xmax >= other.xmin
            && self.ymin <= other.ymax
            && self.ymax >= other.ymin
    }

    pub fn centroid(&self) -> (f64, f64) {
        (0.5 * (self.xmin + self.xmax), 0.5 * (self.ymin + self.ymax))
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            xmin: self.xmin.min(other.xmin),
            ymin: self.ymin.min(other.ymin),
            xmax: self.xmax.max(other.xmax),
            ymax: self.ymax.max(other.ymax),
        }
    }

    pub fn include_xy(&mut self, x: f64, y: f64) {
        self.xmin = self.xmin.min(x);
        self.ymin = self.ymin.min(y);
        self.xmax = self.xmax.max(x);
        self.ymax = self.ymax.max(y);
    }

    pub fn from_xy(x: f64, y: f64) -> Self {
        Self {
            xmin: x,
            ymin: y,
            xmax: x,
            ymax: y,
        }
    }

    pub fn to_geo_rect(self) -> geo::Rect<f64> {
        geo::Rect::new(
            geo::coord! { x: self.xmin, y: self.ymin },
            geo::coord! { x: self.xmax, y: self.ymax },
        )
    }
}

#[derive(Clone, Debug)]
pub(crate) struct DiscoveredGeomColumn {
    pub name: String,
    pub root_index: usize,
    pub leaf_index: usize,
    pub native_type: Option<String>, // "GEOMETRY" | "GEOGRAPHY"
    pub edges: String,
    pub crs: CrsResolution,
    pub encoding: String,
    pub covering_bbox_leaves: Option<[usize; 4]>, // [xmin, ymin, xmax, ymax]
    pub row_group_bboxes: Vec<Option<Bbox2D>>,
    pub has_native_geo_stats: bool,
}

#[derive(Clone)]
pub(crate) struct CachedGeoParquetMeta {
    pub arrow_meta: ArrowReaderMetadata,
    pub gp_version: Option<String>,
    pub primary_from_meta: Option<String>,
    pub discovered: Vec<DiscoveredGeomColumn>,
    pub file_len: u64,
    pub validator: Option<String>, // strong ETag (remote) or mtime_ns (local)
}

/// Bounded session-level cache of parsed Parquet footers and discovered
/// GeoParquet schemas. Entries are reused only when file length and strong
/// identity validator (local mtime or remote strong ETag) match.
#[derive(Default)]
pub struct GeoParquetMetadataCache {
    entries: HashMap<String, Arc<CachedGeoParquetMeta>>,
    order: Vec<String>,
}

impl GeoParquetMetadataCache {
    pub(crate) fn get(
        &self,
        location: &str,
        file_len: u64,
        validator: Option<&str>,
    ) -> Option<Arc<CachedGeoParquetMeta>> {
        let val = validator?;
        let entry = self.entries.get(location)?;
        if entry.file_len == file_len && entry.validator.as_deref() == Some(val) {
            Some(Arc::clone(entry))
        } else {
            None
        }
    }

    pub(crate) fn insert(&mut self, location: String, meta: Arc<CachedGeoParquetMeta>) {
        if meta.validator.is_none() {
            return;
        }
        if !self.entries.contains_key(&location) {
            while self.order.len() >= METADATA_CACHE_CAPACITY {
                let oldest = self.order.remove(0);
                self.entries.remove(&oldest);
            }
            self.order.push(location.clone());
        }
        self.entries.insert(location, meta);
    }
}

// ============================================================================
// Coalesced, Version-Consistent ChunkReader (Local + Remote HTTP Range)
// ============================================================================

#[derive(Clone)]
pub(crate) enum GeoParquetReaderSource {
    Local {
        file: Arc<File>,
        len: u64,
        mtime_validator: Option<String>,
    },
    Http(CoalescedHttpChunkReader),
}

impl GeoParquetReaderSource {
    pub fn open(location: &str) -> Result<Self> {
        if location.starts_with("http://") || location.starts_with("https://") {
            Ok(Self::Http(CoalescedHttpChunkReader::open(location)?))
        } else {
            let file = File::open(location)
                .with_context(|| format!("failed to open GeoParquet file: {location}"))?;
            let md = file.metadata()?;
            let len = md.len();
            let mtime_validator = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| format!("{}:{}", d.as_secs(), d.subsec_nanos()));
            Ok(Self::Local {
                file: Arc::new(file),
                len,
                mtime_validator,
            })
        }
    }

    pub fn validator(&self) -> Option<&str> {
        match self {
            Self::Local {
                mtime_validator, ..
            } => mtime_validator.as_deref(),
            Self::Http(h) => h.strong_etag.as_deref(),
        }
    }

    pub fn clear_prefetched(&self) {
        if let Self::Http(h) = self {
            h.clear_prefetched();
        }
    }

    /// Plan and prefetch coalesced byte ranges for remote sources. No-op for local files.
    pub fn prefetch_ranges(
        &self,
        ranges: &[(u64, u64)],
        coalesce_gap_bytes: u64,
        max_merged_bytes: u64,
        is_metadata: bool,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if let Self::Http(h) = self {
            h.prefetch_ranges(
                ranges,
                coalesce_gap_bytes,
                max_merged_bytes,
                is_metadata,
                cancel,
            )?;
        }
        Ok(())
    }

    pub fn telemetry(&self) -> RemoteIoTelemetry {
        match self {
            Self::Local { .. } => RemoteIoTelemetry::default(),
            Self::Http(h) => h.telemetry(),
        }
    }

    pub fn record_metadata_cache_hit(&self) {
        if let Self::Http(h) = self {
            h.metadata_cache_hits.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl Length for GeoParquetReaderSource {
    fn len(&self) -> u64 {
        match self {
            Self::Local { len, .. } => *len,
            Self::Http(h) => h.len(),
        }
    }
}

/// Bounded streaming `std::io::Read` adapter for `ChunkReader::get_read`.
///
/// Unlike eagerly reading `start..EOF`, this streams directly from local `read_at`
/// or from already-prefetched coalesced HTTP ranges, falling back to bounded
/// 64 KiB HTTP range windows only if unprefetched bytes are accessed.
pub(crate) struct RangeStreamReader {
    source: GeoParquetReaderSource,
    pos: u64,
    buf: Bytes,
    buf_offset: usize,
}

impl Read for RangeStreamReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        let total_len = self.source.len();
        if self.pos >= total_len {
            return Ok(0);
        }
        if self.buf_offset < self.buf.len() {
            let avail = &self.buf[self.buf_offset..];
            let n = avail.len().min(out.len());
            out[..n].copy_from_slice(&avail[..n]);
            self.buf_offset += n;
            self.pos += n as u64;
            return Ok(n);
        }
        match &self.source {
            GeoParquetReaderSource::Local { file, len, .. } => {
                let remaining = (*len - self.pos) as usize;
                let want = out.len().min(remaining);
                read_exact_at(file.as_ref(), self.pos, &mut out[..want])?;
                self.pos += want as u64;
                Ok(want)
            }
            GeoParquetReaderSource::Http(h) => {
                // First check if pos lies inside an already-prefetched segment or tail cache.
                if let Some(slice) = h.lookup_cached_from(self.pos) {
                    let n = slice.len().min(out.len());
                    out[..n].copy_from_slice(&slice[..n]);
                    if slice.len() > n {
                        self.buf = slice;
                        self.buf_offset = n;
                    }
                    self.pos += n as u64;
                    return Ok(n);
                }
                // Bounded fallback read (never fetches start..EOF).
                let remaining = (total_len - self.pos) as usize;
                let fetch_len = remaining.min(out.len().max(STREAM_FALLBACK_CHUNK_BYTES));
                let fetched = h
                    .get_bytes_inner(self.pos, fetch_len, false)
                    .map_err(|e| io::Error::other(e.to_string()))?;
                if fetched.is_empty() {
                    return Ok(0);
                }
                let n = fetched.len().min(out.len());
                out[..n].copy_from_slice(&fetched[..n]);
                if fetched.len() > n {
                    self.buf = fetched;
                    self.buf_offset = n;
                }
                self.pos += n as u64;
                Ok(n)
            }
        }
    }
}

impl ChunkReader for GeoParquetReaderSource {
    type T = RangeStreamReader;

    fn get_read(&self, start: u64) -> parquet::errors::Result<Self::T> {
        if start > self.len() {
            return Err(parquet::errors::ParquetError::EOF(format!(
                "read start out of bounds: start={start} len={}",
                self.len()
            )));
        }
        Ok(RangeStreamReader {
            source: self.clone(),
            pos: start,
            buf: Bytes::new(),
            buf_offset: 0,
        })
    }

    fn get_bytes(&self, start: u64, length: usize) -> parquet::errors::Result<Bytes> {
        match self {
            Self::Local { file, len, .. } => {
                if start.saturating_add(length as u64) > *len {
                    return Err(parquet::errors::ParquetError::EOF(format!(
                        "read out of bounds: start={start} length={length} file_len={len}"
                    )));
                }
                if length == 0 {
                    return Ok(Bytes::new());
                }
                let mut buf = vec![0u8; length];
                read_exact_at(file.as_ref(), start, &mut buf)
                    .map_err(|e| parquet::errors::ParquetError::External(Box::new(e)))?;
                Ok(Bytes::from(buf))
            }
            Self::Http(h) => h.get_bytes(start, length),
        }
    }
}

#[cfg(unix)]
fn read_exact_at(file: &File, mut offset: u64, mut buf: &mut [u8]) -> io::Result<()> {
    use std::os::unix::fs::FileExt;
    while !buf.is_empty() {
        let n = file.read_at(buf, offset)?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "unexpected EOF while reading Parquet file",
            ));
        }
        offset += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

#[cfg(windows)]
fn read_exact_at(file: &File, mut offset: u64, mut buf: &mut [u8]) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        let n = file.seek_read(buf, offset)?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "unexpected EOF while reading Parquet file",
            ));
        }
        offset += n as u64;
        buf = &mut buf[n..];
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn read_exact_at(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
    use std::io::{Seek, SeekFrom};
    let mut cloned = file.try_clone()?;
    cloned.seek(SeekFrom::Start(offset))?;
    cloned.read_exact(buf)
}

#[derive(Clone)]
pub(crate) struct CoalescedHttpChunkReader {
    url: String,
    client: reqwest::blocking::Client,
    len: u64,
    /// Strong ETag captured on HEAD (weak `W/...` ETags are ignored for If-Match).
    strong_etag: Option<String>,
    head_requests: Arc<AtomicU64>,
    metadata_requests: Arc<AtomicU64>,
    metadata_bytes: Arc<AtomicU64>,
    data_requests: Arc<AtomicU64>,
    data_bytes: Arc<AtomicU64>,
    coalesced_ranges: Arc<AtomicU64>,
    raw_column_chunks: Arc<AtomicU64>,
    metadata_cache_hits: Arc<AtomicU64>,
    tail_cache: Arc<Mutex<Option<(u64, Bytes)>>>,
    /// Sorted non-overlapping prefetched byte spans `(start, data)`.
    prefetched: Arc<Mutex<Vec<(u64, Bytes)>>>,
}

impl CoalescedHttpChunkReader {
    fn open(url: &str) -> Result<Self> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
            .context("failed to build HTTP client for remote GeoParquet")?;
        let resp = client
            .head(url)
            .send()
            .with_context(|| format!("HTTP HEAD failed for remote GeoParquet: {url}"))?;
        ensure!(
            resp.status().is_success(),
            "HTTP HEAD returned status {} for {url}",
            resp.status()
        );
        let len = resp
            .headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(|| anyhow!("remote GeoParquet server did not return Content-Length"))?;
        let strong_etag = resp
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with("W/") && !s.starts_with("w/"))
            .map(str::to_owned);
        Ok(Self {
            url: url.to_owned(),
            client,
            len,
            strong_etag,
            head_requests: Arc::new(AtomicU64::new(1)),
            metadata_requests: Arc::new(AtomicU64::new(0)),
            metadata_bytes: Arc::new(AtomicU64::new(0)),
            data_requests: Arc::new(AtomicU64::new(0)),
            data_bytes: Arc::new(AtomicU64::new(0)),
            coalesced_ranges: Arc::new(AtomicU64::new(0)),
            raw_column_chunks: Arc::new(AtomicU64::new(0)),
            metadata_cache_hits: Arc::new(AtomicU64::new(0)),
            tail_cache: Arc::new(Mutex::new(None)),
            prefetched: Arc::new(Mutex::new(Vec::new())),
        })
    }

    fn telemetry(&self) -> RemoteIoTelemetry {
        RemoteIoTelemetry {
            head_requests: self.head_requests.load(Ordering::Relaxed),
            metadata_requests: self.metadata_requests.load(Ordering::Relaxed),
            metadata_bytes: self.metadata_bytes.load(Ordering::Relaxed),
            data_requests: self.data_requests.load(Ordering::Relaxed),
            data_bytes: self.data_bytes.load(Ordering::Relaxed),
            coalesced_ranges: self.coalesced_ranges.load(Ordering::Relaxed),
            raw_column_chunks: self.raw_column_chunks.load(Ordering::Relaxed),
            metadata_cache_hits: self.metadata_cache_hits.load(Ordering::Relaxed),
        }
    }

    fn total_requests(&self) -> u64 {
        self.head_requests.load(Ordering::Relaxed)
            + self.metadata_requests.load(Ordering::Relaxed)
            + self.data_requests.load(Ordering::Relaxed)
    }

    fn total_bytes(&self) -> u64 {
        self.metadata_bytes.load(Ordering::Relaxed) + self.data_bytes.load(Ordering::Relaxed)
    }

    fn clear_prefetched(&self) {
        if let Ok(mut guard) = self.prefetched.lock() {
            guard.clear();
        }
    }

    fn lookup_cached_exact(&self, start: u64, length: usize) -> Option<Bytes> {
        let end = start.checked_add(length as u64)?;
        if let Ok(guard) = self.prefetched.lock() {
            let idx = guard.partition_point(|(s, _)| *s <= start);
            if idx > 0 {
                let (seg_start, ref data) = guard[idx - 1];
                if end <= seg_start + data.len() as u64 {
                    let off = (start - seg_start) as usize;
                    return Some(data.slice(off..off + length));
                }
            }
        }
        if let Ok(guard) = self.tail_cache.lock()
            && let Some((cache_start, ref data)) = *guard
            && start >= cache_start
            && end <= cache_start + data.len() as u64
        {
            let off = (start - cache_start) as usize;
            return Some(data.slice(off..off + length));
        }
        None
    }

    fn lookup_cached_from(&self, start: u64) -> Option<Bytes> {
        if let Ok(guard) = self.prefetched.lock() {
            let idx = guard.partition_point(|(s, _)| *s <= start);
            if idx > 0 {
                let (seg_start, ref data) = guard[idx - 1];
                let seg_end = seg_start + data.len() as u64;
                if start < seg_end {
                    let off = (start - seg_start) as usize;
                    return Some(data.slice(off..));
                }
            }
        }
        if let Ok(guard) = self.tail_cache.lock()
            && let Some((cache_start, ref data)) = *guard
        {
            let cache_end = cache_start + data.len() as u64;
            if start >= cache_start && start < cache_end {
                let off = (start - cache_start) as usize;
                return Some(data.slice(off..));
            }
        }
        None
    }

    fn fetch_http_range(
        &self,
        fetch_start: u64,
        fetch_end: u64,
        is_metadata: bool,
    ) -> parquet::errors::Result<Bytes> {
        let fetch_len = fetch_end.saturating_sub(fetch_start);
        if self.total_requests() >= MAX_REMOTE_PARQUET_REQUESTS {
            return Err(parquet::errors::ParquetError::General(
                "remote GeoParquet request budget exceeded".into(),
            ));
        }
        if self.total_bytes().saturating_add(fetch_len) > MAX_REMOTE_PARQUET_BYTES {
            return Err(parquet::errors::ParquetError::General(
                "remote GeoParquet byte download budget exceeded".into(),
            ));
        }
        if is_metadata {
            self.metadata_requests.fetch_add(1, Ordering::Relaxed);
            self.metadata_bytes.fetch_add(fetch_len, Ordering::Relaxed);
        } else {
            self.data_requests.fetch_add(1, Ordering::Relaxed);
            self.data_bytes.fetch_add(fetch_len, Ordering::Relaxed);
        }
        let range_hdr = format!("bytes={}-{}", fetch_start, fetch_end - 1);
        let mut req = self
            .client
            .get(&self.url)
            .header(reqwest::header::RANGE, range_hdr);
        if let Some(etag) = &self.strong_etag {
            req = req.header(reqwest::header::IF_MATCH, etag);
        }
        let resp = req
            .send()
            .map_err(|e| parquet::errors::ParquetError::External(Box::new(e)))?;
        if resp.status() == reqwest::StatusCode::PRECONDITION_FAILED {
            return Err(parquet::errors::ParquetError::General(format!(
                "remote GeoParquet version changed during read (HTTP 412 If-Match failed for {})",
                self.url
            )));
        }
        if !(resp.status().is_success() || resp.status() == reqwest::StatusCode::PARTIAL_CONTENT) {
            return Err(parquet::errors::ParquetError::General(format!(
                "remote GeoParquet range GET failed with status {}",
                resp.status()
            )));
        }
        // Fail closed if server reports a different total size in Content-Range.
        if let Some(cr) = resp
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            && let Some((_, total_str)) = cr.rsplit_once('/')
            && let Ok(total) = total_str.trim().parse::<u64>()
            && total != self.len
        {
            return Err(parquet::errors::ParquetError::General(format!(
                "remote GeoParquet file size changed mid-read: expected {}, observed {}",
                self.len, total
            )));
        }
        // Fail closed if response ETag conflicts with the strong ETag observed on HEAD.
        if let Some(expected_etag) = &self.strong_etag
            && let Some(got_etag) = resp
                .headers()
                .get(reqwest::header::ETAG)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
            && !got_etag.is_empty()
            && got_etag != expected_etag
        {
            return Err(parquet::errors::ParquetError::General(format!(
                "remote GeoParquet ETag changed mid-read: expected {expected_etag}, observed {got_etag}"
            )));
        }
        let body = resp
            .bytes()
            .map_err(|e| parquet::errors::ParquetError::External(Box::new(e)))?;
        if (body.len() as u64) < fetch_len {
            return Err(parquet::errors::ParquetError::EOF(
                "remote GeoParquet server returned fewer bytes than requested".into(),
            ));
        }
        Ok(body.slice(0..fetch_len as usize))
    }

    fn prefetch_ranges(
        &self,
        ranges: &[(u64, u64)],
        coalesce_gap_bytes: u64,
        max_merged_bytes: u64,
        is_metadata: bool,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if ranges.is_empty() {
            return Ok(());
        }
        let mut pending: Vec<(u64, u64)> = Vec::with_capacity(ranges.len());
        for &(s, e) in ranges {
            if e <= s || s >= self.len {
                continue;
            }
            let ce = e.min(self.len);
            if self.lookup_cached_exact(s, (ce - s) as usize).is_some() {
                continue;
            }
            pending.push((s, ce));
        }
        if pending.is_empty() {
            return Ok(());
        }
        if !is_metadata {
            self.raw_column_chunks
                .fetch_add(pending.len() as u64, Ordering::Relaxed);
        }
        let merged = merge_byte_ranges(&pending, coalesce_gap_bytes, max_merged_bytes);
        let mut fetched_segments: Vec<(u64, Bytes)> = Vec::with_capacity(merged.len());
        for (start, end) in merged {
            check_cancel(cancel)?;
            let data = self
                .fetch_http_range(start, end, is_metadata)
                .map_err(|e| anyhow!("{e}"))?;
            if !is_metadata {
                self.coalesced_ranges.fetch_add(1, Ordering::Relaxed);
            }
            fetched_segments.push((start, data));
        }
        if let Ok(mut guard) = self.prefetched.lock() {
            guard.extend(fetched_segments);
            guard.sort_by_key(|(s, _)| *s);
        }
        Ok(())
    }

    fn get_bytes_inner(
        &self,
        start: u64,
        length: usize,
        is_metadata_hint: bool,
    ) -> parquet::errors::Result<Bytes> {
        if length == 0 {
            return Ok(Bytes::new());
        }
        let end = start.checked_add(length as u64).ok_or_else(|| {
            parquet::errors::ParquetError::General("HTTP range offset overflow".into())
        })?;
        if end > self.len {
            return Err(parquet::errors::ParquetError::EOF(format!(
                "remote range out of bounds: {start}..{end} > {}",
                self.len
            )));
        }
        if let Some(hit) = self.lookup_cached_exact(start, length) {
            return Ok(hit);
        }
        // Prefetch up to 64 KiB tail on the initial 8-byte Parquet footer suffix read
        // so the subsequent Thrift footer read needs zero extra HTTP round-trips.
        let (fetch_start, fetch_end, cache_tail, is_meta) = if end == self.len && length <= 64 {
            let tail_len = self.len.min(65536);
            (self.len - tail_len, self.len, true, true)
        } else {
            (start, end, false, is_metadata_hint)
        };
        let body = self.fetch_http_range(fetch_start, fetch_end, is_meta)?;
        if cache_tail && let Ok(mut guard) = self.tail_cache.lock() {
            *guard = Some((fetch_start, body.clone()));
        }
        let slice_start = (start - fetch_start) as usize;
        if slice_start + length > body.len() {
            return Err(parquet::errors::ParquetError::EOF(
                "remote GeoParquet server returned fewer bytes than requested".into(),
            ));
        }
        Ok(body.slice(slice_start..slice_start + length))
    }
}

impl Length for CoalescedHttpChunkReader {
    fn len(&self) -> u64 {
        self.len
    }
}

impl ChunkReader for CoalescedHttpChunkReader {
    type T = RangeStreamReader;

    fn get_read(&self, start: u64) -> parquet::errors::Result<Self::T> {
        GeoParquetReaderSource::Http(self.clone()).get_read(start)
    }

    fn get_bytes(&self, start: u64, length: usize) -> parquet::errors::Result<Bytes> {
        self.get_bytes_inner(start, length, false)
    }
}

/// Adaptive byte-range coalescing: sorts `(start, end)` spans and merges
/// adjacent ranges when their gap is `<= coalesce_gap_bytes` and the combined
/// window does not exceed `max_merged_bytes`.
pub(crate) fn merge_byte_ranges(
    ranges: &[(u64, u64)],
    coalesce_gap_bytes: u64,
    max_merged_bytes: u64,
) -> Vec<(u64, u64)> {
    if ranges.is_empty() {
        return Vec::new();
    }
    let mut sorted = ranges.to_vec();
    sorted.sort_unstable();
    let max_span = max_merged_bytes.max(64 * 1024);
    let mut out: Vec<(u64, u64)> = Vec::with_capacity(sorted.len());
    let mut cur = sorted[0];
    let mut cur_useful = cur.1.saturating_sub(cur.0);
    let mut cur_waste = 0u64;
    for &(s, e) in &sorted[1..] {
        if e <= cur.1 {
            continue;
        }
        let gap = s.saturating_sub(cur.1);
        let added_useful = e.saturating_sub(cur.1.max(s));
        let new_end = cur.1.max(e);
        let new_useful = cur_useful.saturating_add(added_useful);
        let new_waste = cur_waste.saturating_add(gap);
        // Adaptive coalescing: always merge adjacent/overlapping spans, merge tiny
        // inter-column gaps (<= 4 KiB within coalesce_gap_bytes), and only bridge
        // larger gaps up to coalesce_gap_bytes when total skipped bytes stay <= 50%
        // of useful payload so pruned geometry chunks are never accidentally fetched.
        let within_gap =
            gap == 0 || (gap <= coalesce_gap_bytes && (gap <= 4096 || new_waste <= new_useful / 2));
        if within_gap && new_end.saturating_sub(cur.0) <= max_span {
            cur.1 = new_end;
            cur_useful = new_useful;
            cur_waste = new_waste;
        } else {
            out.push(cur);
            cur = (s, e);
            cur_useful = e.saturating_sub(s);
            cur_waste = 0;
        }
    }
    out.push(cur);
    out
}

// ============================================================================
// GeoParquet 2.0 & 1.x Metadata, CRS, Edge Semantics & Spatial Stats Discovery
// ============================================================================

pub(crate) fn ogc_crs84_projjson() -> Value {
    json!({
        "$schema": "https://proj.org/schemas/v0.5/projjson.schema.json",
        "type": "GeographicCRS",
        "name": "WGS 84 longitude-latitude",
        "datum": {
            "type": "GeodeticReferenceFrame",
            "name": "World Geodetic System 1984",
            "ellipsoid": {
                "name": "WGS 84",
                "semi_major_axis": 6378137.0,
                "inverse_flattening": 298.257223563
            }
        },
        "coordinate_system": {
            "subtype": "ellipsoidal",
            "axis": [
                {"name": "Geodetic longitude", "abbreviation": "Lon", "direction": "east", "unit": "degree"},
                {"name": "Geodetic latitude", "abbreviation": "Lat", "direction": "north", "unit": "degree"}
            ]
        },
        "id": {"authority": "OGC", "code": "CRS84"}
    })
}

pub(crate) fn normalize_crs_code(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("OGC:CRS84")
        || trimmed.eq_ignore_ascii_case("EPSG:4326")
        || trimmed.eq_ignore_ascii_case("CRS:84")
    {
        return ("EPSG:4326".to_owned(), true);
    }
    (trimmed.to_owned(), false)
}

fn resolve_projjson_value(v: &Value) -> Result<CrsResolution> {
    if v.is_null() {
        return Ok(CrsResolution::Unknown);
    }
    let obj = v
        .as_object()
        .ok_or_else(|| anyhow!("GeoParquet CRS metadata must be a PROJJSON object or null"))?;
    if let Some(id) = obj.get("id").and_then(Value::as_object)
        && let Some(auth) = id.get("authority").and_then(Value::as_str)
    {
        let code_str = if let Some(s) = id.get("code").and_then(Value::as_str) {
            Some(s.to_owned())
        } else {
            id.get("code")
                .and_then(Value::as_i64)
                .map(|n| n.to_string())
        };
        if let Some(code_val) = code_str {
            let full = format!("{auth}:{code_val}");
            let (norm, is_crs84) = normalize_crs_code(&full);
            return Ok(CrsResolution::Known(ResolvedCrs {
                code: norm,
                projjson: Some(v.clone()),
                is_crs84,
            }));
        }
    }
    Ok(CrsResolution::Known(ResolvedCrs {
        code: v.to_string(),
        projjson: Some(v.clone()),
        is_crs84: false,
    }))
}

fn resolve_parquet_crs_string(
    raw: Option<&str>,
    kv: &HashMap<String, String>,
) -> Result<CrsResolution> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(CrsResolution::Known(ResolvedCrs {
            code: "EPSG:4326".to_owned(),
            projjson: None,
            is_crs84: true,
        }));
    };
    if s.eq_ignore_ascii_case("srid:0") {
        return Ok(CrsResolution::Unknown);
    }
    if let Some(rest) = s.strip_prefix("srid:").or_else(|| s.strip_prefix("SRID:")) {
        let num: i64 = rest
            .trim()
            .parse()
            .with_context(|| format!("invalid Parquet srid CRS value: {s}"))?;
        if num == 0 {
            return Ok(CrsResolution::Unknown);
        }
        let (norm, is_crs84) = normalize_crs_code(&format!("EPSG:{num}"));
        return Ok(CrsResolution::Known(ResolvedCrs {
            code: norm,
            projjson: None,
            is_crs84,
        }));
    }
    if let Some(key) = s.strip_prefix("projjson:") {
        let json_str = kv.get(key).ok_or_else(|| {
            anyhow!("Parquet CRS references missing key-value metadata entry '{key}'")
        })?;
        let val: Value = serde_json::from_str(json_str)
            .with_context(|| format!("invalid PROJJSON in Parquet metadata key '{key}'"))?;
        return resolve_projjson_value(&val);
    }
    if s.starts_with('{') {
        let val: Value = serde_json::from_str(s)
            .with_context(|| "invalid inline PROJJSON in Parquet GEOMETRY crs property")?;
        return resolve_projjson_value(&val);
    }
    let (norm, is_crs84) = normalize_crs_code(s);
    Ok(CrsResolution::Known(ResolvedCrs {
        code: norm,
        projjson: None,
        is_crs84,
    }))
}

pub(crate) fn find_leaf_index_by_path(
    metadata: &ParquetMetaData,
    path: &[String],
) -> Option<usize> {
    let schema_descr = metadata.file_metadata().schema_descr();
    for (idx, col) in schema_descr.columns().iter().enumerate() {
        if col.path().parts() == path {
            return Some(idx);
        }
    }
    None
}

/// Collect all Parquet leaf column indices belonging to the given root column indices.
pub(crate) fn leaf_indices_for_roots(
    metadata: &ParquetMetaData,
    roots: &BTreeSet<usize>,
) -> Vec<usize> {
    let file_meta = metadata.file_metadata();
    let root_names: BTreeSet<&str> = file_meta
        .schema()
        .get_fields()
        .iter()
        .enumerate()
        .filter(|(idx, _)| roots.contains(idx))
        .map(|(_, f)| f.name())
        .collect();
    let mut leaves = Vec::new();
    for (leaf_idx, col) in file_meta.schema_descr().columns().iter().enumerate() {
        if let Some(first) = col.path().parts().first()
            && root_names.contains(first.as_str())
        {
            leaves.push(leaf_idx);
        }
    }
    leaves
}

fn extract_covering_bbox_leaves(
    metadata: &ParquetMetaData,
    col_meta: &Value,
) -> Option<[usize; 4]> {
    let bbox = col_meta.get("covering")?.get("bbox")?.as_object()?;
    let mut out = [0usize; 4];
    for (i, key) in ["xmin", "ymin", "xmax", "ymax"].iter().enumerate() {
        let parts: Vec<String> = bbox
            .get(*key)?
            .as_array()?
            .iter()
            .map(|v| v.as_str().map(str::to_owned))
            .collect::<Option<Vec<_>>>()?;
        out[i] = find_leaf_index_by_path(metadata, &parts)?;
    }
    Some(out)
}

fn read_stat_min(stats: &Statistics) -> Option<f64> {
    match stats {
        Statistics::Double(s) => s.min_opt().copied(),
        Statistics::Float(s) => s.min_opt().map(|&v| v as f64),
        _ => None,
    }
}

fn read_stat_max(stats: &Statistics) -> Option<f64> {
    match stats {
        Statistics::Double(s) => s.max_opt().copied(),
        Statistics::Float(s) => s.max_opt().map(|&v| v as f64),
        _ => None,
    }
}

fn extract_row_group_bboxes(
    metadata: &ParquetMetaData,
    geom_leaf_idx: usize,
    covering_leaves: Option<[usize; 4]>,
) -> (Vec<Option<Bbox2D>>, bool) {
    let mut bboxes = Vec::with_capacity(metadata.num_row_groups());
    let mut has_native_geo_stats = false;
    for rg in metadata.row_groups() {
        let mut found = None;
        if let Some(geo_stats) = rg.column(geom_leaf_idx).geo_statistics()
            && let Some(bb) = geo_stats.bounding_box()
        {
            has_native_geo_stats = true;
            let cand = Bbox2D {
                xmin: bb.get_xmin(),
                ymin: bb.get_ymin(),
                xmax: bb.get_xmax(),
                ymax: bb.get_ymax(),
            };
            if cand.is_valid() {
                found = Some(cand);
            }
        }
        if found.is_none()
            && let Some([xi, yi, xa, ya]) = covering_leaves
            && let (Some(s_xmin), Some(s_ymin), Some(s_xmax), Some(s_ymax)) = (
                rg.column(xi).statistics(),
                rg.column(yi).statistics(),
                rg.column(xa).statistics(),
                rg.column(ya).statistics(),
            )
            && let (Some(xmin), Some(ymin), Some(xmax), Some(ymax)) = (
                read_stat_min(s_xmin),
                read_stat_min(s_ymin),
                read_stat_max(s_xmax),
                read_stat_max(s_ymax),
            )
        {
            let cand = Bbox2D {
                xmin,
                ymin,
                xmax,
                ymax,
            };
            if cand.is_valid() {
                found = Some(cand);
            }
        }
        bboxes.push(found);
    }
    (bboxes, has_native_geo_stats)
}

pub(crate) fn discover_geoparquet_columns(
    metadata: &ParquetMetaData,
) -> Result<(Option<String>, Option<String>, Vec<DiscoveredGeomColumn>)> {
    let file_meta = metadata.file_metadata();
    let mut kv_map: HashMap<String, String> = HashMap::new();
    if let Some(kvs) = file_meta.key_value_metadata() {
        for kv in kvs {
            if let Some(v) = &kv.value {
                kv_map.insert(kv.key.clone(), v.clone());
            }
        }
    }
    let geo_meta: Option<Value> = kv_map
        .get("geo")
        .map(|s| serde_json::from_str(s).context("invalid JSON in Parquet 'geo' metadata"))
        .transpose()?;
    let geoparquet_version = geo_meta
        .as_ref()
        .and_then(|v| v.get("version"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let primary_from_meta = geo_meta
        .as_ref()
        .and_then(|v| v.get("primary_column"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let geo_columns_obj = geo_meta
        .as_ref()
        .and_then(|v| v.get("columns"))
        .and_then(Value::as_object);

    let root_schema = file_meta.schema();
    let root_fields = root_schema.get_fields();
    let mut discovered = Vec::new();

    for (root_idx, field) in root_fields.iter().enumerate() {
        let name = field.name().to_owned();
        let logical = field.get_basic_info().logical_type_ref();
        let native_kind = match logical {
            Some(LogicalType::Geometry(_)) => Some("GEOMETRY".to_owned()),
            Some(LogicalType::Geography(_)) => Some("GEOGRAPHY".to_owned()),
            _ => None,
        };
        let meta_entry = geo_columns_obj.and_then(|m| m.get(&name));
        if native_kind.is_none() && meta_entry.is_none() {
            continue;
        }
        let Some(leaf_idx) = find_leaf_index_by_path(metadata, std::slice::from_ref(&name)) else {
            continue;
        };

        let encoding = meta_entry
            .and_then(|m| m.get("encoding"))
            .and_then(Value::as_str)
            .unwrap_or("WKB")
            .to_owned();

        let edges = match logical {
            Some(LogicalType::Geography(g)) => g
                .algorithm
                .map(|a| format!("{a:?}").to_lowercase())
                .unwrap_or_else(|| "spherical".to_owned()),
            _ => meta_entry
                .and_then(|m| m.get("edges"))
                .and_then(Value::as_str)
                .unwrap_or("planar")
                .to_owned(),
        };

        let native_crs = match logical {
            Some(LogicalType::Geometry(g)) => {
                Some(resolve_parquet_crs_string(g.crs.as_deref(), &kv_map)?)
            }
            Some(LogicalType::Geography(g)) => {
                Some(resolve_parquet_crs_string(g.crs.as_deref(), &kv_map)?)
            }
            _ => None,
        };
        let meta_crs = match meta_entry {
            Some(m) => {
                if let Some(crs_val) = m.get("crs") {
                    Some(resolve_projjson_value(crs_val)?)
                } else {
                    Some(CrsResolution::Known(ResolvedCrs {
                        code: "EPSG:4326".to_owned(),
                        projjson: None,
                        is_crs84: true,
                    }))
                }
            }
            None => None,
        };
        let final_crs = match (native_crs, meta_crs) {
            (Some(CrsResolution::Unknown), Some(CrsResolution::Unknown)) => CrsResolution::Unknown,
            (Some(CrsResolution::Unknown), Some(CrsResolution::Known(k)))
            | (Some(CrsResolution::Known(k)), Some(CrsResolution::Unknown)) => {
                bail!(
                    "conflicting CRS on column '{name}': one of Parquet logical type / GeoParquet metadata declares unknown CRS while the other declares '{}'",
                    k.code
                );
            }
            (Some(CrsResolution::Known(n)), Some(CrsResolution::Known(m))) => {
                if crate::geometry::crs_equivalent(&n.code, &m.code) == Some(false) {
                    bail!(
                        "conflicting CRS on column '{name}': Parquet logical type declares '{}' while GeoParquet metadata declares '{}'",
                        n.code,
                        m.code
                    );
                }
                CrsResolution::Known(ResolvedCrs {
                    code: n.code,
                    projjson: m.projjson.or(n.projjson),
                    is_crs84: n.is_crs84 || m.is_crs84,
                })
            }
            (Some(c), None) | (None, Some(c)) => c,
            (None, None) => CrsResolution::Unknown,
        };

        let covering_bbox_leaves =
            meta_entry.and_then(|m| extract_covering_bbox_leaves(metadata, m));
        let (row_group_bboxes, has_native_geo_stats) =
            extract_row_group_bboxes(metadata, leaf_idx, covering_bbox_leaves);

        discovered.push(DiscoveredGeomColumn {
            name,
            root_index: root_idx,
            leaf_index: leaf_idx,
            native_type: native_kind,
            edges,
            crs: final_crs,
            encoding,
            covering_bbox_leaves,
            row_group_bboxes,
            has_native_geo_stats,
        });
    }

    ensure!(
        !discovered.is_empty(),
        "no GeoParquet 2.0 native GEOMETRY/GEOGRAPHY or GeoParquet 1.x geometry columns found"
    );

    Ok((geoparquet_version, primary_from_meta, discovered))
}

pub(crate) fn select_geometry_column<'a>(
    discovered: &'a [DiscoveredGeomColumn],
    primary_from_meta: Option<&str>,
    requested: Option<&str>,
) -> Result<&'a DiscoveredGeomColumn> {
    if let Some(req) = requested {
        return discovered.iter().find(|c| c.name == req).ok_or_else(|| {
            let names: Vec<_> = discovered.iter().map(|c| c.name.as_str()).collect();
            anyhow!(
                "requested geometry column '{req}' not found; available geometry columns: {names:?}"
            )
        });
    }
    if let Some(prim) = primary_from_meta
        && let Some(col) = discovered.iter().find(|c| c.name == prim)
    {
        return Ok(col);
    }
    if discovered.len() == 1 {
        return Ok(&discovered[0]);
    }
    let names: Vec<_> = discovered.iter().map(|c| c.name.as_str()).collect();
    bail!(
        "multiple geometry columns found ({names:?}) without GeoParquet primary_column metadata; specify geometry_column explicitly"
    );
}

pub(crate) fn validate_planar_wkb_column(
    geom_col: &DiscoveredGeomColumn,
    crs_override: Option<&str>,
) -> Result<ResolvedCrs> {
    ensure!(
        geom_col.encoding.eq_ignore_ascii_case("WKB"),
        "unsupported GeoParquet geometry encoding '{}'; only WKB is supported",
        geom_col.encoding
    );
    if geom_col.native_type.as_deref() == Some("GEOGRAPHY")
        || !geom_col.edges.eq_ignore_ascii_case("planar")
    {
        bail!(
            "GeoParquet column '{}' uses non-planar/GEOGRAPHY edges ('{}'); Skarve operates on planar geometry and does not silently reinterpret spherical or geodesic edges as planar",
            geom_col.name,
            geom_col.edges
        );
    }
    if let Some(override_crs) = crs_override {
        let (norm, is_crs84) = normalize_crs_code(override_crs);
        Ok(ResolvedCrs {
            code: norm,
            projjson: None,
            is_crs84,
        })
    } else {
        match &geom_col.crs {
            CrsResolution::Known(k) => Ok(k.clone()),
            CrsResolution::Unknown => {
                bail!(
                    "GeoParquet column '{}' has unknown/undefined CRS (srid:0 or crs: null); pass an explicit CRS override",
                    geom_col.name
                );
            }
        }
    }
}

/// Open a local or remote GeoParquet dataset, reusing a validated footer from
/// `cache` whenever file length and strong validator match.
pub(crate) fn open_geoparquet_dataset(
    location: &str,
    cache: Option<&mut GeoParquetMetadataCache>,
) -> Result<(GeoParquetReaderSource, Arc<CachedGeoParquetMeta>)> {
    let source = GeoParquetReaderSource::open(location)?;
    let file_len = source.len();
    let validator = source.validator().map(str::to_owned);
    if let Some(c) = cache.as_ref()
        && let Some(hit) = c.get(location, file_len, validator.as_deref())
    {
        source.record_metadata_cache_hit();
        return Ok((source, hit));
    }
    let arrow_meta = ArrowReaderMetadata::load(&source, ArrowReaderOptions::new())
        .with_context(|| format!("failed to read GeoParquet metadata from {location}"))?;
    let (gp_version, primary_from_meta, discovered) =
        discover_geoparquet_columns(arrow_meta.metadata())?;
    let entry = Arc::new(CachedGeoParquetMeta {
        arrow_meta,
        gp_version,
        primary_from_meta,
        discovered,
        file_len,
        validator,
    });
    if let Some(c) = cache {
        c.insert(location.to_owned(), Arc::clone(&entry));
    }
    Ok((source, entry))
}

/// Inspect a local or remote GeoParquet 2.0 / 1.x file without decoding data pages.
pub fn inspect_geoparquet(location: &str) -> Result<GeoParquetInfo> {
    inspect_geoparquet_with_cache(location, None)
}

pub(crate) fn inspect_geoparquet_with_cache(
    location: &str,
    cache: Option<&mut GeoParquetMetadataCache>,
) -> Result<GeoParquetInfo> {
    let (_source, cached) = open_geoparquet_dataset(location, cache)?;
    let parquet_meta = cached.arrow_meta.metadata();
    let primary = select_geometry_column(
        &cached.discovered,
        cached.primary_from_meta.as_deref(),
        None,
    )
    .map(|c| c.name.clone())
    .unwrap_or_else(|_| cached.discovered[0].name.clone());
    let columns = parquet_meta
        .file_metadata()
        .schema()
        .get_fields()
        .iter()
        .map(|f| f.name().to_owned())
        .collect();
    let has_native_geospatial_stats = cached.discovered.iter().any(|c| c.has_native_geo_stats);
    let has_bbox_covering = cached
        .discovered
        .iter()
        .any(|c| c.covering_bbox_leaves.is_some());
    let has_page_index = parquet_meta.row_groups().iter().any(|rg| {
        rg.columns()
            .iter()
            .any(|c| c.column_index_range().is_some() && c.offset_index_range().is_some())
    });
    let geometry_columns = cached
        .discovered
        .iter()
        .map(|c| {
            let (crs, is_crs84, has_projjson) = match &c.crs {
                CrsResolution::Known(k) => (Some(k.code.clone()), k.is_crs84, k.projjson.is_some()),
                CrsResolution::Unknown => (None, false, false),
            };
            GeometryColumnInfo {
                name: c.name.clone(),
                native_logical_type: c.native_type.clone(),
                edges: c.edges.clone(),
                crs,
                is_crs84,
                has_projjson,
                encoding: c.encoding.clone(),
                row_groups_with_bbox: c.row_group_bboxes.iter().filter(|b| b.is_some()).count(),
            }
        })
        .collect();
    Ok(GeoParquetInfo {
        num_rows: parquet_meta.file_metadata().num_rows(),
        num_row_groups: parquet_meta.num_row_groups(),
        geoparquet_version: cached.gp_version.clone(),
        primary_column: primary,
        geometry_columns,
        columns,
        has_native_geospatial_stats,
        has_bbox_covering,
        has_page_index,
    })
}

// ============================================================================
// Row-Group & Page-Level Spatial Pruning + Projected Chunk Range Planning
// ============================================================================

/// Conservative row-group bbox pruning. Returns `(rg_is_pruned, active_rgs, active_rows, pruned_rows)`.
/// When `preserve_nulls` is true, row groups whose geometry or covering bbox statistics report
/// null values are kept active so null geometries emit `"empty"` rather than `"outside"`.
pub(crate) fn prune_row_groups_by_bbox(
    parquet_meta: &ParquetMetaData,
    geom_col: &DiscoveredGeomColumn,
    query_bbox: Option<Bbox2D>,
    preserve_nulls: bool,
) -> (Vec<bool>, Vec<usize>, usize, usize) {
    let num_rgs = parquet_meta.num_row_groups();
    let mut rg_is_pruned = vec![false; num_rgs];
    let mut active_rgs = Vec::new();
    let mut active_rows_total = 0usize;
    let mut pruned_rows_total = 0usize;
    for rg_idx in 0..num_rgs {
        let rg = parquet_meta.row_group(rg_idx);
        let rg_rows = rg.num_rows().max(0) as usize;
        let has_known_nulls = preserve_nulls && {
            let geom_nulls = rg
                .column(geom_col.leaf_index)
                .statistics()
                .and_then(|s| s.null_count_opt())
                .unwrap_or(0);
            let bbox_nulls = geom_col
                .covering_bbox_leaves
                .and_then(|leaves| rg.column(leaves[0]).statistics())
                .and_then(|s| s.null_count_opt())
                .unwrap_or(0);
            geom_nulls > 0 || bbox_nulls > 0
        };
        let disjoint = !has_known_nulls
            && query_bbox.is_some_and(|qbb| {
                geom_col.row_group_bboxes[rg_idx].is_some_and(|rg_bb| !rg_bb.intersects(&qbb))
            });
        if disjoint {
            rg_is_pruned[rg_idx] = true;
            pruned_rows_total += rg_rows;
        } else {
            active_rows_total += rg_rows;
            active_rgs.push(rg_idx);
        }
    }
    (
        rg_is_pruned,
        active_rgs,
        active_rows_total,
        pruned_rows_total,
    )
}

/// Selectively prefetch and load Parquet Page Indexes (`ColumnIndex` for the 4
/// `covering.bbox` columns and `OffsetIndex` for `covering.bbox` + projected
/// leaf columns) ONLY for active row groups, returning an updated
/// `ArrowReaderMetadata` if any page index was present.
pub(crate) fn load_page_indexes_for_active(
    source: &GeoParquetReaderSource,
    base_meta: &ArrowReaderMetadata,
    active_rgs: &[usize],
    bbox_leaves: [usize; 4],
    projected_leaves: &[usize],
    coalesce_gap_bytes: u64,
    cancel: &AtomicBool,
) -> Result<Option<ArrowReaderMetadata>> {
    if active_rgs.is_empty() {
        return Ok(None);
    }
    let pm = base_meta.metadata();
    let mut off_cols: BTreeSet<usize> = bbox_leaves.into_iter().collect();
    for &l in projected_leaves {
        off_cols.insert(l);
    }
    let mut index_ranges: Vec<(u64, u64)> = Vec::new();
    let mut has_any = false;
    for &rg_idx in active_rgs {
        let rg = pm.row_group(rg_idx);
        let mut rg_has_all_bbox_ci = true;
        for &col_idx in &bbox_leaves {
            if let Some(r) = rg.column(col_idx).column_index_range() {
                index_ranges.push((r.start, r.end));
            } else {
                rg_has_all_bbox_ci = false;
            }
        }
        if rg_has_all_bbox_ci {
            has_any = true;
            for &col_idx in &off_cols {
                if let Some(r) = rg.column(col_idx).offset_index_range() {
                    index_ranges.push((r.start, r.end));
                }
            }
        }
    }
    if !has_any || index_ranges.is_empty() {
        return Ok(None);
    }
    source.prefetch_ranges(
        &index_ranges,
        coalesce_gap_bytes,
        DEFAULT_MAX_COALESCED_BYTES,
        true,
        cancel,
    )?;
    let col_mask = ColumnChunkMask::row_groups_and_columns(
        active_rgs.iter().copied(),
        bbox_leaves.into_iter(),
    );
    let off_mask =
        ColumnChunkMask::row_groups_and_columns(active_rgs.iter().copied(), off_cols.into_iter());
    let mut md_reader = ParquetMetaDataReader::new_with_metadata((**pm).clone())
        .with_column_index_policy(PageIndexPolicy::Optional)
        .with_offset_index_policy(PageIndexPolicy::Optional)
        .with_column_index_mask(col_mask)
        .with_offset_index_mask(off_mask);
    md_reader
        .read_page_indexes(source)
        .context("failed to read Parquet page indexes for bbox pruning")?;
    let pm_with_idx = md_reader
        .finish()
        .context("failed to finalize Parquet metadata with page indexes")?;
    if pm_with_idx.page_index().is_none() {
        return Ok(None);
    }
    let updated = ArrowReaderMetadata::try_new(Arc::new(pm_with_idx), ArrowReaderOptions::new())
        .context("failed to attach Parquet page indexes to ArrowReaderMetadata")?;
    Ok(Some(updated))
}

#[derive(Clone, Debug)]
pub(crate) struct PagePrunePlan {
    pub pages_total: usize,
    pub pages_pruned: usize,
    /// Sorted disjoint `[start, end)` row ranges within the row group that may
    /// intersect `query_bbox`.
    pub surviving_ranges: Vec<(usize, usize)>,
}

fn column_index_page_min(ci: &ColumnIndexMetaData, page: usize) -> Option<f64> {
    match ci {
        ColumnIndexMetaData::DOUBLE(p) => p.min_value(page).copied(),
        ColumnIndexMetaData::FLOAT(p) => p.min_value(page).map(|&v| v as f64),
        _ => None,
    }
}

fn column_index_page_max(ci: &ColumnIndexMetaData, page: usize) -> Option<f64> {
    match ci {
        ColumnIndexMetaData::DOUBLE(p) => p.max_value(page).copied(),
        ColumnIndexMetaData::FLOAT(p) => p.max_value(page).map(|&v| v as f64),
        _ => None,
    }
}

fn column_index_is_null_page(ci: &ColumnIndexMetaData, page: usize) -> bool {
    match ci {
        ColumnIndexMetaData::DOUBLE(p) => p.is_null_page(page),
        ColumnIndexMetaData::FLOAT(p) => p.is_null_page(page),
        _ => true,
    }
}

fn column_index_has_nulls(ci: &ColumnIndexMetaData, page: usize) -> bool {
    match ci {
        ColumnIndexMetaData::DOUBLE(p) => p.null_count(page).unwrap_or(0) > 0,
        ColumnIndexMetaData::FLOAT(p) => p.null_count(page).unwrap_or(0) > 0,
        _ => true,
    }
}

fn intersect_row_ranges(a: &[(usize, usize)], b: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        let start = a[i].0.max(b[j].0);
        let end = a[i].1.min(b[j].1);
        if start < end {
            if let Some(last) = out.last_mut()
                && last.1 == start
            {
                last.1 = end;
            } else {
                out.push((start, end));
            }
        }
        if a[i].1 < b[j].1 {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// Conservative page-level bbox pruning for one row group using Parquet
/// `ColumnIndex` + `OffsetIndex` on the 4 `covering.bbox` columns.
/// Handles differing page boundaries across the 4 subcolumns via exact row-range
/// intersection and never prunes null/NaN/missing-stat pages.
pub(crate) fn prune_pages_for_row_group(
    parquet_meta: &ParquetMetaData,
    rg_idx: usize,
    bbox_leaves: [usize; 4],
    query_bbox: Bbox2D,
    preserve_nulls: bool,
) -> Option<PagePrunePlan> {
    let rg_rows = parquet_meta.row_group(rg_idx).num_rows().max(0) as usize;
    if rg_rows == 0 {
        return Some(PagePrunePlan {
            pages_total: 0,
            pages_pruned: 0,
            surviving_ranges: Vec::new(),
        });
    }
    let rg_pi = parquet_meta.page_index_for_row_group(rg_idx);
    let [xi, yi, xa, ya] = bbox_leaves;
    let ci_xi = rg_pi.column_index(xi)?;
    let ci_yi = rg_pi.column_index(yi)?;
    let ci_xa = rg_pi.column_index(xa)?;
    let ci_ya = rg_pi.column_index(ya)?;
    let oi_xi = rg_pi.page_locations(xi)?;
    let oi_yi = rg_pi.page_locations(yi)?;
    let oi_xa = rg_pi.page_locations(xa)?;
    let oi_ya = rg_pi.page_locations(ya)?;

    let pages_total = oi_xi.len();
    if pages_total <= 1 {
        // Single-page column chunk cannot benefit from page-level pruning.
        return None;
    }

    let build_col_ranges = |ci: &ColumnIndexMetaData,
                            locs: &[parquet::file::page_index::offset_index::PageLocation],
                            is_lower_bound: bool,
                            threshold: f64|
     -> Vec<(usize, usize)> {
        let mut ranges: Vec<(usize, usize)> = Vec::new();
        for p in 0..locs.len() {
            let start = (locs[p].first_row_index.max(0) as usize).min(rg_rows);
            let end = locs
                .get(p + 1)
                .map(|n| (n.first_row_index.max(0) as usize).min(rg_rows))
                .unwrap_or(rg_rows);
            if end <= start {
                continue;
            }
            let keep = if column_index_is_null_page(ci, p)
                || (preserve_nulls && column_index_has_nulls(ci, p))
            {
                true
            } else if is_lower_bound {
                // xmin / ymin column: prune ONLY if page_min > query_max
                match column_index_page_min(ci, p) {
                    Some(v) if v.is_finite() => v <= threshold,
                    _ => true,
                }
            } else {
                // xmax / ymax column: prune ONLY if page_max < query_min
                match column_index_page_max(ci, p) {
                    Some(v) if v.is_finite() => v >= threshold,
                    _ => true,
                }
            };
            if keep {
                if let Some(last) = ranges.last_mut()
                    && last.1 == start
                {
                    last.1 = end;
                } else {
                    ranges.push((start, end));
                }
            }
        }
        ranges
    };

    let r_xi = build_col_ranges(ci_xi, oi_xi, true, query_bbox.xmax);
    let r_yi = build_col_ranges(ci_yi, oi_yi, true, query_bbox.ymax);
    let r_xa = build_col_ranges(ci_xa, oi_xa, false, query_bbox.xmin);
    let r_ya = build_col_ranges(ci_ya, oi_ya, false, query_bbox.ymin);

    let surviving = intersect_row_ranges(
        &intersect_row_ranges(&r_xi, &r_yi),
        &intersect_row_ranges(&r_xa, &r_ya),
    );

    // Count how many xmin pages were completely eliminated by the combined predicate.
    let mut pages_pruned = 0usize;
    for p in 0..oi_xi.len() {
        let start = (oi_xi[p].first_row_index.max(0) as usize).min(rg_rows);
        let end = oi_xi
            .get(p + 1)
            .map(|n| (n.first_row_index.max(0) as usize).min(rg_rows))
            .unwrap_or(rg_rows);
        let overlaps_any = surviving.iter().any(|&(s, e)| s < end && e > start);
        if !overlaps_any {
            pages_pruned += 1;
        }
    }

    Some(PagePrunePlan {
        pages_total,
        pages_pruned,
        surviving_ranges: surviving,
    })
}

pub(crate) fn row_ranges_to_selection(rg_rows: usize, ranges: &[(usize, usize)]) -> RowSelection {
    let mut selectors = Vec::new();
    let mut cursor = 0usize;
    for &(s, e) in ranges {
        if s > cursor {
            selectors.push(RowSelector::skip(s - cursor));
        }
        if e > s {
            selectors.push(RowSelector::select(e - s));
            cursor = e;
        }
    }
    if cursor < rg_rows {
        selectors.push(RowSelector::skip(rg_rows - cursor));
    }
    RowSelection::from(selectors)
}

pub(crate) fn complement_row_ranges(
    rg_rows: usize,
    ranges: &[(usize, usize)],
) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut cursor = 0usize;
    for &(s, e) in ranges {
        if s > cursor {
            out.push((cursor, s));
        }
        cursor = cursor.max(e);
    }
    if cursor < rg_rows {
        out.push((cursor, rg_rows));
    }
    out
}

/// Collect exact byte ranges for the specified projected leaf columns in the
/// specified row groups, using page-level `OffsetIndex` ranges when available
/// and a subset of row ranges is provided.
pub(crate) fn collect_projected_ranges(
    parquet_meta: &ParquetMetaData,
    rg_indices: &[usize],
    leaf_indices: &[usize],
    per_rg_row_ranges: Option<&HashMap<usize, Vec<(usize, usize)>>>,
) -> Vec<(u64, u64)> {
    let mut ranges = Vec::with_capacity(rg_indices.len() * leaf_indices.len());
    for &rg_idx in rg_indices {
        let rg = parquet_meta.row_group(rg_idx);
        let rg_rows = rg.num_rows().max(0) as usize;
        let row_ranges = per_rg_row_ranges.and_then(|m| m.get(&rg_idx));
        let rg_pi = parquet_meta.page_index_for_row_group(rg_idx);
        for &leaf in leaf_indices {
            let col = rg.column(leaf);
            if let Some(surviving) = row_ranges
                && let Some(locs) = rg_pi.page_locations(leaf)
                && !locs.is_empty()
            {
                if surviving.is_empty() {
                    continue;
                }
                // Include dictionary page if present before first data page.
                if let Some(dict_off) = col.dictionary_page_offset() {
                    let first_data = locs[0].offset;
                    if dict_off >= 0 && first_data > dict_off {
                        ranges.push((dict_off as u64, first_data as u64));
                    }
                }
                for p in 0..locs.len() {
                    let p_start = (locs[p].first_row_index.max(0) as usize).min(rg_rows);
                    let p_end = locs
                        .get(p + 1)
                        .map(|n| (n.first_row_index.max(0) as usize).min(rg_rows))
                        .unwrap_or(rg_rows);
                    let overlaps = surviving.iter().any(|&(s, e)| s < p_end && e > p_start);
                    if overlaps && locs[p].offset >= 0 && locs[p].compressed_page_size > 0 {
                        let off = locs[p].offset as u64;
                        let len = locs[p].compressed_page_size as u64;
                        ranges.push((off, off + len));
                    }
                }
            } else {
                let (off, len) = col.byte_range();
                if len > 0 {
                    ranges.push((off, off + len));
                }
            }
        }
    }
    ranges
}

// ============================================================================
// Conservative CRS-Aware Bounding Box Projection
// ============================================================================

pub(crate) fn transform_bbox_conservatively(
    bbox: Bbox2D,
    src_crs: &str,
    dst_crs: &str,
) -> Option<Bbox2D> {
    if crate::geometry::crs_equivalent(src_crs, dst_crs) == Some(true) {
        return bbox.is_valid().then_some(bbox);
    }
    let samples = 16usize;
    let mut xs = Vec::with_capacity(samples * 4);
    let mut ys = Vec::with_capacity(samples * 4);
    let dx = bbox.xmax - bbox.xmin;
    let dy = bbox.ymax - bbox.ymin;
    for i in 0..samples {
        let t = (i as f64) / (samples as f64);
        for &(x, y) in &[
            (bbox.xmin + t * dx, bbox.ymin),
            (bbox.xmax, bbox.ymin + t * dy),
            (bbox.xmax - t * dx, bbox.ymax),
            (bbox.xmin, bbox.ymax - t * dy),
        ] {
            xs.push(x);
            ys.push(y);
        }
    }
    if crate::geometry::transform_points_in_place(src_crs, dst_crs, &mut xs, &mut ys).is_err() {
        return None;
    }
    let mut xmin = f64::INFINITY;
    let mut ymin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        xmin = xmin.min(x);
        ymin = ymin.min(y);
        xmax = xmax.max(x);
        ymax = ymax.max(y);
    }
    if dst_crs.eq_ignore_ascii_case("EPSG:4326") && (xmax - xmin) > 180.0 {
        return None;
    }
    let pad_x = (xmax - xmin) * 0.01 + 1e-6;
    let pad_y = (ymax - ymin) * 0.01 + 1e-6;
    let bb = Bbox2D {
        xmin: xmin - pad_x,
        ymin: ymin - pad_y,
        xmax: xmax + pad_x,
        ymax: ymax + pad_y,
    };
    bb.is_valid().then_some(bb)
}

// ============================================================================
// Fast Zero-Allocation 2D WKB Inspector & Full geo::Geometry<f64> Decoder
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WkbGeomKind {
    Point,
    LineString,
    Polygon,
    MultiPoint,
    MultiLineString,
    MultiPolygon,
    GeometryCollection,
}

impl WkbGeomKind {
    pub fn geoparquet_label(self) -> &'static str {
        match self {
            Self::Point => "Point",
            Self::LineString => "LineString",
            Self::Polygon => "Polygon",
            Self::MultiPoint => "MultiPoint",
            Self::MultiLineString => "MultiLineString",
            Self::MultiPolygon => "MultiPolygon",
            Self::GeometryCollection => "GeometryCollection",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct WkbFastMeta {
    pub kind: WkbGeomKind,
    pub bbox: Option<Bbox2D>,
    pub is_empty: bool,
}

struct WkbCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> WkbCursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn read_u8(&mut self) -> Result<u8> {
        let b = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| anyhow!("unexpected EOF in WKB"))?;
        self.pos += 1;
        Ok(b)
    }

    fn read_u32(&mut self, le: bool) -> Result<u32> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 4)
            .ok_or_else(|| anyhow!("unexpected EOF reading WKB u32"))?;
        self.pos += 4;
        let arr: [u8; 4] = slice.try_into().unwrap();
        Ok(if le {
            u32::from_le_bytes(arr)
        } else {
            u32::from_be_bytes(arr)
        })
    }

    fn read_f64(&mut self, le: bool) -> Result<f64> {
        let slice = self
            .bytes
            .get(self.pos..self.pos + 8)
            .ok_or_else(|| anyhow!("unexpected EOF reading WKB f64"))?;
        self.pos += 8;
        let arr: [u8; 8] = slice.try_into().unwrap();
        Ok(if le {
            f64::from_le_bytes(arr)
        } else {
            f64::from_be_bytes(arr)
        })
    }

    fn read_header(&mut self) -> Result<(bool, WkbGeomKind)> {
        let order = self.read_u8()?;
        let le = match order {
            1 => true,
            0 => false,
            other => bail!("invalid WKB byte order tag: {other}"),
        };
        let raw_type = self.read_u32(le)?;
        let has_z = (raw_type & 0x8000_0000) != 0;
        let has_m = (raw_type & 0x4000_0000) != 0;
        let has_srid = (raw_type & 0x2000_0000) != 0;
        let clean = raw_type & !0xE000_0000;
        let iso_dim = clean / 1000;
        if has_z || has_m || iso_dim != 0 {
            bail!(
                "unsupported non-2D WKB geometry (Z/M/ZM dimensions are not supported; raw type {raw_type})"
            );
        }
        if has_srid {
            let _srid = self.read_u32(le)?;
        }
        let kind = match clean {
            1 => WkbGeomKind::Point,
            2 => WkbGeomKind::LineString,
            3 => WkbGeomKind::Polygon,
            4 => WkbGeomKind::MultiPoint,
            5 => WkbGeomKind::MultiLineString,
            6 => WkbGeomKind::MultiPolygon,
            7 => WkbGeomKind::GeometryCollection,
            other => bail!("unsupported WKB geometry type code: {other}"),
        };
        Ok((le, kind))
    }
}

fn scan_wkb_recursive(cur: &mut WkbCursor<'_>, depth: usize) -> Result<WkbFastMeta> {
    ensure!(depth <= 8, "WKB geometry nesting exceeds maximum depth");
    let (le, kind) = cur.read_header()?;
    let mut bbox: Option<Bbox2D> = None;
    let mut update_xy = |x: f64, y: f64| -> Result<()> {
        ensure!(
            x.is_finite() && y.is_finite(),
            "non-finite coordinate in WKB geometry"
        );
        match &mut bbox {
            Some(b) => b.include_xy(x, y),
            None => bbox = Some(Bbox2D::from_xy(x, y)),
        }
        Ok(())
    };
    let mut is_empty = true;

    match kind {
        WkbGeomKind::Point => {
            let x = cur.read_f64(le)?;
            let y = cur.read_f64(le)?;
            if x.is_nan() && y.is_nan() {
                // OGC WKB representation of POINT EMPTY is (NaN, NaN).
                is_empty = true;
            } else {
                update_xy(x, y)?;
                is_empty = false;
            }
        }
        WkbGeomKind::LineString => {
            let n = cur.read_u32(le)? as usize;
            for _ in 0..n {
                let x = cur.read_f64(le)?;
                let y = cur.read_f64(le)?;
                update_xy(x, y)?;
                is_empty = false;
            }
        }
        WkbGeomKind::Polygon => {
            let rings = cur.read_u32(le)? as usize;
            for _ in 0..rings {
                let pts = cur.read_u32(le)? as usize;
                for _ in 0..pts {
                    let x = cur.read_f64(le)?;
                    let y = cur.read_f64(le)?;
                    update_xy(x, y)?;
                    is_empty = false;
                }
            }
        }
        WkbGeomKind::MultiPoint
        | WkbGeomKind::MultiLineString
        | WkbGeomKind::MultiPolygon
        | WkbGeomKind::GeometryCollection => {
            let parts = cur.read_u32(le)? as usize;
            for _ in 0..parts {
                let sub = scan_wkb_recursive(cur, depth + 1)?;
                match kind {
                    WkbGeomKind::MultiPoint => ensure!(
                        sub.kind == WkbGeomKind::Point,
                        "MultiPoint child must be Point"
                    ),
                    WkbGeomKind::MultiLineString => ensure!(
                        sub.kind == WkbGeomKind::LineString,
                        "MultiLineString child must be LineString"
                    ),
                    WkbGeomKind::MultiPolygon => ensure!(
                        sub.kind == WkbGeomKind::Polygon,
                        "MultiPolygon child must be Polygon"
                    ),
                    _ => {}
                }
                if !sub.is_empty {
                    is_empty = false;
                }
                if let Some(sb) = sub.bbox {
                    bbox = Some(match bbox {
                        Some(b) => b.union(&sb),
                        None => sb,
                    });
                }
            }
        }
    }

    Ok(WkbFastMeta {
        kind,
        bbox,
        is_empty,
    })
}

/// Zero-allocation single-pass 2D WKB validator and bounding-box scanner.
/// Supports all 7 OGC 2D WKB geometry types and rejects Z/M/ZM, non-finite
/// coordinates, truncated buffers, and trailing garbage.
pub(crate) fn wkb_fast_inspect_2d(bytes: &[u8]) -> Result<WkbFastMeta> {
    let mut cur = WkbCursor::new(bytes);
    let meta = scan_wkb_recursive(&mut cur, 0)?;
    ensure!(
        cur.pos == bytes.len(),
        "trailing {} bytes after WKB geometry",
        bytes.len() - cur.pos
    );
    Ok(meta)
}

fn read_coords_vec(
    cur: &mut WkbCursor<'_>,
    le: bool,
    n: usize,
    reproject: Option<(&str, &str)>,
) -> Result<Vec<geo::Coord<f64>>> {
    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        let x = cur.read_f64(le)?;
        let y = cur.read_f64(le)?;
        ensure!(
            x.is_finite() && y.is_finite(),
            "non-finite coordinate in WKB geometry"
        );
        xs.push(x);
        ys.push(y);
    }
    if let Some((src, dst)) = reproject
        && !xs.is_empty()
    {
        crate::geometry::transform_points_in_place(src, dst, &mut xs, &mut ys)?;
    }
    Ok(xs
        .into_iter()
        .zip(ys)
        .map(|(x, y)| geo::Coord { x, y })
        .collect())
}

fn decode_wkb_geo_recursive(
    cur: &mut WkbCursor<'_>,
    reproject: Option<(&str, &str)>,
    depth: usize,
) -> Result<Option<geo::Geometry<f64>>> {
    ensure!(depth <= 8, "WKB geometry nesting exceeds maximum depth");
    let (le, kind) = cur.read_header()?;
    match kind {
        WkbGeomKind::Point => {
            let x = cur.read_f64(le)?;
            let y = cur.read_f64(le)?;
            if x.is_nan() && y.is_nan() {
                return Ok(None);
            }
            ensure!(
                x.is_finite() && y.is_finite(),
                "non-finite coordinate in WKB Point"
            );
            let (mut xs, mut ys) = ([x], [y]);
            if let Some((src, dst)) = reproject {
                crate::geometry::transform_points_in_place(src, dst, &mut xs, &mut ys)?;
            }
            Ok(Some(geo::Geometry::Point(geo::Point::new(xs[0], ys[0]))))
        }
        WkbGeomKind::LineString => {
            let n = cur.read_u32(le)? as usize;
            let coords = read_coords_vec(cur, le, n, reproject)?;
            if coords.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::LineString(geo::LineString::new(
                    coords,
                ))))
            }
        }
        WkbGeomKind::Polygon => {
            let rings = cur.read_u32(le)? as usize;
            if rings == 0 {
                return Ok(None);
            }
            let mut ext: Option<geo::LineString<f64>> = None;
            let mut ints: Vec<geo::LineString<f64>> = Vec::with_capacity(rings.saturating_sub(1));
            for r in 0..rings {
                let pts = cur.read_u32(le)? as usize;
                let coords = read_coords_vec(cur, le, pts, reproject)?;
                let ls = geo::LineString::new(coords);
                if r == 0 {
                    ext = Some(ls);
                } else {
                    ints.push(ls);
                }
            }
            let Some(exterior) = ext else {
                return Ok(None);
            };
            if exterior.0.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::Polygon(geo::Polygon::new(
                    exterior, ints,
                ))))
            }
        }
        WkbGeomKind::MultiPoint => {
            let parts = cur.read_u32(le)? as usize;
            let mut pts = Vec::with_capacity(parts);
            for _ in 0..parts {
                if let Some(g) = decode_wkb_geo_recursive(cur, reproject, depth + 1)? {
                    match g {
                        geo::Geometry::Point(p) => pts.push(p),
                        _ => bail!("MultiPoint child must be Point"),
                    }
                }
            }
            if pts.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::MultiPoint(geo::MultiPoint::new(pts))))
            }
        }
        WkbGeomKind::MultiLineString => {
            let parts = cur.read_u32(le)? as usize;
            let mut lines = Vec::with_capacity(parts);
            for _ in 0..parts {
                if let Some(g) = decode_wkb_geo_recursive(cur, reproject, depth + 1)? {
                    match g {
                        geo::Geometry::LineString(l) => lines.push(l),
                        _ => bail!("MultiLineString child must be LineString"),
                    }
                }
            }
            if lines.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::MultiLineString(
                    geo::MultiLineString::new(lines),
                )))
            }
        }
        WkbGeomKind::MultiPolygon => {
            let parts = cur.read_u32(le)? as usize;
            let mut polys = Vec::with_capacity(parts);
            for _ in 0..parts {
                if let Some(g) = decode_wkb_geo_recursive(cur, reproject, depth + 1)? {
                    match g {
                        geo::Geometry::Polygon(p) => polys.push(p),
                        _ => bail!("MultiPolygon child must be Polygon"),
                    }
                }
            }
            if polys.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::MultiPolygon(geo::MultiPolygon::new(
                    polys,
                ))))
            }
        }
        WkbGeomKind::GeometryCollection => {
            let parts = cur.read_u32(le)? as usize;
            let mut geoms = Vec::with_capacity(parts);
            for _ in 0..parts {
                if let Some(g) = decode_wkb_geo_recursive(cur, reproject, depth + 1)? {
                    geoms.push(g);
                }
            }
            if geoms.is_empty() {
                Ok(None)
            } else {
                Ok(Some(geo::Geometry::GeometryCollection(
                    geo::GeometryCollection::new_from(geoms),
                )))
            }
        }
    }
}

/// Decode a 2D WKB geometry into `geo::Geometry<f64>` (supporting Points,
/// LineStrings, Polygons, Multi* variants, and GeometryCollections).
pub(crate) fn wkb_to_geo_geometry(
    bytes: &[u8],
    reproject: Option<(&str, &str)>,
) -> Result<Option<geo::Geometry<f64>>> {
    let mut cur = WkbCursor::new(bytes);
    let geom = decode_wkb_geo_recursive(&mut cur, reproject, 0)?;
    ensure!(
        cur.pos == bytes.len(),
        "trailing {} bytes after WKB geometry",
        bytes.len() - cur.pos
    );
    Ok(geom)
}

fn parse_geojson_ring(
    arr: &Value,
    reproject: Option<(&str, &str)>,
) -> Result<geo::LineString<f64>> {
    let pts = arr
        .as_array()
        .ok_or_else(|| anyhow!("GeoJSON linear ring must be an array of coordinates"))?;
    let mut xs = Vec::with_capacity(pts.len());
    let mut ys = Vec::with_capacity(pts.len());
    for pt in pts {
        let coords = pt
            .as_array()
            .ok_or_else(|| anyhow!("GeoJSON coordinate must be an array"))?;
        ensure!(coords.len() >= 2, "GeoJSON coordinate requires [x, y]");
        let x = coords[0]
            .as_f64()
            .ok_or_else(|| anyhow!("GeoJSON x coordinate must be finite number"))?;
        let y = coords[1]
            .as_f64()
            .ok_or_else(|| anyhow!("GeoJSON y coordinate must be finite number"))?;
        ensure!(
            x.is_finite() && y.is_finite(),
            "non-finite GeoJSON coordinate"
        );
        xs.push(x);
        ys.push(y);
    }
    if let Some((src, dst)) = reproject
        && !xs.is_empty()
    {
        crate::geometry::transform_points_in_place(src, dst, &mut xs, &mut ys)?;
    }
    Ok(geo::LineString::new(
        xs.into_iter()
            .zip(ys)
            .map(|(x, y)| geo::Coord { x, y })
            .collect(),
    ))
}

fn parse_geojson_polygon(
    coords: &Value,
    reproject: Option<(&str, &str)>,
) -> Result<geo::Polygon<f64>> {
    let rings = coords
        .as_array()
        .ok_or_else(|| anyhow!("GeoJSON Polygon coordinates must be an array of rings"))?;
    ensure!(
        !rings.is_empty(),
        "GeoJSON Polygon must have at least one ring"
    );
    let exterior = parse_geojson_ring(&rings[0], reproject)?;
    let mut interiors = Vec::with_capacity(rings.len().saturating_sub(1));
    for r in &rings[1..] {
        interiors.push(parse_geojson_ring(r, reproject)?);
    }
    Ok(geo::Polygon::new(exterior, interiors))
}

/// Parse a filter geometry (GeoJSON Polygon, MultiPolygon, Feature, or Skarve
/// `{"type":"WKB",...}` envelope) into `geo::Geometry<f64>` and its exact `Bbox2D`.
pub(crate) fn parse_filter_polygon(
    input: &Value,
    reproject: Option<(&str, &str)>,
    cancel: &AtomicBool,
) -> Result<(geo::Geometry<f64>, Bbox2D)> {
    let norm = crate::geometry::normalize_geometry(input, cancel)?;
    let g_type = norm["type"]
        .as_str()
        .ok_or_else(|| anyhow!("filter geometry missing 'type' field"))?;
    let geom = match g_type {
        "Polygon" => {
            geo::Geometry::Polygon(parse_geojson_polygon(&norm["coordinates"], reproject)?)
        }
        "MultiPolygon" => {
            let parts = norm["coordinates"]
                .as_array()
                .ok_or_else(|| anyhow!("GeoJSON MultiPolygon coordinates must be an array"))?;
            ensure!(!parts.is_empty(), "filter MultiPolygon must be non-empty");
            let mut polys = Vec::with_capacity(parts.len());
            for p in parts {
                polys.push(parse_geojson_polygon(p, reproject)?);
            }
            geo::Geometry::MultiPolygon(geo::MultiPolygon::new(polys))
        }
        other => bail!("filter polygon must be Polygon or MultiPolygon (got '{other}')"),
    };
    use geo::BoundingRect;
    let rect = geom
        .bounding_rect()
        .ok_or_else(|| anyhow!("filter polygon has empty bounding box"))?;
    let bb = Bbox2D {
        xmin: rect.min().x,
        ymin: rect.min().y,
        xmax: rect.max().x,
        ymax: rect.max().y,
    };
    ensure!(
        bb.is_valid(),
        "filter polygon produced invalid bounding box"
    );
    Ok((geom, bb))
}

// ============================================================================
// Arrow Extraction, C Data Interface Export & GeoParquet 2.0 File Writer
// ============================================================================

pub(crate) fn extract_wkb_slice(array: &ArrayRef, row: usize) -> Result<Option<&[u8]>> {
    if array.is_null(row) {
        return Ok(None);
    }
    if let Some(a) = array.as_any().downcast_ref::<BinaryArray>() {
        return Ok(Some(a.value(row)));
    }
    if let Some(a) = array.as_any().downcast_ref::<LargeBinaryArray>() {
        return Ok(Some(a.value(row)));
    }
    if let Some(a) = array.as_any().downcast_ref::<BinaryViewArray>() {
        return Ok(Some(a.value(row)));
    }
    bail!(
        "unsupported Arrow type {:?} for WKB geometry column (expected Binary, LargeBinary, or BinaryView)",
        array.data_type()
    );
}

pub(crate) fn extract_id_string(array: &ArrayRef, row: usize, fallback_idx: usize) -> String {
    if array.is_null(row) {
        return format!("z{fallback_idx}");
    }
    if let Some(a) = array.as_any().downcast_ref::<StringArray>() {
        return a.value(row).to_owned();
    }
    if let Some(a) = array.as_any().downcast_ref::<LargeStringArray>() {
        return a.value(row).to_owned();
    }
    if let Some(a) = array.as_any().downcast_ref::<StringViewArray>() {
        return a.value(row).to_owned();
    }
    if let Some(a) = array.as_any().downcast_ref::<Int64Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<Int32Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<Int16Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<Int8Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<UInt64Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<UInt32Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<UInt16Array>() {
        return a.value(row).to_string();
    }
    if let Some(a) = array.as_any().downcast_ref::<UInt8Array>() {
        return a.value(row).to_string();
    }
    format!("z{fallback_idx}")
}

pub(crate) fn make_geoarrow_wkb_field(name: &str, crs: &ResolvedCrs) -> Field {
    let mut metadata = HashMap::new();
    metadata.insert("ARROW:extension:name".to_owned(), "geoarrow.wkb".to_owned());
    let ext_meta = if crs.is_crs84 {
        json!({"crs": ogc_crs84_projjson()}).to_string()
    } else if let Some(pj) = &crs.projjson {
        json!({"crs": pj}).to_string()
    } else {
        json!({"crs": crs.code}).to_string()
    };
    metadata.insert("ARROW:extension:metadata".to_owned(), ext_meta);
    Field::new(name, DataType::Binary, true).with_metadata(metadata)
}

pub(crate) fn normalize_wkb_array_to_binary(array: &ArrayRef) -> Result<ArrayRef> {
    if array.data_type() == &DataType::Binary {
        return Ok(Arc::clone(array));
    }
    let mut vals: Vec<Option<&[u8]>> = Vec::with_capacity(array.len());
    for i in 0..array.len() {
        vals.push(extract_wkb_slice(array, i)?);
    }
    Ok(Arc::new(BinaryArray::from_opt_vec(vals)))
}

/// Export a slice of Arrow `RecordBatch`es (concatenating if >1, or exporting an
/// empty batch of `schema` if 0) directly into C Data Interface `ArrowArray` +
/// `ArrowSchema` pointers, preserving field-level `geoarrow.wkb` metadata.
pub(crate) fn export_batches_to_arrow(
    schema: &SchemaRef,
    batches: &[RecordBatch],
    out_array: *mut ArrowArray,
    out_schema: *mut ArrowSchema,
) -> Result<()> {
    ensure!(
        !out_array.is_null() && !out_schema.is_null(),
        "null Arrow C Data Interface output pointer"
    );
    let combined = match batches.len() {
        0 => RecordBatch::new_empty(Arc::clone(schema)),
        1 => batches[0].clone(),
        _ => arrow_select::concat::concat_batches(schema, batches)
            .context("failed to concatenate output RecordBatches for Arrow export")?,
    };
    let ffi_schema = FFI_ArrowSchema::try_from(combined.schema().as_ref())
        .context("failed to convert Arrow Schema to C Data Interface")?;
    let struct_arr = StructArray::from(combined);
    let ffi_array = FFI_ArrowArray::new(&struct_arr.into_data());
    unsafe {
        std::ptr::write(out_schema.cast::<FFI_ArrowSchema>(), ffi_schema);
        std::ptr::write(out_array.cast::<FFI_ArrowArray>(), ffi_array);
    }
    Ok(())
}

/// Spec-conformant GeoParquet 2.0 (or plain Parquet) streaming writer.
/// Tracks written geometry types and file-level 2D bounding box across all 7
/// OGC WKB geometry types and appends `geo` v2.0.0 KV metadata on [`Self::close`].
pub(crate) struct GeoParquet2Writer {
    writer: ArrowWriter<File>,
    geom_col_name: Option<String>,
    crs: Option<ResolvedCrs>,
    written_types: BTreeSet<&'static str>,
    written_bbox: Option<Bbox2D>,
}

impl GeoParquet2Writer {
    pub fn try_new(
        out_path: &str,
        schema: SchemaRef,
        geom_col: Option<(String, ResolvedCrs)>,
        zstd_level: i32,
        max_row_group_rows: usize,
    ) -> Result<Self> {
        if let Some(parent) = Path::new(out_path).parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        let out_file = File::create(out_path)
            .with_context(|| format!("failed to create output Parquet file: {out_path}"))?;
        let zstd =
            ZstdLevel::try_new(zstd_level.clamp(1, 22)).unwrap_or_else(|_| ZstdLevel::default());
        let props = WriterProperties::builder()
            .set_compression(Compression::ZSTD(zstd))
            .set_max_row_group_row_count(Some(max_row_group_rows.max(1)))
            .build();
        let writer = ArrowWriter::try_new(out_file, schema, Some(props))
            .context("failed to initialize Parquet ArrowWriter")?;
        let (geom_col_name, crs) = match geom_col {
            Some((n, c)) => (Some(n), Some(c)),
            None => (None, None),
        };
        Ok(Self {
            writer,
            geom_col_name,
            crs,
            written_types: BTreeSet::new(),
            written_bbox: None,
        })
    }

    pub fn write_batch(&mut self, batch: &RecordBatch) -> Result<()> {
        if let Some(gname) = &self.geom_col_name
            && let Ok(gidx) = batch.schema().index_of(gname)
        {
            let garr = batch.column(gidx);
            for r in 0..garr.len() {
                if let Some(wkb) = extract_wkb_slice(garr, r)?
                    && !wkb.is_empty()
                    && let Ok(meta) = wkb_fast_inspect_2d(wkb)
                {
                    self.written_types.insert(meta.kind.geoparquet_label());
                    if let Some(bb) = meta.bbox {
                        self.written_bbox = Some(match self.written_bbox {
                            Some(cur) => cur.union(&bb),
                            None => bb,
                        });
                    }
                }
            }
        }
        self.writer.write(batch)?;
        Ok(())
    }

    pub fn close(mut self) -> Result<()> {
        if let (Some(gname), Some(crs)) = (self.geom_col_name, self.crs) {
            let mut col_obj = json!({
                "encoding": "WKB",
                "geometry_types": self.written_types.into_iter().collect::<Vec<_>>(),
            });
            if !crs.is_crs84
                && let Some(pj) = &crs.projjson
            {
                col_obj["crs"] = pj.clone();
            }
            if let Some(bb) = self.written_bbox {
                col_obj["bbox"] = json!([bb.xmin, bb.ymin, bb.xmax, bb.ymax]);
            }
            let can_emit_geo_kv = crs.is_crs84 || crs.projjson.is_some();
            if can_emit_geo_kv {
                let geo_val = json!({
                    "version": "2.0.0",
                    "primary_column": gname,
                    "columns": {
                        gname: col_obj
                    }
                });
                self.writer.append_key_value_metadata(KeyValue::new(
                    "geo".to_owned(),
                    Some(geo_val.to_string()),
                ));
            }
        }
        self.writer
            .close()
            .context("failed to close output Parquet writer")?;
        Ok(())
    }
}

// ============================================================================
// Process Peak RSS Helper (Distinguished from Internal Tracked Working Bytes)
// ============================================================================

/// Read the OS-reported process peak resident set size (`VmHWM` on Linux,
/// `ru_maxrss` on other Unix platforms) in bytes, for telemetry clearly
/// separated from Skarve's internal tracked working-memory budget.
pub(crate) fn current_peak_rss_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/proc/self/status").ok()?;
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("VmHWM:") {
                let kb = rest.split_whitespace().next()?.parse::<u64>().ok()?;
                return Some(kb.saturating_mul(1024));
            }
        }
        None
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        unsafe {
            let mut usage: libc::rusage = std::mem::zeroed();
            if libc::getrusage(libc::RUSAGE_SELF, &mut usage) == 0 {
                #[cfg(target_os = "macos")]
                {
                    return Some(usage.ru_maxrss.max(0) as u64);
                }
                #[cfg(not(target_os = "macos"))]
                {
                    return Some((usage.ru_maxrss.max(0) as u64).saturating_mul(1024));
                }
            }
        }
        None
    }
    #[cfg(not(unix))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_byte_ranges_respects_gap_and_max_span() {
        let input = vec![(100, 200), (250, 400), (5000, 5200), (5210, 5400)];
        let merged = merge_byte_ranges(&input, 100, 1024 * 1024);
        assert_eq!(merged, vec![(100, 400), (5000, 5400)]);
    }

    #[test]
    fn merge_byte_ranges_adaptive_waste_guard() {
        // Two 5 KiB ID chunks separated by a 40 KiB pruned geometry chunk -> must NOT bridge!
        let pruned_gap = vec![(0, 5_000), (45_000, 50_000)];
        assert_eq!(
            merge_byte_ranges(&pruned_gap, 64 * 1024, 4 * 1024 * 1024),
            vec![(0, 5_000), (45_000, 50_000)]
        );
        // Two 200 KiB chunks separated by a 40 KiB gap (<= 50% of 400 KiB useful) -> merges!
        let big_chunks = vec![(0, 200_000), (240_000, 440_000)];
        assert_eq!(
            merge_byte_ranges(&big_chunks, 64 * 1024, 4 * 1024 * 1024),
            vec![(0, 440_000)]
        );
    }

    #[test]
    fn intersect_row_ranges_merges_adjacent() {
        let a = vec![(0, 100), (200, 400)];
        let b = vec![(50, 250), (300, 500)];
        assert_eq!(
            intersect_row_ranges(&a, &b),
            vec![(50, 100), (200, 250), (300, 400)]
        );
    }
}
