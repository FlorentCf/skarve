//! Experimental self-contained typed serving objects. No numerical kernel lives
//! here: normalization and stored-state validation come from the source engine.
#[path = "skv_prefetch.rs"]
mod boundary_prefetch;
#[path = "skv_group.rs"]
mod group;
#[cfg(feature = "fast-codecs")]
#[path = "skv_deflate.rs"]
mod native_deflate;
#[path = "skv_native.rs"]
mod native_window;
use crate::{
    downloads::{Bytes, Downloads},
    io::{RangeSource, RegistrationPrefix, RemoteLimits, read_exact_at},
    model::{Grid, Raster, Sum, check_cancel},
    open_files::OpenFile,
    persistent::TileSummary,
    source::{
        Ahead, BandMetadata, Counted, Held, RasterMetadata, RawBandWindow, RawRasterMetadata,
        RawWindow, ReadMetrics, SourceSpec, VerificationPolicy, Wanted, WindowSource,
        nodata_as_stored,
    },
    stored_summary::{StoredSummarySource, SummaryLayout, validated_state},
};
use anyhow::{Context, Result, ensure};
use flate2::Compression;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    any::Any,
    cell::RefCell,
    collections::{HashSet, VecDeque},
    fs::{self, File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const MAGIC: &[u8; 8] = b"SKVRAST\0";
pub const BOOTSTRAP: usize = 16_384;
pub const RECORD: usize = 128;
pub const RECORDS_PER_PAGE: usize = 64;
pub const PAGE: usize = 16 + RECORD * RECORDS_PER_PAGE + 32;
pub const MAX_OBJECT: u64 = 128 * 1024 * 1024 * 1024;
const MAX_METADATA: usize = 65_536;
const PAGE_CACHE: usize = 64;
const DIRECTORY_RANGE_PAGES: usize = 8;
/// Most bytes that a file on a server keeps for later.
const CACHE_BYTES: usize = 8 << 20;
/// Most bytes of the directory to hold during a scan, beyond what is needed at the moment.
const DIRECTORY_BYTES: usize = 32 << 20;
const MAX_READS: usize = 65_536;
const MAX_LEAF_RECORDS: usize = 131_072;
// Previously inadmissible large objects use the existing writer's contiguous
// group-major payload order, checked from bounded neighbor descriptors.
const MAX_LARGE_GROUPED_LEAF_RECORDS: usize = 16_777_216;
pub const VERIFY_WORKING_BYTES: usize = 128 << 20;
const SCHEMA: &str = "native_grid_planar_compensated_v1";
const MAX_PREDICTOR_SCRATCH: usize = 256 * 256 * 8;

fn band_payload_layout() -> String {
    "band".into()
}
fn payload_layout_is_band(value: &str) -> bool {
    value == "band"
}
fn validate_payload_layout(value: &str) -> Result<()> {
    ensure!(
        ["band", "row_group_v1"].contains(&value),
        "unsupported SKV payload layout"
    );
    Ok(())
}

fn no_predictor() -> String {
    "none".into()
}
fn auto_predictor() -> String {
    "auto".into()
}
fn predictor_is_none(value: &str) -> bool {
    value == "none"
}
fn validate_predictor(value: &str) -> Result<()> {
    ensure!(
        ["none", "byte_delta_v1"].contains(&value),
        "unsupported SKV predictor"
    );
    Ok(())
}
fn validate_compile_predictor(value: &str) -> Result<()> {
    ensure!(
        ["auto", "none", "byte_delta_v1"].contains(&value),
        "unsupported SKV predictor"
    );
    Ok(())
}

fn serialize_chunk_edge<S>(value: &usize, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    if *value == 0 {
        serializer.serialize_str("auto")
    } else {
        serializer.serialize_u64(*value as u64)
    }
}

fn deserialize_chunk_edge<'de, D>(deserializer: D) -> std::result::Result<usize, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct ChunkEdgeVisitor;
    impl<'de> serde::de::Visitor<'de> for ChunkEdgeVisitor {
        type Value = usize;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("64, 128, 256, or \"auto\"")
        }
        fn visit_str<E: serde::de::Error>(self, v: &str) -> std::result::Result<usize, E> {
            if v == "auto" {
                Ok(0)
            } else {
                Err(E::custom(
                    "SKV chunk edge must be 64, 128, 256, or \"auto\"",
                ))
            }
        }
        fn visit_u64<E: serde::de::Error>(self, v: u64) -> std::result::Result<usize, E> {
            match v {
                64 | 128 | 256 => Ok(v as usize),
                _ => Err(E::custom(
                    "SKV chunk edge must be 64, 128, 256, or \"auto\"",
                )),
            }
        }
    }
    deserializer.deserialize_any(ChunkEdgeVisitor)
}

fn resolve_chunk_edge(requested: usize, grid: &Grid, raw_metadata: &RawRasterMetadata) -> usize {
    if requested != 0 {
        return requested;
    }
    let multi_band = raw_metadata.bands.len() >= 2;
    let multi_byte = raw_metadata
        .bands
        .iter()
        .any(|b| b.scalar_type.byte_width() >= 2);
    let large_enough = grid.width > 512 && grid.height > 512;
    if multi_band && multi_byte && large_enough {
        128
    } else {
        256
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct CompileOptions {
    /// Leaf chunk edge in pixels (`64`, `128`, `256`), or `0` / `"auto"` (default) to pick
    /// `128` for multi-band multi-byte rasters larger than 512x512 px and `256` otherwise.
    #[serde(
        serialize_with = "serialize_chunk_edge",
        deserialize_with = "deserialize_chunk_edge"
    )]
    pub chunk_edge: usize,
    pub band_group: usize,
    pub payload_layout: String,
    pub codec: String,
    pub predictor: String,
    pub compression_level: u32,
    pub summaries: bool,
    pub working_bytes: usize,
    pub max_output_bytes: u64,
}
impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            chunk_edge: 0,
            band_group: 4,
            payload_layout: band_payload_layout(),
            codec: "deflate".into(),
            predictor: auto_predictor(),
            compression_level: 3,
            summaries: true,
            working_bytes: 64 << 20,
            max_output_bytes: 2 * 1024 * 1024 * 1024,
        }
    }
}
impl CompileOptions {
    fn validate(&self) -> Result<()> {
        validate_payload_layout(&self.payload_layout)?;
        validate_compile_predictor(&self.predictor)?;
        ensure!(
            [0, 64, 128, 256].contains(&self.chunk_edge),
            "SKV chunk edge must be 64, 128, 256, or auto"
        );
        ensure!(
            (1..=64).contains(&self.band_group),
            "SKV band group must be1..64"
        );
        ensure!(
            ["none", "deflate"].contains(&self.codec.as_str()) && self.compression_level <= 9,
            "unsupported SKV codec or compression level"
        );
        ensure!(
            (16 << 20..=256 << 20).contains(&self.working_bytes),
            "SKV compiler memory must be16..256MiB"
        );
        ensure!(
            self.max_output_bytes >= BOOTSTRAP as u64 && self.max_output_bytes <= MAX_OBJECT,
            "SKV output limit exceeds v0 object budget"
        );
        Ok(())
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct HierarchyDescription {
    tile_edge: usize,
    levels: Vec<(usize, usize, usize)>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Header {
    version: u32,
    grid: Grid,
    raw_metadata: RawRasterMetadata,
    chunk_edge: usize,
    band_group: usize,
    #[serde(
        default = "band_payload_layout",
        skip_serializing_if = "payload_layout_is_band"
    )]
    payload_layout: String,
    codec: String,
    #[serde(default = "no_predictor", skip_serializing_if = "predictor_is_none")]
    predictor: String,
    compression_level: u32,
    summaries: bool,
    hierarchy: HierarchyDescription,
    numerical_schema: String,
    build_id: String,
    original_source_id: String,
    original_identity: Option<Value>,
    logical_digest: String,
    directory_digest: String,
    summary_disabled_reason: Option<String>,
}
impl Header {
    fn feature_flags(&self) -> u32 {
        u32::from(self.summaries)
            | if self.predictor == "byte_delta_v1" {
                2
            } else {
                0
            }
            | if self.raw_metadata.source_overview.is_some() {
                4
            } else {
                0
            }
            | if self.grouped() { 8 } else { 0 }
    }
    fn grouped(&self) -> bool {
        self.payload_layout == "row_group_v1"
    }
    /// Membership uses the worst full-tile shape, so clipped edge tiles have
    /// identical band groups and a smaller packet. Types may differ only when
    /// their original scalar byte widths agree; no values are converted.
    fn band_group_bounds(&self, band: usize) -> Result<(usize, usize)> {
        ensure!(band < self.bands(), "SKV group band out of bounds");
        if !self.grouped() {
            return Ok((band, 1));
        }
        let mut first = 0;
        while first < self.bands() {
            let scalar = self.raw_metadata.bands[first].scalar_type.byte_width();
            let cap = (group::MAX_BYTES / (self.chunk_edge * self.chunk_edge * (scalar + 1)))
                .min(self.band_group);
            ensure!(cap > 0, "SKV scalar cannot fit a grouped packet");
            let count = self.raw_metadata.bands[first..]
                .iter()
                .take(cap)
                .take_while(|b| b.scalar_type.byte_width() == scalar)
                .count();
            if band < first + count {
                return Ok((first, count));
            }
            first += count;
        }
        anyhow::bail!("SKV group membership missing")
    }
    fn canonical_group(&self, id: usize) -> Result<(usize, usize)> {
        let node = id / self.bands();
        let (first, count) = self.band_group_bounds(id % self.bands())?;
        Ok((node * self.bands() + first, count))
    }
    fn groups_per_tile(&self) -> Result<usize> {
        let mut first = 0;
        let mut groups = 0;
        while first < self.bands() {
            first += self.band_group_bounds(first)?.1;
            groups += 1;
        }
        Ok(groups)
    }
    fn layout(&self) -> SummaryLayout {
        SummaryLayout {
            tile_edge: self.hierarchy.tile_edge,
            levels: self.hierarchy.levels.clone(),
        }
    }
    fn bands(&self) -> usize {
        self.raw_metadata.bands.len()
    }
    fn leaves(&self) -> usize {
        self.grid.width.div_ceil(self.chunk_edge) * self.grid.height.div_ceil(self.chunk_edge)
    }
    fn ordered_large_payloads(&self) -> bool {
        self.leaves().saturating_mul(self.bands()) > MAX_LEAF_RECORDS
    }
    /// Canonical physical neighbors in the existing grouped writer schedule.
    /// No allocation proportional to raster extent or band count is required.
    fn physical_neighbors(&self, id: usize) -> Result<(Option<usize>, Option<usize>)> {
        ensure!(self.grouped(), "ordered payload validation requires groups");
        let node = id / self.bands();
        let (first, count) = self.band_group_bounds(id % self.bands())?;
        ensure!(
            node < self.leaves() && id % self.bands() == first,
            "ordered payload descriptor is not a canonical leaf"
        );
        let previous = if node > 0 {
            Some((node - 1) * self.bands() + first)
        } else if first > 0 {
            let (prior, _) = self.band_group_bounds(first - 1)?;
            Some((self.leaves() - 1) * self.bands() + prior)
        } else {
            None
        };
        let next = if node + 1 < self.leaves() {
            Some((node + 1) * self.bands() + first)
        } else if first + count < self.bands() {
            Some(first + count)
        } else {
            None
        };
        Ok((previous, next))
    }
    fn records(&self) -> Result<usize> {
        self.layout()
            .records()?
            .checked_mul(self.bands())
            .context("SKV record count overflow")
    }
    fn pages(&self) -> Result<usize> {
        Ok(self.records()?.div_ceil(RECORDS_PER_PAGE))
    }
    fn data_offset(&self) -> Result<u64> {
        (self.pages()? as u64)
            .checked_mul(PAGE as u64)
            .and_then(|n| n.checked_add(BOOTSTRAP as u64))
            .context("SKV directory size overflow")
    }
    fn validate(&self) -> Result<()> {
        validate_payload_layout(&self.payload_layout)?;
        validate_predictor(&self.predictor)?;
        ensure!(
            self.version == 0 && self.numerical_schema == SCHEMA,
            "unsupported SKV interpretation version"
        );
        self.grid.validate()?;
        ensure!(
            [64, 128, 256].contains(&self.chunk_edge)
                && self.chunk_edge == self.hierarchy.tile_edge,
            "invalid SKV chunk shape"
        );
        ensure!(
            (1..=64).contains(&self.bands()) && (1..=64).contains(&self.band_group),
            "invalid SKV band count/group"
        );
        ensure!(
            ["none", "deflate"].contains(&self.codec.as_str()) && self.compression_level <= 9,
            "unsupported SKV codec"
        );
        ensure!(
            self.raw_metadata.source_band_count >= self.bands()
                && self.raw_metadata.source_band_count <= 65_536
                && self
                    .raw_metadata
                    .source_overview
                    .is_none_or(|level| level < 64)
                && ["Area", "Point", "unspecified"]
                    .contains(&self.raw_metadata.pixel_convention.as_str()),
            "invalid SKV source metadata"
        );
        let mut seen = std::collections::BTreeSet::new();
        for band in &self.raw_metadata.bands {
            ensure!(
                f64::from_bits(band.scale_f64_bits).is_finite()
                    && f64::from_bits(band.offset_f64_bits).is_finite(),
                "invalid SKV scale/offset"
            );
            ensure!(
                band.unit.as_ref().is_none_or(|s| s.len() <= 1024)
                    && band.description.len() <= 4096
                    && band.mask_flags & !15 == 0
                    && band.original_band_index < self.raw_metadata.source_band_count
                    && seen.insert(band.original_band_index),
                "invalid SKV band interpretation"
            );
        }
        self.layout().validate(&self.grid)?;
        ensure!(
            self.hierarchy.levels == SummaryLayout::new(&self.grid, self.chunk_edge, true)?.levels,
            "SKV hierarchy must include every native-grid parent level"
        );
        ensure!(
            self.leaves()
                .checked_mul(self.bands())
                .is_some_and(|n| n <= MAX_LEAF_RECORDS
                    || (self.grouped() && n <= MAX_LARGE_GROUPED_LEAF_RECORDS)),
            "SKV v0 exceeds131072 independent typed leaf chunks or16777216 ordered grouped chunks"
        );
        for value in [&self.build_id, &self.logical_digest, &self.directory_digest] {
            ensure!(
                value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()),
                "invalid SKV digest"
            );
        }
        ensure!(
            self.original_source_id.len() <= 1024
                && self
                    .summary_disabled_reason
                    .as_ref()
                    .is_none_or(|s| s.len() <= 256),
            "SKV provenance exceeds budget"
        );
        ensure!(
            self.data_offset()? <= MAX_OBJECT,
            "SKV directory exceeds object budget"
        );
        Ok(())
    }
}
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(
        bytes[at..at + 4]
            .try_into()
            .expect("fixed checked structure"),
    )
}
fn u64_at(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(
        bytes[at..at + 8]
            .try_into()
            .expect("fixed checked structure"),
    )
}
fn put_u32(bytes: &mut [u8], at: usize, n: u32) {
    bytes[at..at + 4].copy_from_slice(&n.to_le_bytes());
}
fn put_u64(bytes: &mut [u8], at: usize, n: u64) {
    bytes[at..at + 8].copy_from_slice(&n.to_le_bytes());
}
fn encode(input: &[u8], codec: u32, level: u32, cancel: &AtomicBool) -> Result<Vec<u8>> {
    check_cancel(cancel)?;
    if codec == 0 {
        return Ok(input.to_vec());
    }
    ensure!(codec == 1, "unsupported SKV codec");
    TL_ZLIB_COMPRESS.with(|cell| -> Result<Vec<u8>> {
        let mut slot = cell.borrow_mut();
        let comp = match slot.as_mut() {
            Some((lvl, c)) if *lvl == level => {
                c.reset();
                c
            }
            _ => {
                *slot = Some((level, flate2::Compress::new(Compression::new(level), true)));
                &mut slot.as_mut().expect("initialized compressor").1
            }
        };
        let mut output = Vec::with_capacity(input.len().min(65_536) + 64);
        for part in input.chunks(65_536) {
            let mut pos = 0usize;
            while pos < part.len() {
                check_cancel(cancel)?;
                if output.capacity() - output.len() < 1024 {
                    output.reserve(16_384);
                }
                let in_before = comp.total_in();
                comp.compress_vec(&part[pos..], &mut output, flate2::FlushCompress::None)
                    .context("SKV deflate compression error")?;
                let step = (comp.total_in() - in_before) as usize;
                pos += step;
                if step == 0 && output.capacity() == output.len() {
                    output.reserve(16_384);
                }
            }
        }
        loop {
            check_cancel(cancel)?;
            if output.capacity() - output.len() < 256 {
                output.reserve(4096);
            }
            match comp
                .compress_vec(&[], &mut output, flate2::FlushCompress::Finish)
                .context("SKV deflate finish error")?
            {
                flate2::Status::StreamEnd => break,
                flate2::Status::Ok | flate2::Status::BufError => {
                    output.reserve(16_384);
                }
            }
        }
        check_cancel(cancel)?;
        Ok(output)
    })
}
fn decode(input: &[u8], codec: u32, expected: usize, cancel: &AtomicBool) -> Result<Vec<u8>> {
    Ok(decode_report(input, codec, expected, cancel)?.0)
}
fn decode_report(
    input: &[u8],
    codec: u32,
    expected: usize,
    cancel: &AtomicBool,
) -> Result<(Vec<u8>, usize)> {
    let mut output = Vec::new();
    let peak = decode_report_into(input, codec, expected, &mut output, cancel)?;
    Ok((output, peak))
}
fn decode_report_into(
    input: &[u8],
    codec: u32,
    expected: usize,
    output: &mut Vec<u8>,
    cancel: &AtomicBool,
) -> Result<usize> {
    check_cancel(cancel)?;
    ensure!(expected <= 4 << 20, "SKV decoded block exceeds limit");
    if codec == 0 {
        ensure!(input.len() == expected, "SKV uncompressed length mismatch");
        output.clear();
        output.extend_from_slice(input);
        return Ok(0);
    }
    ensure!(codec == 1, "unsupported SKV codec");
    #[cfg(feature = "fast-codecs")]
    {
        native_deflate::decode_zlib_into(input, expected, output, cancel)
    }
    #[cfg(not(feature = "fast-codecs"))]
    {
        decode_in_rust_into(input, expected, output, cancel)?;
        Ok(0)
    }
}
// To compare the decoders with each other in tests.
#[cfg(test)]
#[allow(dead_code)]
fn decode_in_rust(input: &[u8], expected: usize, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    decode_in_rust_into(input, expected, &mut output, cancel)?;
    Ok(output)
}
#[cfg(any(not(feature = "fast-codecs"), test))]
fn decode_in_rust_into(
    input: &[u8],
    expected: usize,
    output: &mut Vec<u8>,
    cancel: &AtomicBool,
) -> Result<()> {
    output.clear();
    check_cancel(cancel)?;
    ensure!(
        !input.is_empty() && expected <= 4 << 20,
        "invalid SKV compressed block"
    );
    let target = expected.max(1);
    if output.capacity() < target {
        output.reserve_exact(target - output.capacity());
    }
    output.resize(expected, 0);
    TL_ZLIB_DECOMPRESS.with(|cell| -> Result<()> {
        let mut decomp = cell.borrow_mut();
        decomp.reset(true);
        let mut in_pos = 0usize;
        let mut out_pos = 0usize;
        loop {
            check_cancel(cancel).inspect_err(|_| output.clear())?;
            let in_end = (in_pos + 65_536).min(input.len());
            let out_end = (out_pos + 65_536).min(expected);
            let in_before = decomp.total_in();
            let out_before = decomp.total_out();
            let mut probe = [0u8; 1];
            let dst: &mut [u8] = if out_pos < out_end {
                &mut output[out_pos..out_end]
            } else {
                &mut probe[..]
            };
            let status = decomp
                .decompress(&input[in_pos..in_end], dst, flate2::FlushDecompress::None)
                .map_err(|_| {
                    output.clear();
                    anyhow::anyhow!("invalid SKV compressed block")
                })?;
            check_cancel(cancel).inspect_err(|_| output.clear())?;
            let used_in = (decomp.total_in() - in_before) as usize;
            let used_out = (decomp.total_out() - out_before) as usize;
            if out_pos == expected && used_out > 0 {
                output.clear();
                anyhow::bail!("SKV decompression length overflow");
            }
            in_pos += used_in;
            out_pos += used_out;
            match status {
                flate2::Status::StreamEnd => break,
                flate2::Status::Ok => {
                    if used_in == 0 && used_out == 0 {
                        output.clear();
                        anyhow::bail!("invalid SKV compressed block");
                    }
                }
                flate2::Status::BufError => {
                    output.clear();
                    anyhow::bail!("invalid SKV compressed block");
                }
            }
        }
        if out_pos != expected || in_pos != input.len() {
            output.clear();
            anyhow::bail!("SKV decompressed length or trailing codec bytes mismatch");
        }
        Ok(())
    })
}

/// Fast SWAR check whether every byte in `mask` is nonzero (all pixels unmasked).
/// Allows `TypedBandView` to take the unmasked SIMD span reduction path cleanly.
#[inline]
fn all_mask_nonzero(mask: &[u8]) -> bool {
    const LO: u64 = 0x0101_0101_0101_0101;
    const HI: u64 = 0x8080_8080_8080_8080;
    let chunks = mask.chunks_exact(8);
    let rem = chunks.remainder();
    for c in chunks {
        let w = u64::from_ne_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
        if (w.wrapping_sub(LO) & !w & HI) != 0 {
            return false;
        }
    }
    rem.iter().all(|&b| b != 0)
}

thread_local! {
    static TL_DELTA_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static TL_SKV_IO_SCRATCH: RefCell<(Vec<u8>, Vec<u8>)> = const { RefCell::new((Vec::new(), Vec::new())) };
    static TL_ZLIB_COMPRESS: RefCell<Option<(u32, flate2::Compress)>> = const { RefCell::new(None) };
    #[cfg(any(not(feature = "fast-codecs"), test))]
    static TL_ZLIB_DECOMPRESS: RefCell<flate2::Decompress> = RefCell::new(flate2::Decompress::new(true));
}

/// Reversible byte-only transform of the sample prefix. The stored mask suffix
/// is untouched. Planes span the actual tile; each actual row resets its delta.
/// One heap sample buffer is at most 524,288 bytes, already covered by the
/// reader's 8MiB scratch reservation and the compiler's extra 4MiB allowance.
#[allow(clippy::too_many_arguments)]
fn byte_delta(
    payload: &mut [u8],
    sample_bytes: usize,
    width: usize,
    height: usize,
    scalar_bytes: usize,
    inverse: bool,
    cancel: &AtomicBool,
) -> Result<usize> {
    check_cancel(cancel)?;
    ensure!(
        (1..=256).contains(&width)
            && (1..=256).contains(&height)
            && [1, 2, 4, 8].contains(&scalar_bytes),
        "invalid SKV predictor shape"
    );
    let cells = width
        .checked_mul(height)
        .context("SKV predictor size overflow")?;
    ensure!(
        cells.checked_mul(scalar_bytes) == Some(sample_bytes)
            && sample_bytes <= MAX_PREDICTOR_SCRATCH
            && sample_bytes.checked_add(cells) == Some(payload.len()),
        "SKV predictor sample/mask length mismatch"
    );
    if inverse {
        let samples = &mut payload[..sample_bytes];
        if scalar_bytes == 1 {
            for row in 0..height {
                if row & 31 == 0 {
                    check_cancel(cancel)?;
                }
                let start = row * width;
                crate::io::geotiff_native::prefix_sum_bytes_stride1(
                    &mut samples[start..start + width],
                );
            }
            check_cancel(cancel)?;
            return Ok(sample_bytes);
        }
        TL_DELTA_SCRATCH.with(|cell| -> Result<()> {
            let mut scratch = cell.borrow_mut();
            if scratch.len() < sample_bytes {
                scratch.resize(sample_bytes, 0);
            }
            let dst = &mut scratch[..sample_bytes];
            match scalar_bytes {
                2 => {
                    let (p0, p1) = samples.split_at(cells);
                    crate::io::geotiff_native::prefix_sum_and_unshuffle_2_planes(
                        p0, p1, width, height, dst,
                    );
                }
                4 => {
                    let (p0, rest) = samples.split_at(cells);
                    let (p1, rest) = rest.split_at(cells);
                    let (p2, p3) = rest.split_at(cells);
                    crate::io::geotiff_native::prefix_sum_and_unshuffle_4_planes(
                        p0, p1, p2, p3, width, height, dst,
                    );
                }
                _ => {
                    for plane in 0..scalar_bytes {
                        let pbase = plane * cells;
                        for row in 0..height {
                            if row & 31 == 0 {
                                check_cancel(cancel)?;
                            }
                            let start = pbase + row * width;
                            crate::io::geotiff_native::prefix_sum_bytes_stride1(
                                &mut samples[start..start + width],
                            );
                        }
                    }
                    for idx in 0..cells {
                        let base = idx * scalar_bytes;
                        for plane in 0..scalar_bytes {
                            dst[base + plane] = samples[plane * cells + idx];
                        }
                    }
                }
            }
            samples.copy_from_slice(dst);
            Ok(())
        })?;
        check_cancel(cancel)?;
        return Ok(sample_bytes);
    }
    // Forward transform (compile): zero-allocation thread-local scratch + vectorized row delta.
    let samples = &mut payload[..sample_bytes];
    TL_DELTA_SCRATCH.with(|cell| -> Result<()> {
        let mut scratch = cell.borrow_mut();
        if scratch.len() < sample_bytes {
            scratch.resize(sample_bytes, 0);
        }
        let dst = &mut scratch[..sample_bytes];
        if scalar_bytes == 1 {
            for row in 0..height {
                if row & 31 == 0 {
                    check_cancel(cancel)?;
                }
                let start = row * width;
                let src_row = &samples[start..start + width];
                let dst_row = &mut dst[start..start + width];
                dst_row[0] = src_row[0];
                for x in 1..width {
                    dst_row[x] = src_row[x].wrapping_sub(src_row[x - 1]);
                }
            }
        } else {
            let mut row_planes = [[0u8; 256]; 8];
            for row in 0..height {
                if row & 15 == 0 {
                    check_cancel(cancel)?;
                }
                let row_start = row * width;
                let src_row =
                    &samples[row_start * scalar_bytes..(row_start + width) * scalar_bytes];
                match scalar_bytes {
                    2 => {
                        for x in 0..width {
                            row_planes[0][x] = src_row[x * 2];
                            row_planes[1][x] = src_row[x * 2 + 1];
                        }
                    }
                    4 => {
                        for x in 0..width {
                            let b = x * 4;
                            row_planes[0][x] = src_row[b];
                            row_planes[1][x] = src_row[b + 1];
                            row_planes[2][x] = src_row[b + 2];
                            row_planes[3][x] = src_row[b + 3];
                        }
                    }
                    _ => {
                        for x in 0..width {
                            let b = x * scalar_bytes;
                            for p in 0..scalar_bytes {
                                row_planes[p][x] = src_row[b + p];
                            }
                        }
                    }
                }
                for plane in 0..scalar_bytes {
                    let plane_start = plane * cells + row_start;
                    let p_src = &row_planes[plane][..width];
                    let p_dst = &mut dst[plane_start..plane_start + width];
                    p_dst[0] = p_src[0];
                    for x in 1..width {
                        p_dst[x] = p_src[x].wrapping_sub(p_src[x - 1]);
                    }
                }
            }
        }
        samples.copy_from_slice(dst);
        Ok(())
    })?;
    check_cancel(cancel)?;
    Ok(sample_bytes)
}
fn encode_header(header: &Header, length: u64, cancel: &AtomicBool) -> Result<Vec<u8>> {
    header.validate()?;
    let metadata = serde_json::to_vec(header)?;
    ensure!(
        metadata.len() <= MAX_METADATA,
        "SKV metadata exceeds decoded limit"
    );
    let encoded = encode(&metadata, 1, 3, cancel)?;
    ensure!(
        encoded.len() <= BOOTSTRAP - 96,
        "SKV metadata exceeds bounded bootstrap"
    );
    let mut bytes = vec![0; BOOTSTRAP];
    bytes[..8].copy_from_slice(MAGIC);
    put_u32(&mut bytes, 12, header.feature_flags());
    put_u32(&mut bytes, 16, BOOTSTRAP as u32);
    put_u32(&mut bytes, 20, 1);
    put_u32(&mut bytes, 24, encoded.len() as u32);
    put_u32(&mut bytes, 28, metadata.len() as u32);
    put_u64(&mut bytes, 32, length);
    put_u64(&mut bytes, 40, BOOTSTRAP as u64);
    put_u64(&mut bytes, 48, header.pages()? as u64);
    put_u64(&mut bytes, 56, header.data_offset()?);
    bytes[64..64 + encoded.len()].copy_from_slice(&encoded);
    let digest = blake3::hash(&bytes[..BOOTSTRAP - 32]);
    bytes[BOOTSTRAP - 32..].copy_from_slice(digest.as_bytes());
    Ok(bytes)
}
fn decode_header(bytes: &[u8], length: u64, cancel: &AtomicBool) -> Result<Header> {
    ensure!(
        bytes.len() == BOOTSTRAP && &bytes[..8] == MAGIC,
        "not a complete SKV v0 bootstrap"
    );
    ensure!(
        blake3::hash(&bytes[..BOOTSTRAP - 32]).as_bytes() == &bytes[BOOTSTRAP - 32..],
        "SKV bootstrap checksum mismatch"
    );
    ensure!(
        u32_at(bytes, 8) == 0
            && u32_at(bytes, 12) & !15 == 0
            && u32_at(bytes, 16) == BOOTSTRAP as u32
            && u32_at(bytes, 20) == 1
            && u64_at(bytes, 32) == length
            && length <= MAX_OBJECT
            && u64_at(bytes, 40) == BOOTSTRAP as u64,
        "unsupported SKV version/features/length"
    );
    let (encoded, decoded) = (u32_at(bytes, 24) as usize, u32_at(bytes, 28) as usize);
    ensure!(
        encoded > 0 && encoded <= BOOTSTRAP - 96 && decoded > 0 && decoded <= MAX_METADATA,
        "SKV metadata allocation bound exceeded"
    );
    ensure!(
        bytes[64 + encoded..BOOTSTRAP - 32].iter().all(|&b| b == 0),
        "noncanonical SKV bootstrap padding"
    );
    let header: Header =
        serde_json::from_slice(&decode(&bytes[64..64 + encoded], 1, decoded, cancel)?)?;
    header.validate()?;
    ensure!(
        header.pages()? as u64 == u64_at(bytes, 48)
            && header.data_offset()? == u64_at(bytes, 56)
            && header.data_offset()? <= length
            && header.feature_flags() == u32_at(bytes, 12),
        "SKV directory/header disagreement"
    );
    Ok(header)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct LocalStatStamp {
    len: u64,
    modified: SystemTime,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
    #[cfg(unix)]
    ctime: i64,
    #[cfg(unix)]
    ctime_nsec: i64,
}

impl LocalStatStamp {
    fn from_meta(stat: &fs::Metadata) -> Result<Self> {
        ensure!(stat.is_file(), "SKV source must be a regular file");
        let modified = stat.modified()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Ok(Self {
                len: stat.len(),
                modified,
                dev: stat.dev(),
                ino: stat.ino(),
                ctime: stat.ctime(),
                ctime_nsec: stat.ctime_nsec(),
            })
        }
        #[cfg(not(unix))]
        {
            Ok(Self {
                len: stat.len(),
                modified,
            })
        }
    }
}

enum Store {
    Local {
        file: OpenFile,
        path: PathBuf,
        signature: String,
        stamp: LocalStatStamp,
        length: u64,
    },
    Remote(Arc<Remote>),
}
/// A file on a server.
struct Remote {
    source: Mutex<RangeSource>,
    /// What a scan reads next, by its place in the file.
    ahead: Downloads<Bytes, Vec<u8>>,
    /// Parts of the directory that a scan needs again and again.
    directory: Mutex<VecDeque<Arc<dyn Any + Send + Sync>>>,
}
impl Remote {
    fn new(mut source: RangeSource) -> Self {
        source.limit_cache(CACHE_BYTES);
        Self {
            ahead: Downloads::new(source.permits()),
            source: Mutex::new(source),
            directory: Mutex::new(VecDeque::new()),
        }
    }
    fn source(&self) -> MutexGuard<'_, RangeSource> {
        self.source.lock().unwrap_or_else(PoisonError::into_inner)
    }
    fn directory(&self) -> MutexGuard<'_, VecDeque<Arc<dyn Any + Send + Sync>>> {
        self.directory
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
    /// Hold parts of the directory instead of those that nobody needed for the longest time.
    fn keep_directory(&self, held: &Held) {
        let mut directory = self.directory();
        for answer in held {
            directory.retain(|kept| !std::ptr::addr_eq(Arc::as_ptr(kept), Arc::as_ptr(answer)));
            directory.push_back(Arc::clone(answer));
        }
        let size = |answer: &Arc<dyn Any + Send + Sync>| {
            answer.downcast_ref::<Vec<u8>>().map_or(0, Vec::len)
        };
        let mut all: usize = directory.iter().map(size).sum();
        while all > DIRECTORY_BYTES
            && let Some(answer) = directory.pop_front()
        {
            all -= size(&answer);
        }
    }
    fn read(&self, offset: u64, length: u64, cancel: &AtomicBool) -> Result<Vec<u8>> {
        if let Some((bytes, place)) = self.ahead.find(&(offset, length)) {
            self.source().check_valid()?;
            return Ok(bytes[place].to_vec());
        }
        self.source().read_range_cancellable(offset, length, cancel)
    }
}
// SKV serving is self-contained. GeoTIFF mask/PAM siblings do not participate
// in this generation pin, and neither source paths nor credentials are exposed.
fn local_signature_for(path: &Path, stat: &fs::Metadata) -> Result<String> {
    ensure!(stat.is_file(), "SKV source must be a regular file");
    let mut digest = Sha256::new();
    digest.update(path.as_os_str().as_encoded_bytes());
    digest.update(stat.len().to_le_bytes());
    digest.update(format!("{:?}", stat.modified()?).as_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        digest.update(stat.dev().to_le_bytes());
        digest.update(stat.ino().to_le_bytes());
        digest.update(stat.ctime().to_le_bytes());
        digest.update(stat.ctime_nsec().to_le_bytes());
    }
    Ok(format!("skv-local-stat-sha256:{:x}", digest.finalize()))
}
impl Store {
    fn local(path: &str) -> Result<Self> {
        let path = fs::canonicalize(path).context("SKV source not found")?;
        let meta = fs::metadata(&path)?;
        let signature = local_signature_for(&path, &meta)?;
        let stamp = LocalStatStamp::from_meta(&meta)?;
        let file = File::open(&path)?;
        let length = file.metadata()?.len();
        ensure!(
            length >= BOOTSTRAP as u64 && length <= MAX_OBJECT,
            "SKV object length exceeds limit"
        );
        let store = Self::Local {
            file: OpenFile::new(&path, file),
            path,
            signature,
            stamp,
            length,
        };
        store.verify_local()?;
        Ok(store)
    }
    fn length(&self) -> u64 {
        match self {
            Self::Local { length, .. } => *length,
            Self::Remote(remote) => remote.source().length,
        }
    }
    fn verify_local(&self) -> Result<()> {
        if let Self::Local {
            path,
            stamp,
            file,
            length,
            ..
        } = self
        {
            let opened = LocalStatStamp::from_meta(&file.get()?.metadata()?)?;
            let current = LocalStatStamp::from_meta(&fs::metadata(path)?)?;
            ensure!(
                current == *stamp && opened == *stamp && opened.len == *length,
                "SKV serving object changed"
            );
        }
        Ok(())
    }
    fn verify(&mut self) -> Result<()> {
        match self {
            Self::Local { .. } => self.verify_local(),
            Self::Remote(remote) => remote.source().verify_remote(),
        }
    }
    fn read(&mut self, offset: u64, length: usize, cancel: &AtomicBool) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        ensure!(
            length > 0
                && length <= 4 << 20
                && offset
                    .checked_add(length as u64)
                    .is_some_and(|n| n <= self.length()),
            "SKV range out of bounds"
        );
        self.verify_local()?;
        let bytes = match self {
            Self::Local { file, .. } => {
                let (mut v, file) = (vec![0; length], file.get()?);
                for (i, chunk) in v.chunks_mut(65_536).enumerate() {
                    check_cancel(cancel)?;
                    read_exact_at(&file, offset + 65_536 * i as u64, chunk)?;
                }
                v
            }
            Self::Remote(remote) => remote.read(offset, length as u64, cancel)?,
        };
        check_cancel(cancel)?;
        self.verify_local()?;
        Ok(bytes)
    }
    fn diagnostics(&self) -> Value {
        match self {
            Self::Local { .. } => json!({"kind":"local","authority":"pinned_file_stat"}),
            Self::Remote(_) => json!({"kind":"http","authority":"strong_etag_conditional_ranges",
                "metrics":self.remote_metrics()}),
        }
    }
    fn generation(&self) -> String {
        match self {
            Self::Local { signature, .. } => signature.clone(),
            Self::Remote(remote) => remote.source().source_id.clone(),
        }
    }
    fn remote_metrics(&self) -> Option<crate::io::RemoteMetrics> {
        match self {
            Self::Remote(remote) => Some(remote.source().metrics.clone()),
            _ => None,
        }
    }
    fn raw_range_limit(&self) -> usize {
        match self {
            Self::Local { .. } => 4 << 20,
            Self::Remote(remote) => remote.source().range_byte_limit().min(4 << 20) as usize,
        }
    }
    fn directory_range_pages(&self) -> usize {
        match self {
            Self::Local { .. } => 1,
            Self::Remote(remote) => {
                (remote.source().range_byte_limit() as usize / PAGE).min(DIRECTORY_RANGE_PAGES)
            }
        }
    }
}
#[derive(Serialize)]
struct ReadRecord {
    kind: &'static str,
    offset: u64,
    length: usize,
    start_ms: f64,
    duration_ms: f64,
}
#[derive(Default, Serialize)]
struct Metrics {
    logical_reads: usize,
    logical_bytes: u64,
    bootstrap_bytes: u64,
    directory_bytes: u64,
    raw_encoded_bytes: u64,
    raw_decoded_bytes: u64,
    decoder_calls: usize,
    coalesced_raw_ranges: usize,
    coalesced_raw_chunks: usize,
    materialized_cells: u64,
    copied_bytes: u64,
    interval_insert_shift_bytes: u64,
    page_cache_hits: usize,
    directory_pages_prefetched: usize,
    page_cache_evictions: usize,
    page_cache_peak_bytes: usize,
    summary_states_read: usize,
    decode_ms: f64,
    libdeflate_context_peak_bytes: usize,
    group_unpack_ms: f64,
    /// Fused sample/mask extraction, optional inverse predictor and final copy.
    /// Separate from the unfused full-verification component timers.
    group_restore_ms: f64,
    predictor_decode_ms: f64,
    predictor_scratch_peak_bytes: usize,
    metadata_decode_ms: f64,
    normalization_ms: f64,
    /// Normalized source-window instrumentation; typed raw reads do not increment these.
    native_window_calls: u64,
    native_normalized_written_bytes: u64,
    native_row_scratch_peak_bytes: usize,
    native_window_cells: u64,
    native_raw_intermediate_allocated_bytes: u64,
    native_output_allocated_bytes: u64,
    native_window_validation_ms: f64,
    boundary_prefetch_calls: usize,
    boundary_prefetch_admissions: usize,
    boundary_prefetch_ranges: usize,
    boundary_prefetch_encoded_bytes: u64,
    boundary_prefetch_planned_request_savings: usize,
    boundary_prefetch_plan_ms: f64,
    boundary_prefetch_fetch_ms: f64,
    boundary_prefetch_scratch_bound_bytes: usize,
    boundary_prefetch_demand_cache_charge_peak_bytes: usize,
    read_ms: f64,
    verified_whole_file_bytes: u64,
    records: Vec<ReadRecord>,
}
struct ReaderState {
    store: Store,
    metrics: Metrics,
    pages: VecDeque<(usize, Vec<u8>)>,
    /// Sorted by begin; fixed capacity makes the retained allocation explicit.
    /// Most sequential reads append. Unordered reads use a bounded binary-search
    /// insertion; the payload layout itself is unchanged.
    intervals: Vec<(u64, u64, usize)>,
    started: Instant,
    /// How many reads a query can make. A scan reads each part of the file a few times at most, so
    /// it needs no limit.
    logical_read_limit: usize,
    /// How many reads there were before this query.
    earlier_reads: usize,
    scans: usize,
    exhaustive_ordered_verify: bool,
}
impl Drop for ReaderState {
    fn drop(&mut self) {
        if self.pages.is_empty() {
            return;
        }
        let batch: Vec<Vec<u8>> = self
            .pages
            .drain(..)
            .map(|(_, buf)| buf)
            .filter(|buf| buf.capacity() > 0)
            .collect();
        recycle_skv_band_buffers(batch);
    }
}
impl ReaderState {
    fn begin_query(&mut self) {
        self.earlier_reads = self.metrics.logical_reads;
    }
    /// How many reads this query has made.
    fn reads(&self) -> usize {
        self.metrics.logical_reads - self.earlier_reads
    }
    /// Whether so many more reads are within the limit.
    fn admits(&self, reads: usize) -> bool {
        self.scans > 0 || self.reads().saturating_add(reads) <= self.logical_read_limit
    }
    fn read(
        &mut self,
        kind: &'static str,
        offset: u64,
        length: usize,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        ensure!(self.admits(1), "SKV logical read budget exceeded");
        let start = Instant::now();
        let begin_ms = self.started.elapsed().as_secs_f64() * 1000.;
        let value = self.store.read(offset, length, cancel)?;
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        self.metrics.logical_reads += 1;
        self.metrics.logical_bytes += length as u64;
        self.metrics.read_ms += elapsed;
        match kind {
            "bootstrap" => self.metrics.bootstrap_bytes += length as u64,
            "directory" => self.metrics.directory_bytes += length as u64,
            "raw" => self.metrics.raw_encoded_bytes += length as u64,
            _ => {}
        }
        if self.metrics.records.len() < 4096 {
            self.metrics.records.push(ReadRecord {
                kind,
                offset,
                length,
                start_ms: begin_ms,
                duration_ms: elapsed,
            });
        }
        Ok(value)
    }
}
// Bounded lookahead descriptors. Physical ordering is independent of
// native output band order and mathematical contribution order.
#[allow(dead_code)]
struct Pending {
    out_index: usize,
    band: usize,
    id: usize,
    bounds: [usize; 4],
    record: [u8; RECORD],
}
fn selected_group_members(grouped: bool, entry: &Pending, remaining: &[Pending]) -> usize {
    if grouped {
        let leader = u64_at(&entry.record, 112);
        1 + remaining
            .iter()
            .take_while(|e| u64_at(&e.record, 112) == leader)
            .count()
    } else {
        1
    }
}
fn pending_range_fits(
    offset: u64,
    length: usize,
    count: usize,
    next: &Pending,
    members: usize,
    limit: usize,
) -> bool {
    u64_at(&next.record, 0) == offset + length as u64
        && length.saturating_add(u32_at(&next.record, 8) as usize) <= limit
        && count + members <= 256
}
/// Process-wide bounded freelist of warm decoded SKV band buffers.
///
/// Ephemeral `SkvSource` handles (such as single `zonal_stats` calls run on worker threads
/// like Python's `skarve-call` or Rayon workers) allocate several MiB of decoded band chunks
/// from non-main allocator arenas and drop them all at once when the call completes. Returning
/// `4–8 MiB` directly to a glibc non-main arena triggers `heap_trim() -> madvise(MADV_DONTNEED)`
/// whenever no live allocation pins the top of the sub-heap, creating bimodal minor-page-fault
/// swings on identical inputs. Recycling those buffers in a small `PerProcess` pool (capped at
/// the scale of one `SkvTileCache` plus in-flight worker bands, lazily grown only to what callers
/// actually decode) keeps warm pages mapped across calls without raising peak RSS or leaking
/// mutex state across `fork()`.
const SKV_BAND_POOL_BYTES: usize = 12 << 20;
const SKV_BAND_POOL_MAX_BUFFERS: usize = 512;
const SKV_BAND_POOL_MAX_ITEM_BYTES: usize = 4 << 20;

#[derive(Default)]
struct SkvBandBufferPool {
    buffers: VecDeque<Vec<u8>>,
    total_capacity: usize,
}

impl SkvBandBufferPool {
    fn take(&mut self, min_cap: usize, max_cap: usize) -> Option<Vec<u8>> {
        let mut best_idx = None;
        let mut best_cap = usize::MAX;
        for (idx, buf) in self.buffers.iter().enumerate().rev() {
            let cap = buf.capacity();
            if cap == min_cap {
                best_idx = Some(idx);
                break;
            }
            if cap >= min_cap && cap <= max_cap && cap < best_cap {
                best_idx = Some(idx);
                best_cap = cap;
            }
        }
        let idx = best_idx?;
        let buf = self.buffers.remove(idx)?;
        self.total_capacity = self.total_capacity.saturating_sub(buf.capacity());
        Some(buf)
    }

    fn put(&mut self, buf: Vec<u8>) {
        let cap = buf.capacity();
        if cap == 0 || cap > SKV_BAND_POOL_MAX_ITEM_BYTES {
            return;
        }
        while self.total_capacity.saturating_add(cap) > SKV_BAND_POOL_BYTES
            || self.buffers.len() >= SKV_BAND_POOL_MAX_BUFFERS
        {
            let Some(evicted) = self.buffers.pop_front() else {
                break;
            };
            self.total_capacity = self.total_capacity.saturating_sub(evicted.capacity());
        }
        if self.total_capacity.saturating_add(cap) <= SKV_BAND_POOL_BYTES {
            self.total_capacity += cap;
            self.buffers.push_back(buf);
        }
    }
}

static SKV_BAND_POOL: crate::per_process::PerProcess<Mutex<SkvBandBufferPool>> =
    crate::per_process::PerProcess::new();

fn take_skv_band_buffer(min_cap: usize, max_cap: usize) -> Vec<u8> {
    let mut pool = SKV_BAND_POOL
        .get()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    pool.take(min_cap, max_cap)
        .unwrap_or_else(|| Vec::with_capacity(min_cap))
}

fn take_or_recycle_tl_band_buffer(
    recycled: &mut Vec<u8>,
    min_cap: usize,
    max_cap: usize,
) -> Vec<u8> {
    let cap = recycled.capacity();
    if cap >= min_cap && cap <= max_cap {
        return std::mem::take(recycled);
    }
    let leftover = std::mem::take(recycled);
    let mut pool = SKV_BAND_POOL
        .get()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if leftover.capacity() > 0 {
        pool.put(leftover);
    }
    pool.take(min_cap, max_cap)
        .unwrap_or_else(|| Vec::with_capacity(min_cap))
}

fn recycle_skv_band_buffer(buf: Vec<u8>) {
    let cap = buf.capacity();
    if cap == 0 || cap > SKV_BAND_POOL_MAX_ITEM_BYTES {
        return;
    }
    let mut pool = SKV_BAND_POOL
        .get()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    pool.put(buf);
}

fn recycle_skv_band_buffers(batch: Vec<Vec<u8>>) {
    if batch.is_empty() {
        return;
    }
    let mut pool = SKV_BAND_POOL
        .get()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for buf in batch {
        pool.put(buf);
    }
}

struct SkvDecodedBand {
    /// Contiguous `[samples_le (sample_bytes), mask (cells)]`.
    data: Vec<u8>,
    sample_bytes: usize,
    has_mask: bool,
}

impl Drop for SkvDecodedBand {
    fn drop(&mut self) {
        let buf = std::mem::take(&mut self.data);
        if buf.capacity() > 0 {
            recycle_skv_band_buffer(buf);
        }
    }
}

#[derive(Default)]
struct SkvTileCache {
    entries: VecDeque<(usize, Arc<SkvDecodedBand>)>,
    resident_bytes: usize,
    in_flight: HashSet<usize>,
}

impl Drop for SkvTileCache {
    fn drop(&mut self) {
        if self.entries.is_empty() {
            return;
        }
        let mut batch = Vec::with_capacity(self.entries.len());
        for (_, band) in self.entries.drain(..) {
            if let Ok(mut inner) = Arc::try_unwrap(band) {
                let buf = std::mem::take(&mut inner.data);
                if buf.capacity() > 0 {
                    batch.push(buf);
                }
            }
        }
        recycle_skv_band_buffers(batch);
    }
}

impl SkvTileCache {
    const MAX_ENTRIES: usize = 1024;

    fn get(&mut self, id: usize) -> Option<Arc<SkvDecodedBand>> {
        let pos = self.entries.iter().position(|(k, _)| *k == id)?;
        let entry = self.entries.remove(pos).unwrap();
        let val = Arc::clone(&entry.1);
        self.entries.push_back(entry);
        Some(val)
    }

    fn insert(&mut self, id: usize, band: Arc<SkvDecodedBand>, limit: usize) -> Option<Vec<u8>> {
        let charge = band.data.len().saturating_add(64);
        if limit == 0 || charge > limit {
            return None;
        }
        let mut recycled = None;
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == id) {
            let old = self.entries.remove(pos).unwrap();
            self.resident_bytes = self.resident_bytes.saturating_sub(old.1.data.len() + 64);
            if let Ok(mut inner) = Arc::try_unwrap(old.1) {
                recycled = Some(std::mem::take(&mut inner.data));
            }
        }
        while self.resident_bytes + charge > limit || self.entries.len() >= Self::MAX_ENTRIES {
            if let Some(old) = self.entries.pop_front() {
                self.resident_bytes = self.resident_bytes.saturating_sub(old.1.data.len() + 64);
                if recycled.is_none()
                    && let Ok(mut inner) = Arc::try_unwrap(old.1)
                {
                    recycled = Some(std::mem::take(&mut inner.data));
                }
            } else {
                break;
            }
        }
        self.resident_bytes += charge;
        self.entries.push_back((id, band));
        recycled
    }
}

pub struct SkvSource {
    header: Header,
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    mapping: Vec<usize>,
    layout: SummaryLayout,
    state: Mutex<ReaderState>,
    tile_cache: Mutex<SkvTileCache>,
    tile_cache_notify: Condvar,
    tile_cache_cap: usize,
    invalidated: AtomicBool,
    summaries: bool,
    boundary_read_ahead: bool,
    root_digest: String,
    retained: usize,
    descriptor: Value,
    fused_open: bool,
    fresh_remote_open: AtomicBool,
    remote_location: Option<String>,
}
impl SkvSource {
    pub fn open(spec: &SourceSpec, cancel: &AtomicBool) -> Result<Self> {
        check_cancel(cancel)?;
        crate::source::validate_source_spec(spec)?;
        if crate::http::is_url(&spec.location) {
            if let Some(snapshot) = spec.http.load_header_cache()? {
                ensure!(
                    snapshot.format == crate::header_cache::HeaderFormat::Skv,
                    "cached header format ({}) does not match SKV source",
                    snapshot.format.as_str()
                );
                let source = RangeSource::register_from_header_cache(
                    &spec.location,
                    RemoteLimits::from(&spec.http),
                    Arc::new(AtomicBool::new(false)),
                    &spec.http,
                    &snapshot,
                    spec.identity
                        .as_ref()
                        .and_then(|identity| identity.etag.as_deref()),
                    cancel,
                )?;
                return Self::open_registered(spec, cancel, source);
            }
            let (source, prefix) = RangeSource::register_configured_prefix(
                &spec.location,
                RemoteLimits::from(&spec.http),
                Arc::new(AtomicBool::new(false)),
                Some(&spec.http),
                BOOTSTRAP,
                spec.identity
                    .as_ref()
                    .and_then(|identity| identity.etag.as_deref()),
                cancel,
            )?;
            let store = Store::Remote(Arc::new(Remote::new(source)));
            Self::from_store_with_prefix(spec, store, cancel, Some(prefix))
        } else {
            Self::from_store(spec, Store::local(&spec.location)?, cancel)
        }
    }
    pub(crate) fn open_registered(
        spec: &SourceSpec,
        cancel: &AtomicBool,
        source: RangeSource,
    ) -> Result<Self> {
        let store = Store::Remote(Arc::new(Remote::new(source)));
        Self::from_store(spec, store, cancel)
    }
    fn from_store(spec: &SourceSpec, store: Store, cancel: &AtomicBool) -> Result<Self> {
        Self::from_store_with_prefix(spec, store, cancel, None)
    }
    fn from_store_with_prefix(
        spec: &SourceSpec,
        store: Store,
        cancel: &AtomicBool,
        prefix: Option<RegistrationPrefix>,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        crate::source::validate_source_spec(spec)?;
        ensure!(
            spec.variable.is_none() && spec.overview.is_none() && spec.longitude_shift == 0,
            "SKV does not support source reinterpretation selectors"
        );
        let length = store.length();
        let mut state = ReaderState {
            store,
            metrics: Metrics {
                records: Vec::with_capacity(4096),
                ..Metrics::default()
            },
            pages: VecDeque::with_capacity(PAGE_CACHE),
            intervals: Vec::new(),
            logical_read_limit: MAX_READS,
            earlier_reads: 0,
            scans: 0,
            exhaustive_ordered_verify: false,
            started: prefix.as_ref().map_or_else(Instant::now, |p| p.started),
        };
        let bytes = if let Some(prefix) = prefix {
            ensure!(
                prefix.bytes.len() == BOOTSTRAP,
                "SKV bootstrap length mismatch"
            );
            // The initial GET was charged by RangeSource. Consume its owned bytes
            // once even with cache0, and record the same logical bootstrap read.
            state.metrics.logical_reads = 1;
            state.metrics.logical_bytes = BOOTSTRAP as u64;
            state.metrics.bootstrap_bytes = BOOTSTRAP as u64;
            state.metrics.read_ms = prefix.duration_ms;
            state.metrics.records.push(ReadRecord {
                kind: "bootstrap",
                offset: 0,
                length: BOOTSTRAP,
                start_ms: 0.,
                duration_ms: prefix.duration_ms,
            });
            prefix.bytes
        } else {
            state.read("bootstrap", 0, BOOTSTRAP, cancel)?
        };
        let metadata_started = Instant::now();
        let header = decode_header(&bytes, length, cancel)?;
        state.metrics.metadata_decode_ms = metadata_started.elapsed().as_secs_f64() * 1000.;
        let root_digest = blake3::hash(&bytes).to_hex().to_string();
        if let Some(crs) = &spec.crs {
            ensure!(
                crs == &header.grid.crs,
                "SKV CRS override conflicts with stored grid"
            );
        }
        if let Some(identity) = &spec.identity {
            ensure!(
                identity.byte_length == length
                    && identity.sha256.len() == 64
                    && identity.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
                "SKV content identity mismatch"
            );
            if let Store::Remote(remote) = &state.store {
                if let Some(etag) = &identity.etag {
                    ensure!(*etag == remote.source().etag, "SKV expected ETag mismatch");
                }
                if identity.policy == VerificationPolicy::TrustedManifest {
                    ensure!(
                        identity.etag.is_some(),
                        "remote SKV trusted manifest requires ETag"
                    );
                }
            }
            if identity.policy == VerificationPolicy::Verify {
                let mut hash = Sha256::new();
                let mut offset = 0;
                while offset < length {
                    let n = (length - offset).min(spec.http.max_range_bytes.min(4 << 20)) as usize;
                    ensure!(n > 0, "invalid SKV verification range limit");
                    hash.update(state.read("verification", offset, n, cancel)?);
                    offset += n as u64;
                }
                ensure!(
                    format!("{:x}", hash.finalize()) == identity.sha256.to_ascii_lowercase(),
                    "SKV content SHA256 mismatch"
                );
                state.metrics.verified_whole_file_bytes = length;
            }
        }
        let mapping = spec
            .bands
            .clone()
            .unwrap_or_else(|| (0..header.bands()).collect());
        ensure!(
            !mapping.is_empty()
                && mapping.len() <= 64
                && mapping
                    .iter()
                    .enumerate()
                    .all(|(i, b)| *b < header.bands() && !mapping[..i].contains(b)),
            "invalid SKV band mapping"
        );
        let raw_metadata = RawRasterMetadata {
            bands: mapping
                .iter()
                .map(|&i| header.raw_metadata.bands[i].clone())
                .collect(),
            pixel_convention: header.raw_metadata.pixel_convention.clone(),
            source_band_count: header.raw_metadata.source_band_count,
            source_overview: header.raw_metadata.source_overview,
        };
        // Versions before the rounding in `nodata_as_stored` counted these cells as data, in the
        // masks and in the summaries. Later versions never write such a NoData value.
        for (band, info) in mapping.iter().zip(&raw_metadata.bands) {
            if let Some(nodata) = info.nodata_f64_bits.map(f64::from_bits) {
                ensure!(
                    nodata.is_nan() || nodata == nodata_as_stored(nodata, info.scalar_type),
                    "SKV band {band} was compiled with its NoData value {nodata} counted as data; compile the snapshot again from the original raster"
                );
            }
        }
        let (serving_identity, identity_authority) = if let Some(identity) = &spec.identity {
            (
                json!({"content_sha256":identity.sha256.to_ascii_lowercase(),"byte_length":length}),
                if identity.policy == VerificationPolicy::Verify {
                    "verified_content_sha256"
                } else {
                    "explicit_trusted_manifest_sha256"
                },
            )
        } else {
            (
                json!({"generation":state.store.generation(),"byte_length":length}),
                "serving_object_generation",
            )
        };
        let source_key=blake3::hash(&serde_json::to_vec(&json!({"bootstrap_blake3":root_digest,"band_mapping":mapping,"serving_identity":serving_identity}))?).to_hex().to_string();
        let metadata = RasterMetadata {
            grid: header.grid.clone(),
            source_id: format!("skv-v0-source:{source_key}"),
            bands: raw_metadata
                .bands
                .iter()
                .map(|b| BandMetadata {
                    data_type: format!("{:?}", b.scalar_type),
                    nodata: b.nodata_f64_bits.map(f64::from_bits),
                    scale: f64::from_bits(b.scale_f64_bits),
                    offset: f64::from_bits(b.offset_f64_bits),
                    unit: b.unit.clone(),
                    block_size: (header.chunk_edge, header.chunk_edge),
                })
                .collect(),
        };
        let descriptor = json!({"format":"skv_v0","root_blake3":root_digest,"build_id":header.build_id,
            "logical_digest":header.logical_digest,"serving_length":length,"band_mapping":mapping,
            "interpretation":"skarve_normalized_f64_v1","serving_identity":serving_identity,"identity_authority":identity_authority,
            "bootstrap_digest_scope":"bootstrap_only_not_a_merkle_root","cold_integrity":"serving_generation_and_independent_page_payload_checksums",
            "whole_content_sha256_verified":state.metrics.verified_whole_file_bytes==length});
        let layout = header.layout();
        let summaries = header.summaries && spec.use_summaries;
        // Finite Rust-owned capacities: transfer payloads are separately charged
        // by RangeSource; header/decoded metadata and client state have a2MiB
        // reserve. Per-read buffers are additional in read_buffer_bound.
        let interval_capacity = if header.ordered_large_payloads() {
            MAX_LEAF_RECORDS
        } else {
            header.leaves() * header.groups_per_tile()?
        };
        let is_remote = matches!(state.store, Store::Remote(_));
        let downloads = if is_remote { spec.http.cache_bytes } else { 0 };
        let base_retained = downloads
            .min(CACHE_BYTES)
            .saturating_add(PAGE_CACHE * (PAGE + std::mem::size_of::<(usize, Vec<u8>)>()))
            .saturating_add(interval_capacity * std::mem::size_of::<(u64, u64, usize)>())
            .saturating_add(4096 * std::mem::size_of::<ReadRecord>())
            .saturating_add(MAX_READS * std::mem::size_of::<crate::io::RemoteRange>())
            .saturating_add(2 << 20);
        ensure!(
            base_retained <= crate::source::NATIVE_SOURCE_RETAINED_BYTES,
            "SKV retained source capacity exceeds admission"
        );
        let tile_cache_cap = if is_remote {
            0
        } else {
            crate::source::NATIVE_SOURCE_RETAINED_BYTES
                .saturating_sub(base_retained)
                .min(8 << 20)
        };
        let retained = base_retained.saturating_add(tile_cache_cap);
        state.intervals = Vec::with_capacity(interval_capacity);
        let fused = is_remote && (spec.http.fused_open || spec.http.has_header_cache());
        let remote_location = is_remote
            .then(|| crate::header_cache::canonical_cache_key(&spec.location).ok())
            .flatten();
        Ok(Self {
            header,
            metadata,
            raw_metadata,
            mapping,
            layout,
            state: Mutex::new(state),
            tile_cache: Mutex::new(SkvTileCache::default()),
            tile_cache_notify: Condvar::new(),
            tile_cache_cap,
            invalidated: AtomicBool::new(false),
            summaries,
            boundary_read_ahead: spec.http.boundary_read_ahead,
            root_digest,
            retained,
            descriptor,
            fused_open: fused,
            fresh_remote_open: AtomicBool::new(fused),
            remote_location,
        })
    }
    /// The file and what is known about it. Only one thread has it at a time, so a caller must not
    /// call this again before it has dropped the guard.
    fn state(&self) -> MutexGuard<'_, ReaderState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// The file, if it is on a server.
    fn remote(&self) -> Option<Arc<Remote>> {
        match &self.state().store {
            Store::Remote(remote) => Some(Arc::clone(remote)),
            Store::Local { .. } => None,
        }
    }
    /// Read, checksum-verify, decode, and cache one local non-grouped SKV band chunk with
    /// single-flight deduplication across concurrent workers.
    fn read_or_cache_local_band(
        &self,
        id: usize,
        bi: usize,
        w: usize,
        h: usize,
        cancel: &AtomicBool,
    ) -> Result<(Arc<SkvDecodedBand>, bool, f64)> {
        struct InFlightGuard<'a> {
            cache: &'a Mutex<SkvTileCache>,
            notify: &'a Condvar,
            id: usize,
            active: bool,
        }
        impl Drop for InFlightGuard<'_> {
            fn drop(&mut self) {
                if self.active {
                    let mut cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
                    cache.in_flight.remove(&self.id);
                    drop(cache);
                    self.notify.notify_all();
                }
            }
        }

        let mut guard = if self.tile_cache_cap > 0 {
            let mut cache = self
                .tile_cache
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            loop {
                check_cancel(cancel)?;
                if let Some(hit) = cache.get(id) {
                    return Ok((hit, false, 0.0));
                }
                if cache.in_flight.contains(&id) {
                    let (next_cache, _) = self
                        .tile_cache_notify
                        .wait_timeout(cache, Duration::from_millis(50))
                        .unwrap_or_else(PoisonError::into_inner);
                    cache = next_cache;
                    continue;
                }
                cache.in_flight.insert(id);
                break InFlightGuard {
                    cache: &self.tile_cache,
                    notify: &self.tile_cache_notify,
                    id,
                    active: true,
                };
            }
        } else {
            InFlightGuard {
                cache: &self.tile_cache,
                notify: &self.tile_cache_notify,
                id,
                active: false,
            }
        };

        let rec = self.record(id, cancel)?;
        let info = &self.raw_metadata.bands[bi];
        let scalar = info.scalar_type.byte_width();
        let off = u64_at(&rec, 0);
        let enc_len = u32_at(&rec, 8) as usize;
        let expected = u32_at(&rec, 12) as usize;
        let sample_bytes = u64_at(&rec, 16) as usize;
        let codec = u32_at(&rec, 24);
        let is_delta = self.header.predictor == "byte_delta_v1";
        let t0 = Instant::now();
        let (decoded, has_mask, ctx_peak) =
            TL_SKV_IO_SCRATCH.with(|cell| -> Result<(Vec<u8>, bool, usize)> {
                let mut scratch = cell.borrow_mut();
                let (encoded, recycled) = &mut *scratch;
                encoded.resize(enc_len, 0);
                let handle = {
                    let mut state = self.state();
                    // Another worker can start while this one decodes.
                    // Admit and charge the read under the same lock, then perform pread lock-free.
                    ensure!(state.admits(1), "SKV read budget exceeded");
                    let Store::Local { file, .. } = &state.store else {
                        unreachable!()
                    };
                    let handle = file.get()?;
                    state.metrics.logical_reads += 1;
                    state.metrics.logical_bytes += enc_len as u64;
                    state.metrics.raw_encoded_bytes += enc_len as u64;
                    handle
                };
                read_exact_at(&handle, off, encoded)?;
                let hash = payload_hash(&self.header, id, &rec, encoded)?;
                ensure!(
                    hash.as_bytes() == &rec[32..64],
                    "SKV payload checksum mismatch"
                );
                let (decoded, has_mask, ctx_peak) = if is_delta && (scalar == 2 || scalar == 4) {
                    TL_DELTA_SCRATCH.with(|dcell| -> Result<(Vec<u8>, bool, usize)> {
                        let mut raw_buf = dcell.borrow_mut();
                        let peak =
                            decode_report_into(encoded, codec, expected, &mut raw_buf, cancel)?;
                        let cells = w.checked_mul(h).context("SKV predictor size overflow")?;
                        ensure!(
                            (1..=256).contains(&w)
                                && (1..=256).contains(&h)
                                && cells.checked_mul(scalar) == Some(sample_bytes)
                                && sample_bytes <= MAX_PREDICTOR_SCRATCH
                                && sample_bytes.checked_add(cells) == Some(raw_buf.len()),
                            "SKV predictor sample/mask length mismatch"
                        );
                        let has_mask = !all_mask_nonzero(&raw_buf[sample_bytes..]);
                        let store_len = if has_mask { expected } else { sample_bytes };
                        let mut decoded = take_or_recycle_tl_band_buffer(
                            recycled,
                            store_len,
                            store_len.saturating_mul(2),
                        );
                        if decoded.len() != store_len {
                            decoded.resize(store_len, 0);
                        }
                        let samples_in = &raw_buf[..sample_bytes];
                        let samples_out = &mut decoded[..sample_bytes];
                        if scalar == 4 {
                            let (p0, rest) = samples_in.split_at(cells);
                            let (p1, rest) = rest.split_at(cells);
                            let (p2, p3) = rest.split_at(cells);
                            crate::io::geotiff_native::prefix_sum_and_unshuffle_4_planes(
                                p0,
                                p1,
                                p2,
                                p3,
                                w,
                                h,
                                samples_out,
                            );
                        } else {
                            let (p0, p1) = samples_in.split_at(cells);
                            crate::io::geotiff_native::prefix_sum_and_unshuffle_2_planes(
                                p0,
                                p1,
                                w,
                                h,
                                samples_out,
                            );
                        }
                        if has_mask {
                            decoded[sample_bytes..].copy_from_slice(&raw_buf[sample_bytes..]);
                        }
                        check_cancel(cancel)?;
                        Ok((decoded, has_mask, peak))
                    })?
                } else {
                    let mut decoded = take_or_recycle_tl_band_buffer(
                        recycled,
                        expected,
                        expected.saturating_mul(2),
                    );
                    let peak = decode_report_into(encoded, codec, expected, &mut decoded, cancel)?;
                    if is_delta {
                        byte_delta(&mut decoded, sample_bytes, w, h, scalar, true, cancel)?;
                    }
                    let has_mask = !all_mask_nonzero(&decoded[sample_bytes..]);
                    if !has_mask {
                        decoded.truncate(sample_bytes);
                    }
                    (decoded, has_mask, peak)
                };
                Ok((decoded, has_mask, ctx_peak))
            })?;
        let rms = t0.elapsed().as_secs_f64() * 1000.0;
        let mat_cells = expected.saturating_sub(sample_bytes) as u64;
        {
            let mut state = self.state();
            state.metrics.decode_ms += rms;
            state.metrics.libdeflate_context_peak_bytes =
                state.metrics.libdeflate_context_peak_bytes.max(ctx_peak);
            state.metrics.decoder_calls += usize::from(codec != 0);
            state.metrics.raw_decoded_bytes += expected as u64;
            state.metrics.materialized_cells += mat_cells;
        }
        let arc = Arc::new(SkvDecodedBand {
            data: decoded,
            sample_bytes,
            has_mask,
        });
        if self.tile_cache_cap > 0 {
            let mut cache = self
                .tile_cache
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let evicted = cache.insert(id, Arc::clone(&arc), self.tile_cache_cap);
            cache.in_flight.remove(&id);
            guard.active = false;
            drop(cache);
            self.tile_cache_notify.notify_all();
            if let Some(evicted) = evicted {
                let displaced = TL_SKV_IO_SCRATCH
                    .with(|cell| std::mem::replace(&mut cell.borrow_mut().1, evicted));
                if displaced.capacity() > 0 {
                    recycle_skv_band_buffer(displaced);
                }
            }
        }
        Ok((arc, true, rms))
    }
    fn guarded<T>(&self, operation: impl FnOnce() -> Result<T>) -> Result<T> {
        ensure!(
            !self.invalidated.load(Ordering::Relaxed),
            "SKV reader invalidated; close and reopen"
        );
        let result = operation();
        if result.is_err() {
            self.invalidated.store(true, Ordering::Relaxed);
        }
        result
    }
    fn bounds(&self, node: usize) -> Result<[usize; 4]> {
        self.layout.bounds(&self.header.grid, node)
    }
    fn descriptor(&self, id: usize, cancel: &AtomicBool) -> Result<[u8; RECORD]> {
        check_cancel(cancel)?;
        ensure!(
            id < self.header.records()?,
            "SKV record index out of bounds"
        );
        let page_id = id / RECORDS_PER_PAGE;
        let mut state = self.state();
        let page = if let Some(position) = state.pages.iter().position(|(n, _)| *n == page_id) {
            state.metrics.page_cache_hits += 1;
            state.pages.remove(position).expect("checked page position")
        } else {
            let cap = state.store.directory_range_pages();
            ensure!(cap > 0, "SKV directory page exceeds range limit");
            let first = page_id / cap * cap;
            let count = cap.min(self.header.pages()? - first);
            let bytes = state.read(
                "directory",
                BOOTSTRAP as u64 + first as u64 * PAGE as u64,
                count * PAGE,
                cancel,
            )?;
            // Validate every fetched neighbor before publishing any page. No
            // raw bytes are fetched, and record-level checks still happen only
            // for the requested record below. Sparse access can overread pages.
            for (i, page) in bytes.chunks_exact(PAGE).enumerate() {
                check_cancel(cancel)?;
                validate_page(&self.header, first + i, page)?;
            }
            check_cancel(cancel)?;
            state.metrics.directory_pages_prefetched += count - 1;
            for (i, page) in bytes.chunks_exact(PAGE).enumerate() {
                let fetched = first + i;
                let mut buf =
                    if let Some(position) = state.pages.iter().position(|(n, _)| *n == fetched) {
                        state
                            .pages
                            .remove(position)
                            .expect("checked page position")
                            .1
                    } else if state.pages.len() == PAGE_CACHE {
                        state.metrics.page_cache_evictions += 1;
                        state.pages.pop_front().expect("page cache is non-empty").1
                    } else {
                        take_skv_band_buffer(PAGE, PAGE.saturating_mul(2))
                    };
                buf.clear();
                buf.extend_from_slice(page);
                state.pages.push_back((fetched, buf));
            }
            state.metrics.page_cache_peak_bytes = state
                .metrics
                .page_cache_peak_bytes
                .max(state.pages.len() * PAGE);
            let position = state
                .pages
                .iter()
                .position(|(n, _)| *n == page_id)
                .expect("requested page belongs to validated directory range");
            state.pages.remove(position).expect("checked page position")
        };
        let at = 16 + (id % RECORDS_PER_PAGE) * RECORD;
        let bytes: [u8; RECORD] = page.1[at..at + RECORD].try_into()?;
        if state.pages.len() == PAGE_CACHE {
            if let Some((_, evicted)) = state.pages.pop_front() {
                recycle_skv_band_buffer(evicted);
            }
            state.metrics.page_cache_evictions += 1;
        }
        state.pages.push_back(page);
        state.metrics.page_cache_peak_bytes = state
            .metrics
            .page_cache_peak_bytes
            .max(state.pages.len() * PAGE);
        validate_record(&self.header, id, &bytes, state.store.length())?;
        Ok(bytes)
    }
    fn record(&self, id: usize, cancel: &AtomicBool) -> Result<[u8; RECORD]> {
        let bytes = self.descriptor(id, cancel)?;
        let mut state = self.state();
        if id / self.header.bands() < self.header.leaves() {
            let (leader, _) = self.header.canonical_group(id)?;
            if self.header.grouped() && id != leader {
                // A nonleader cannot invent another range with the same group
                // identity. Authenticate its descriptor against the canonical
                // record; only that leader enters the physical interval set.
                drop(state);
                let canonical = self.record(leader, cancel)?;
                ensure!(
                    bytes[..28] == canonical[..28]
                        && bytes[32..64] == canonical[32..64]
                        && bytes[112..] == canonical[112..],
                    "SKV group alias differs from canonical leader"
                );
                return Ok(bytes);
            }
            let (begin, end) = (
                u64_at(&bytes, 0),
                u64_at(&bytes, 0) + u32_at(&bytes, 8) as u64,
            );
            if self.header.ordered_large_payloads() {
                let length = state.store.length();
                drop(state);
                let (previous, next) = self.header.physical_neighbors(id)?;
                let expected_begin = if let Some(prior) = previous {
                    let record = self.descriptor(prior, cancel)?;
                    u64_at(&record, 0)
                        .checked_add(u32_at(&record, 8) as u64)
                        .context("SKV prior payload end overflow")?
                } else {
                    self.header.data_offset()?
                };
                let expected_end = if let Some(next) = next {
                    u64_at(&self.descriptor(next, cancel)?, 0)
                } else {
                    length
                };
                ensure!(
                    begin == expected_begin && end == expected_end,
                    "SKV ordered payload gap or overlap"
                );
                state = self.state();
                // A complete audit checks every adjacency, which proves global
                // contiguity. Partial serving also retains the historical
                // cross-visited overlap check in a fixed-capacity set; exhaustion
                // fails closed rather than dropping evidence or growing memory.
                if state.exhaustive_ordered_verify {
                    return Ok(bytes);
                }
            }
            match state
                .intervals
                .binary_search_by_key(&begin, |entry| entry.0)
            {
                Ok(position) => ensure!(
                    state.intervals[position] == (begin, end, id),
                    "overlapping SKV payload records"
                ),
                Err(position) => {
                    ensure!(
                        position == 0 || state.intervals[position - 1].1 <= begin,
                        "overlapping SKV payload records"
                    );
                    ensure!(
                        position == state.intervals.len() || end <= state.intervals[position].0,
                        "overlapping SKV payload records"
                    );
                    if state.intervals.len() == state.intervals.capacity()
                        && self.header.ordered_large_payloads()
                    {
                        // The neighbors of each payload are checked as well, and so is its content,
                        // which goes with its number. That goes on without the ones from before.
                        state.intervals.clear();
                        state.intervals.push((begin, end, id));
                        return Ok(bytes);
                    }
                    ensure!(
                        state.intervals.len() < state.intervals.capacity(),
                        "SKV visited interval budget exceeded"
                    );
                    state.metrics.interval_insert_shift_bytes += ((state.intervals.len()
                        - position)
                        * std::mem::size_of::<(u64, u64, usize)>())
                        as u64;
                    state.intervals.insert(position, (begin, end, id));
                }
            }
        }
        Ok(bytes)
    }
    fn payload(&self, id: usize, record: &[u8; RECORD], cancel: &AtomicBool) -> Result<Vec<u8>> {
        let encoded =
            self.state()
                .read("raw", u64_at(record, 0), u32_at(record, 8) as usize, cancel)?;
        self.decode_payload(id, record, &encoded, cancel)
    }
    fn decode_payload(
        &self,
        id: usize,
        record: &[u8; RECORD],
        encoded: &[u8],
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        let mut decoded = self.decode_packet(id, record, encoded, cancel)?;
        if self.header.grouped() {
            return self.group_member(id, record, &decoded, cancel);
        }
        self.inverse_band(id, record, &mut decoded, cancel)?;
        Ok(decoded)
    }
    fn decode_packet(
        &self,
        id: usize,
        record: &[u8; RECORD],
        encoded: &[u8],
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        let hash = payload_hash(&self.header, id, record, encoded)?;
        ensure!(
            hash.as_bytes() == &record[32..64],
            "SKV payload checksum mismatch"
        );
        let start = Instant::now();
        let (decoded, context_peak) = decode_report(
            encoded,
            u32_at(record, 24),
            u32_at(record, 12) as usize,
            cancel,
        )?;
        let decode_ms = start.elapsed().as_secs_f64() * 1000.;
        let count = self.header.canonical_group(id)?.1;
        let mut state = self.state();
        state.metrics.decode_ms += decode_ms;
        state.metrics.libdeflate_context_peak_bytes = state
            .metrics
            .libdeflate_context_peak_bytes
            .max(context_peak);
        state.metrics.decoder_calls += usize::from(u32_at(record, 24) != 0);
        state.metrics.raw_decoded_bytes += decoded.len() as u64;
        state.metrics.materialized_cells +=
            (decoded.len() - u64_at(record, 16) as usize * count) as u64;
        Ok(decoded)
    }
    fn group_member(
        &self,
        id: usize,
        record: &[u8; RECORD],
        packed: &[u8],
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        let node = id / self.header.bands();
        let band = id % self.header.bands();
        let (leader, count) = self.header.canonical_group(id)?;
        let [x0, y0, x1, y1] = self.bounds(node)?;
        let start = Instant::now();
        let mut decoded = group::extract(
            packed,
            id - leader,
            count,
            x1 - x0,
            y1 - y0,
            self.header.raw_metadata.bands[band]
                .scalar_type
                .byte_width(),
            self.header.predictor == "byte_delta_v1",
            cancel,
        )?;
        self.state().metrics.group_unpack_ms += start.elapsed().as_secs_f64() * 1000.;
        self.inverse_band(id, record, &mut decoded, cancel)?;
        Ok(decoded)
    }
    fn inverse_band(
        &self,
        id: usize,
        record: &[u8; RECORD],
        decoded: &mut [u8],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let mut predictor_ms = 0.;
        let mut predictor_scratch = 0;
        if self.header.predictor == "byte_delta_v1" {
            let start = Instant::now();
            let node = id / self.header.bands();
            let band = id % self.header.bands();
            let [x0, y0, x1, y1] = self.layout.bounds(&self.header.grid, node)?;
            predictor_scratch = byte_delta(
                decoded,
                u64_at(record, 16) as usize,
                x1 - x0,
                y1 - y0,
                self.header.raw_metadata.bands[band]
                    .scalar_type
                    .byte_width(),
                true,
                cancel,
            )?;
            predictor_ms = start.elapsed().as_secs_f64() * 1000.;
        }
        let mut state = self.state();
        state.metrics.predictor_decode_ms += predictor_ms;
        state.metrics.predictor_scratch_peak_bytes = state
            .metrics
            .predictor_scratch_peak_bytes
            .max(predictor_scratch);
        Ok(())
    }
    fn validate_window(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        bands: &[usize],
    ) -> Result<usize> {
        ensure!(
            w > 0
                && h > 0
                && x.checked_add(w)
                    .is_some_and(|n| n <= self.metadata.grid.width)
                && y.checked_add(h)
                    .is_some_and(|n| n <= self.metadata.grid.height),
            "SKV window out of bounds"
        );
        ensure!(
            !bands.is_empty()
                && bands.len() <= self.max_read_bands()
                && bands
                    .iter()
                    .enumerate()
                    .all(|(i, b)| *b < self.mapping.len() && !bands[..i].contains(b)),
            "SKV reads require1..64 distinct mapped bands"
        );
        w.checked_mul(h).context("SKV window size overflow")
    }
    pub fn inspect_format(&self) -> Value {
        json!({"format":"skv","version":0,"unstable":true,"header":self.header,
            "root_blake3":self.root_digest,"summaries_available":self.summaries,
            "self_contained":true,"original_source_opened":false,"diagnostics":self.diagnostics()})
    }
}
fn validate_page(header: &Header, id: usize, page: &[u8]) -> Result<()> {
    ensure!(
        page.len() == PAGE
            && &page[..4] == b"SKVP"
            && page[4..6] == [0, 0]
            && u64_at(page, 8) == id as u64,
        "invalid SKV directory page"
    );
    ensure!(
        blake3::hash(&page[..PAGE - 32]).as_bytes() == &page[PAGE - 32..],
        "SKV directory checksum mismatch"
    );
    let count = (header.records()? - id * RECORDS_PER_PAGE).min(RECORDS_PER_PAGE);
    ensure!(
        u16::from_le_bytes(page[6..8].try_into()?) as usize == count
            && page[16 + count * RECORD..PAGE - 32].iter().all(|&b| b == 0),
        "SKV directory occupancy mismatch"
    );
    Ok(())
}
fn validate_record(header: &Header, id: usize, bytes: &[u8; RECORD], length: u64) -> Result<()> {
    ensure!(
        u64_at(bytes, 104) == id as u64
            && bytes[124..].iter().all(|&b| b == 0)
            && u32_at(bytes, 28) & !3 == 0,
        "SKV record id/features mismatch"
    );
    let node = id / header.bands();
    let leaf = node < header.leaves();
    ensure!(
        (u32_at(bytes, 28) & 1 != 0) == leaf,
        "SKV record kind mismatch"
    );
    let [x0, y0, x1, y1] = header.layout().bounds(&header.grid, node)?;
    let cells = (x1 - x0)
        .checked_mul(y1 - y0)
        .context("SKV record cell overflow")?;
    if leaf {
        let sample = cells
            .checked_mul(
                header.raw_metadata.bands[id % header.bands()]
                    .scalar_type
                    .byte_width(),
            )
            .context("SKV sample size overflow")?;
        let band_decoded = sample
            .checked_add(cells)
            .context("SKV chunk size overflow")?;
        let (leader, count) = header.canonical_group(id)?;
        let decoded = band_decoded
            .checked_mul(count)
            .context("SKV group length overflow")?;
        if header.grouped() {
            ensure!(
                u64_at(bytes, 112) == leader as u64
                    && u32_at(bytes, 120) == count as u32
                    && decoded <= group::MAX_BYTES,
                "SKV canonical group membership mismatch"
            );
        } else {
            ensure!(
                bytes[112..].iter().all(|&b| b == 0),
                "SKV band record has group fields"
            );
        }
        let begin = u64_at(bytes, 0);
        let encoded = u32_at(bytes, 8) as usize;
        ensure!(
            sample as u64 == u64_at(bytes, 16)
                && decoded == u32_at(bytes, 12) as usize
                && encoded > 0
                && encoded <= 4 << 20
                && (!header.grouped() || encoded <= decoded)
                && begin >= header.data_offset()?
                && begin
                    .checked_add(encoded as u64)
                    .is_some_and(|end| end <= length)
                && u32_at(bytes, 24) <= 1,
            "invalid SKV payload shape/codec/range"
        );
        if u32_at(bytes, 24) == 0 {
            ensure!(encoded == decoded, "SKV raw length mismatch");
        }
    } else {
        ensure!(
            bytes[..28].iter().all(|&b| b == 0)
                && bytes[32..64].iter().all(|&b| b == 0)
                && bytes[112..].iter().all(|&b| b == 0),
            "SKV parent contains raw payload"
        );
    }
    if u32_at(bytes, 28) & 2 != 0 {
        validated_state(
            [
                f64::from_bits(u64_at(bytes, 64)),
                f64::from_bits(u64_at(bytes, 72)),
            ],
            u64_at(bytes, 80),
            f64::from_bits(u64_at(bytes, 88)),
            f64::from_bits(u64_at(bytes, 96)),
            cells,
        )?;
    } else {
        ensure!(
            bytes[64..104].iter().all(|&b| b == 0),
            "SKV absent summary has nonzero state"
        );
    }
    ensure!(
        !header.summaries || u32_at(bytes, 28) & 2 != 0,
        "SKV declared summary missing"
    );
    Ok(())
}
fn payload_hash(
    header: &Header,
    id: usize,
    record: &[u8; RECORD],
    encoded: &[u8],
) -> Result<blake3::Hash> {
    let mut hash = blake3::Hasher::new();
    if header.grouped() {
        let (leader, count) = header.canonical_group(id)?;
        hash.update(b"SKV-row-group-v1\0");
        hash.update(&(leader as u64).to_le_bytes());
        hash.update(&(count as u32).to_le_bytes());
        hash.update(&record[12..24]);
    } else {
        hash.update(&(id as u64).to_le_bytes());
    }
    hash.update(encoded);
    Ok(hash.finalize())
}
enum WindowOutput {
    Raw(RawWindow),
    Native(Raster),
}
impl SkvSource {
    fn read_window(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        bands: &[usize],
        native: bool,
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(WindowOutput, ReadMetrics)> {
        self.guarded(|| {
            check_cancel(cancel)?;
            self.state().store.verify_local()?;
            let cells = self.validate_window(x, y, w, h, bands)?;
            ensure!(
                self.raw_read_buffer_bound(w, h, bands)? <= max_bytes,
                "SKV raw window exceeds memory budget"
            );
            let start = Instant::now();
            self.prepare_native_window([x, y, w, h], bands, cancel)?;
            let mut output = if native {
                WindowOutput::Native(native_window::allocate(
                    &self.metadata,
                    &self.raw_metadata,
                    [x, y, w, h],
                    bands,
                    cancel,
                )?)
            } else {
                WindowOutput::Raw(RawWindow {
                    width: w,
                    height: h,
                    bands: bands
                        .iter()
                        .map(|&b| RawBandWindow {
                            samples_le: vec![
                                0;
                                cells
                                    * self.raw_metadata.bands[b]
                                        .scalar_type
                                        .byte_width()
                            ],
                            mask: vec![0; cells],
                        })
                        .collect(),
                })
            };
            let mut normalization_ms = 0.;
            let edge = self.header.chunk_edge;
            let nx = self.header.grid.width.div_ceil(edge);
            let mut calls = 0;
            struct Pending {
                out_index: usize,
                band: usize,
                id: usize,
                bounds: [usize; 4],
                record: [u8; RECORD],
            }
            const MAX_PENDING: usize = 256;
            // The queue and the current tile's at most64 records coexist.
            // On64-bit targets320 *184 =58,880 bytes, bounded by64KiB.
            // Within the existing8MiB raw scratch: encoded range<=4MiB,
            // one decoded chunk<=576KiB, predictor<=512KiB, plus bounded
            // codec/HTTP/page scratch. No decoded tile is retained in this queue.
            const _: () = assert!(std::mem::size_of::<Pending>() * (MAX_PENDING + 64) <= 65_536);
            // Conservative grouped allowance: encoded span + decoded packet +
            // historical band/inverse reserves +512KiB bounded codec,
            // transport, queue and structural scratch. Transport cache capacity
            // and the directory LRU are separately retained-reserved. Neither
            // a second packet nor an unbounded compression context is retained.
            // Fused restoration now writes directly to the admitted output and
            // allocates neither historical per-band buffer; keep the cap fixed.
            const _: () = assert!(
                2 * group::MAX_BYTES + 256 * 256 * 9 + MAX_PREDICTOR_SCRATCH + (512 << 10)
                    <= 8 << 20
            );
            let mut limit = self.state().store.raw_range_limit();
            if self.header.grouped() {
                limit = limit.min(group::MAX_BYTES);
            }
            let mut pending = Vec::<Pending>::with_capacity(MAX_PENDING);
            let mut offset = 0;
            let mut length = 0usize;
            let mut flush = |pending: &mut Vec<Pending>, offset, length| -> Result<()> {
                if pending.is_empty() {
                    return Ok(());
                }
                check_cancel(cancel)?;
                let encoded = self.state().read("raw", offset, length, cancel)?;
                calls += 1;
                let physical_count = pending
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| {
                        *i == 0 || u64_at(&pending[*i - 1].record, 0) != u64_at(&e.record, 0)
                    })
                    .count();
                if physical_count > 1 {
                    let mut state = self.state();
                    state.metrics.coalesced_raw_ranges += 1;
                    state.metrics.coalesced_raw_chunks += physical_count;
                }
                let consume =
                    |entry: &Pending, decoded: &[u8], output: &mut WindowOutput| -> Result<f64> {
                        let [x0, y0, x1, y1] = entry.bounds;
                        let tw = x1 - x0;
                        let (rx0, ry0, rx1, ry1) =
                            (x.max(x0), y.max(y0), (x + w).min(x1), (y + h).min(y1));
                        let info = &self.raw_metadata.bands[entry.band];
                        let scalar = info.scalar_type.byte_width();
                        let sample_bytes = u64_at(&entry.record, 16) as usize;
                        let start = Instant::now();
                        for row in ry0..ry1 {
                            let input = (row - y0) * tw + rx0 - x0;
                            let target = (row - y) * w + rx0 - x;
                            let count = rx1 - rx0;
                            let samples = &decoded[input * scalar..(input + count) * scalar];
                            let mask = &decoded[sample_bytes + input..sample_bytes + input + count];
                            match output {
                                WindowOutput::Raw(out) => {
                                    let out = &mut out.bands[entry.out_index];
                                    out.samples_le[target * scalar..(target + count) * scalar]
                                        .copy_from_slice(samples);
                                    out.mask[target..target + count].copy_from_slice(mask);
                                    self.state().metrics.copied_bytes +=
                                        (count * (scalar + 1)) as u64;
                                }
                                WindowOutput::Native(out) => {
                                    let out = &mut out.bands[entry.out_index];
                                    native_window::normalize_row(
                                        samples,
                                        mask,
                                        info,
                                        &mut out.values[target..target + count],
                                        &mut out.valid[target..target + count],
                                        cancel,
                                    )?;
                                }
                            }
                        }
                        Ok(if matches!(output, WindowOutput::Native(_)) {
                            start.elapsed().as_secs_f64() * 1000.
                        } else {
                            0.
                        })
                    };
                let mut first = 0;
                while first < pending.len() {
                    let entry = &pending[first];
                    let at = (u64_at(&entry.record, 0) - offset) as usize;
                    let encoded = &encoded[at..at + u32_at(&entry.record, 8) as usize];
                    if self.header.grouped() {
                        let leader = self.header.canonical_group(entry.id)?.0;
                        let end = first
                            + pending[first..]
                                .iter()
                                .take_while(|e| u64_at(&e.record, 112) == leader as u64)
                                .count();
                        ensure!(end > first, "SKV pending group membership mismatch");
                        let packed =
                            self.decode_packet(entry.id, &entry.record, encoded, cancel)?;
                        let group_slice = &pending[first..end];
                        let [gx0, gy0, gx1, gy1] = entry.bounds;
                        let (_, gcount) = self.header.canonical_group(entry.id)?;
                        let gscalar = self.raw_metadata.bands[entry.band].scalar_type.byte_width();
                        let use_bulk = group_slice.len() >= 2
                            && matches!(&output, WindowOutput::Raw(_))
                            && group_slice.iter().all(|m| {
                                m.bounds == entry.bounds
                                    && self.raw_metadata.bands[m.band].scalar_type.byte_width()
                                        == gscalar
                            });
                        if use_bulk && let WindowOutput::Raw(out) = &mut output {
                            let (rx0, ry0, rx1, ry1) =
                                (x.max(gx0), y.max(gy0), (x + w).min(gx1), (y + h).min(gy1));
                            let time = Instant::now();
                            let region = group::CopyRegion {
                                source: [rx0 - gx0, ry0 - gy0, rx1 - gx0, ry1 - gy0],
                                target: [rx0 - x, ry0 - y],
                                output_shape: [w, h],
                            };
                            let members: Vec<(usize, usize)> = group_slice
                                .iter()
                                .map(|m| (m.id - leader, m.out_index))
                                .collect();
                            let copied = group::restore_group_windows_bulk(
                                &packed,
                                &members,
                                gcount,
                                gx1 - gx0,
                                gy1 - gy0,
                                gscalar,
                                self.header.predictor == "byte_delta_v1",
                                region,
                                &mut out.bands,
                                cancel,
                            )?;
                            let mut state = self.state();
                            state.metrics.group_restore_ms += time.elapsed().as_secs_f64() * 1000.;
                            state.metrics.copied_bytes += copied as u64;
                        } else {
                            for member in group_slice {
                                let [x0, y0, x1, y1] = member.bounds;
                                let (rx0, ry0, rx1, ry1) =
                                    (x.max(x0), y.max(y0), (x + w).min(x1), (y + h).min(y1));
                                let (_, count) = self.header.canonical_group(member.id)?;
                                let scalar = self.raw_metadata.bands[member.band]
                                    .scalar_type
                                    .byte_width();
                                let time = Instant::now();
                                let region = group::CopyRegion {
                                    source: [rx0 - x0, ry0 - y0, rx1 - x0, ry1 - y0],
                                    target: [rx0 - x, ry0 - y],
                                    output_shape: [w, h],
                                };
                                let copied = match &mut output {
                                    WindowOutput::Raw(out) => group::restore_member_window(
                                        &packed,
                                        member.id - leader,
                                        count,
                                        x1 - x0,
                                        y1 - y0,
                                        scalar,
                                        self.header.predictor == "byte_delta_v1",
                                        region,
                                        &mut out.bands[member.out_index],
                                        cancel,
                                    )?,
                                    WindowOutput::Native(out) => {
                                        let copied = group::restore_member_native_window(
                                            &packed,
                                            member.id - leader,
                                            count,
                                            x1 - x0,
                                            y1 - y0,
                                            &self.raw_metadata.bands[member.band],
                                            self.header.predictor == "byte_delta_v1",
                                            region,
                                            &mut out.bands[member.out_index],
                                            cancel,
                                        )?;
                                        normalization_ms += time.elapsed().as_secs_f64() * 1000.;
                                        self.state().metrics.native_row_scratch_peak_bytes =
                                            256 * 9;
                                        copied
                                    }
                                };
                                let mut state = self.state();
                                state.metrics.group_restore_ms +=
                                    time.elapsed().as_secs_f64() * 1000.;
                                state.metrics.copied_bytes += copied as u64;
                            }
                        }
                        first = end;
                    } else {
                        let decoded =
                            self.decode_payload(entry.id, &entry.record, encoded, cancel)?;
                        normalization_ms += consume(entry, &decoded, &mut output)?;
                        first += 1;
                    }
                }
                pending.clear();
                Ok(())
            };
            for ty in y / edge..=(y + h - 1) / edge {
                for tx in x / edge..=(x + w - 1) / edge {
                    let tile = ty * nx + tx;
                    let bounds = self.bounds(tile)?;
                    // Gather only records this read already needs. Sorting their
                    // physical offsets changes I/O order, never band output order
                    // or reduction order. There are at most64 selected records.
                    let mut selected = Vec::with_capacity(bands.len());
                    for (out_index, &band) in bands.iter().enumerate() {
                        let id = tile * self.header.bands() + self.mapping[band];
                        selected.push(Pending {
                            out_index,
                            band,
                            id,
                            bounds,
                            record: self.record(id, cancel)?,
                        });
                    }
                    selected.sort_unstable_by_key(|entry| u64_at(&entry.record, 0));
                    let mut selected = selected.into_iter();
                    while let Some(entry) = selected.next() {
                        let next_offset = u64_at(&entry.record, 0);
                        let next_length = u32_at(&entry.record, 8) as usize;
                        // Reserve the whole selected canonical group before
                        // appending aliases, so queue pressure cannot split it
                        // into repeated reads/decodes within this source call.
                        let members = if self.header.grouped() {
                            let leader = u64_at(&entry.record, 112);
                            1 + selected
                                .as_slice()
                                .iter()
                                .take_while(|e| u64_at(&e.record, 112) == leader)
                                .count()
                        } else {
                            1
                        };
                        if !pending.is_empty()
                            && (next_offset != offset + length as u64
                                || length.saturating_add(next_length) > limit
                                || pending.len() + members > MAX_PENDING)
                        {
                            flush(&mut pending, offset, length)?;
                        }
                        ensure!(
                            next_length <= limit,
                            "SKV payload exceeds per-request byte budget (configured range limit)"
                        );
                        if pending.is_empty() {
                            offset = next_offset;
                            length = 0;
                        }
                        length += next_length;
                        pending.push(entry);
                        for _ in 1..members {
                            pending.push(selected.next().expect("counted group member"));
                        }
                    }
                }
            }
            flush(&mut pending, offset, length)?;
            check_cancel(cancel)?;
            self.state().store.verify_local()?;
            Ok((
                output,
                ReadMetrics {
                    read_decode_ms: (start.elapsed().as_secs_f64() * 1000. - normalization_ms)
                        .max(0.),
                    normalization_ms,
                    raster_io_calls: calls,
                    ..Default::default()
                },
            ))
        })
    }
}
impl WindowSource for SkvSource {
    fn boundary_prefetch_enabled(&self) -> bool {
        self.boundary_read_ahead
            && self.summaries
            && self
                .remote()
                .is_some_and(|remote| remote.source().cache_byte_capacity() >= 4096)
    }
    fn boundary_prefetch_batch_size(&self, bands: &[usize]) -> usize {
        if !self.boundary_prefetch_enabled() {
            return 2;
        }
        let per_leaf = if self.header.grouped() {
            bands.len().div_ceil(self.header.band_group.max(1)).max(1)
        } else {
            bands.len().max(1)
        };
        (256 / per_leaf).clamp(2, 256)
    }
    fn prefetch_boundary_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.prepare_boundary_wave(windows, bands, max_bytes, cancel)?;
        Ok(())
    }
    fn prefetch_boundary_wave(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<usize> {
        self.prepare_boundary_wave(windows, bands, max_bytes, cancel)
    }
    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let can_keep = |remote: Arc<Remote>| remote.source().cache_byte_capacity() >= 4096;
        if self.boundary_read_ahead && self.remote().is_some_and(can_keep) {
            self.prepare_boundary_wave(windows, bands, max_bytes, cancel)?;
        }
        Ok(())
    }
    fn max_read_bands(&self) -> usize {
        64
    }
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }
    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        Some(&self.raw_metadata)
    }
    fn verify_immutable(&self) -> Result<()> {
        self.guarded(|| self.state().store.verify())
    }
    fn verify_before_query(&self) -> Result<()> {
        self.state().begin_query();
        if let Some(remote) = self.remote() {
            remote.source().begin_query();
        }
        if self.fused_open && self.fresh_remote_open.swap(false, Ordering::AcqRel) {
            return Ok(());
        }
        self.verify_immutable()
    }
    fn begin_query_budget(&self) -> Result<()> {
        self.state().begin_query();
        self.guarded(|| match &mut self.state().store {
            Store::Remote(remote) => remote.source().begin_query_budget(),
            store => store.verify_local(),
        })
    }
    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        self.state().begin_query();
        self.guarded(|| match &mut self.state().store {
            Store::Remote(remote) => remote.source().begin_verified_query(renew),
            store => store.verify_local(),
        })
    }
    fn end_verified_query(&self) -> Result<()> {
        self.guarded(|| match &mut self.state().store {
            Store::Remote(remote) => remote.source().end_verified_query(),
            store => store.verify_local(),
        })
    }
    fn stored_summaries(&self) -> Option<&dyn StoredSummarySource> {
        self.summaries.then_some(self)
    }
    fn registered_http_identity(&self) -> Option<crate::io::RemoteIdentity> {
        let remote = self.remote()?;
        Some(remote.source().registered_identity())
    }
    fn export_header(
        &self,
        max_bytes: usize,
        include_directory: bool,
        cancel: &AtomicBool,
    ) -> Result<crate::header_cache::HeaderSnapshot> {
        let Some(remote) = self.remote() else {
            anyhow::bail!("header cache export is only supported for remote SKV sources");
        };
        ensure!(
            !self.invalidated.load(Ordering::Acquire),
            "SKV source handle invalidated by an earlier failure"
        );
        let canonical_location = self
            .remote_location
            .clone()
            .context("remote canonical location unavailable for SKV header export")?;
        let max_bytes = max_bytes.min(crate::header_cache::MAX_HEADER_CACHE_BYTES);
        ensure!(
            max_bytes >= BOOTSTRAP,
            "export max_bytes ({max_bytes}) is smaller than SKV bootstrap ({BOOTSTRAP} bytes)"
        );
        let mut end_offset = BOOTSTRAP as u64;
        if include_directory {
            let dir_end = self.header.data_offset()?;
            let dir_total = dir_end.saturating_sub(BOOTSTRAP as u64);
            let avail = (max_bytes - BOOTSTRAP) as u64;
            let pages_fit = (dir_total.min(avail)) / PAGE as u64;
            end_offset = BOOTSTRAP as u64 + pages_fit * PAGE as u64;
        }
        let mut src = remote.source();
        src.check_valid()?;
        let version = src.version().clone();
        ensure!(
            end_offset <= version.length,
            "SKV header export range exceeds object length"
        );
        let mut data = Vec::with_capacity(end_offset as usize);
        let max_req = src.max_range_bytes();
        let mut cur = 0u64;
        while cur < end_offset {
            check_cancel(cancel)?;
            let step = (end_offset - cur).min(max_req);
            data.extend_from_slice(&src.read_range_cancellable(cur, step, cancel)?);
            cur += step;
        }
        Ok(crate::header_cache::HeaderSnapshot {
            format: crate::header_cache::HeaderFormat::Skv,
            canonical_location,
            byte_length: version.length,
            etag: version.etag,
            modified: version.modified,
            ranges: vec![(0, data)],
        })
    }
    fn join(&mut self, others: &crate::together::Together) {
        let state = self.state.get_mut().unwrap_or_else(PoisonError::into_inner);
        let remote = match &mut state.store {
            Store::Local { file, .. } => return file.join(&others.files),
            Store::Remote(remote) => Arc::get_mut(remote),
        };
        if let Some(remote) = remote {
            let mut source = remote.source();
            source.share_requests(&others.requests);
            let before = source.cache_byte_capacity();
            self.retained -= before - source.limit_cache(others.downloads_kept);
            drop(source);
            remote.ahead.share(&others.requests);
        }
    }
    fn requests_at_once(&self) -> usize {
        let remote = self.remote();
        remote.map_or(0, |remote| remote.source().max_concurrency())
    }
    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        match self.remote() {
            Some(remote) => self.guarded(|| self.download_from(&remote, wanted, max_bytes, cancel)),
            None => Ok(Ahead::nothing_for(wanted.len())),
        }
    }
    /// The directory, which says how small they are, is not here yet.
    fn bytes_to_download(&self, part: Wanted<'_>, counted: &mut Counted) -> usize {
        if self.remote().is_none() {
            return 0;
        }
        let edge = self.header.chunk_edge;
        let [x, y, width, height] = part.window;
        let mut bytes = 0;
        for tile_y in y / edge..(y + height).div_ceil(edge) {
            for tile_x in x / edge..(x + width).div_ceil(edge) {
                for &band in part.bands {
                    if counted.add(self, [tile_y, tile_x, band]) {
                        let sample = self.raw_metadata.bands[band].scalar_type.byte_width();
                        bytes += edge * edge * (sample + 1);
                    }
                }
            }
        }
        bytes
    }
    fn begin_scan(&self) {
        self.state().scans += 1;
    }
    fn can_scan_subset(&self) -> bool {
        // A quantile selection can read the same tiles on several passes.
        // Keep the per-query logical read limit and leave the directory
        // cache of any concurrent full scan alone.
        false
    }
    fn end_scan(&self) {
        let mut state = self.state();
        state.scans = state.scans.saturating_sub(1);
        if let (0, Store::Remote(remote)) = (state.scans, &state.store) {
            remote.directory().clear();
        }
    }
    fn retained_memory_bound(&self) -> usize {
        self.retained
    }
    fn identity_descriptor(&self) -> Option<Value> {
        Some(self.descriptor.clone())
    }
    fn access_layout(&self) -> Value {
        json!({"format":"skv","version":0,"physical_hint":if self.header.grouped(){"grouped_typed_row_packets"}else{"independent_typed_band_chunks"},
        "chunk_edge":self.header.chunk_edge,"band_group":self.header.band_group,"payload_layout":self.header.payload_layout,
        "maximum_group_bytes":if self.header.grouped(){Some(group::MAX_BYTES)}else{None},
        "codec":self.header.codec,"predictor":self.header.predictor,
        "deflate_decoder":if cfg!(feature="fast-codecs"){"libdeflate"}else{"zlib-rs"},
        "libdeflate_context_bound_bytes":if cfg!(feature="fast-codecs"){65_536}else{0},
        "source_overview":self.raw_metadata.source_overview,"max_read_bands":self.max_read_bands(),
        "summaries_available":self.summaries,"boundary_read_ahead_enabled":self.boundary_prefetch_enabled(),"self_contained":true,"summary_disabled_reason":self.header.summary_disabled_reason})
    }
    fn diagnostics(&self) -> Value {
        let read_ahead = self.boundary_prefetch_enabled();
        let state = self.state();
        json!({"format":"skv","metrics":state.metrics,"transport":state.store.diagnostics(),
            "remote":state.store.remote_metrics(),
            "metrics_scope":"source_handle_lifetime","boundary_read_ahead_enabled":read_ahead,"retained_bound_bytes":self.retained,"invalidated":self.invalidated.load(Ordering::Relaxed),
            "trace_truncated":state.metrics.logical_reads>state.metrics.records.len(),"original_source_opened":false})
    }
    fn raw_read_buffer_bound(&self, w: usize, h: usize, bands: &[usize]) -> Result<usize> {
        ensure!(
            !bands.is_empty() && bands.len() <= self.max_read_bands(),
            "SKV read band budget exceeded"
        );
        let per_cell = bands.iter().try_fold(0usize, |n, &b| {
            Ok::<_, anyhow::Error>(
                n + self
                    .raw_metadata
                    .bands
                    .get(b)
                    .context("SKV band out of bounds")?
                    .scalar_type
                    .byte_width()
                    + 1,
            )
        })?;
        w.checked_mul(h)
            .and_then(|n| n.checked_mul(per_cell))
            .and_then(|n| n.checked_add(8 << 20))
            .context("SKV read bound overflow")
    }
    fn read_buffer_bound(&self, w: usize, h: usize, bands: &[usize]) -> Result<usize> {
        self.raw_read_buffer_bound(w, h, bands)?
            .checked_add(
                w.checked_mul(h)
                    .and_then(|n| n.checked_mul(bands.len() * 9))
                    .context("SKV normalization size overflow")?,
            )
            .and_then(|n| n.checked_add(crate::source::source_window_overhead(bands.len())))
            .context("SKV window buffer overflow")
    }
    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        let (output, metrics) = self.read_window(x, y, w, h, bands, false, max_bytes, cancel)?;
        let WindowOutput::Raw(raw) = output else {
            unreachable!("raw output requested")
        };
        Ok((raw, metrics))
    }
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        self.guarded(|| {
            self.state().metrics.native_window_calls += 1;
            ensure!(
                self.read_buffer_bound(w, h, bands)? <= max_bytes,
                "SKV normalized window exceeds memory budget"
            );
            let (output, metrics) = self.read_window(x, y, w, h, bands, true, max_bytes, cancel)?;
            let WindowOutput::Native(normalized) = output else {
                unreachable!("native output requested")
            };
            {
                let mut state = self.state();
                let cells = normalized
                    .bands
                    .iter()
                    .map(|band| band.valid.len() as u64)
                    .sum::<u64>();
                state.metrics.native_window_cells += cells;
                state.metrics.native_normalized_written_bytes += cells * 9;
                state.metrics.normalization_ms += metrics.normalization_ms;
                state.metrics.native_output_allocated_bytes +=
                    (normalized.bytes() - std::mem::size_of::<Raster>()) as u64;
            }
            let validation_start = Instant::now();
            let validation = crate::source::validate_window_structure(
                &self.metadata,
                &normalized,
                [x, y, w, h],
                bands,
            );
            let validation_ms = validation_start.elapsed().as_secs_f64() * 1000.;
            self.state().metrics.native_window_validation_ms += validation_ms;
            validation?;
            Ok((normalized, metrics))
        })
    }
    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.header.chunk_edge, self.header.chunk_edge))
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
        let edge = self.header.chunk_edge;
        let x = tile_x * edge;
        let y = tile_y * edge;
        let w = edge.min(self.header.grid.width - x);
        let h = edge.min(self.header.grid.height - y);
        let nx = self.header.grid.width.div_ceil(edge);
        let is_local = matches!(self.state().store, Store::Local { .. });

        if is_local && !self.header.grouped() {
            return self.guarded(|| {
                check_cancel(cancel)?;
                self.state().store.verify_local()?;
                ensure!(
                    self.raw_read_buffer_bound(w, h, bands)? <= max_bytes,
                    "SKV raw window exceeds memory budget"
                );
                let mut held: Vec<Arc<SkvDecodedBand>> = Vec::with_capacity(bands.len());
                let mut io_calls = 0usize;
                let mut total_rms = 0.0f64;
                for &bi in bands {
                    let id = (tile_y * nx + tile_x) * self.header.bands() + self.mapping[bi];
                    let (band, did_io, rms) =
                        self.read_or_cache_local_band(id, bi, w, h, cancel)?;
                    if did_io {
                        io_calls += 1;
                    }
                    total_rms += rms;
                    held.push(band);
                }
                fn make_cached_view<'a>(
                    raw_metadata: &RawRasterMetadata,
                    bi: usize,
                    band: &'a SkvDecodedBand,
                    w: usize,
                    h: usize,
                ) -> crate::typed_reduce::TypedBandView<'a> {
                    let info = &raw_metadata.bands[bi];
                    let scalar = info.scalar_type.byte_width();
                    let mask_slice = &band.data[band.sample_bytes..];
                    crate::typed_reduce::TypedBandView {
                        samples_le: &band.data[..band.sample_bytes],
                        mask: band.has_mask.then_some(mask_slice),
                        width: w,
                        height: h,
                        scalar_type: info.scalar_type,
                        pixel_stride_bytes: scalar,
                        band_offset_bytes: 0,
                        nodata: info.nodata_f64_bits.map(f64::from_bits),
                        scale: f64::from_bits(info.scale_f64_bits),
                        offset: f64::from_bits(info.offset_f64_bits),
                    }
                }
                if bands.len() == 1 {
                    let view = make_cached_view(&self.raw_metadata, bands[0], &held[0], w, h);
                    visitor(&[view])?;
                } else {
                    let views: Vec<crate::typed_reduce::TypedBandView<'_>> = bands
                        .iter()
                        .zip(&held)
                        .map(|(&bi, band)| make_cached_view(&self.raw_metadata, bi, band, w, h))
                        .collect();
                    visitor(&views)?;
                }
                self.state().store.verify_local()?;
                Ok(Some(ReadMetrics {
                    raster_io_calls: io_calls,
                    read_decode_ms: total_rms,
                    ..Default::default()
                }))
            });
        }

        if is_local && self.header.grouped() && self.tile_cache_cap > 0 {
            let cached: Option<Vec<Arc<SkvDecodedBand>>> = self.guarded(|| {
                check_cancel(cancel)?;
                self.state().store.verify_local()?;
                ensure!(
                    self.raw_read_buffer_bound(w, h, bands)? <= max_bytes,
                    "SKV raw window exceeds memory budget"
                );
                let mut cache = self
                    .tile_cache
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner);
                let mut found = Vec::with_capacity(bands.len());
                for &bi in bands {
                    let id = (tile_y * nx + tile_x) * self.header.bands() + self.mapping[bi];
                    if let Some(entry) = cache.get(id) {
                        found.push(entry);
                    } else {
                        return Ok(None);
                    }
                }
                Ok(Some(found))
            })?;
            if let Some(held) = cached {
                return self.guarded(|| {
                    let views: Vec<crate::typed_reduce::TypedBandView<'_>> = bands
                        .iter()
                        .zip(&held)
                        .map(|(&bi, band)| {
                            let info = &self.raw_metadata.bands[bi];
                            let scalar = info.scalar_type.byte_width();
                            let mask_slice = &band.data[band.sample_bytes..];
                            crate::typed_reduce::TypedBandView {
                                samples_le: &band.data[..band.sample_bytes],
                                mask: band.has_mask.then_some(mask_slice),
                                width: w,
                                height: h,
                                scalar_type: info.scalar_type,
                                pixel_stride_bytes: scalar,
                                band_offset_bytes: 0,
                                nodata: info.nodata_f64_bits.map(f64::from_bits),
                                scale: f64::from_bits(info.scale_f64_bits),
                                offset: f64::from_bits(info.offset_f64_bits),
                            }
                        })
                        .collect();
                    visitor(&views)?;
                    self.state().store.verify_local()?;
                    Ok(Some(ReadMetrics::default()))
                });
            }
        }

        let (raw, metrics) =
            self.read_raw_selected_window_cancellable(x, y, w, h, bands, max_bytes, cancel)?;
        let views: Vec<crate::typed_reduce::TypedBandView<'_>> = bands
            .iter()
            .zip(&raw.bands)
            .map(|(&bi, band_win)| {
                let info = &self.raw_metadata.bands[bi];
                let mask_slice = band_win.mask.as_slice();
                crate::typed_reduce::TypedBandView {
                    samples_le: &band_win.samples_le,
                    mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                    width: w,
                    height: h,
                    scalar_type: info.scalar_type,
                    pixel_stride_bytes: info.scalar_type.byte_width(),
                    band_offset_bytes: 0,
                    nodata: info.nodata_f64_bits.map(f64::from_bits),
                    scale: f64::from_bits(info.scale_f64_bits),
                    offset: f64::from_bits(info.offset_f64_bits),
                }
            })
            .collect();
        visitor(&views)?;
        if is_local && self.header.grouped() && self.tile_cache_cap > 0 {
            let mut prepared = Vec::with_capacity(bands.len());
            for (&bi, band_win) in bands.iter().zip(&raw.bands) {
                let sample_bytes = band_win.samples_le.len();
                let has_mask = !all_mask_nonzero(&band_win.mask);
                let store_len = if has_mask {
                    sample_bytes + band_win.mask.len()
                } else {
                    sample_bytes
                };
                if store_len + 64 <= self.tile_cache_cap {
                    let id = (tile_y * nx + tile_x) * self.header.bands() + self.mapping[bi];
                    let mut data = take_skv_band_buffer(store_len, store_len.saturating_mul(2));
                    data.clear();
                    data.extend_from_slice(&band_win.samples_le);
                    if has_mask {
                        data.extend_from_slice(&band_win.mask);
                    }
                    prepared.push((
                        id,
                        Arc::new(SkvDecodedBand {
                            data,
                            sample_bytes,
                            has_mask,
                        }),
                    ));
                }
            }
            if !prepared.is_empty() {
                let mut evicted_batch = Vec::new();
                {
                    let mut cache = self
                        .tile_cache
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner);
                    for (id, band) in prepared {
                        if let Some(evicted) = cache.insert(id, band, self.tile_cache_cap) {
                            evicted_batch.push(evicted);
                        }
                    }
                }
                recycle_skv_band_buffers(evicted_batch);
            }
        }
        Ok(Some(metrics))
    }
    fn reduce_native_tiles(
        &self,
        tasks: &[crate::source::NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &crate::aggregate::Options,
        max_bytes: usize,
        _cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<crate::source::NativeTileReduction>> {
        use crate::{
            aggregate::{Acc, Recipe},
            parallel,
            typed_reduce::{TypedBandView, reduce_typed_tile_into},
        };
        check_cancel(cancel)?;
        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            let accumulators = bands.iter().map(|_| Acc::new(&recipe)).collect();
            return Ok(Some(crate::source::NativeTileReduction {
                accumulators,
                tiles_read: 0,
                cache_hits: 0,
                cache_misses: 0,
                decoded_bytes: 0,
                raster_io_calls: 0,
                read_decode_ms: 0.0,
                aggregation_ms: 0.0,
                max_tile_resident_bytes: 0,
            }));
        }

        // Zero-alloc direct local SKV path (both 1-thread and multi-core, non-grouped,
        // unweighted): resolves validated directory records on main thread, then pread +
        // BLAKE3 verify + thread-local libdeflate/zlib-rs decode + SIMD byte_delta + AVX2 SIMD!
        let local_file = match &self.state().store {
            Store::Local { file, .. }
                if !self.header.grouped() && weight_band.is_none() && max_bytes >= (8 << 20) =>
            {
                Some(file.get()?)
            }
            _ => None,
        };
        if let Some(file) = local_file {
            self.guarded(|| self.state().store.verify_local())?;
            let edge = self.header.chunk_edge;
            let nx = self.header.grid.width.div_ceil(edge);
            let total_bands = self.header.bands();
            // Reject a request that cannot fit even before looking up its
            // descriptors. Recheck below after charging the directory reads.
            let jobs = tasks
                .len()
                .checked_mul(bands.len())
                .context("SKV tile count overflow")?;
            ensure!(self.state().admits(jobs), "SKV read budget exceeded");
            let mut records: Vec<(usize, usize, usize, [u8; RECORD])> = Vec::with_capacity(jobs);
            for (ti, task) in tasks.iter().enumerate() {
                let node = task.tile_y * nx + task.tile_x;
                for (bp, &bi) in bands.iter().enumerate() {
                    let id = node * total_bands + self.mapping[bi];
                    let rec = self.guarded(|| self.record(id, cancel))?;
                    records.push((ti, bp, id, rec));
                }
            }
            {
                ensure!(
                    self.state().admits(records.len()),
                    "SKV read budget exceeded"
                );
            }
            let header = &self.header;
            let raw_bands = &self.raw_metadata.bands;
            let is_delta = header.predictor == "byte_delta_v1";
            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut read_decode_ms = 0.0;
            let mut aggregation_ms = 0.0;
            let mut decoded_bytes = 0u64;
            let mut max_res = 0usize;

            let max_workers = (max_bytes / (2 << 20)).clamp(1, parallel::MAX_THREADS);
            let workers = threads.min(max_workers).max(1);
            if workers > 1 && records.len() >= 4 {
                let waves =
                    crate::streaming::TileWaves::new(tasks, bands.len(), options, max_bytes)?;
                let reduce = |job: usize| {
                    let (ti, bp, id, rec) = records[job];
                    let task = &tasks[ti];
                    let bi = bands[bp];
                    let info = &raw_bands[bi];
                    let scalar = info.scalar_type.byte_width();
                    let off = u64_at(&rec, 0);
                    let enc_len = u32_at(&rec, 8) as usize;
                    let expected = u32_at(&rec, 12) as usize;
                    let sample_bytes = u64_at(&rec, 16) as usize;
                    let codec = u32_at(&rec, 24);
                    TL_SKV_IO_SCRATCH.with(|cell| {
                        let mut scratch = cell.borrow_mut();
                        let (encoded, decoded) = &mut *scratch;
                        let t0 = Instant::now();
                        encoded.resize(enc_len, 0);
                        read_exact_at(&file, off, encoded)?;
                        let hash = payload_hash(header, id, &rec, encoded)?;
                        ensure!(
                            hash.as_bytes() == &rec[32..64],
                            "SKV payload checksum mismatch"
                        );
                        let context_peak =
                            decode_report_into(encoded, codec, expected, decoded, cancel)?;
                        if is_delta {
                            byte_delta(
                                decoded,
                                sample_bytes,
                                task.width,
                                task.height,
                                scalar,
                                true,
                                cancel,
                            )?;
                        }
                        let read_ms = t0.elapsed().as_secs_f64() * 1000.0;
                        let t1 = Instant::now();
                        let mask_slice = &decoded[sample_bytes..];
                        let view = TypedBandView {
                            samples_le: &decoded[..sample_bytes],
                            mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                            width: task.width,
                            height: task.height,
                            scalar_type: info.scalar_type,
                            pixel_stride_bytes: scalar,
                            band_offset_bytes: 0,
                            nodata: info.nodata_f64_bits.map(f64::from_bits),
                            scale: f64::from_bits(info.scale_f64_bits),
                            offset: f64::from_bits(info.offset_f64_bits),
                        };
                        let mut acc = Acc::new(&recipe);
                        reduce_typed_tile_into(
                            &mut acc,
                            &view,
                            &task.spans,
                            &task.cells,
                            None,
                            cancel,
                        )?;
                        let agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                        let mat_cells = decoded.len().saturating_sub(sample_bytes) as u64;
                        Ok((
                            bp,
                            acc,
                            read_ms,
                            agg_ms,
                            enc_len as u64,
                            decoded.len(),
                            context_peak,
                            usize::from(codec != 0),
                            mat_cells,
                        ))
                    })
                };
                for group in waves.ranges(bands.len()) {
                    let partial = self.guarded(|| {
                        parallel::map_indexed(workers, group.len(), cancel, |offset| {
                            reduce(group.start + offset)
                        })
                    })?;
                    let mut state = self.state();
                    for (bp, acc, rms, ams, elen, dlen, ctx_peak, dec_calls, mat_cells) in partial {
                        accumulators[bp].merge_acc(acc)?;
                        read_decode_ms += rms;
                        aggregation_ms += ams;
                        decoded_bytes += dlen as u64;
                        max_res = max_res.max(dlen);
                        state.metrics.logical_reads += 1;
                        state.metrics.logical_bytes += elen;
                        state.metrics.raw_encoded_bytes += elen;
                        state.metrics.decode_ms += rms;
                        state.metrics.libdeflate_context_peak_bytes =
                            state.metrics.libdeflate_context_peak_bytes.max(ctx_peak);
                        state.metrics.decoder_calls += dec_calls;
                        state.metrics.raw_decoded_bytes += dlen as u64;
                        state.metrics.materialized_cells += mat_cells;
                    }
                }
            } else {
                // Single-threaded direct zero-alloc path: reduces directly into `accumulators[bp]`
                // with zero intermediate Acc allocation or merge and zero RawWindow copy.
                let mut total_enc_bytes = 0u64;
                let mut max_ctx_peak = 0usize;
                let mut total_dec_calls = 0usize;
                let mut total_mat_cells = 0u64;
                self.guarded(|| {
                    TL_SKV_IO_SCRATCH.with(|cell| -> Result<()> {
                        let mut scratch = cell.borrow_mut();
                        let (encoded, decoded) = &mut *scratch;
                        for &(ti, bp, id, rec) in &records {
                            check_cancel(cancel)?;
                            let task = &tasks[ti];
                            let bi = bands[bp];
                            let info = &raw_bands[bi];
                            let scalar = info.scalar_type.byte_width();
                            let off = u64_at(&rec, 0);
                            let enc_len = u32_at(&rec, 8) as usize;
                            let expected = u32_at(&rec, 12) as usize;
                            let sample_bytes = u64_at(&rec, 16) as usize;
                            let codec = u32_at(&rec, 24);
                            let t0 = Instant::now();
                            encoded.resize(enc_len, 0);
                            read_exact_at(&file, off, encoded)?;
                            let hash = payload_hash(header, id, &rec, encoded)?;
                            ensure!(
                                hash.as_bytes() == &rec[32..64],
                                "SKV payload checksum mismatch"
                            );
                            let ctx_peak =
                                decode_report_into(encoded, codec, expected, decoded, cancel)?;
                            if is_delta {
                                byte_delta(
                                    decoded,
                                    sample_bytes,
                                    task.width,
                                    task.height,
                                    scalar,
                                    true,
                                    cancel,
                                )?;
                            }
                            let rms = t0.elapsed().as_secs_f64() * 1000.0;
                            let t1 = Instant::now();
                            let mask_slice = &decoded[sample_bytes..];
                            let view = TypedBandView {
                                samples_le: &decoded[..sample_bytes],
                                mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                                width: task.width,
                                height: task.height,
                                scalar_type: info.scalar_type,
                                pixel_stride_bytes: scalar,
                                band_offset_bytes: 0,
                                nodata: info.nodata_f64_bits.map(f64::from_bits),
                                scale: f64::from_bits(info.scale_f64_bits),
                                offset: f64::from_bits(info.offset_f64_bits),
                            };
                            reduce_typed_tile_into(
                                &mut accumulators[bp],
                                &view,
                                &task.spans,
                                &task.cells,
                                None,
                                cancel,
                            )?;
                            let ams = t1.elapsed().as_secs_f64() * 1000.0;
                            read_decode_ms += rms;
                            aggregation_ms += ams;
                            total_enc_bytes += enc_len as u64;
                            decoded_bytes += decoded.len() as u64;
                            max_res = max_res.max(decoded.len());
                            max_ctx_peak = max_ctx_peak.max(ctx_peak);
                            total_dec_calls += usize::from(codec != 0);
                            total_mat_cells += decoded.len().saturating_sub(sample_bytes) as u64;
                        }
                        Ok(())
                    })
                })?;
                let mut state = self.state();
                state.metrics.logical_reads += records.len();
                state.metrics.logical_bytes += total_enc_bytes;
                state.metrics.raw_encoded_bytes += total_enc_bytes;
                state.metrics.decode_ms += read_decode_ms;
                state.metrics.libdeflate_context_peak_bytes = state
                    .metrics
                    .libdeflate_context_peak_bytes
                    .max(max_ctx_peak);
                state.metrics.decoder_calls += total_dec_calls;
                state.metrics.raw_decoded_bytes += decoded_bytes;
                state.metrics.materialized_cells += total_mat_cells;
            }
            self.guarded(|| self.state().store.verify_local())?;
            return Ok(Some(crate::source::NativeTileReduction {
                accumulators,
                tiles_read: tasks.len(),
                cache_hits: 0,
                cache_misses: tasks.len(),
                decoded_bytes,
                raster_io_calls: records.len(),
                read_decode_ms,
                aggregation_ms,
                max_tile_resident_bytes: max_res,
            }));
        }

        // Grouped row_group_v1, weighted, tight-budget, or remote SKV: zero-copy direct
        // typed reduction over raw decoded SKV chunks (zero Vec<f64>+Vec<bool> normalization).
        let mut read_bands = bands.to_vec();
        let weight_pos = if let Some(wb) = weight_band {
            if let Some(p) = read_bands.iter().position(|&b| b == wb) {
                Some(p)
            } else {
                read_bands.push(wb);
                Some(read_bands.len() - 1)
            }
        } else {
            None
        };
        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut read_decode_ms = 0.0;
        let mut aggregation_ms = 0.0;
        let mut decoded_bytes = 0u64;
        let mut raster_io_calls = 0usize;
        let mut max_res = 0usize;

        for wave in tasks.chunks(32) {
            if wave.len() >= 2 {
                let wins: Vec<[usize; 4]> =
                    wave.iter().map(|t| [t.x, t.y, t.width, t.height]).collect();
                self.prepare_windows(&wins, &read_bands, max_bytes, cancel)?;
            }
            for task in wave {
                check_cancel(cancel)?;
                let (raw, metrics) = self.read_raw_selected_window_cancellable(
                    task.x,
                    task.y,
                    task.width,
                    task.height,
                    &read_bands,
                    max_bytes,
                    cancel,
                )?;
                read_decode_ms += metrics.read_decode_ms;
                raster_io_calls += metrics.raster_io_calls;
                let mut tile_bytes = 0usize;
                for rb in &raw.bands {
                    tile_bytes += rb.samples_le.len() + rb.mask.len();
                }
                decoded_bytes += tile_bytes as u64;
                max_res = max_res.max(tile_bytes);
                let views: Vec<TypedBandView<'_>> = read_bands
                    .iter()
                    .zip(&raw.bands)
                    .map(|(&bi, band_win)| {
                        let info = &self.raw_metadata.bands[bi];
                        let mask_slice = band_win.mask.as_slice();
                        TypedBandView {
                            samples_le: &band_win.samples_le,
                            mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                            width: task.width,
                            height: task.height,
                            scalar_type: info.scalar_type,
                            pixel_stride_bytes: info.scalar_type.byte_width(),
                            band_offset_bytes: 0,
                            nodata: info.nodata_f64_bits.map(f64::from_bits),
                            scale: f64::from_bits(info.scale_f64_bits),
                            offset: f64::from_bits(info.offset_f64_bits),
                        }
                    })
                    .collect();
                let weight_view = weight_pos.map(|p| &views[p]);
                let t1 = Instant::now();
                for (pos, view) in views.iter().take(bands.len()).enumerate() {
                    reduce_typed_tile_into(
                        &mut accumulators[pos],
                        view,
                        &task.spans,
                        &task.cells,
                        weight_view,
                        cancel,
                    )?;
                }
                aggregation_ms += t1.elapsed().as_secs_f64() * 1000.0;
            }
        }
        Ok(Some(crate::source::NativeTileReduction {
            accumulators,
            tiles_read: tasks.len(),
            cache_hits: 0,
            cache_misses: tasks.len(),
            decoded_bytes,
            raster_io_calls,
            read_decode_ms,
            aggregation_ms,
            max_tile_resident_bytes: max_res,
        }))
    }

    fn reduce_native_batch_tiles(
        &self,
        tiles: &[crate::source::NativeBatchTile<'_>],
        bands: &[usize],
        band_offset: usize,
        options: &crate::aggregate::Options,
        max_bytes: usize,
        threads: usize,
        accumulators: &mut [Vec<crate::aggregate::Acc>],
        cancel: &AtomicBool,
    ) -> Result<Option<crate::source::NativeBatchReduction>> {
        use crate::{
            aggregate::{Acc, Recipe},
            parallel,
            typed_reduce::{TypedBandView, reduce_typed_tile_into_offset},
        };
        check_cancel(cancel)?;
        if tiles.is_empty() || bands.is_empty() {
            return Ok(Some(crate::source::NativeBatchReduction::default()));
        }

        let edge = self.header.chunk_edge;
        let nx = self.header.grid.width.div_ceil(edge);
        let total_bands = self.header.bands();
        let mut by_phys: std::collections::BTreeMap<(usize, usize), Vec<usize>> =
            std::collections::BTreeMap::new();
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

        // Zero-alloc local non-grouped SKV path (both 1-thread and multi-core):
        // pre-validate records on main thread, then pread + BLAKE3 verify + thread-local
        // libdeflate/zlib-rs decode + SIMD byte_delta + AVX2 SIMD!
        let local_file = match &self.state().store {
            Store::Local { file, .. } if !self.header.grouped() && max_bytes >= (8 << 20) => {
                Some(file.get()?)
            }
            _ => None,
        };
        if let Some(file) = local_file {
            self.guarded(|| self.state().store.verify_local())?;
            let recipe = Recipe::new(options);
            let mut records: Vec<(usize, usize, usize, [u8; RECORD], usize, usize)> =
                Vec::with_capacity(groups.len() * bands.len());
            for (gi, &((pty, ptx), _)) in groups.iter().enumerate() {
                let node = pty * nx + ptx;
                let pw = edge.min(self.header.grid.width - ptx * edge);
                let ph = edge.min(self.header.grid.height - pty * edge);
                for (bp, &bi) in bands.iter().enumerate() {
                    let id = node * total_bands + self.mapping[bi];
                    let rec = self.guarded(|| self.record(id, cancel))?;
                    records.push((gi, bp, id, rec, pw, ph));
                }
            }
            {
                ensure!(
                    self.state().admits(records.len()),
                    "SKV read budget exceeded"
                );
            }
            let max_workers = (max_bytes / (2 << 20)).clamp(1, parallel::MAX_THREADS);
            let workers = threads.min(max_workers).max(1);
            let header = &self.header;
            let raw_bands = &self.raw_metadata.bands;
            let is_delta = header.predictor == "byte_delta_v1";

            let mut total_read_ms = 0.0f64;
            let mut total_red_ms = 0.0f64;
            if workers > 1 && records.len() >= 2 {
                let wave_size = (workers * 16).max(32);
                let mut job_start = 0usize;
                while job_start < records.len() {
                    let wave_len = (records.len() - job_start).min(wave_size);
                    let partial = self.guarded(|| {
                        parallel::map_indexed(workers, wave_len, cancel, |off_idx| {
                            let (gi, bp, id, rec, pw, ph) = records[job_start + off_idx];
                            let (_, ref win_indices) = groups[gi];
                            let bi = bands[bp];
                            let info = &raw_bands[bi];
                            let scalar = info.scalar_type.byte_width();
                            let off = u64_at(&rec, 0);
                            let enc_len = u32_at(&rec, 8) as usize;
                            let expected = u32_at(&rec, 12) as usize;
                            let sample_bytes = u64_at(&rec, 16) as usize;
                            let codec = u32_at(&rec, 24);
                            TL_SKV_IO_SCRATCH.with(|cell| {
                                let mut scratch = cell.borrow_mut();
                                let (encoded, decoded) = &mut *scratch;
                                let t0 = Instant::now();
                                encoded.resize(enc_len, 0);
                                read_exact_at(&file, off, encoded)?;
                                let hash = payload_hash(header, id, &rec, encoded)?;
                                ensure!(
                                    hash.as_bytes() == &rec[32..64],
                                    "SKV payload checksum mismatch"
                                );
                                let ctx_peak =
                                    decode_report_into(encoded, codec, expected, decoded, cancel)?;
                                if is_delta {
                                    byte_delta(
                                        decoded,
                                        sample_bytes,
                                        pw,
                                        ph,
                                        scalar,
                                        true,
                                        cancel,
                                    )?;
                                }
                                let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                let t1 = Instant::now();
                                let mask_slice = &decoded[sample_bytes..];
                                let view = TypedBandView {
                                    samples_le: &decoded[..sample_bytes],
                                    mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                                    width: pw,
                                    height: ph,
                                    scalar_type: info.scalar_type,
                                    pixel_stride_bytes: scalar,
                                    band_offset_bytes: 0,
                                    nodata: info.nodata_f64_bits.map(f64::from_bits),
                                    scale: f64::from_bits(info.scale_f64_bits),
                                    offset: f64::from_bits(info.offset_f64_bits),
                                };
                                let sel_cap: usize = win_indices
                                    .iter()
                                    .map(|&wi| tiles[wi].selections.len())
                                    .sum();
                                let mut zone_accs = Vec::with_capacity(sel_cap);
                                for &wi in win_indices {
                                    let w = &tiles[wi];
                                    for sel in &w.selections {
                                        let mut acc = Acc::new(&recipe);
                                        reduce_typed_tile_into_offset(
                                            &mut acc, &view, sel.spans, sel.cells, w.local_y,
                                            w.local_x, None, cancel,
                                        )?;
                                        zone_accs.push((sel.zone, acc));
                                    }
                                }
                                let ams = t1.elapsed().as_secs_f64() * 1000.0;
                                let mat_cells = decoded.len().saturating_sub(sample_bytes) as u64;
                                Ok((
                                    bp,
                                    zone_accs,
                                    rms,
                                    ams,
                                    enc_len as u64,
                                    decoded.len(),
                                    ctx_peak,
                                    usize::from(codec != 0),
                                    mat_cells,
                                ))
                            })
                        })
                    })?;
                    {
                        let mut state = self.state();
                        for (bp, zone_accs, rms, ams, elen, dlen, ctx_peak, dec_calls, mat_cells) in
                            partial
                        {
                            for (zone, acc) in zone_accs {
                                accumulators[zone][band_offset + bp].merge_acc(acc)?;
                            }
                            total_read_ms += rms;
                            total_red_ms += ams;
                            state.metrics.logical_reads += 1;
                            state.metrics.logical_bytes += elen;
                            state.metrics.raw_encoded_bytes += elen;
                            state.metrics.decode_ms += rms;
                            state.metrics.libdeflate_context_peak_bytes =
                                state.metrics.libdeflate_context_peak_bytes.max(ctx_peak);
                            state.metrics.decoder_calls += dec_calls;
                            state.metrics.raw_decoded_bytes += dlen as u64;
                            state.metrics.materialized_cells += mat_cells;
                        }
                    }
                    job_start += wave_len;
                }
            } else {
                // Single-threaded direct zero-alloc batch path: reduces directly into
                // `accumulators[sel.zone][band_offset + bp]` without RawWindow or Acc merges.
                let mut total_enc_bytes = 0u64;
                let mut total_dec_bytes = 0u64;
                let mut max_ctx_peak = 0usize;
                let mut total_dec_calls = 0usize;
                let mut total_mat_cells = 0u64;
                self.guarded(|| {
                    TL_SKV_IO_SCRATCH.with(|cell| -> Result<()> {
                        let mut scratch = cell.borrow_mut();
                        let (encoded, decoded) = &mut *scratch;
                        for &(gi, bp, id, rec, pw, ph) in &records {
                            check_cancel(cancel)?;
                            let (_, ref win_indices) = groups[gi];
                            let bi = bands[bp];
                            let info = &raw_bands[bi];
                            let scalar = info.scalar_type.byte_width();
                            let off = u64_at(&rec, 0);
                            let enc_len = u32_at(&rec, 8) as usize;
                            let expected = u32_at(&rec, 12) as usize;
                            let sample_bytes = u64_at(&rec, 16) as usize;
                            let codec = u32_at(&rec, 24);
                            let t0 = Instant::now();
                            encoded.resize(enc_len, 0);
                            read_exact_at(&file, off, encoded)?;
                            let hash = payload_hash(header, id, &rec, encoded)?;
                            ensure!(
                                hash.as_bytes() == &rec[32..64],
                                "SKV payload checksum mismatch"
                            );
                            let ctx_peak =
                                decode_report_into(encoded, codec, expected, decoded, cancel)?;
                            if is_delta {
                                byte_delta(decoded, sample_bytes, pw, ph, scalar, true, cancel)?;
                            }
                            let rms = t0.elapsed().as_secs_f64() * 1000.0;
                            let t1 = Instant::now();
                            let mask_slice = &decoded[sample_bytes..];
                            let view = TypedBandView {
                                samples_le: &decoded[..sample_bytes],
                                mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                                width: pw,
                                height: ph,
                                scalar_type: info.scalar_type,
                                pixel_stride_bytes: scalar,
                                band_offset_bytes: 0,
                                nodata: info.nodata_f64_bits.map(f64::from_bits),
                                scale: f64::from_bits(info.scale_f64_bits),
                                offset: f64::from_bits(info.offset_f64_bits),
                            };
                            for &wi in win_indices {
                                let w = &tiles[wi];
                                for sel in &w.selections {
                                    reduce_typed_tile_into_offset(
                                        &mut accumulators[sel.zone][band_offset + bp],
                                        &view,
                                        sel.spans,
                                        sel.cells,
                                        w.local_y,
                                        w.local_x,
                                        None,
                                        cancel,
                                    )?;
                                }
                            }
                            let ams = t1.elapsed().as_secs_f64() * 1000.0;
                            total_read_ms += rms;
                            total_red_ms += ams;
                            total_enc_bytes += enc_len as u64;
                            total_dec_bytes += decoded.len() as u64;
                            max_ctx_peak = max_ctx_peak.max(ctx_peak);
                            total_dec_calls += usize::from(codec != 0);
                            total_mat_cells += decoded.len().saturating_sub(sample_bytes) as u64;
                        }
                        Ok(())
                    })
                })?;
                let mut state = self.state();
                state.metrics.logical_reads += records.len();
                state.metrics.logical_bytes += total_enc_bytes;
                state.metrics.raw_encoded_bytes += total_enc_bytes;
                state.metrics.decode_ms += total_read_ms;
                state.metrics.libdeflate_context_peak_bytes = state
                    .metrics
                    .libdeflate_context_peak_bytes
                    .max(max_ctx_peak);
                state.metrics.decoder_calls += total_dec_calls;
                state.metrics.raw_decoded_bytes += total_dec_bytes;
                state.metrics.materialized_cells += total_mat_cells;
            }
            self.guarded(|| self.state().store.verify_local())?;
            return Ok(Some(crate::source::NativeBatchReduction {
                raster_io_calls: records.len(),
                read_decode_ms: total_read_ms,
                reduction_ms: total_red_ms,
                raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
            }));
        }

        // Single-threaded, grouped, or remote SKV path: wave-prefetch + direct zero-copy
        // typed reduction directly into `accumulators`!
        let mut total_io_calls = 0usize;
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;
        for wave in groups.chunks(32) {
            if wave.len() >= 2 {
                let wins: Vec<[usize; 4]> = wave
                    .iter()
                    .map(|&((pty, ptx), _)| {
                        let x = ptx * edge;
                        let y = pty * edge;
                        let w = edge.min(self.header.grid.width - x);
                        let h = edge.min(self.header.grid.height - y);
                        [x, y, w, h]
                    })
                    .collect();
                self.prepare_windows(&wins, bands, max_bytes, cancel)?;
            }
            for &((pty, ptx), ref win_indices) in wave {
                check_cancel(cancel)?;
                let mut red_err = None;
                let mut red_ms = 0.0f64;
                if let Some(metrics) =
                    self.visit_native_tile(pty, ptx, bands, max_bytes, cancel, &mut |views| {
                        let t1 = Instant::now();
                        for (bp, view) in views.iter().enumerate() {
                            for &wi in win_indices {
                                let w = &tiles[wi];
                                for sel in &w.selections {
                                    reduce_typed_tile_into_offset(
                                        &mut accumulators[sel.zone][band_offset + bp],
                                        view,
                                        sel.spans,
                                        sel.cells,
                                        w.local_y,
                                        w.local_x,
                                        None,
                                        cancel,
                                    )?;
                                }
                            }
                        }
                        red_ms = t1.elapsed().as_secs_f64() * 1000.0;
                        Ok(())
                    })?
                {
                    total_io_calls += metrics.raster_io_calls;
                    total_read_ms += metrics.read_decode_ms;
                    total_red_ms += red_ms;
                } else {
                    red_err = Some(());
                }
                if red_err.is_some() {
                    return Ok(None);
                }
            }
        }
        Ok(Some(crate::source::NativeBatchReduction {
            raster_io_calls: total_io_calls,
            read_decode_ms: total_read_ms,
            reduction_ms: total_red_ms,
            raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
        }))
    }
}
impl StoredSummarySource for SkvSource {
    fn parallel_reader(&self) -> Option<&crate::source::SharedSource> {
        Some(self)
    }

    fn summary_layout(&self) -> &SummaryLayout {
        &self.layout
    }
    fn summary_read_buffer_bound(&self, bands: &[usize]) -> Result<usize> {
        ensure!(
            !bands.is_empty() && bands.len() <= 20,
            "SKV summary band budget exceeded"
        );
        // Up to8 remote pages plus one page copy; retained cache capacity is
        // charged separately. Include record/state and HTTP transport scratch.
        let pages = self.state().store.directory_range_pages().max(1);
        Ok(PAGE * (pages + 1)
            + crate::io::HTTP_SCRATCH_BYTES
            + RECORD
            + bands.len() * std::mem::size_of::<TileSummary>())
    }
    fn read_summary(
        &self,
        node: usize,
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<Vec<TileSummary>> {
        self.guarded(|| {
            ensure!(self.summaries, "SKV stored summaries unavailable");
            check_cancel(cancel)?;
            self.state().store.verify_local()?;
            self.summary_read_buffer_bound(bands)?;
            let [x0, y0, x1, y1] = self.bounds(node)?;
            let cells = (x1 - x0) * (y1 - y0);
            let mut result = Vec::with_capacity(bands.len());
            for &band in bands {
                let stored = *self
                    .mapping
                    .get(band)
                    .context("SKV summary band out of bounds")?;
                let record = self.record(node * self.header.bands() + stored, cancel)?;
                result.push(validated_state(
                    [
                        f64::from_bits(u64_at(&record, 64)),
                        f64::from_bits(u64_at(&record, 72)),
                    ],
                    u64_at(&record, 80),
                    f64::from_bits(u64_at(&record, 88)),
                    f64::from_bits(u64_at(&record, 96)),
                    cells,
                )?);
            }
            self.state().metrics.summary_states_read += bands.len();
            check_cancel(cancel)?;
            self.state().store.verify_local()?;
            Ok(result)
        })
    }
    fn prefetch_summary_nodes(
        &self,
        nodes: &[usize],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        if !self.summaries || nodes.is_empty() || bands.is_empty() {
            return Ok(());
        }
        self.guarded(|| {
            let total_bands = self.header.bands();
            let mut ids = Vec::with_capacity(nodes.len().saturating_mul(bands.len()));
            for &node in nodes {
                for &band in bands {
                    if let Some(&stored) = self.mapping.get(band) {
                        ids.push(node * total_bands + stored);
                    }
                }
            }
            self.prefetch_directory_for_records(&ids, cancel)
        })
    }
}

fn blank_record(id: usize, leaf: bool) -> [u8; RECORD] {
    let mut bytes = [0; RECORD];
    put_u32(&mut bytes, 28, u32::from(leaf));
    put_u64(&mut bytes, 104, id as u64);
    bytes
}
fn state_of(record: &[u8; RECORD], cells: usize) -> Result<Option<TileSummary>> {
    if u32_at(record, 28) & 2 == 0 {
        return Ok(None);
    }
    Ok(Some(validated_state(
        [
            f64::from_bits(u64_at(record, 64)),
            f64::from_bits(u64_at(record, 72)),
        ],
        u64_at(record, 80),
        f64::from_bits(u64_at(record, 88)),
        f64::from_bits(u64_at(record, 96)),
        cells,
    )?))
}
fn write_state(record: &mut [u8; RECORD], state: &TileSummary) -> Result<()> {
    let min = if state.valid_count == 0 {
        0.
    } else {
        state.min
    };
    let max = if state.valid_count == 0 {
        0.
    } else {
        state.max
    };
    validated_state(
        state.sum.parts(),
        state.valid_count as u64,
        min,
        max,
        state.valid_count,
    )?;
    let flags = u32_at(record, 28) | 2;
    put_u32(record, 28, flags);
    put_u64(record, 64, state.sum.parts()[0].to_bits());
    put_u64(record, 72, state.sum.parts()[1].to_bits());
    put_u64(record, 80, state.valid_count as u64);
    put_u64(record, 88, min.to_bits());
    put_u64(record, 96, max.to_bits());
    Ok(())
}
fn summarize(raster: &Raster, cancel: &AtomicBool) -> Result<TileSummary> {
    ensure!(
        raster.bands.len() == 1,
        "SKV summary expects a single typed band"
    );
    let band = &raster.bands[0];
    let mut state = TileSummary {
        sum: Sum::default(),
        valid_count: 0,
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
    };
    for (i, (&value, &valid)) in band.values.iter().zip(&band.valid).enumerate() {
        if i % 4096 == 0 {
            check_cancel(cancel)?;
        }
        if valid {
            state.sum.add(value);
            state.valid_count += 1;
            state.min = state.min.min(value);
            state.max = state.max.max(value);
        }
    }
    Ok(state)
}
#[inline]
fn summarize_leaf_bytes(
    samples_le: &[u8],
    mask: &[u8],
    cells: usize,
    info: &crate::source::RawBandMetadata,
) -> TileSummary {
    let stats = crate::typed_reduce::summarize_raw_contiguous(
        samples_le,
        (!all_mask_nonzero(mask)).then_some(mask),
        cells,
        info.scalar_type,
        info.nodata_f64_bits.map(f64::from_bits),
        f64::from_bits(info.scale_f64_bits),
        f64::from_bits(info.offset_f64_bits),
    );
    TileSummary {
        sum: stats.sum,
        valid_count: stats.count,
        min: stats.min,
        max: stats.max,
    }
}
fn merge_children(
    header: &Header,
    node: usize,
    band: usize,
    mut read: impl FnMut(usize) -> Result<[u8; RECORD]>,
) -> Result<Option<TileSummary>> {
    let layout = header.layout();
    let (level, &(nx, _, first)) = layout
        .levels
        .iter()
        .enumerate()
        .rev()
        .find(|(_, (_, _, offset))| node >= *offset)
        .context("SKV parent level missing")?;
    ensure!(level > 0, "SKV leaf has no children");
    let local = node - first;
    let (tx, ty) = (local % nx, local / nx);
    let (cnx, cny, child_first) = layout.levels[level - 1];
    let mut result = TileSummary {
        sum: Sum::default(),
        valid_count: 0,
        min: f64::INFINITY,
        max: f64::NEG_INFINITY,
    };
    for dy in 0..2 {
        for dx in 0..2 {
            let (x, y) = (tx * 2 + dx, ty * 2 + dy);
            if x >= cnx || y >= cny {
                continue;
            }
            let child = child_first + y * cnx + x;
            let [x0, y0, x1, y1] = layout.bounds(&header.grid, child)?;
            let Some(state) =
                state_of(&read(child * header.bands() + band)?, (x1 - x0) * (y1 - y0))?
            else {
                return Ok(None);
            };
            result.sum.merge(state.sum);
            result.valid_count = result
                .valid_count
                .checked_add(state.valid_count)
                .context("SKV summary count overflow")?;
            result.min = result.min.min(state.min);
            result.max = result.max.max(state.max);
        }
    }
    Ok(Some(result))
}
enum RecordStore {
    Memory(Vec<[u8; RECORD]>),
    Disk(File),
}
impl RecordStore {
    fn read(&mut self, id: usize) -> Result<[u8; RECORD]> {
        match self {
            Self::Memory(records) => records
                .get(id)
                .copied()
                .context("SKV record index out of bounds"),
            Self::Disk(file) => {
                file.seek(SeekFrom::Start((id * RECORD) as u64))?;
                let mut record = [0; RECORD];
                file.read_exact(&mut record)?;
                Ok(record)
            }
        }
    }
    fn write(&mut self, id: usize, record: &[u8; RECORD]) -> Result<()> {
        match self {
            Self::Memory(records) => {
                records[id] = *record;
                Ok(())
            }
            Self::Disk(file) => {
                file.seek(SeekFrom::Start((id * RECORD) as u64))?;
                file.write_all(record)?;
                Ok(())
            }
        }
    }
    fn read_page_records(&mut self, first_id: usize, dst: &mut [u8]) -> Result<()> {
        match self {
            Self::Memory(records) => {
                let count = dst.len() / RECORD;
                for (i, slot) in dst.chunks_exact_mut(RECORD).enumerate() {
                    slot.copy_from_slice(&records[first_id + i]);
                }
                debug_assert_eq!(count * RECORD, dst.len());
                Ok(())
            }
            Self::Disk(file) => {
                file.seek(SeekFrom::Start((first_id * RECORD) as u64))?;
                file.read_exact(dst)?;
                Ok(())
            }
        }
    }
}
fn verify_leaf_summary_record(
    header: &Header,
    id: usize,
    band: usize,
    bounds: [usize; 4],
    decoded: &[u8],
    record: &[u8; RECORD],
    cached_meta: &mut Option<RasterMetadata>,
    cancel: &AtomicBool,
) -> Result<()> {
    let [x0, y0, x1, y1] = bounds;
    let cells = (x1 - x0) * (y1 - y0);
    let sample = u64_at(record, 16) as usize;
    let computed = summarize_leaf_bytes(
        &decoded[..sample],
        &decoded[sample..],
        cells,
        &header.raw_metadata.bands[band],
    );
    let mut comparison = blank_record(id, true);
    if write_state(&mut comparison, &computed).is_ok() && comparison[64..104] == record[64..104] {
        return Ok(());
    }
    // Differential 1-lane fallback for files compiled with legacy 1-lane float order.
    let raw = RawWindow {
        width: x1 - x0,
        height: y1 - y0,
        bands: vec![RawBandWindow {
            samples_le: decoded[..sample].to_vec(),
            mask: decoded[sample..].to_vec(),
        }],
    };
    let metadata = cached_meta.get_or_insert_with(|| metadata_for_header(header));
    let normalized = raw.normalize(
        &header.raw_metadata,
        metadata,
        x0,
        y0,
        &[band],
        16 << 20,
        cancel,
    )?;
    let fallback = summarize(&normalized, cancel)?;
    let mut fallback_cmp = blank_record(id, true);
    write_state(&mut fallback_cmp, &fallback)?;
    ensure!(
        fallback_cmp[64..104] == record[64..104],
        "SKV summary does not match raw values or child states"
    );
    Ok(())
}
fn verify_complete(source: &SkvSource, check_logical: bool, cancel: &AtomicBool) -> Result<Value> {
    // A local exhaustive audit is a finite preparation operation, not ordinary
    // serving. It may visit every descriptor/payload, while retaining the same
    // bounded trace/page caches. Remote verification keeps all transport limits.
    let prior_limit = source.state().logical_read_limit;
    if matches!(source.state().store, Store::Local { .. }) {
        // Each record can read itself, its canonical group leader, and four
        // children (each possibly resolving a leader). Reserve ten descriptor
        // calls, each loading at most DIRECTORY_RANGE_PAGES pages, plus payload.
        let extra = source
            .header
            .records()?
            .checked_mul(10 * DIRECTORY_RANGE_PAGES + 1)
            .and_then(|n| n.checked_add(source.header.pages().ok()?))
            .context("SKV verification read budget overflow")?;
        let mut state = source.state();
        state.logical_read_limit = state
            .reads()
            .checked_add(extra)
            .context("SKV verification read budget overflow")?
            .max(prior_limit);
    }
    let prior_exhaustive = source.state().exhaustive_ordered_verify;
    source.state().exhaustive_ordered_verify = source.header.ordered_large_payloads();
    let result = verify_complete_inner(source, check_logical, cancel);
    source.state().exhaustive_ordered_verify = prior_exhaustive;
    source.state().logical_read_limit = prior_limit;
    result
}
fn verify_complete_inner(
    source: &SkvSource,
    check_logical: bool,
    cancel: &AtomicBool,
) -> Result<Value> {
    // Full inspection is explicit. Ordinary serving verifies only visited pages
    // and payloads and does not pretend that a header hash authenticates all data.
    let started = Instant::now();
    source.verify_immutable()?;
    let header = &source.header;
    let total_pages = header.pages()?;
    let total_records = header.records()?;
    let mut directory = blake3::Hasher::new();
    let mut page_id = 0usize;
    while page_id < total_pages {
        let batch_pages = if matches!(source.state().store, Store::Local { .. }) {
            (total_pages - page_id).min(64)
        } else {
            1
        };
        let bytes = source.state().read(
            "directory",
            BOOTSTRAP as u64 + page_id as u64 * PAGE as u64,
            batch_pages * PAGE,
            cancel,
        )?;
        for (i, page) in bytes.chunks_exact(PAGE).enumerate() {
            validate_page(header, page_id + i, page)?;
            directory.update(page);
        }
        page_id += batch_pages;
    }
    ensure!(
        directory.finalize().to_hex().as_str() == header.directory_digest,
        "SKV complete directory digest mismatch"
    );

    // Parallel multi-core verification fast path for local non-grouped SKV files:
    // preserves 100% of `source.record(id)` validation, overlap interval checks,
    // BLAKE3 payload hashes, decompressed bytes, summary checks, and metrics!
    let local_parallel_file = match &source.state().store {
        Store::Local { file, .. }
            if !header.grouped() && header.leaves() * header.bands() >= 16 =>
        {
            Some(file.get()?)
        }
        _ => None,
    };
    if let Some(file) = local_parallel_file {
        let leaf_total = header.leaves() * header.bands();
        let max_scalar = header
            .raw_metadata
            .bands
            .iter()
            .map(|b| b.scalar_type.byte_width())
            .max()
            .unwrap_or(8);
        let max_chunk_decoded = (header.chunk_edge * header.chunk_edge * (max_scalar + 1)).max(1);
        let wave_cap = ((16 << 20) / max_chunk_decoded).clamp(16, 512);
        let workers = crate::parallel::effective_threads(None).max(1);
        let layout = header.layout();
        let is_delta = header.predictor == "byte_delta_v1";
        let mut logical = blake3::Hasher::new();
        let mut states = 0usize;
        let mut raw_bytes = 0u64;
        let mut leaf_base = 0usize;
        let mut wave_records: Vec<(usize, [usize; 4], [u8; RECORD])> = Vec::with_capacity(wave_cap);
        while leaf_base < leaf_total {
            check_cancel(cancel)?;
            let wave_end = (leaf_base + wave_cap).min(leaf_total);
            wave_records.clear();
            for id in leaf_base..wave_end {
                let rec = source.record(id, cancel)?;
                let bounds = layout.bounds(&header.grid, id / header.bands())?;
                wave_records.push((id, bounds, rec));
            }
            let wave_out =
                crate::parallel::map_indexed(workers, wave_records.len(), cancel, |wi| {
                    let (id, bounds, rec) = wave_records[wi];
                    let band = id % header.bands();
                    let [x0, y0, x1, y1] = bounds;
                    let w = x1 - x0;
                    let h = y1 - y0;
                    let cells = w * h;
                    let off = u64_at(&rec, 0);
                    let enc_len = u32_at(&rec, 8) as usize;
                    let expected = u32_at(&rec, 12) as usize;
                    let sample_bytes = u64_at(&rec, 16) as usize;
                    let codec = u32_at(&rec, 24);
                    let scalar = header.raw_metadata.bands[band].scalar_type.byte_width();
                    TL_SKV_IO_SCRATCH.with(|cell| {
                        let mut scratch = cell.borrow_mut();
                        let (encoded, _) = &mut *scratch;
                        encoded.resize(enc_len, 0);
                        read_exact_at(&file, off, encoded)?;
                        let hash = payload_hash(header, id, &rec, encoded)?;
                        ensure!(
                            hash.as_bytes() == &rec[32..64],
                            "SKV payload checksum mismatch"
                        );
                        let t_dec = Instant::now();
                        let (mut decoded, ctx_peak) =
                            decode_report(encoded, codec, expected, cancel)?;
                        let dec_ms = t_dec.elapsed().as_secs_f64() * 1000.;
                        let mut pred_ms = 0.;
                        let mut pred_scratch = 0usize;
                        if is_delta {
                            let t_pred = Instant::now();
                            pred_scratch =
                                byte_delta(&mut decoded, sample_bytes, w, h, scalar, true, cancel)?;
                            pred_ms = t_pred.elapsed().as_secs_f64() * 1000.;
                        }
                        let mut verified_state = 0usize;
                        if let Some(stored) = state_of(&rec, cells)? {
                            let mut meta_cache = None;
                            verify_leaf_summary_record(
                                header,
                                id,
                                band,
                                bounds,
                                &decoded,
                                &rec,
                                &mut meta_cache,
                                cancel,
                            )?;
                            ensure!(
                                stored.valid_count <= cells,
                                "SKV summary count exceeds coverage"
                            );
                            verified_state = 1;
                        }
                        Ok((
                            id,
                            decoded,
                            enc_len as u64,
                            sample_bytes,
                            codec,
                            ctx_peak,
                            dec_ms,
                            pred_ms,
                            pred_scratch,
                            verified_state,
                        ))
                    })
                })?;
            {
                let mut state = source.state();
                for (
                    id,
                    decoded,
                    elen,
                    sample_bytes,
                    codec,
                    ctx_peak,
                    dec_ms,
                    pred_ms,
                    pred_scratch,
                    v_state,
                ) in wave_out
                {
                    logical.update(&(id as u64).to_le_bytes());
                    logical.update(&decoded);
                    let dlen = decoded.len() as u64;
                    raw_bytes += dlen;
                    states += v_state;
                    state.metrics.logical_reads += 1;
                    state.metrics.logical_bytes += elen;
                    state.metrics.raw_encoded_bytes += elen;
                    state.metrics.raw_decoded_bytes += dlen;
                    state.metrics.decoder_calls += usize::from(codec != 0);
                    state.metrics.materialized_cells +=
                        decoded.len().saturating_sub(sample_bytes) as u64;
                    state.metrics.decode_ms += dec_ms;
                    state.metrics.libdeflate_context_peak_bytes =
                        state.metrics.libdeflate_context_peak_bytes.max(ctx_peak);
                    state.metrics.predictor_decode_ms += pred_ms;
                    state.metrics.predictor_scratch_peak_bytes =
                        state.metrics.predictor_scratch_peak_bytes.max(pred_scratch);
                }
            }
            leaf_base = wave_end;
        }
        for id in leaf_total..total_records {
            check_cancel(cancel)?;
            let record = source.record(id, cancel)?;
            let node = id / header.bands();
            let band = id % header.bands();
            let [x0, y0, x1, y1] = layout.bounds(&header.grid, node)?;
            let cells = (x1 - x0) * (y1 - y0);
            let actual = merge_children(header, node, band, |child| source.record(child, cancel))?;
            if let Some(stored) = state_of(&record, cells)? {
                let computed = actual.context("SKV summary cannot be recomputed from children")?;
                let mut comparison = blank_record(id, false);
                write_state(&mut comparison, &computed)?;
                ensure!(
                    comparison[64..104] == record[64..104],
                    "SKV summary does not match raw values or child states"
                );
                ensure!(
                    stored.valid_count <= cells,
                    "SKV summary count exceeds coverage"
                );
                states += 1;
            }
        }
        let logical_digest = logical.finalize().to_hex().to_string();
        if check_logical {
            ensure!(
                logical_digest == header.logical_digest,
                "SKV complete logical digest mismatch"
            );
        }
        {
            let state = source.state();
            let mut position = header.data_offset()?;
            if !header.ordered_large_payloads() {
                ensure!(
                    state.intervals.len() == header.leaves() * header.groups_per_tile()?,
                    "SKV missing typed payload interval"
                );
                for &(begin, end, _) in &state.intervals {
                    ensure!(begin == position, "SKV payload gap or overlap");
                    position = end;
                }
                ensure!(
                    position == state.store.length(),
                    "SKV unreferenced trailing payload"
                );
            } else {
                ensure!(
                    state.intervals.len() <= MAX_LEAF_RECORDS,
                    "SKV ordered visited interval limit exceeded"
                );
            }
        }
        check_cancel(cancel)?;
        source.verify_immutable()?;
        return Ok(
            json!({"verified":true,"format":"skv","version":0,"all_stored_bands":header.bands(),
            "leaf_chunks":header.leaves()*header.bands(),"records":total_records,"summary_states_verified":states,
            "decoded_raw_bytes":raw_bytes,"logical_digest":logical_digest,"directory_digest":header.directory_digest,
            "root_blake3":source.root_digest,"verification_ms":started.elapsed().as_secs_f64()*1000.,
            "original_source_opened":false,"diagnostics":source.diagnostics()}),
        );
    }

    let mut logical = blake3::Hasher::new();
    let mut states = 0usize;
    let mut raw_bytes = 0u64;
    let mut verified_group: Option<(usize, Vec<u8>)> = None;
    let mut cached_meta: Option<RasterMetadata> = None;
    for id in 0..total_records {
        check_cancel(cancel)?;
        let record = source.record(id, cancel)?;
        let node = id / header.bands();
        let band = id % header.bands();
        let [x0, y0, x1, y1] = header.layout().bounds(&header.grid, node)?;
        let cells = (x1 - x0) * (y1 - y0);
        if node < header.leaves() {
            let decoded = if header.grouped() {
                let (leader, _) = header.canonical_group(id)?;
                if verified_group
                    .as_ref()
                    .is_none_or(|(prior, _)| *prior != leader)
                {
                    // Drop the preceding packet before reading its successor.
                    drop(verified_group.take());
                    let encoded = source.state().read(
                        "raw",
                        u64_at(&record, 0),
                        u32_at(&record, 8) as usize,
                        cancel,
                    )?;
                    let packed = source.decode_packet(id, &record, &encoded, cancel)?;
                    verified_group = Some((leader, packed));
                }
                source.group_member(
                    id,
                    &record,
                    &verified_group.as_ref().expect("group loaded").1,
                    cancel,
                )?
            } else {
                source.payload(id, &record, cancel)?
            };
            logical.update(&(id as u64).to_le_bytes());
            logical.update(&decoded);
            raw_bytes += decoded.len() as u64;
            if let Some(stored) = state_of(&record, cells)? {
                verify_leaf_summary_record(
                    header,
                    id,
                    band,
                    [x0, y0, x1, y1],
                    &decoded,
                    &record,
                    &mut cached_meta,
                    cancel,
                )?;
                ensure!(
                    stored.valid_count <= cells,
                    "SKV summary count exceeds coverage"
                );
                states += 1;
            }
        } else {
            let actual = merge_children(header, node, band, |child| source.record(child, cancel))?;
            if let Some(stored) = state_of(&record, cells)? {
                let computed = actual.context("SKV summary cannot be recomputed from children")?;
                let mut comparison = blank_record(id, false);
                write_state(&mut comparison, &computed)?;
                ensure!(
                    comparison[64..104] == record[64..104],
                    "SKV summary does not match raw values or child states"
                );
                ensure!(
                    stored.valid_count <= cells,
                    "SKV summary count exceeds coverage"
                );
                states += 1;
            }
        }
    }
    let logical_digest = logical.finalize().to_hex().to_string();
    if check_logical {
        ensure!(
            logical_digest == header.logical_digest,
            "SKV complete logical digest mismatch"
        );
    }
    {
        let state = source.state();
        let mut position = header.data_offset()?;
        if !header.ordered_large_payloads() {
            ensure!(
                state.intervals.len() == header.leaves() * header.groups_per_tile()?,
                "SKV missing typed payload interval"
            );
            for &(begin, end, _) in &state.intervals {
                ensure!(begin == position, "SKV payload gap or overlap");
                position = end;
            }
            ensure!(
                position == state.store.length(),
                "SKV unreferenced trailing payload"
            );
        } else {
            ensure!(
                state.intervals.len() <= MAX_LEAF_RECORDS,
                "SKV ordered visited interval limit exceeded"
            );
        }
    }
    check_cancel(cancel)?;
    source.verify_immutable()?;
    Ok(
        json!({"verified":true,"format":"skv","version":0,"all_stored_bands":header.bands(),
        "leaf_chunks":header.leaves()*header.bands(),"records":total_records,"summary_states_verified":states,
        "decoded_raw_bytes":raw_bytes,"logical_digest":logical_digest,"directory_digest":header.directory_digest,
        "root_blake3":source.root_digest,"verification_ms":started.elapsed().as_secs_f64()*1000.,
        "original_source_opened":false,"diagnostics":source.diagnostics()}),
    )
}
fn metadata_for_header(header: &Header) -> RasterMetadata {
    RasterMetadata {
        grid: header.grid.clone(),
        source_id: header.original_source_id.clone(),
        bands: header
            .raw_metadata
            .bands
            .iter()
            .map(|b| BandMetadata {
                data_type: format!("{:?}", b.scalar_type),
                nodata: b.nodata_f64_bits.map(f64::from_bits),
                scale: f64::from_bits(b.scale_f64_bits),
                offset: f64::from_bits(b.offset_f64_bits),
                unit: b.unit.clone(),
                block_size: (header.chunk_edge, header.chunk_edge),
            })
            .collect(),
    }
}
/// Explicit complete verification reads every directory record and payload. It
/// never follows original-source provenance and is not part of each query open.
pub fn verify(spec: &SourceSpec, cancel: &AtomicBool) -> Result<Value> {
    let source = SkvSource::open(spec, cancel)?;
    verify_complete(&source, true, cancel)
}
struct TemporaryFiles(Vec<PathBuf>);
impl Drop for TemporaryFiles {
    fn drop(&mut self) {
        for path in &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}
static BUILD_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Compile exactly the exposed typed source bands. Raw values and masks remain
/// native-width bytes; summaries are optional, derived normalized f64 states.
pub fn compile(
    source: &dyn WindowSource,
    output: &str,
    options: &CompileOptions,
    cancel: &AtomicBool,
) -> Result<Value> {
    let started = Instant::now();
    check_cancel(cancel)?;
    options.validate()?;
    source.verify_before_query()?;
    let raw_metadata = source
        .raw_metadata()
        .context("source does not support lossless typed SKV compilation")?
        .clone();
    ensure!(
        raw_metadata.bands.len() == source.metadata().bands.len(),
        "SKV raw/normalized metadata band mismatch"
    );
    let edge = resolve_chunk_edge(options.chunk_edge, &source.metadata().grid, &raw_metadata);
    let layout = SummaryLayout::new(&source.metadata().grid, edge, true)?;
    let mut generation = Sha256::new();
    generation.update(source.metadata().source_id.as_bytes());
    generation.update(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_nanos()
            .to_le_bytes(),
    );
    generation.update(BUILD_SEQUENCE.fetch_add(1, Ordering::Relaxed).to_le_bytes());
    generation.update(std::process::id().to_le_bytes());
    generation.update(serde_json::to_vec(options)?);
    let build_id = format!("{:x}", generation.finalize());
    let resolved_predictor = match options.predictor.as_str() {
        "auto" => {
            if options.codec != "none"
                && !raw_metadata.bands.is_empty()
                && raw_metadata
                    .bands
                    .iter()
                    .all(|b| b.scalar_type.byte_width() >= 2)
            {
                "byte_delta_v1".to_string()
            } else {
                "none".to_string()
            }
        }
        other => other.to_string(),
    };
    let mut header = Header {
        version: 0,
        grid: source.metadata().grid.clone(),
        raw_metadata,
        chunk_edge: edge,
        band_group: options.band_group,
        payload_layout: options.payload_layout.clone(),
        codec: options.codec.clone(),
        predictor: resolved_predictor,
        compression_level: options.compression_level,
        summaries: options.summaries,
        hierarchy: HierarchyDescription {
            tile_edge: layout.tile_edge,
            levels: layout.levels.clone(),
        },
        numerical_schema: SCHEMA.into(),
        build_id: build_id.clone(),
        original_source_id: source.metadata().source_id.clone(),
        original_identity: source.identity_descriptor(),
        logical_digest: "0".repeat(64),
        directory_digest: "0".repeat(64),
        summary_disabled_reason: None,
    };
    header.validate()?;
    let cells = edge * edge;
    let mut working = 32usize << 20;
    for band in 0..header.bands() {
        let extra = cells
            .checked_mul(3 * (header.raw_metadata.bands[band].scalar_type.byte_width() + 1) + 9)
            .and_then(|n| n.checked_add(4 << 20))
            .context("SKV build buffer overflow")?;
        let extra = if header.grouped() {
            extra
                .checked_add(2 * group::MAX_BYTES + (1 << 20))
                .context("SKV grouped build buffer overflow")?
        } else {
            extra
        };
        // Admission must cover the actual compiler schedule: a source may
        // prove a smaller footprint for an aligned chunk, or require more for
        // a later chunk crossing a physical block boundary. Readers without a
        // position-aware bound retain the conservative default trait contract.
        for node in 0..header.leaves() {
            check_cancel(cancel)?;
            let [x0, y0, x1, y1] = layout.bounds(&header.grid, node)?;
            let input = source.raw_read_buffer_bound_at(x0, y0, x1 - x0, y1 - y0, &[band])?;
            working = working.max(
                input
                    .checked_add(extra)
                    .context("SKV build buffer overflow")?,
            );
        }
    }
    check_cancel(cancel)?;
    ensure!(
        working <= options.working_bytes,
        "SKV compilation exceeds working memory budget: requires {working} bytes"
    );
    ensure!(
        header.data_offset()? < options.max_output_bytes,
        "SKV directory exceeds requested output limit"
    );
    let destination = Path::new(output);
    let name = destination
        .file_name()
        .context("SKV output needs a file name")?
        .to_str()
        .context("non-UTF8 SKV output")?;
    ensure!(
        !name.is_empty() && name != "." && name != "..",
        "invalid SKV output name"
    );
    let parent = fs::canonicalize(
        destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new(".")),
    )?;
    let destination = parent.join(name);
    ensure!(
        !destination.try_exists()?,
        "SKV output already exists; compilation never overwrites"
    );
    let temporary = parent.join(format!(".{name}.{}.incomplete", &build_id[..20]));
    let record_path = parent.join(format!(".{name}.{}.records", &build_id[..20]));
    let mut owned = TemporaryFiles(Vec::new());
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    owned.0.push(temporary.clone());
    let total_records = header.records()?;
    let record_table_bytes = total_records.saturating_mul(RECORD);
    let mut records = if record_table_bytes <= 16 << 20
        && working.saturating_add(record_table_bytes) <= options.working_bytes
    {
        RecordStore::Memory(vec![[0u8; RECORD]; total_records])
    } else {
        let rf = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&record_path)?;
        owned.0.push(record_path);
        rf.set_len(record_table_bytes as u64)?;
        RecordStore::Disk(rf)
    };
    file.set_len(header.data_offset()?)?;
    file.seek(SeekFrom::Start(header.data_offset()?))?;
    let mut write_buf = Vec::<u8>::with_capacity(1 << 20);
    let emit_payload = |file: &mut File, buf: &mut Vec<u8>, bytes: &[u8]| -> Result<()> {
        if bytes.len() >= (1 << 20) {
            if !buf.is_empty() {
                file.write_all(buf)?;
                buf.clear();
            }
            file.write_all(bytes)?;
        } else {
            if buf.len() + bytes.len() > (1 << 20) {
                file.write_all(buf)?;
                buf.clear();
            }
            buf.extend_from_slice(bytes);
        }
        Ok(())
    };
    let mut position = header.data_offset()?;
    let mut sample_bytes = 0u64;
    let mut mask_bytes = 0u64;
    let mut source_calls = 0usize;
    let mut source_read_ms = 0.;
    let mut compression_ms = 0.;
    let mut group_pack_ms = 0.;
    let mut predictor_encode_ms = 0.;
    let mut predictor_scratch_peak_bytes = 0;
    let mut summary_ms = 0.;
    let codec = u32::from(options.codec == "deflate");
    let is_delta = header.predictor == "byte_delta_v1";
    let mut all_summaries = options.summaries;
    // Independent-band storage keeps its historical physical order. Optional
    // row groups share one packet only within deterministic, bounded members.
    let mut physical_groups = Vec::new();
    let mut first = 0;
    while first < header.bands() {
        let count = if header.grouped() {
            header.band_group_bounds(first)?.1
        } else {
            options.band_group.min(header.bands() - first)
        };
        physical_groups.push((first, count));
        first += count;
    }

    let (nx, ny, _) = layout.levels[0];
    let workers = crate::parallel::effective_threads(None).max(1);
    let native_grid = source.native_tile_grid().filter(|_| header.leaves() >= 4);

    for (first, group_count) in physical_groups {
        let group_bands: Vec<usize> = (first..first + group_count).collect();
        let can_macro = if let Some((phys_w, phys_h)) = native_grid {
            group_count <= source.max_read_bands()
                && phys_w > 0
                && phys_h > 0
                && source
                    .raw_read_buffer_bound(edge, edge, &group_bands)
                    .is_ok_and(|b| b.saturating_add(16 << 20) <= options.working_bytes)
        } else {
            false
        };

        if can_macro {
            let (phys_w, phys_h) = native_grid.expect("checked native_tile_grid");
            let ideal_cy = if phys_h >= edge && phys_h <= 1024 && phys_h % edge == 0 {
                phys_h / edge
            } else {
                1
            };
            let base_cx = if phys_w >= edge && phys_w <= 1024 && phys_w % edge == 0 {
                (phys_w / edge) * (4096 / phys_w).clamp(1, 4)
            } else {
                (1024 / edge).clamp(1, 16)
            };
            let per_chunk_raw: usize = group_bands
                .iter()
                .map(|&b| cells * (header.raw_metadata.bands[b].scalar_type.byte_width() + 1))
                .sum::<usize>()
                .max(1);
            let strip_budget = (options.working_bytes / 2).max(4 << 20);
            let safe_uncompressed_cy =
                (strip_budget / (nx * per_chunk_raw).max(1)).clamp(1, ideal_cy);
            let mut active_cy = safe_uncompressed_cy;
            let mut cy0 = 0usize;
            while cy0 < ny {
                check_cancel(cancel)?;
                let cy1 = (cy0 + active_cy).min(ny);
                let sh_chunks = cy1 - cy0;
                let mut chunks_x = base_cx.min(nx).max(1);
                while chunks_x > 1
                    && source
                        .raw_read_buffer_bound(chunks_x * edge, sh_chunks * edge, &group_bands)
                        .map_or(true, |b| b.saturating_add(16 << 20) > options.working_bytes)
                {
                    chunks_x = (chunks_x / 2).max(1);
                }
                if sh_chunks > 1
                    && source
                        .raw_read_buffer_bound(chunks_x * edge, sh_chunks * edge, &group_bands)
                        .map_or(true, |b| b.saturating_add(16 << 20) > options.working_bytes)
                {
                    active_cy = 1;
                    continue;
                }

                let mut strip_raw_total = 0usize;
                let mut strip_enc_total = 0usize;
                if !header.grouped() {
                    let mut strip_slots: Vec<Option<(Vec<u8>, [u8; RECORD])>> =
                        vec![None; sh_chunks * nx * group_count];
                    let mut cx0 = 0usize;
                    while cx0 < nx {
                        check_cancel(cancel)?;
                        let cx1 = (cx0 + chunks_x).min(nx);
                        let sw_chunks = cx1 - cx0;
                        let mx0 = cx0 * edge;
                        let my0 = cy0 * edge;
                        let mw = (cx1 * edge).min(header.grid.width) - mx0;
                        let mh = (cy1 * edge).min(header.grid.height) - my0;
                        let (raw_macro, metrics) = source.read_raw_selected_window_cancellable(
                            mx0,
                            my0,
                            mw,
                            mh,
                            &group_bands,
                            options.working_bytes,
                            cancel,
                        )?;
                        source_calls += metrics.raster_io_calls;
                        source_read_ms += metrics.read_decode_ms;
                        ensure!(
                            raw_macro.width == mw
                                && raw_macro.height == mh
                                && raw_macro.bands.len() == group_count,
                            "source returned wrong raw chunk shape"
                        );
                        let sub_jobs = sh_chunks * sw_chunks * group_count;
                        let batch =
                            crate::parallel::map_indexed(workers, sub_jobs, cancel, |job| {
                                let g_idx = job % group_count;
                                let spatial = job / group_count;
                                let lcx = spatial % sw_chunks;
                                let lcy = spatial / sw_chunks;
                                let cx = cx0 + lcx;
                                let cy = cy0 + lcy;
                                let band = first + g_idx;
                                let node = cy * nx + cx;
                                let id = node * header.bands() + band;
                                let lx0 = lcx * edge;
                                let ly0 = lcy * edge;
                                let cw = edge.min(mw - lx0);
                                let ch = edge.min(mh - ly0);
                                let count = cw * ch;
                                let info = &header.raw_metadata.bands[band];
                                let scalar = info.scalar_type.byte_width();
                                let samples = count * scalar;
                                let src_band = &raw_macro.bands[g_idx];
                                let mut payload = vec![0u8; samples + count];
                                for r in 0..ch {
                                    let src_row_off = (ly0 + r) * mw + lx0;
                                    payload[r * cw * scalar..(r + 1) * cw * scalar]
                                        .copy_from_slice(
                                            &src_band.samples_le
                                                [src_row_off * scalar..(src_row_off + cw) * scalar],
                                        );
                                    payload[samples + r * cw..samples + (r + 1) * cw]
                                        .copy_from_slice(
                                            &src_band.mask[src_row_off..src_row_off + cw],
                                        );
                                }
                                let mut record = blank_record(id, true);
                                let mut summary_ok = true;
                                let mut sum_ms = 0.;
                                if options.summaries {
                                    let t0 = Instant::now();
                                    let state = summarize_leaf_bytes(
                                        &payload[..samples],
                                        &payload[samples..],
                                        count,
                                        info,
                                    );
                                    if write_state(&mut record, &state).is_err() {
                                        summary_ok = false;
                                    }
                                    sum_ms = t0.elapsed().as_secs_f64() * 1000.;
                                }
                                let mut pred_ms = 0.;
                                let mut pred_scratch = 0usize;
                                if is_delta {
                                    let t0 = Instant::now();
                                    pred_scratch = byte_delta(
                                        &mut payload,
                                        samples,
                                        cw,
                                        ch,
                                        scalar,
                                        false,
                                        cancel,
                                    )?;
                                    pred_ms = t0.elapsed().as_secs_f64() * 1000.;
                                }
                                let t_comp = Instant::now();
                                let encoded =
                                    encode(&payload, codec, options.compression_level, cancel)?;
                                let comp_ms = t_comp.elapsed().as_secs_f64() * 1000.;
                                ensure!(
                                    !encoded.is_empty() && encoded.len() <= 4 << 20,
                                    "SKV encoded chunk exceeds limit"
                                );
                                put_u32(&mut record, 8, encoded.len() as u32);
                                put_u32(&mut record, 12, payload.len() as u32);
                                put_u64(&mut record, 16, samples as u64);
                                put_u32(&mut record, 24, codec);
                                let mut hash = blake3::Hasher::new();
                                hash.update(&(id as u64).to_le_bytes());
                                hash.update(&encoded);
                                record[32..64].copy_from_slice(hash.finalize().as_bytes());
                                let slot_idx = (lcy * nx + cx) * group_count + g_idx;
                                Ok((
                                    slot_idx,
                                    encoded,
                                    record,
                                    summary_ok,
                                    samples,
                                    count,
                                    sum_ms,
                                    pred_ms,
                                    pred_scratch,
                                    comp_ms,
                                ))
                            })?;
                        drop(raw_macro);
                        for (
                            slot_idx,
                            encoded,
                            record,
                            summary_ok,
                            samples,
                            count,
                            sum_ms,
                            pred_ms,
                            pred_scratch,
                            comp_ms,
                        ) in batch
                        {
                            if !summary_ok {
                                all_summaries = false;
                            }
                            sample_bytes += samples as u64;
                            mask_bytes += count as u64;
                            strip_raw_total += samples + count;
                            strip_enc_total += encoded.len();
                            summary_ms += sum_ms;
                            predictor_encode_ms += pred_ms;
                            predictor_scratch_peak_bytes =
                                predictor_scratch_peak_bytes.max(pred_scratch);
                            compression_ms += comp_ms;
                            strip_slots[slot_idx] = Some((encoded, record));
                        }
                        cx0 = cx1;
                    }
                    for (slot_idx, slot) in strip_slots.into_iter().enumerate() {
                        let (encoded, mut record) = slot.expect("strip slot populated");
                        let g_idx = slot_idx % group_count;
                        let spatial = slot_idx / group_count;
                        let cx = spatial % nx;
                        let lcy = spatial / nx;
                        let node = (cy0 + lcy) * nx + cx;
                        let id = node * header.bands() + first + g_idx;
                        let end = position
                            .checked_add(encoded.len() as u64)
                            .context("SKV output size overflow")?;
                        ensure!(
                            end <= options.max_output_bytes,
                            "SKV compilation exceeds requested output byte limit"
                        );
                        put_u64(&mut record, 0, position);
                        emit_payload(&mut file, &mut write_buf, &encoded)?;
                        records.write(id, &record)?;
                        position = end;
                    }
                } else {
                    // Parallel macro-window `row_group_v1` encoder across all `group_count` bands!
                    let mut strip_slots: Vec<Option<(Vec<u8>, Vec<[u8; RECORD]>)>> =
                        vec![None; sh_chunks * nx];
                    let mut cx0 = 0usize;
                    while cx0 < nx {
                        check_cancel(cancel)?;
                        let cx1 = (cx0 + chunks_x).min(nx);
                        let sw_chunks = cx1 - cx0;
                        let mx0 = cx0 * edge;
                        let my0 = cy0 * edge;
                        let mw = (cx1 * edge).min(header.grid.width) - mx0;
                        let mh = (cy1 * edge).min(header.grid.height) - my0;
                        let (raw_macro, metrics) = source.read_raw_selected_window_cancellable(
                            mx0,
                            my0,
                            mw,
                            mh,
                            &group_bands,
                            options.working_bytes,
                            cancel,
                        )?;
                        source_calls += metrics.raster_io_calls;
                        source_read_ms += metrics.read_decode_ms;
                        ensure!(
                            raw_macro.width == mw
                                && raw_macro.height == mh
                                && raw_macro.bands.len() == group_count,
                            "source returned wrong raw chunk shape"
                        );
                        let sub_jobs = sh_chunks * sw_chunks;
                        let batch =
                            crate::parallel::map_indexed(workers, sub_jobs, cancel, |job| {
                                let lcx = job % sw_chunks;
                                let lcy = job / sw_chunks;
                                let cx = cx0 + lcx;
                                let cy = cy0 + lcy;
                                let node = cy * nx + cx;
                                let leader = node * header.bands() + first;
                                let lx0 = lcx * edge;
                                let ly0 = lcy * edge;
                                let cw = edge.min(mw - lx0);
                                let ch = edge.min(mh - ly0);
                                let count = cw * ch;
                                let scalar =
                                    header.raw_metadata.bands[first].scalar_type.byte_width();
                                let samples = count * scalar;
                                let (_, band_bytes) = group::shape(cw, ch, scalar, group_count)?;
                                let mut group_packet = vec![0u8; band_bytes * group_count];
                                let mut group_records = Vec::with_capacity(group_count);
                                let mut payload = vec![0u8; samples + count];
                                let mut summary_ok = true;
                                let mut sum_ms = 0.;
                                let mut pred_ms = 0.;
                                let mut pred_scratch = 0usize;
                                let mut pack_ms = 0.;
                                for g_idx in 0..group_count {
                                    let band = first + g_idx;
                                    let id = leader + g_idx;
                                    let src_band = &raw_macro.bands[g_idx];
                                    for r in 0..ch {
                                        let src_row_off = (ly0 + r) * mw + lx0;
                                        payload[r * cw * scalar..(r + 1) * cw * scalar]
                                            .copy_from_slice(
                                                &src_band.samples_le[src_row_off * scalar
                                                    ..(src_row_off + cw) * scalar],
                                            );
                                        payload[samples + r * cw..samples + (r + 1) * cw]
                                            .copy_from_slice(
                                                &src_band.mask[src_row_off..src_row_off + cw],
                                            );
                                    }
                                    let mut record = blank_record(id, true);
                                    if options.summaries {
                                        let t0 = Instant::now();
                                        let state = summarize_leaf_bytes(
                                            &payload[..samples],
                                            &payload[samples..],
                                            count,
                                            &header.raw_metadata.bands[band],
                                        );
                                        if write_state(&mut record, &state).is_err() {
                                            summary_ok = false;
                                        }
                                        sum_ms += t0.elapsed().as_secs_f64() * 1000.;
                                    }
                                    if is_delta {
                                        let t0 = Instant::now();
                                        let sc = byte_delta(
                                            &mut payload,
                                            samples,
                                            cw,
                                            ch,
                                            scalar,
                                            false,
                                            cancel,
                                        )?;
                                        pred_ms += t0.elapsed().as_secs_f64() * 1000.;
                                        pred_scratch = pred_scratch.max(sc);
                                    }
                                    let t_pack = Instant::now();
                                    group::insert(
                                        &mut group_packet,
                                        &payload,
                                        g_idx,
                                        group_count,
                                        cw,
                                        ch,
                                        scalar,
                                        is_delta,
                                        cancel,
                                    )?;
                                    pack_ms += t_pack.elapsed().as_secs_f64() * 1000.;
                                    group_records.push(record);
                                }
                                let t_comp = Instant::now();
                                let (encoded, stored_codec) = group::encode(
                                    &group_packet,
                                    codec,
                                    options.compression_level,
                                    cancel,
                                )?;
                                let comp_ms = t_comp.elapsed().as_secs_f64() * 1000.;
                                let mut group_digest = None;
                                for (member, record) in group_records.iter_mut().enumerate() {
                                    let id = leader + member;
                                    put_u32(record, 8, encoded.len() as u32);
                                    put_u32(record, 12, group_packet.len() as u32);
                                    put_u64(record, 16, samples as u64);
                                    put_u32(record, 24, stored_codec);
                                    put_u64(record, 112, leader as u64);
                                    put_u32(record, 120, group_count as u32);
                                    let digest = match group_digest {
                                        Some(digest) => digest,
                                        None => {
                                            let d = payload_hash(&header, id, record, &encoded)?;
                                            group_digest = Some(d);
                                            d
                                        }
                                    };
                                    record[32..64].copy_from_slice(digest.as_bytes());
                                }
                                let slot_idx = lcy * nx + cx;
                                Ok((
                                    slot_idx,
                                    encoded,
                                    group_records,
                                    summary_ok,
                                    samples * group_count,
                                    count * group_count,
                                    sum_ms,
                                    pred_ms,
                                    pred_scratch,
                                    pack_ms,
                                    comp_ms,
                                ))
                            })?;
                        drop(raw_macro);
                        for (
                            slot_idx,
                            encoded,
                            group_records,
                            summary_ok,
                            samples_tot,
                            mask_tot,
                            sum_ms,
                            pred_ms,
                            pred_scratch,
                            pack_ms,
                            comp_ms,
                        ) in batch
                        {
                            if !summary_ok {
                                all_summaries = false;
                            }
                            sample_bytes += samples_tot as u64;
                            mask_bytes += mask_tot as u64;
                            strip_raw_total += samples_tot + mask_tot;
                            strip_enc_total += encoded.len();
                            summary_ms += sum_ms;
                            predictor_encode_ms += pred_ms;
                            predictor_scratch_peak_bytes =
                                predictor_scratch_peak_bytes.max(pred_scratch);
                            group_pack_ms += pack_ms;
                            compression_ms += comp_ms;
                            strip_slots[slot_idx] = Some((encoded, group_records));
                        }
                        cx0 = cx1;
                    }
                    for (slot_idx, slot) in strip_slots.into_iter().enumerate() {
                        let (encoded, group_records) = slot.expect("strip group slot populated");
                        let cx = slot_idx % nx;
                        let lcy = slot_idx / nx;
                        let node = (cy0 + lcy) * nx + cx;
                        let leader = node * header.bands() + first;
                        let end = position
                            .checked_add(encoded.len() as u64)
                            .context("SKV output size overflow")?;
                        ensure!(
                            end <= options.max_output_bytes,
                            "SKV compilation exceeds requested output byte limit"
                        );
                        for (member, mut record) in group_records.into_iter().enumerate() {
                            put_u64(&mut record, 0, position);
                            records.write(leader + member, &record)?;
                        }
                        emit_payload(&mut file, &mut write_buf, &encoded)?;
                        position = end;
                    }
                }
                // Upgrade strip height up to physical tile height `ideal_cy` once empirical
                // compression shows the full physical strip fits easily inside 25% of budget.
                if codec == 1
                    && active_cy < ideal_cy
                    && strip_raw_total > 0
                    && strip_enc_total.saturating_mul(ideal_cy) / sh_chunks.max(1)
                        <= strip_budget / 2
                {
                    active_cy = ideal_cy;
                } else if strip_enc_total > strip_budget && active_cy > 1 {
                    active_cy = (active_cy / 2).max(1);
                }
                cy0 = cy1;
            }
            continue;
        }

        // Exact chunk-by-chunk reference path (custom WindowSource wrappers / tiny rasters).
        for node in 0..header.leaves() {
            let [x0, y0, x1, y1] = layout.bounds(&header.grid, node)?;
            let mut group_packet = if header.grouped() {
                let scalar = header.raw_metadata.bands[first].scalar_type.byte_width();
                let (_, band_bytes) = group::shape(x1 - x0, y1 - y0, scalar, group_count)?;
                vec![0; band_bytes * group_count]
            } else {
                Vec::new()
            };
            let mut group_records =
                Vec::with_capacity(if header.grouped() { group_count } else { 0 });
            for band in first..first + group_count {
                check_cancel(cancel)?;
                let id = node * header.bands() + band;
                let (raw, metrics) = source.read_raw_selected_window_cancellable(
                    x0,
                    y0,
                    x1 - x0,
                    y1 - y0,
                    &[band],
                    options.working_bytes,
                    cancel,
                )?;
                source_calls += metrics.raster_io_calls;
                source_read_ms += metrics.read_decode_ms;
                ensure!(
                    raw.width == x1 - x0 && raw.height == y1 - y0 && raw.bands.len() == 1,
                    "source returned wrong raw chunk shape"
                );
                let count = (x1 - x0) * (y1 - y0);
                let samples = count * header.raw_metadata.bands[band].scalar_type.byte_width();
                ensure!(
                    raw.bands[0].samples_le.len() == samples && raw.bands[0].mask.len() == count,
                    "source returned wrong raw chunk bytes"
                );
                let mut record = blank_record(id, true);
                if options.summaries {
                    let time = Instant::now();
                    let state = summarize_leaf_bytes(
                        &raw.bands[0].samples_le,
                        &raw.bands[0].mask,
                        count,
                        &header.raw_metadata.bands[band],
                    );
                    if write_state(&mut record, &state).is_err() {
                        all_summaries = false;
                    }
                    summary_ms += time.elapsed().as_secs_f64() * 1000.;
                }
                let mut payload = Vec::with_capacity(samples + count);
                payload.extend_from_slice(&raw.bands[0].samples_le);
                payload.extend_from_slice(&raw.bands[0].mask);
                if is_delta {
                    let time = Instant::now();
                    let scratch = byte_delta(
                        &mut payload,
                        samples,
                        x1 - x0,
                        y1 - y0,
                        header.raw_metadata.bands[band].scalar_type.byte_width(),
                        false,
                        cancel,
                    )?;
                    predictor_encode_ms += time.elapsed().as_secs_f64() * 1000.;
                    predictor_scratch_peak_bytes = predictor_scratch_peak_bytes.max(scratch);
                }
                if header.grouped() {
                    let time = Instant::now();
                    group::insert(
                        &mut group_packet,
                        &payload,
                        band - first,
                        group_count,
                        x1 - x0,
                        y1 - y0,
                        header.raw_metadata.bands[band].scalar_type.byte_width(),
                        is_delta,
                        cancel,
                    )?;
                    group_pack_ms += time.elapsed().as_secs_f64() * 1000.;
                    group_records.push(record);
                    sample_bytes += samples as u64;
                    mask_bytes += count as u64;
                    continue;
                }
                let time = Instant::now();
                let encoded = encode(&payload, codec, options.compression_level, cancel)?;
                compression_ms += time.elapsed().as_secs_f64() * 1000.;
                ensure!(
                    !encoded.is_empty() && encoded.len() <= 4 << 20,
                    "SKV encoded chunk exceeds limit"
                );
                let end = position
                    .checked_add(encoded.len() as u64)
                    .context("SKV output size overflow")?;
                ensure!(
                    end <= options.max_output_bytes,
                    "SKV compilation exceeds requested output byte limit"
                );
                put_u64(&mut record, 0, position);
                put_u32(&mut record, 8, encoded.len() as u32);
                put_u32(&mut record, 12, payload.len() as u32);
                put_u64(&mut record, 16, samples as u64);
                put_u32(&mut record, 24, codec);
                let mut hash = blake3::Hasher::new();
                hash.update(&(id as u64).to_le_bytes());
                hash.update(&encoded);
                record[32..64].copy_from_slice(hash.finalize().as_bytes());
                emit_payload(&mut file, &mut write_buf, &encoded)?;
                records.write(id, &record)?;
                position = end;
                sample_bytes += samples as u64;
                mask_bytes += count as u64;
            }
            if header.grouped() {
                let time = Instant::now();
                let (encoded, stored_codec) =
                    group::encode(&group_packet, codec, options.compression_level, cancel)?;
                compression_ms += time.elapsed().as_secs_f64() * 1000.;
                let end = position
                    .checked_add(encoded.len() as u64)
                    .context("SKV output size overflow")?;
                ensure!(
                    end <= options.max_output_bytes,
                    "SKV compilation exceeds requested output byte limit"
                );
                let leader = node * header.bands() + first;
                let count = (x1 - x0) * (y1 - y0);
                let mut group_digest = None;
                for (member, mut record) in group_records.into_iter().enumerate() {
                    let id = leader + member;
                    put_u64(&mut record, 0, position);
                    put_u32(&mut record, 8, encoded.len() as u32);
                    put_u32(&mut record, 12, group_packet.len() as u32);
                    put_u64(
                        &mut record,
                        16,
                        (count * header.raw_metadata.bands[first].scalar_type.byte_width()) as u64,
                    );
                    put_u32(&mut record, 24, stored_codec);
                    put_u64(&mut record, 112, leader as u64);
                    put_u32(&mut record, 120, group_count as u32);
                    let digest = match group_digest {
                        Some(digest) => digest,
                        None => {
                            let digest = payload_hash(&header, id, &record, &encoded)?;
                            group_digest = Some(digest);
                            digest
                        }
                    };
                    record[32..64].copy_from_slice(digest.as_bytes());
                    records.write(id, &record)?;
                }
                emit_payload(&mut file, &mut write_buf, &encoded)?;
                position = end;
            }
        }
    }
    if !write_buf.is_empty() {
        file.write_all(&write_buf)?;
        write_buf.clear();
    }
    for node in header.leaves()..layout.records()? {
        for band in 0..header.bands() {
            check_cancel(cancel)?;
            let id = node * header.bands() + band;
            let mut record = blank_record(id, false);
            if options.summaries {
                let time = Instant::now();
                match merge_children(&header, node, band, |child| records.read(child))? {
                    Some(state) => {
                        if write_state(&mut record, &state).is_err() {
                            all_summaries = false;
                        }
                    }
                    None => all_summaries = false,
                }
                summary_ms += time.elapsed().as_secs_f64() * 1000.;
            }
            records.write(id, &record)?;
        }
    }
    header.summaries = all_summaries;
    if options.summaries && !all_summaries {
        header.summary_disabled_reason =
            Some("nonfinite_or_unrepresentable_compensated_state".into());
    }
    let assemble = Instant::now();
    let mut directory = blake3::Hasher::new();
    file.seek(SeekFrom::Start(BOOTSTRAP as u64))?;
    let mut page = vec![0; PAGE];
    for page_id in 0..header.pages()? {
        check_cancel(cancel)?;
        page.fill(0);
        let first_id = page_id * RECORDS_PER_PAGE;
        let count = (total_records - first_id).min(RECORDS_PER_PAGE);
        page[..4].copy_from_slice(b"SKVP");
        page[6..8].copy_from_slice(&(count as u16).to_le_bytes());
        put_u64(&mut page, 8, page_id as u64);
        records.read_page_records(first_id, &mut page[16..16 + count * RECORD])?;
        let checksum = blake3::hash(&page[..PAGE - 32]);
        page[PAGE - 32..].copy_from_slice(checksum.as_bytes());
        directory.update(&page);
        emit_payload(&mut file, &mut write_buf, &page)?;
    }
    if !write_buf.is_empty() {
        file.write_all(&write_buf)?;
        write_buf.clear();
    }
    header.directory_digest = directory.finalize().to_hex().to_string();
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&encode_header(&header, position, cancel)?)?;
    file.flush()?;
    let assembly_ms = assemble.elapsed().as_secs_f64() * 1000.;
    let temp_spec: SourceSpec = serde_json::from_value(
        json!({"location":temporary.to_str().context("non-UTF8 SKV temporary path")?,"format":"skv"}),
    )?;
    let verifier = SkvSource::open(&temp_spec, cancel)?;
    let verification = verify_complete(&verifier, false, cancel)?;
    header.logical_digest = verification["logical_digest"]
        .as_str()
        .context("missing SKV verifier digest")?
        .into();
    drop(verifier);
    let bootstrap = encode_header(&header, position, cancel)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&bootstrap)?;
    file.sync_all()?;
    // Report a portable content identity, charging this complete pass to build
    // cost. Queries only rehash when the caller explicitly requests verification.
    let hash_time = Instant::now();
    file.seek(SeekFrom::Start(0))?;
    let mut sha = Sha256::new();
    let mut remaining = position;
    // Reuse bounded heap buffer for final SHA256 pass.
    let mut buffer = vec![0u8; 262_144];
    while remaining > 0 {
        check_cancel(cancel)?;
        let n = remaining.min(buffer.len() as u64) as usize;
        file.read_exact(&mut buffer[..n])?;
        sha.update(&buffer[..n]);
        remaining -= n as u64;
    }
    let sha256 = format!("{:x}", sha.finalize());
    let content_hash_ms = hash_time.elapsed().as_secs_f64() * 1000.;
    let peak_scratch_file_bytes = if matches!(records, RecordStore::Disk(_)) {
        position + record_table_bytes as u64
    } else {
        position
    };
    drop(file);
    source.verify_immutable()?;
    check_cancel(cancel)?;
    // hard_link is an atomic no-replace publication on the same filesystem.
    // Unsupported filesystems fail closed and retain no final destination.
    fs::hard_link(&temporary, &destination)
        .context("cannot atomically create SKV destination without replacement")?;
    #[cfg(unix)]
    let directory_sync = File::open(&parent)
        .and_then(|directory| directory.sync_all())
        .is_ok();
    #[cfg(not(unix))]
    let directory_sync = {
        let _ = &parent;
        false
    };
    let mut receipt = json!({"compiled":true,"format":"skv","version":0,"unstable":true,"output":destination,
        "build_id":build_id,"sha256":sha256,"byte_length":position,"logical_digest":header.logical_digest,
        "root_blake3":blake3::hash(&bootstrap).to_hex().to_string(),"directory_digest":header.directory_digest,
        "grid":header.grid,"bands":header.bands(),"summaries":header.summaries,"summary_disabled_reason":header.summary_disabled_reason,
        "sample_bytes":sample_bytes,"mask_bytes":mask_bytes,"directory_bytes":header.pages()?*PAGE,
        "bootstrap_bytes":BOOTSTRAP,"encoded_payload_bytes":position-header.data_offset()?,"leaf_chunks":header.leaves()*header.bands(),
        "working_bound_bytes":working,"source_retained_bytes":source.retained_memory_bound(),
        "peak_scratch_file_bytes":peak_scratch_file_bytes,
        "source_raster_io_calls":source_calls,"source_read_decode_ms":source_read_ms,"compression_ms":compression_ms,
        "summary_ms":summary_ms,"directory_assembly_ms":assembly_ms,"content_sha256_ms":content_hash_ms,"content_sha256_read_bytes":position,
        "verification":verification,"source_diagnostics":source.diagnostics(),"source_identity":source.identity_descriptor(),
        "directory_sync_completed":directory_sync,"elapsed_ms":started.elapsed().as_secs_f64()*1000.,
        "serving_requires_original":false,"overwrite":false});
    receipt["codec"] = json!(header.codec);
    receipt["predictor"] = json!(header.predictor);
    receipt["payload_layout"] = json!(header.payload_layout);
    receipt["chunk_edge"] = json!(header.chunk_edge);
    receipt["band_group"] = json!(header.band_group);
    receipt["group_pack_ms"] = json!(group_pack_ms);
    receipt["payload_checksum_scope"] = json!(if header.grouped() {
        "once_per_canonical_group_packet"
    } else {
        "once_per_independent_band_chunk"
    });
    receipt["physical_payloads"] = json!(header.leaves() * header.groups_per_tile()?);
    receipt["maximum_group_bytes"] = if header.grouped() {
        json!(group::MAX_BYTES)
    } else {
        Value::Null
    };
    receipt["predictor_encode_ms"] = json!(predictor_encode_ms);
    receipt["predictor_scratch_peak_bytes"] = json!(predictor_scratch_peak_bytes);
    drop(records);
    drop(owned);
    Ok(receipt)
}

#[cfg(all(test, feature = "gdal"))]
mod tests {
    use super::*;
    use gdal::{DriverManager, raster::Buffer, spatial_ref::SpatialRef};
    use std::cell::Cell;
    fn set_sparse_len(file: &File, length: u64) {
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            const FSCTL_SET_SPARSE: u32 = 0x0009_00c4;
            unsafe extern "system" {
                fn DeviceIoControl(
                    h_device: *mut std::ffi::c_void,
                    dw_io_control_code: u32,
                    lp_in_buffer: *mut std::ffi::c_void,
                    n_in_buffer_size: u32,
                    lp_out_buffer: *mut std::ffi::c_void,
                    n_out_buffer_size: u32,
                    lp_bytes_returned: *mut u32,
                    lp_overlapped: *mut std::ffi::c_void,
                ) -> i32;
            }
            let mut returned = 0u32;
            // SAFETY: valid OS file handle; FSCTL_SET_SPARSE takes no input/output buffers.
            unsafe {
                let _ = DeviceIoControl(
                    file.as_raw_handle(),
                    FSCTL_SET_SPARSE,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    0,
                    &mut returned,
                    std::ptr::null_mut(),
                );
            }
        }
        file.set_len(length).unwrap();
    }
    fn spec(path: &Path) -> SourceSpec {
        serde_json::from_value(json!({"location":path,"format":"skv"})).unwrap()
    }
    fn fixture(path: &Path, huge: bool) {
        let mut dataset = DriverManager::get_driver_by_name("GTiff")
            .unwrap()
            .create_with_band_type::<f64, _>(path, 129, 131, 1)
            .unwrap();
        dataset
            .set_geo_transform(&[0., 1., 0., 131., 0., -1.])
            .unwrap();
        dataset
            .set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
            .unwrap();
        let values = (0..129 * 131)
            .map(|i| {
                if huge {
                    f64::MAX
                } else {
                    (i % 197) as f64 - 98.
                }
            })
            .collect();
        dataset
            .rasterband(1)
            .unwrap()
            .write((0, 0), (129, 131), &mut Buffer::new((129, 131), values))
            .unwrap();
        dataset.flush_cache().unwrap();
    }
    fn built(dir: &Path, huge: bool) -> (PathBuf, Value) {
        let input = dir.join("input.tif");
        fixture(&input, huge);
        let input_spec = serde_json::from_value(json!({"location":input})).unwrap();
        let source =
            crate::io::open_source_for_compile(&input_spec, &AtomicBool::new(false)).unwrap();
        let target = dir.join("input.skv");
        let options = CompileOptions {
            chunk_edge: 64,
            ..Default::default()
        };
        let receipt = compile(
            source.as_ref(),
            target.to_str().unwrap(),
            &options,
            &AtomicBool::new(false),
        )
        .unwrap();
        (target, receipt)
    }
    fn bootstrap_hash(bytes: &mut [u8]) {
        let hash = blake3::hash(&bytes[..BOOTSTRAP - 32]);
        bytes[BOOTSTRAP - 32..BOOTSTRAP].copy_from_slice(hash.as_bytes());
    }
    fn mutate_record(bytes: &mut [u8], id: usize, change: impl FnOnce(&mut [u8])) {
        let page_start = BOOTSTRAP + id / RECORDS_PER_PAGE * PAGE;
        let at = page_start + 16 + id % RECORDS_PER_PAGE * RECORD;
        change(&mut bytes[at..at + RECORD]);
        let hash = blake3::hash(&bytes[page_start..page_start + PAGE - 32]);
        bytes[page_start + PAGE - 32..page_start + PAGE].copy_from_slice(hash.as_bytes());
        let mut header = decode_header(
            &bytes[..BOOTSTRAP],
            bytes.len() as u64,
            &AtomicBool::new(false),
        )
        .unwrap();
        header.directory_digest =
            blake3::hash(&bytes[BOOTSTRAP..header.data_offset().unwrap() as usize])
                .to_hex()
                .to_string();
        let encoded = encode_header(&header, bytes.len() as u64, &AtomicBool::new(false)).unwrap();
        bytes[..BOOTSTRAP].copy_from_slice(&encoded);
    }
    #[test]
    fn large_grid_capacity_is_bounded_and_preserves_existing_header_layout() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let old = SkvSource::open(&spec(&path), &AtomicBool::new(false)).unwrap();
        assert_eq!(old.state().intervals.capacity(), 9);
        let mut header = old.header.clone();
        header.grid.width = 17643;
        header.grid.height = 11708;
        header.chunk_edge = 256;
        header.band_group = 36;
        header.payload_layout = "row_group_v1".into();
        let mut band = header.raw_metadata.bands[0].clone();
        band.scalar_type = crate::source::RawScalarType::Float32;
        header.raw_metadata.bands = (0..36)
            .map(|i| {
                let mut value = band.clone();
                value.original_band_index = i;
                value
            })
            .collect();
        header.raw_metadata.source_band_count = 36;
        header.hierarchy = HierarchyDescription {
            tile_edge: 256,
            levels: SummaryLayout::new(&header.grid, 256, true).unwrap().levels,
        };
        header.validate().unwrap();
        assert_eq!(header.leaves() * header.bands(), 114264);
        assert_eq!(header.groups_per_tile().unwrap(), 4);
        assert_eq!(header.band_group_bounds(0).unwrap(), (0, 10));
        let large = dir.path().join("large_grid-header.skv");
        let length = header.data_offset().unwrap() + 1;
        let bytes = encode_header(&header, length, &AtomicBool::new(false)).unwrap();
        fs::write(&large, bytes).unwrap();
        let f = OpenOptions::new().write(true).open(&large).unwrap();
        set_sparse_len(&f, length);
        drop(f);
        let opened = SkvSource::open(&spec(&large), &AtomicBool::new(false)).unwrap();
        assert_eq!(opened.state().intervals.capacity(), 12696);
        assert!(opened.retained <= crate::source::NATIVE_SOURCE_RETAINED_BYTES);
        // Capacity extension changes no header version or byte interpretation.
        assert_eq!(opened.header.version, 0);
        header.payload_layout = "band".into();
        let bytes = encode_header(&header, length, &AtomicBool::new(false)).unwrap();
        let independent = dir.path().join("large_grid-band-header.skv");
        fs::write(&independent, bytes).unwrap();
        let f = OpenOptions::new().write(true).open(&independent).unwrap();
        set_sparse_len(&f, length);
        drop(f);
        let band_source = SkvSource::open(&spec(&independent), &AtomicBool::new(false)).unwrap();
        assert_eq!(band_source.state().intervals.capacity(), 114264);
        assert!(band_source.retained <= crate::source::NATIVE_SOURCE_RETAINED_BYTES);
        header.chunk_edge = 128;
        header.hierarchy = HierarchyDescription {
            tile_edge: 128,
            levels: SummaryLayout::new(&header.grid, 128, true).unwrap().levels,
        };
        assert!(
            header
                .validate()
                .unwrap_err()
                .to_string()
                .contains("131072")
        );
    }
    // Sparse capacity fixture: only the first directory range is populated.
    // It is deliberately not a complete valid object; tests below prove that
    // accessed descriptors retain fail-closed checks without scanning the file.
    fn sparse_ordered_fixture(dir: &Path, patch: impl Fn(usize, &mut [u8; RECORD])) -> PathBuf {
        let (path, _) = built(dir, false);
        let original = SkvSource::open(&spec(&path), &AtomicBool::new(false)).unwrap();
        let mut header = original.header.clone();
        header.grid.width = 430706;
        header.grid.height = 62971;
        header.chunk_edge = 256;
        header.band_group = 10;
        header.payload_layout = "row_group_v1".into();
        header.summaries = false;
        let mut band = header.raw_metadata.bands[0].clone();
        band.scalar_type = crate::source::RawScalarType::Float32;
        header.raw_metadata.bands = (0..36)
            .map(|i| {
                let mut b = band.clone();
                b.original_band_index = i;
                b
            })
            .collect();
        header.raw_metadata.source_band_count = 36;
        header.hierarchy = HierarchyDescription {
            tile_edge: 256,
            levels: SummaryLayout::new(&header.grid, 256, true).unwrap().levels,
        };
        let length = 64u64 << 30;
        let target = dir.join("sparse-ordered.skv");
        let mut file = File::create(&target).unwrap();
        file.write_all(&encode_header(&header, length, &AtomicBool::new(false)).unwrap())
            .unwrap();
        set_sparse_len(&file, length);
        for page_id in 0..DIRECTORY_RANGE_PAGES {
            let mut page = vec![0u8; PAGE];
            page[..4].copy_from_slice(b"SKVP");
            page[6..8].copy_from_slice(&(RECORDS_PER_PAGE as u16).to_le_bytes());
            put_u64(&mut page, 8, page_id as u64);
            for local in 0..RECORDS_PER_PAGE {
                let id = page_id * RECORDS_PER_PAGE + local;
                let mut record = [0u8; RECORD];
                let (leader, count) = header.canonical_group(id).unwrap();
                put_u64(
                    &mut record,
                    0,
                    header.data_offset().unwrap() + (id / 36) as u64,
                );
                put_u32(&mut record, 8, 1);
                put_u32(&mut record, 12, (256 * 256 * 5 * count) as u32);
                put_u64(&mut record, 16, 256 * 256 * 4);
                put_u32(&mut record, 24, 1);
                put_u32(&mut record, 28, 1);
                put_u64(&mut record, 104, id as u64);
                put_u64(&mut record, 112, leader as u64);
                put_u32(&mut record, 120, count as u32);
                patch(id, &mut record);
                let at = 16 + local * RECORD;
                page[at..at + RECORD].copy_from_slice(&record);
            }
            let digest = blake3::hash(&page[..PAGE - 32]);
            page[PAGE - 32..].copy_from_slice(digest.as_bytes());
            file.write_all(&page).unwrap();
        }
        target
    }
    #[test]
    fn large_ordered_descriptors_reject_gaps_aliases_and_nonlocal_overlap() {
        let cancel = AtomicBool::new(false);
        let dir = tempfile::tempdir().unwrap();
        let path = sparse_ordered_fixture(dir.path(), |_, _| {});
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        source.record(0, &cancel).unwrap();
        source.record(1, &cancel).unwrap();
        source.record(36, &cancel).unwrap();
        assert_eq!(source.state().intervals.len(), 2);
        assert!(source.state().metrics.logical_bytes < 1 << 20);
        let dir = tempfile::tempdir().unwrap();
        let path = sparse_ordered_fixture(dir.path(), |id, r| {
            if id == 36 {
                let offset = u64_at(r, 0) + 1;
                put_u64(r, 0, offset);
            }
        });
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        assert!(
            source
                .record(0, &cancel)
                .unwrap_err()
                .to_string()
                .contains("gap or overlap")
        );
        let dir = tempfile::tempdir().unwrap();
        let path = sparse_ordered_fixture(dir.path(), |id, r| {
            if id == 1 {
                r[32] = 1;
            }
        });
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        assert!(
            source
                .record(1, &cancel)
                .unwrap_err()
                .to_string()
                .contains("alias differs")
        );
        let dir = tempfile::tempdir().unwrap();
        let path = sparse_ordered_fixture(dir.path(), |id, r| {
            if (3..=5).contains(&(id / 36)) {
                let offset = u64_at(r, 0) - 3;
                put_u64(r, 0, offset);
            }
        });
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        source.record(36, &cancel).unwrap();
        // Its immediate neighbors are internally contiguous, but it aliases an
        // already visited non-neighbor: the bounded cross-visited guard catches it.
        assert!(
            source
                .record(144, &cancel)
                .unwrap_err()
                .to_string()
                .contains("overlapping")
        );
        cancel.store(true, Ordering::Relaxed);
        assert!(source.descriptor(400, &cancel).is_err());
    }

    #[test]
    fn large_sparse_native_window_checks_all_bands_over64gib_object() {
        let dir = tempfile::tempdir().unwrap();
        let path = sparse_ordered_fixture(dir.path(), |_, _| {});
        let cancel = AtomicBool::new(false);
        let opened = SkvSource::open(&spec(&path), &cancel).unwrap();
        let header = opened.header.clone();
        drop(opened);
        let base = header.data_offset().unwrap();
        let starts = [base, 16u64 << 30, 32u64 << 30, 48u64 << 30];
        let firsts = [0usize, 10, 20, 30];
        let mut payloads = Vec::new();
        for first in firsts {
            let (_, count) = header.band_group_bounds(first).unwrap();
            payloads.push(
                group::encode(&vec![0u8; 256 * 256 * 5 * count], 1, 3, &cancel)
                    .unwrap()
                    .0,
            );
        }
        let mut ranges = std::collections::BTreeSet::new();
        for id in [
            0,
            10,
            20,
            30,
            (header.leaves() - 1) * 36,
            (header.leaves() - 1) * 36 + 10,
            (header.leaves() - 1) * 36 + 20,
        ] {
            let first = (id / RECORDS_PER_PAGE) / DIRECTORY_RANGE_PAGES * DIRECTORY_RANGE_PAGES;
            for page in first..first + DIRECTORY_RANGE_PAGES {
                ranges.insert(page);
            }
        }
        let mut file = OpenOptions::new().write(true).open(&path).unwrap();
        for page_id in ranges {
            let mut page = vec![0u8; PAGE];
            page[..4].copy_from_slice(b"SKVP");
            page[6..8].copy_from_slice(&(RECORDS_PER_PAGE as u16).to_le_bytes());
            put_u64(&mut page, 8, page_id as u64);
            for local in 0..RECORDS_PER_PAGE {
                let id = page_id * RECORDS_PER_PAGE + local;
                let node = id / 36;
                if node >= header.leaves() {
                    continue;
                }
                let (leader, count) = header.canonical_group(id).unwrap();
                let group = (leader % 36) / 10;
                let [x0, y0, x1, y1] = header.layout().bounds(&header.grid, node).unwrap();
                let cells = (x1 - x0) * (y1 - y0);
                let mut r = [0u8; RECORD];
                let encoded = if node == 0 { payloads[group].len() } else { 1 };
                let offset = if node == 0 {
                    starts[group]
                } else if node == 1 {
                    starts[group] + payloads[group].len() as u64
                } else if node + 1 == header.leaves() && group < 3 {
                    starts[group + 1] - 1
                } else {
                    starts[group] + payloads[group].len() as u64 + node as u64
                };
                put_u64(&mut r, 0, offset);
                put_u32(&mut r, 8, encoded as u32);
                put_u32(&mut r, 12, (cells * 5 * count) as u32);
                put_u64(&mut r, 16, (cells * 4) as u64);
                put_u32(&mut r, 24, 1);
                put_u32(&mut r, 28, 1);
                put_u64(&mut r, 104, id as u64);
                put_u64(&mut r, 112, leader as u64);
                put_u32(&mut r, 120, count as u32);
                if node == 0 {
                    let hash = payload_hash(&header, id, &r, &payloads[group]).unwrap();
                    r[32..64].copy_from_slice(hash.as_bytes());
                }
                let at = 16 + local * RECORD;
                page[at..at + RECORD].copy_from_slice(&r);
            }
            let hash = blake3::hash(&page[..PAGE - 32]);
            page[PAGE - 32..].copy_from_slice(hash.as_bytes());
            file.seek(SeekFrom::Start(
                BOOTSTRAP as u64 + page_id as u64 * PAGE as u64,
            ))
            .unwrap();
            file.write_all(&page).unwrap();
        }
        for (start, payload) in starts.into_iter().zip(payloads) {
            file.seek(SeekFrom::Start(start)).unwrap();
            file.write_all(&payload).unwrap();
        }
        drop(file);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        let bands = (0..36).collect::<Vec<_>>();
        let (window, _) = source
            .read_selected_window_cancellable(0, 0, 2, 2, &bands, 128 << 20, &cancel)
            .unwrap();
        assert_eq!(window.bands.len(), 36);
        assert!(window.bands.iter().all(|b| b.valid == vec![false; 4]));
        assert!(source.retained <= crate::source::NATIVE_SOURCE_RETAINED_BYTES);
        assert!(source.state().metrics.logical_bytes < 1 << 20);
        // Optional export for the installed controlled-HTTP test; sparse holes
        // outside touched pages are intentional and must not be called a full audit.
        if let Ok(target) = std::env::var("SKARVE_LARGE_SKV_FIXTURE") {
            fs::hard_link(&path, target).unwrap();
        }
    }

    #[test]
    fn large_header_capacity_has_fixed_retention_and_checked_group_neighbors() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let original = SkvSource::open(&spec(&path), &AtomicBool::new(false)).unwrap();
        let mut header = original.header.clone();
        header.grid.width = 430706;
        header.grid.height = 62971;
        header.chunk_edge = 256;
        header.band_group = 10;
        header.payload_layout = "row_group_v1".into();
        let mut band = header.raw_metadata.bands[0].clone();
        band.scalar_type = crate::source::RawScalarType::Float32;
        header.raw_metadata.bands = (0..36)
            .map(|i| {
                let mut band = band.clone();
                band.original_band_index = i;
                band
            })
            .collect();
        header.raw_metadata.source_band_count = 36;
        header.hierarchy = HierarchyDescription {
            tile_edge: 256,
            levels: SummaryLayout::new(&header.grid, 256, true).unwrap().levels,
        };
        header.validate().unwrap();
        assert_eq!(header.leaves() * header.bands(), 14_904_648);
        assert_eq!(header.data_offset().unwrap(), 2_560_843_584);
        let last = (header.leaves() - 1) * 36;
        assert_eq!(header.physical_neighbors(0).unwrap(), (None, Some(36)));
        assert_eq!(
            header.physical_neighbors(last).unwrap(),
            (Some(last - 36), Some(10))
        );
        assert_eq!(
            header.physical_neighbors(10).unwrap(),
            (Some(last), Some(46))
        );
        assert_eq!(
            header.physical_neighbors(last + 30).unwrap(),
            (Some(last - 6), None)
        );
        assert!(header.physical_neighbors(1).is_err());
        let target = dir.path().join("large-sparse-header.skv");
        let length = 64u64 << 30;
        fs::write(
            &target,
            encode_header(&header, length, &AtomicBool::new(false)).unwrap(),
        )
        .unwrap();
        let f = OpenOptions::new().write(true).open(&target).unwrap();
        set_sparse_len(&f, length);
        drop(f);
        let opened = SkvSource::open(&spec(&target), &AtomicBool::new(false)).unwrap();
        assert_eq!(opened.state().intervals.capacity(), MAX_LEAF_RECORDS);
        assert!(opened.retained <= crate::source::NATIVE_SOURCE_RETAINED_BYTES);
        assert_eq!(opened.header.version, 0);
        assert!(opened.record(0, &AtomicBool::new(false)).is_err()); // absent page never accepted
        header.payload_layout = "band".into();
        assert!(header.validate().is_err());
        header.payload_layout = "row_group_v1".into();
        header.grid.width *= 2;
        header.hierarchy.levels = SummaryLayout::new(&header.grid, 256, true).unwrap().levels;
        assert!(header.validate().is_err());
    }

    #[test]
    #[ignore = "bounded preparation roundtrip: run separately from ordinary unit tests"]
    fn large_grouped_complete_verification_streams_without_growing_intervals() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("large-grouped.tif");
        let mut dataset = DriverManager::get_driver_by_name("GTiff")
            .unwrap()
            .create_with_band_type::<u8, _>(&path, 1, 2049 * 64, 64)
            .unwrap();
        dataset
            .set_geo_transform(&[0., 1., 0., 131136., 0., -1.])
            .unwrap();
        dataset
            .set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
            .unwrap();
        for band in 1..=64 {
            dataset
                .rasterband(band)
                .unwrap()
                .fill(band as f64, None)
                .unwrap();
        }
        dataset.flush_cache().unwrap();
        drop(dataset);
        let input: SourceSpec = serde_json::from_value(json!({"location":path})).unwrap();
        let cancel = AtomicBool::new(false);
        let source = crate::io::open_source_for_compile(&input, &cancel).unwrap();
        let output = dir.path().join("large-grouped.skv");
        let options = CompileOptions {
            chunk_edge: 64,
            band_group: 64,
            payload_layout: "row_group_v1".into(),
            ..Default::default()
        };
        compile(source.as_ref(), output.to_str().unwrap(), &options, &cancel).unwrap();
        let stored = SkvSource::open(&spec(&output), &cancel).unwrap();
        assert_eq!(stored.header.leaves() * stored.header.bands(), 131136);
        assert!(stored.header.ordered_large_payloads());
        let before = stored.state().intervals.len();
        verify_complete(&stored, true, &cancel).unwrap();
        assert_eq!(stored.state().intervals.len(), before);
        assert!(!stored.state().exhaustive_ordered_verify);
        let (window, _) = stored
            .read_selected_window_cancellable(0, 131130, 1, 6, &[63, 0], 128 << 20, &cancel)
            .unwrap();
        assert_eq!(window.bands[0].values, vec![64.; 6]);
        assert_eq!(window.bands[1].values, vec![1.; 6]);
    }

    #[test]
    fn extended_capacity_compiles_and_round_trips_above_old_record_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tall.tif");
        let height = 65_537 * 64;
        let mut dataset = DriverManager::get_driver_by_name("GTiff")
            .unwrap()
            .create_with_band_type::<u8, _>(&path, 1, height, 1)
            .unwrap();
        dataset
            .set_geo_transform(&[0., 1., 0., height as f64, 0., -1.])
            .unwrap();
        dataset
            .set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
            .unwrap();
        dataset
            .rasterband(1)
            .unwrap()
            .write(
                (0, (height - 1) as isize),
                (1, 1),
                &mut Buffer::new((1, 1), vec![197u8]),
            )
            .unwrap();
        dataset.flush_cache().unwrap();
        drop(dataset);
        let cancel = AtomicBool::new(false);
        let input: SourceSpec = serde_json::from_value(json!({"location":path})).unwrap();
        let source = crate::io::open_source_for_compile(&input, &cancel).unwrap();
        let output = dir.path().join("tall.skv");
        let receipt = compile(
            source.as_ref(),
            output.to_str().unwrap(),
            &CompileOptions {
                chunk_edge: 64,
                summaries: false,
                codec: "none".into(),
                ..Default::default()
            },
            &cancel,
        )
        .unwrap();
        assert_eq!(receipt["leaf_chunks"], 65_537);
        let opened = SkvSource::open(&spec(&output), &cancel).unwrap();
        let (raw, _) = opened
            .read_raw_selected_window_cancellable(0, height - 1, 1, 1, &[0], 32 << 20, &cancel)
            .unwrap();
        assert_eq!(raw.bands[0].samples_le, vec![197u8]);
        assert_eq!(opened.state().logical_read_limit, MAX_READS);
        assert!(receipt["verification"]["verified"].as_bool().unwrap());
    }
    #[test]
    fn exhaustive_local_verification_does_not_relax_serving_read_limit() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        source.state().metrics.logical_reads = MAX_READS;
        assert!(source.state().read("raw", 0, 1, &cancel).is_err());
        verify_complete(&source, true, &cancel).unwrap();
        assert_eq!(source.state().logical_read_limit, MAX_READS);
        assert!(source.state().read("raw", 0, 1, &cancel).is_err());
        cancel.store(true, Ordering::Relaxed);
        assert!(verify_complete(&source, true, &cancel).is_err());
        assert_eq!(source.state().logical_read_limit, MAX_READS);
    }
    #[test]
    fn the_last_read_is_charged_before_another_worker_can_begin() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        // Warm the directory so that only the raw tile needs a read.
        source.record(0, &cancel).unwrap();
        source.begin_query_budget().unwrap();
        source.state().logical_read_limit = 1;
        source
            .visit_native_tile(0, 0, &[0], 16 << 20, &cancel, &mut |_| {
                assert!(!source.state().admits(1));
                Ok(())
            })
            .unwrap()
            .unwrap();
        assert_eq!(source.state().reads(), 1);
    }

    #[test]
    fn a_bounded_scan_does_not_exempt_skv_members_of_a_mosaic_or_stack() {
        use crate::source::{Scan, SharedSource, Wanted};
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        for stack in [false, true] {
            let source = SkvSource::open(&spec(&path), &cancel).unwrap();
            source.state().logical_read_limit = 0;
            let tiles: Vec<Box<SharedSource>> = vec![Box::new(source)];
            let reader: Box<SharedSource> = if stack {
                Box::new(crate::stack_source::StackSource::new(tiles).unwrap())
            } else {
                Box::new(crate::mosaic_source::MosaicSource::new(tiles).unwrap())
            };
            reader.verify_before_query().unwrap();
            let wanted = Wanted {
                window: [0, 0, 1, 1],
                bands: &[0],
            };
            let scan = Scan::bounded(reader.as_ref());
            let result = scan.visit_physical(0, 0, wanted, 64 << 20, &cancel, &mut |_| Ok(()));
            let error = result.err().expect("SKV member has no reads left");
            assert!(format!("{error:#}").contains("read budget"), "{error:#}");
        }
    }

    #[test]
    fn a_quantile_pass_cannot_borrow_the_full_scan_exemption() {
        use crate::quantile_select::{self, Selection, Share};
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        source.verify_before_query().unwrap();
        source.state().logical_read_limit = 0;
        let task = crate::source::NativeTileTask {
            tile_y: 0,
            tile_x: 0,
            x: 0,
            y: 0,
            width: 1,
            height: 1,
            spans: vec![crate::coverage::Span {
                row: 0,
                start: 0,
                end: 1,
            }],
            cells: vec![],
        };
        let mut selections = [Selection::survey(&[0.5], 1, Share::new(&source, 1, 1))];
        let error = quantile_select::run(
            &crate::source::Scan::bounded(&source),
            &[task],
            &[0],
            &mut selections,
            64 << 20,
            &cancel,
        )
        .err()
        .expect("query has no reads left");
        assert!(error.to_string().contains("read budget"), "{error:#}");
        assert_eq!(source.state().reads(), 0);
    }

    #[test]
    fn each_query_has_its_own_reads_and_a_scan_has_no_limit() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        let can_read = || source.state().read("raw", 0, 1, &cancel).is_ok();
        let read_a_lot = || source.state().metrics.logical_reads += MAX_READS;
        read_a_lot();
        assert!(!can_read());
        let begin: [fn(&SkvSource) -> Result<()>; 3] = [
            |source| source.verify_before_query(),
            |source| source.begin_query_budget(),
            |source| source.begin_verified_query(true),
        ];
        for begin in begin {
            begin(&source).unwrap();
            assert!(can_read());
            read_a_lot();
            assert!(!can_read());
        }
        source.begin_scan();
        read_a_lot();
        assert!(can_read());
        source.end_scan();
        assert!(!can_read());
    }
    #[test]
    fn full_verification_and_parser_reject_coherent_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let original = fs::read(&path).unwrap();
        let cancel = AtomicBool::new(false);
        let verified = verify(&spec(&path), &cancel).unwrap();
        assert_eq!(verified["leaf_chunks"], 9);
        assert_eq!(verified["summary_states_verified"], 14);
        let bad = dir.path().join("bad.skv");
        for mutation in 0..9 {
            let mut bytes = original.clone();
            match mutation {
                0 => {
                    put_u32(&mut bytes, 8, 1);
                    bootstrap_hash(&mut bytes);
                }
                1 => {
                    bytes.truncate(bytes.len() - 1);
                }
                2 => {
                    bytes[BOOTSTRAP + 32] ^= 1;
                }
                3 => mutate_record(&mut bytes, 0, |r| put_u64(r, 0, u64::MAX - 8)),
                4 => mutate_record(&mut bytes, 0, |r| put_u32(r, 12, u32::MAX)),
                5 => mutate_record(&mut bytes, 0, |r| put_u32(r, 24, 123)),
                6 => mutate_record(&mut bytes, 0, |r| put_u64(r, 80, u64::MAX)),
                7 => mutate_record(&mut bytes, 0, |r| r[127] = 1),
                _ => mutate_record(&mut bytes, 0, |r| put_u64(r, 104, 1)),
            }
            fs::write(&bad, &bytes).unwrap();
            assert!(
                verify(&spec(&bad), &cancel).is_err(),
                "accepted corruption{mutation}"
            );
        }
        let mut bytes = original.clone();
        mutate_record(&mut bytes, 0, |r| {
            let sum = f64::from_bits(u64_at(r, 64));
            put_u64(r, 64, (sum + 1.).to_bits());
        });
        fs::write(&bad, &bytes).unwrap();
        let err = verify(&spec(&bad), &cancel).unwrap_err().to_string();
        assert!(err.contains("does not match raw"), "{err}");
        let first = original[BOOTSTRAP + 16..BOOTSTRAP + 16 + RECORD].to_vec();
        let mut bytes = original.clone();
        mutate_record(&mut bytes, 1, |r| r[..64].copy_from_slice(&first[..64]));
        fs::write(&bad, &bytes).unwrap();
        let err = verify(&spec(&bad), &cancel).unwrap_err().to_string();
        assert!(err.contains("overlapping"), "{err}");
        let mut bytes = original;
        let offset = u64_at(&bytes, BOOTSTRAP + 16) as usize;
        bytes[offset] ^= 1;
        fs::write(&bad, &bytes).unwrap();
        let err = verify(&spec(&bad), &cancel).unwrap_err().to_string();
        assert!(err.contains("payload checksum"), "{err}");
        let opened = SkvSource::open(&spec(&bad), &cancel).unwrap();
        assert!(
            opened
                .read_raw_selected_window_cancellable(0, 0, 2, 2, &[0], 32 << 20, &cancel)
                .is_err()
        );
        assert!(
            opened
                .verify_immutable()
                .unwrap_err()
                .to_string()
                .contains("invalidated")
        );
    }
    #[test]
    fn codecs_reject_expansion_trailing_data_and_cancellation() {
        let cancel = AtomicBool::new(false);
        let bytes = vec![7u8; 65_537];
        let encoded = encode(&bytes, 1, 3, &cancel).unwrap();
        assert_eq!(decode(&encoded, 1, bytes.len(), &cancel).unwrap(), bytes);
        assert!(decode(&encoded, 1, 10, &cancel).is_err());
        assert!(decode(&encoded, 1, bytes.len() + 1, &cancel).is_err());
        let mut trailing = encoded.clone();
        trailing.push(0);
        assert!(decode(&trailing, 1, bytes.len(), &cancel).is_err());
        assert!(decode(&encoded[..encoded.len() - 2], 1, bytes.len(), &cancel).is_err());
        assert!(decode(&encoded, 2, bytes.len(), &cancel).is_err());
        assert!(decode(&[], 0, usize::MAX, &cancel).is_err());
        cancel.store(true, Ordering::Relaxed);
        assert!(decode(&encoded, 1, bytes.len(), &cancel).is_err());
        assert!(encode(&bytes, 1, 3, &cancel).is_err());
    }
    #[test]
    fn raw_survives_unrepresentable_summary_and_resource_failure_is_atomic() {
        let dir = tempfile::tempdir().unwrap();
        let (path, receipt) = built(dir.path(), true);
        assert_eq!(receipt["summaries"], false);
        assert_eq!(
            receipt["summary_disabled_reason"],
            "nonfinite_or_unrepresentable_compensated_state"
        );
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        assert!(source.stored_summaries().is_none());
        let (raw, _) = source
            .read_raw_selected_window_cancellable(0, 0, 2, 1, &[0], 32 << 20, &cancel)
            .unwrap();
        assert_eq!(
            raw.bands[0].samples_le,
            [f64::MAX.to_le_bytes(), f64::MAX.to_le_bytes()].concat()
        );
        verify(&spec(&path), &cancel).unwrap();
        let target = dir.path().join("limited.skv");
        let options = CompileOptions {
            chunk_edge: 64,
            max_output_bytes: BOOTSTRAP as u64 + PAGE as u64 + 1,
            ..Default::default()
        };
        assert!(compile(&source, target.to_str().unwrap(), &options, &cancel).is_err());
        assert!(!target.exists());
        assert!(!fs::read_dir(dir.path()).unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".incomplete")
        }));
        let low = CompileOptions {
            working_bytes: 16 << 20,
            ..Default::default()
        };
        assert!(compile(&source, target.to_str().unwrap(), &low, &cancel).is_err());
        cancel.store(true, Ordering::Relaxed);
        assert!(
            compile(
                &source,
                target.to_str().unwrap(),
                &CompileOptions::default(),
                &cancel
            )
            .is_err()
        );
        assert!(!target.exists());
    }
    struct PositionBoundSource<'a> {
        source: &'a dyn WindowSource,
        bounds: RefCell<Vec<(usize, usize, usize, usize)>>,
        reads: Cell<usize>,
        late_oversize: bool,
        cancel: &'a AtomicBool,
        cancel_at: Option<usize>,
    }
    impl WindowSource for PositionBoundSource<'_> {
        fn metadata(&self) -> &RasterMetadata {
            self.source.metadata()
        }
        fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
            self.source.raw_metadata()
        }
        fn verify_immutable(&self) -> Result<()> {
            self.source.verify_immutable()
        }
        fn raw_read_buffer_bound(&self, _: usize, _: usize, _: &[usize]) -> Result<usize> {
            Ok(512 << 20)
        }
        fn raw_read_buffer_bound_at(
            &self,
            x: usize,
            y: usize,
            w: usize,
            h: usize,
            bands: &[usize],
        ) -> Result<usize> {
            assert_eq!(bands, &[0]);
            let mut bounds = self.bounds.borrow_mut();
            bounds.push((x, y, w, h));
            if self.cancel_at == Some(bounds.len()) {
                self.cancel.store(true, Ordering::Relaxed);
            }
            Ok(if self.late_oversize && x == 128 && y == 128 {
                64 << 20
            } else {
                32 << 20
            })
        }
        fn read_raw_selected_window_cancellable(
            &self,
            x: usize,
            y: usize,
            w: usize,
            h: usize,
            bands: &[usize],
            max_bytes: usize,
            cancel: &AtomicBool,
        ) -> Result<(RawWindow, ReadMetrics)> {
            self.reads.set(self.reads.get() + 1);
            self.source
                .read_raw_selected_window_cancellable(x, y, w, h, bands, max_bytes, cancel)
        }
        fn read_selected_window_cancellable(
            &self,
            _: usize,
            _: usize,
            _: usize,
            _: usize,
            _: &[usize],
            _: usize,
            _: &AtomicBool,
        ) -> Result<(Raster, ReadMetrics)> {
            anyhow::bail!("unused normalized read")
        }
    }
    #[test]
    fn compiler_admits_every_actual_window_before_output_and_preserves_cancellation() {
        let dir = tempfile::tempdir().unwrap();
        let (input, original) = built(dir.path(), false);
        let source_cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&input), &source_cancel).unwrap();
        let options = CompileOptions {
            chunk_edge: 64,
            ..Default::default()
        };
        for (name, late_oversize, cancel_at) in [
            ("admitted", false, None),
            ("late-oversize", true, None),
            ("cancel-before-last", false, Some(8)),
            ("cancel-at-last", false, Some(9)),
        ] {
            let cancel = AtomicBool::new(false);
            let wrapped = PositionBoundSource {
                source: &source,
                bounds: RefCell::new(Vec::new()),
                reads: Cell::new(0),
                late_oversize,
                cancel: &cancel,
                cancel_at,
            };
            let destination = dir.path().join(name);
            fs::create_dir(&destination).unwrap();
            let output = destination.join("result.skv");
            let result = compile(&wrapped, output.to_str().unwrap(), &options, &cancel);
            if name == "admitted" {
                let receipt = result.unwrap();
                assert_eq!(wrapped.reads.get(), 9);
                assert_eq!(receipt["logical_digest"], original["logical_digest"]);
                verify(&spec(&output), &AtomicBool::new(false)).unwrap();
            } else {
                assert!(result.is_err());
                assert_eq!(wrapped.reads.get(), 0);
                assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
                if late_oversize {
                    assert!(
                        result
                            .unwrap_err()
                            .to_string()
                            .contains("working memory budget")
                    );
                }
            }
            let bounds = wrapped.bounds.borrow();
            assert_eq!(bounds[0], (0, 0, 64, 64));
            assert_eq!(bounds.len(), cancel_at.unwrap_or(9));
            if bounds.len() == 9 {
                assert_eq!(bounds[8], (128, 128, 1, 3));
            }
        }
    }
    struct CancelAfterRead<'a>(&'a dyn WindowSource);
    impl WindowSource for CancelAfterRead<'_> {
        fn metadata(&self) -> &RasterMetadata {
            self.0.metadata()
        }
        fn verify_immutable(&self) -> Result<()> {
            self.0.verify_immutable()
        }
        fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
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
        ) -> Result<(RawWindow, ReadMetrics)> {
            let value = self
                .0
                .read_raw_selected_window_cancellable(x, y, w, h, b, m, c)?;
            c.store(true, Ordering::Relaxed);
            Ok(value)
        }
        fn read_selected_window_cancellable(
            &self,
            _: usize,
            _: usize,
            _: usize,
            _: usize,
            _: &[usize],
            _: usize,
            _: &AtomicBool,
        ) -> Result<(Raster, ReadMetrics)> {
            anyhow::bail!("unused normalized read")
        }
    }
    #[test]
    fn cancelled_partial_build_cleans_only_owned_temporary_files() {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = built(dir.path(), false);
        let cancel = AtomicBool::new(false);
        let source = SkvSource::open(&spec(&path), &cancel).unwrap();
        let wrapper = CancelAfterRead(&source);
        let target = dir.path().join("cancel.skv");
        let existing = dir.path().join(".cancel.skv.unrelated.incomplete");
        fs::write(&existing, b"keep unique work").unwrap();
        assert!(
            compile(
                &wrapper,
                target.to_str().unwrap(),
                &CompileOptions::default(),
                &cancel
            )
            .is_err()
        );
        assert!(!target.exists());
        assert_eq!(fs::read(&existing).unwrap(), b"keep unique work");
        assert_eq!(
            fs::read_dir(dir.path())
                .unwrap()
                .filter(|e| e
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains(".incomplete"))
                .count(),
            1
        );
    }

    #[test]
    fn vectorized_byte_delta_and_all_mask_nonzero_match_reference() {
        let cancel = AtomicBool::new(false);
        for scalar in [1usize, 2, 4, 8] {
            for (w, h) in [
                (1, 1),
                (15, 3),
                (16, 4),
                (17, 5),
                (31, 3),
                (32, 4),
                (33, 5),
                (64, 8),
                (128, 16),
            ] {
                let cells = w * h;
                let sample_bytes = cells * scalar;
                let mut payload = vec![0u8; sample_bytes + cells];
                for (i, b) in payload[..sample_bytes].iter_mut().enumerate() {
                    *b = ((i * 131 + (i >> 3) * 17 + 7) & 0xFF) as u8;
                }
                for (i, b) in payload[sample_bytes..].iter_mut().enumerate() {
                    *b = if i % 7 == 0 { 0 } else { 255 };
                }
                let original = payload.clone();
                byte_delta(&mut payload, sample_bytes, w, h, scalar, false, &cancel).unwrap();
                assert_eq!(&payload[sample_bytes..], &original[sample_bytes..]);
                byte_delta(&mut payload, sample_bytes, w, h, scalar, true, &cancel).unwrap();
                assert_eq!(
                    payload, original,
                    "byte_delta roundtrip mismatch scalar={scalar} {w}x{h}"
                );
            }
        }
        assert!(all_mask_nonzero(&[]));
        assert!(all_mask_nonzero(&[1]));
        assert!(!all_mask_nonzero(&[0]));
        for len in [7usize, 8, 9, 15, 16, 17, 63, 64, 65] {
            let mut m = vec![255u8; len];
            assert!(all_mask_nonzero(&m));
            for pos in 0..len {
                m[pos] = 1;
                assert!(all_mask_nonzero(&m));
                m[pos] = 0;
                assert!(!all_mask_nonzero(&m), "missed zero at pos={pos} len={len}");
                m[pos] = 128;
                assert!(all_mask_nonzero(&m));
            }
        }
    }
}

#[cfg(test)]
mod auto_predictor_tests {
    use super::*;
    use crate::{
        memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage},
        model::Grid,
        source::{RawScalarType, SharedSource, read_checked_window},
    };

    fn make_mem_source(scalar_type: RawScalarType, bands: usize) -> Arc<SharedSource> {
        let (w, h) = (32usize, 32usize);
        let grid = Grid {
            width: w,
            height: h,
            transform: [0.0, 1.0, 0.0, h as f64, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let mut band_inputs = Vec::with_capacity(bands);
        for b in 0..bands {
            let mut data = Vec::with_capacity(w * h * scalar_type.byte_width());
            for y in 0..h {
                for x in 0..w {
                    match scalar_type {
                        RawScalarType::Byte => data.push(((x + y + b) % 20) as u8),
                        RawScalarType::Int16 => {
                            let v = ((x * 7 + y * 3 + b * 11) as i16).wrapping_sub(50);
                            data.extend_from_slice(&v.to_le_bytes());
                        }
                        RawScalarType::Float32 => {
                            let v = (x as f32) * 1.5 + (y as f32) * 0.25 + (b as f32);
                            data.extend_from_slice(&v.to_le_bytes());
                        }
                        _ => unreachable!(),
                    }
                }
            }
            band_inputs.push(MemoryBandInput {
                scalar_type,
                samples_le: MemoryStorage::Owned(Arc::from(data)),
                mask: None,
                nodata: None,
                scale: 1.0,
                offset: 0.0,
                unit: None,
                description: String::new(),
            });
        }
        Arc::new(MemoryRasterSource::new(grid, band_inputs, false).unwrap())
    }

    #[test]
    fn auto_predictor_selects_deterministically_and_respects_explicit_overrides() {
        let dir = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);

        // 1. Multi-byte Float32 + deflate -> auto picks byte_delta_v1 and records layout fields.
        let src_f32 = make_mem_source(RawScalarType::Float32, 4);
        let f32_auto = dir.path().join("f32_auto.skv");
        let rec = compile(
            src_f32.as_ref(),
            f32_auto.to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec["predictor"], "byte_delta_v1");
        assert_eq!(rec["payload_layout"], "band");
        assert_eq!(rec["chunk_edge"], 256);
        assert_eq!(rec["band_group"], 4);

        // 2. Explicit predictor="none" is respected verbatim even on Float32.
        let f32_none = dir.path().join("f32_none.skv");
        let rec_none = compile(
            src_f32.as_ref(),
            f32_none.to_str().unwrap(),
            &CompileOptions {
                predictor: "none".into(),
                ..CompileOptions::default()
            },
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_none["predictor"], "none");
        assert_eq!(rec_none["logical_digest"], rec["logical_digest"]);

        // 3. Uncompressed codec="none" -> auto picks "none".
        let f32_raw = dir.path().join("f32_raw.skv");
        let rec_raw = compile(
            src_f32.as_ref(),
            f32_raw.to_str().unwrap(),
            &CompileOptions {
                codec: "none".into(),
                ..CompileOptions::default()
            },
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_raw["predictor"], "none");

        // 4. 1-byte Byte raster + deflate -> auto picks "none" (avoids sparse Byte regression).
        let src_u8 = make_mem_source(RawScalarType::Byte, 2);
        let u8_auto = dir.path().join("u8_auto.skv");
        let rec_u8 = compile(
            src_u8.as_ref(),
            u8_auto.to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_u8["predictor"], "none");

        // 5. Int16 raster + deflate -> auto picks byte_delta_v1 and fused decode reads bit-exact.
        let src_i16 = make_mem_source(RawScalarType::Int16, 2);
        let i16_auto = dir.path().join("i16_auto.skv");
        let rec_i16 = compile(
            src_i16.as_ref(),
            i16_auto.to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_i16["predictor"], "byte_delta_v1");

        // Verify both compiled SKV files open and match the original source bit-for-bit.
        for (orig, path) in [(&src_f32, &f32_auto), (&src_i16, &i16_auto)] {
            let spec: SourceSpec =
                serde_json::from_value(json!({"location": path.to_str().unwrap()})).unwrap();
            let skv_src: Arc<SharedSource> = Arc::new(SkvSource::open(&spec, &cancel).unwrap());
            let bands: Vec<usize> = (0..orig.metadata().bands.len()).collect();
            let wanted = Wanted {
                window: [0, 0, 32, 32],
                bands: &bands,
            };
            let (w_orig, _) =
                read_checked_window(orig.as_ref(), wanted, 32 << 20, &cancel).unwrap();
            let (w_skv, _) =
                read_checked_window(skv_src.as_ref(), wanted, 32 << 20, &cancel).unwrap();
            assert_eq!(w_orig.bands.len(), w_skv.bands.len());
            for (a, b) in w_orig.bands.iter().zip(&w_skv.bands) {
                assert_eq!(a.values, b.values);
                assert_eq!(a.valid, b.valid);
            }
            // Also exercise scan_native_tile (decode_tile_cached fused prefix-sum + unshuffle path).
            let mut visited = 0usize;
            let hit = skv_src
                .scan_native_tile(0, 0, wanted, &[], 32 << 20, &cancel, &mut |views| {
                    assert_eq!(views.len(), bands.len());
                    for (bi, view) in views.iter().enumerate() {
                        assert_eq!(view.width, 32);
                        assert_eq!(view.height, 32);
                        let mut row_vals = [0.0f64; 32];
                        for y in 0..32 {
                            crate::typed_reduce::read_row(view, y, 0, &mut row_vals);
                            for x in 0..32 {
                                assert!(w_orig.bands[bi].valid[y * 32 + x]);
                                assert_eq!(
                                    row_vals[x].to_bits(),
                                    w_orig.bands[bi].values[y * 32 + x].to_bits()
                                );
                            }
                        }
                    }
                    visited += 1;
                    Ok(())
                })
                .unwrap();
            assert!(hit.is_some() && visited == 1);
        }
    }

    #[test]
    fn auto_chunk_edge_adapts_to_multiband_multibyte_and_validates_json() {
        let dir = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);

        let make_sized = |scalar: RawScalarType, bands: usize, w: usize, h: usize| {
            let grid = Grid {
                width: w,
                height: h,
                transform: [0.0, 1.0, 0.0, h as f64, 0.0, -1.0],
                crs: "EPSG:3857".into(),
            };
            let n = w * h;
            let mut band_inputs = Vec::with_capacity(bands);
            for b in 0..bands {
                let bytes = match scalar {
                    RawScalarType::Byte => vec![(b as u8).wrapping_add(1); n],
                    RawScalarType::Int16 => vec![0u8; n * 2],
                    RawScalarType::Float32 => {
                        let v = (b as f32 + 1.5).to_le_bytes();
                        let mut out = Vec::with_capacity(n * 4);
                        for _ in 0..n {
                            out.extend_from_slice(&v);
                        }
                        out
                    }
                    _ => unreachable!(),
                };
                band_inputs.push(MemoryBandInput {
                    scalar_type: scalar,
                    samples_le: MemoryStorage::Owned(Arc::from(bytes)),
                    mask: None,
                    nodata: None,
                    scale: 1.0,
                    offset: 0.0,
                    unit: None,
                    description: String::new(),
                });
            }
            Arc::new(MemoryRasterSource::new(grid, band_inputs, false).unwrap())
        };

        // Multi-band multi-byte > 512x512 px -> auto selects chunk_edge=128 + byte_delta_v1.
        let mb_f32 = make_sized(RawScalarType::Float32, 3, 600, 600);
        let rec_mb_f32 = compile(
            mb_f32.as_ref(),
            dir.path().join("mb_f32.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_mb_f32["chunk_edge"], 128);
        assert_eq!(rec_mb_f32["predictor"], "byte_delta_v1");

        // Multi-band Int16 > 512x512 px -> auto selects chunk_edge=128 + byte_delta_v1.
        let mb_i16 = make_sized(RawScalarType::Int16, 2, 600, 600);
        let rec_mb_i16 = compile(
            mb_i16.as_ref(),
            dir.path().join("mb_i16.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_mb_i16["chunk_edge"], 128);
        assert_eq!(rec_mb_i16["predictor"], "byte_delta_v1");

        // Small / narrow multi-band multi-byte grids (width <= 512 or height <= 512) -> stay 256.
        let small_mb_i16 = make_sized(RawScalarType::Int16, 2, 647, 389);
        let rec_small = compile(
            small_mb_i16.as_ref(),
            dir.path().join("small_mb_i16.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_small["chunk_edge"], 256);

        let boundary_mb_i16 = make_sized(RawScalarType::Int16, 2, 512, 512);
        let rec_boundary = compile(
            boundary_mb_i16.as_ref(),
            dir.path().join("boundary_mb_i16.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_boundary["chunk_edge"], 256);

        // Multi-band 1-byte > 512 px -> stays chunk_edge=256 + predictor=none.
        let mb_u8 = make_sized(RawScalarType::Byte, 3, 600, 600);
        let rec_mb_u8 = compile(
            mb_u8.as_ref(),
            dir.path().join("mb_u8.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_mb_u8["chunk_edge"], 256);
        assert_eq!(rec_mb_u8["predictor"], "none");

        // Single-band Float32 > 512 px -> stays chunk_edge=256 + byte_delta_v1.
        let sb_f32 = make_sized(RawScalarType::Float32, 1, 600, 600);
        let rec_sb_f32 = compile(
            sb_f32.as_ref(),
            dir.path().join("sb_f32.skv").to_str().unwrap(),
            &CompileOptions::default(),
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_sb_f32["chunk_edge"], 256);
        assert_eq!(rec_sb_f32["predictor"], "byte_delta_v1");

        // Explicit chunk_edge=256 overrides auto on large multi-band Float32.
        let explicit_256: CompileOptions =
            serde_json::from_value(json!({"chunk_edge": 256})).unwrap();
        let rec_explicit = compile(
            mb_f32.as_ref(),
            dir.path().join("mb_f32_256.skv").to_str().unwrap(),
            &explicit_256,
            &cancel,
        )
        .unwrap();
        assert_eq!(rec_explicit["chunk_edge"], 256);

        // JSON "auto" works and CompileOptions round-trips cleanly via serde; explicit invalid
        // numbers including 0 are rejected fail-closed.
        let serialized_default = serde_json::to_value(CompileOptions::default()).unwrap();
        assert_eq!(serialized_default["chunk_edge"], "auto");
        let roundtrip_default: CompileOptions = serde_json::from_value(serialized_default).unwrap();
        assert_eq!(roundtrip_default.chunk_edge, 0);
        let serialized_128 = serde_json::to_value(CompileOptions {
            chunk_edge: 128,
            ..CompileOptions::default()
        })
        .unwrap();
        assert_eq!(serialized_128["chunk_edge"], 128);
        let roundtrip_128: CompileOptions = serde_json::from_value(serialized_128).unwrap();
        assert_eq!(roundtrip_128.chunk_edge, 128);
        let auto_json: CompileOptions =
            serde_json::from_value(json!({"chunk_edge": "auto"})).unwrap();
        assert_eq!(auto_json.chunk_edge, 0);
        assert!(serde_json::from_value::<CompileOptions>(json!({"chunk_edge": 0})).is_err());
        assert!(serde_json::from_value::<CompileOptions>(json!({"chunk_edge": 17})).is_err());
        assert!(serde_json::from_value::<CompileOptions>(json!({"chunk_edge": "big"})).is_err());
    }

    #[test]
    fn cached_visit_native_tile_rejects_mutation_inside_callback() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width: 32,
            height: 32,
            transform: [0.0, 1.0, 0.0, 32.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let bytes: Vec<u8> = (0..(32 * 32))
            .flat_map(|i| (i as f32).to_le_bytes())
            .collect();
        let orig = MemoryRasterSource::new(
            grid,
            vec![MemoryBandInput {
                scalar_type: RawScalarType::Float32,
                samples_le: MemoryStorage::Owned(Arc::from(bytes)),
                mask: None,
                nodata: None,
                scale: 1.0,
                offset: 0.0,
                unit: None,
                description: String::new(),
            }],
            false,
        )
        .unwrap();
        let skv_path = dir.path().join("cached_mut.skv");
        compile(
            &orig,
            skv_path.to_str().unwrap(),
            &CompileOptions {
                chunk_edge: 64,
                ..CompileOptions::default()
            },
            &cancel,
        )
        .unwrap();
        let spec: SourceSpec = serde_json::from_value(json!({
            "location": skv_path.to_str().unwrap(),
            "format": "skv",
        }))
        .unwrap();
        let src = SkvSource::open(&spec, &cancel).unwrap();
        // Warm the tile cache (first read performs I/O).
        let first = src
            .visit_native_tile(0, 0, &[0], 16 << 20, &cancel, &mut |_| Ok(()))
            .unwrap()
            .unwrap();
        assert_eq!(first.raster_io_calls, 1);
        // Second read hits cache (io_calls == 0); mutating the file inside the callback must still
        // fail closed immediately inside visit_native_tile and quarantine the source handle.
        let mut mutated_inside = false;
        let err = src
            .visit_native_tile(0, 0, &[0], 16 << 20, &cancel, &mut |_| {
                let mut f = fs::OpenOptions::new().append(true).open(&skv_path).unwrap();
                f.write_all(&[0u8]).unwrap();
                f.sync_all().unwrap();
                mutated_inside = true;
                Ok(())
            })
            .err()
            .expect("cached visit_native_tile must reject mutation inside callback");
        assert!(mutated_inside);
        assert!(err.to_string().contains("changed"), "{err:#}");
        // Handle remains quarantined even on subsequent visits.
        assert!(
            src.visit_native_tile(0, 0, &[0], 16 << 20, &cancel, &mut |_| Ok(()))
                .is_err()
        );
    }

    #[test]
    fn band_buffer_pool_reuses_exact_fit_and_enforces_cap() {
        let mut pool = SkvBandBufferPool::default();
        // Empty and oversized buffers are ignored cleanly.
        pool.put(Vec::new());
        pool.put(Vec::with_capacity(SKV_BAND_POOL_MAX_ITEM_BYTES + 1));
        assert_eq!(pool.total_capacity, 0);
        assert!(pool.buffers.is_empty());

        // Exact-capacity match wins over larger buffered allocations without disturbing them.
        let mut a = Vec::with_capacity(1024);
        a.resize(1024, 0xAA);
        let a_ptr = a.as_ptr();
        let mut b = Vec::with_capacity(2048);
        b.resize(2048, 0xBB);
        let b_ptr = b.as_ptr();
        pool.put(a);
        pool.put(b);
        assert_eq!(pool.total_capacity, 3072);

        let hit_exact = pool.take(1024, 2048).expect("exact match");
        assert_eq!(hit_exact.as_ptr(), a_ptr);
        assert_eq!(pool.total_capacity, 2048);

        // Request below max_cap / 2 does not steal an oversized buffer.
        assert!(pool.take(100, 200).is_none());
        let hit_fit = pool.take(1500, 3000).expect("bounded best-fit match");
        assert_eq!(hit_fit.as_ptr(), b_ptr);
        assert_eq!(pool.total_capacity, 0);

        // Total pooled capacity never exceeds SKV_BAND_POOL_BYTES and evicts oldest entries.
        let chunk = 1 << 20;
        for _ in 0..((SKV_BAND_POOL_BYTES / chunk) + 4) {
            pool.put(Vec::with_capacity(chunk));
            assert!(pool.total_capacity <= SKV_BAND_POOL_BYTES);
            assert!(pool.buffers.len() <= SKV_BAND_POOL_MAX_BUFFERS);
        }
        assert_eq!(pool.total_capacity, SKV_BAND_POOL_BYTES);
    }

    #[test]
    fn ephemeral_skv_readers_recycle_buffers_without_stale_data() {
        let dir = tempfile::tempdir().unwrap();
        let cancel = AtomicBool::new(false);
        let (w, h) = (70usize, 70usize);
        let grid = Grid {
            width: w,
            height: h,
            transform: [0.0, 1.0, 0.0, h as f64, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };

        let build_skv = |name: &str,
                         scalar: RawScalarType,
                         samples: Vec<u8>,
                         mask: Option<Vec<u8>>,
                         grouped: bool| {
            let src = MemoryRasterSource::new(
                grid.clone(),
                vec![MemoryBandInput {
                    scalar_type: scalar,
                    samples_le: MemoryStorage::Owned(Arc::from(samples)),
                    mask: mask.map(|m| MemoryStorage::Owned(Arc::from(m))),
                    nodata: None,
                    scale: 1.0,
                    offset: 0.0,
                    unit: None,
                    description: String::new(),
                }],
                false,
            )
            .unwrap();
            let path = dir.path().join(name);
            let opts = CompileOptions {
                chunk_edge: 64,
                payload_layout: if grouped {
                    "row_group_v1".into()
                } else {
                    "band".into()
                },
                ..CompileOptions::default()
            };
            compile(&src, path.to_str().unwrap(), &opts, &cancel).unwrap();
            path
        };

        // File 1 (Float32 delta, masked) -> File 2 (Float32 delta, unmasked, different values)
        let f32_a: Vec<u8> = (0..(w * h))
            .flat_map(|i| (1000.0f32 + i as f32).to_le_bytes())
            .collect();
        let mask_a: Vec<u8> = (0..(w * h))
            .map(|i| u8::from(((i / w) + (i % w)) % 5 != 0))
            .collect();
        let f32_b: Vec<u8> = (0..(w * h))
            .flat_map(|i| (-50.0f32 - (i as f32) * 0.25).to_le_bytes())
            .collect();
        // File 3 (Byte non-delta, masked) -> File 4 (Byte non-delta, unmasked)
        let u8_a: Vec<u8> = (0..(w * h)).map(|i| ((i * 13) & 0xFF) as u8).collect();
        let u8_b: Vec<u8> = (0..(w * h)).map(|i| ((i * 7 + 3) & 0xFF) as u8).collect();

        let p_f32_a = build_skv(
            "f32_a.skv",
            RawScalarType::Float32,
            f32_a.clone(),
            Some(mask_a.clone()),
            false,
        );
        let p_f32_b = build_skv(
            "f32_b.skv",
            RawScalarType::Float32,
            f32_b.clone(),
            None,
            false,
        );
        let p_u8_a = build_skv(
            "u8_a.skv",
            RawScalarType::Byte,
            u8_a.clone(),
            Some(mask_a.clone()),
            false,
        );
        let p_u8_b = build_skv("u8_b.skv", RawScalarType::Byte, u8_b.clone(), None, false);
        let p_grp = build_skv("grp.skv", RawScalarType::Float32, f32_b.clone(), None, true);

        let verify_all_tiles = |path: &Path,
                                expected_samples: &[u8],
                                expected_mask: Option<&[u8]>,
                                width_bytes: usize| {
            let spec: SourceSpec = serde_json::from_value(json!({
                "location": path.to_str().unwrap(),
                "format": "skv",
            }))
            .unwrap();
            let src = SkvSource::open(&spec, &cancel).unwrap();
            for ty in 0..2 {
                for tx in 0..2 {
                    let x0 = tx * 64;
                    let y0 = ty * 64;
                    let tw = (w - x0).min(64);
                    let th = (h - y0).min(64);
                    src.visit_native_tile(ty, tx, &[0], 16 << 20, &cancel, &mut |views| {
                        assert_eq!(views.len(), 1);
                        let v = &views[0];
                        assert_eq!((v.width, v.height), (tw, th));
                        for r in 0..th {
                            let dst_row = r * tw * width_bytes;
                            let src_row = ((y0 + r) * w + x0) * width_bytes;
                            assert_eq!(
                                &v.samples_le[dst_row..dst_row + tw * width_bytes],
                                &expected_samples[src_row..src_row + tw * width_bytes]
                            );
                            if let Some(m) = expected_mask {
                                let vm = v.mask.expect("masked tile must expose mask");
                                assert_eq!(
                                    &vm[r * tw..(r + 1) * tw],
                                    &m[(y0 + r) * w + x0..(y0 + r) * w + x0 + tw]
                                );
                            } else {
                                assert!(v.mask.is_none());
                            }
                        }
                        Ok(())
                    })
                    .unwrap()
                    .unwrap();
                }
            }
            drop(src);
        };

        for _ in 0..3 {
            verify_all_tiles(&p_f32_a, &f32_a, Some(&mask_a), 4);
            verify_all_tiles(&p_f32_b, &f32_b, None, 4);
            verify_all_tiles(&p_u8_a, &u8_a, Some(&mask_a), 1);
            verify_all_tiles(&p_u8_b, &u8_b, None, 1);
            verify_all_tiles(&p_grp, &f32_b, None, 4);
        }
    }
}
