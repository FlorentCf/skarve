//! Pure-Rust native Zarr v2 & Zarr v3 reader and zero-copy native-tile executor.
//!
//! Supports both local filesystem Zarr directories and remote `http://` / `https://`
//! object-storage prefix URLs without GDAL:
//! - **Zarr v2**: consolidated `.zmetadata` (single HTTP GET) or `.zarray` / `.zgroup` + `.zattrs`,
//!   2D `[H, W]` and 3D `[B, H, W]` arrays, C/F memory order, `.` / `/` dimension separators,
//!   little-endian and big-endian numeric dtypes, `fill_value` (including `"NaN"` and sparse
//!   missing chunks), `shuffle` filter, and `null` / `zlib` / `gzip` / `zstd` / `blosc` compressors.
//! - **Zarr v3**: `zarr.json` (`node_type == "array"` or `"group"` + `spec.variable` or
//!   unambiguous data-array auto-discovery), `regular` chunk grids, `default` (`c/0/1`) and `v2`
//!   (`0.1`) chunk key encodings, `bytes` (little/big endian), `transpose`, `gzip`, `zstd`,
//!   `blosc`, `crc32c`, and **`sharding_indexed`** (inner chunks inside shard files with byte-range
//!   shard-index table lookup at shard start or end).
//! - **Strict contracts**: GeoZarr / rioxarray / GDAL / STAC `proj:*` / CF 1D coordinate array
//!   georeferencing, explicit CRS conflict detection, bounded HTTP budgets with strong `ETag` /
//!   conditional `If-Match` shard reads, change detection for every file of a local array,
//!   `<= 16 MiB` bounded LRU caches, and deterministic multi-core `WindowSource` native-tile
//!   reduction. `docs/sources-and-caching.md` has the rules for transforms, NoData and changes.

use crate::{
    aggregate::{Acc, Options, Recipe},
    blosc, buckets,
    crs::{Crs, Unit},
    decompress::{Codec, fill_exactly},
    downloads::{Bytes, Downloads, Order, at_once, join},
    http::{Account, Server, Task, Version, Whole, is_url},
    io::{RemoteIdentity, RemoteLimits, RemoteMetrics, env_http_concurrency, read_exact_at},
    model::{Grid, Raster, check_cancel},
    parallel::{self, Permits},
    projection::is_same,
    shared_chunks::{LARGE_CHUNK_BYTES, MAX_CHUNK_BYTES, SharedChunks, part_rows},
    source::{
        Ahead, BandMetadata, Chunks, Counted, Held, HttpOptions, MAX_BANDS, MISSING_CRS,
        NATIVE_SOURCE_RETAINED_BYTES, NativeBatchReduction, NativeBatchTile, NativeTileReduction,
        NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow, RawRasterMetadata,
        RawScalarType, RawWindow, ReadMetrics, SourceSpec, VerificationPolicy, Wanted,
        WindowSource, are_distinct, described_bytes, enough_for, nodata_as_stored,
        source_window_overhead,
    },
    together::Together,
    typed_reduce::{TypedBandView, hiding, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use flate2::read::{GzDecoder, ZlibDecoder};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::Read,
    ops::Range,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Instant, SystemTime},
};

/// Maximum uncompressed byte size admitted for a single Zarr chunk (`1 GiB`).
const MAX_DECODED_CHUNK_BYTES: usize = MAX_CHUNK_BYTES;
/// Maximum byte size admitted for a Zarr metadata JSON document (`16 MiB`).
const MAX_METADATA_JSON_BYTES: usize = 16 * 1024 * 1024;
/// Decoded chunk cache budget (`14 MiB`), next to `2 MiB` for shard indexes and file stamps.
const MAX_DECODED_CACHE_BYTES: usize = 14 * 1024 * 1024;
/// Maximum retained byte budget for parsed Zarr v3 shard index tables (`2 MiB`, or `1 MiB` for a
/// local array, whose file stamps take the rest).
const MAX_SHARD_INDEX_CACHE_BYTES: usize = 2 * 1024 * 1024;
/// Largest local array, in files, whose files are all recorded on opening (16 bytes each, `1 MiB`).
const MAX_STAMPED_FILES: usize = 65_536;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Endian {
    Little,
    Big,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BytesCodec {
    Blosc,
    Zstd,
    Zlib,
    Gzip,
    Crc32c,
}

#[derive(Clone, Debug)]
struct LeafCodecPipeline {
    /// Optional axis permutation applied before `bytes` serialization (`[1, 0]` for 2D `"F"`).
    transpose_order: Option<Vec<usize>>,
    endian: Endian,
    /// Optional Zarr v2 Numcodecs `shuffle` filter element size.
    byte_shuffle_elem_size: Option<usize>,
    /// `bytes -> bytes` codecs in encoding order (executed in reverse on decode).
    bytes_codecs: Vec<BytesCodec>,
}

#[derive(Clone, Debug)]
struct ShardingPlan {
    outer_shard_shape: Vec<usize>,
    inner_chunk_shape: Vec<usize>,
    chunks_per_shard: Vec<usize>,
    inner_pipeline: LeafCodecPipeline,
    index_pipeline: LeafCodecPipeline,
    /// Exact encoded byte size of the shard index when all `index_codecs` are fixed-width.
    index_encoded_bytes: usize,
    /// `true` when `index_location == "start"`, `false` when `"end"` (default).
    index_at_start: bool,
    outer_bytes_codecs: Vec<BytesCodec>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChunkKeyEncoding {
    /// Zarr v2 (`0.1` or `0/1`) and Zarr v3 `"v2"` chunk key encoding.
    V2 { sep: char },
    /// Zarr v3 `"default"` (`c/0/1` or `c.0.1`) chunk key encoding.
    V3Default { sep: char },
}

impl ChunkKeyEncoding {
    fn encode(self, coords: &[usize]) -> String {
        match self {
            Self::V2 { sep } => {
                if coords.is_empty() {
                    return "0".to_owned();
                }
                let mut out = String::with_capacity(coords.len() * 6);
                for (i, c) in coords.iter().enumerate() {
                    if i > 0 {
                        out.push(sep);
                    }
                    out.push_str(&c.to_string());
                }
                out
            }
            Self::V3Default { sep } => {
                if coords.is_empty() {
                    return "c".to_owned();
                }
                let mut out = String::with_capacity(2 + coords.len() * 6);
                out.push('c');
                for c in coords {
                    out.push(sep);
                    out.push_str(&c.to_string());
                }
                out
            }
        }
    }
}

// ============================================================================
// Pure-Rust CRC-32C, LZ4 block decompressor, Shuffle/Bitshuffle, and Blosc v1
// ============================================================================

const fn build_crc32c_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0x82F6_3B78;
            } else {
                crc >>= 1;
            }
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

const CRC32C_TABLE: [u32; 256] = build_crc32c_table();

#[inline]
fn crc32c(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        let idx = ((crc ^ (b as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32C_TABLE[idx];
    }
    !crc
}

fn verify_and_strip_crc32c(src: &[u8]) -> Result<&[u8]> {
    ensure!(src.len() >= 4, "Zarr crc32c stream shorter than 4 bytes");
    let (payload, tail) = src.split_at(src.len() - 4);
    let expected = u32::from_le_bytes([tail[0], tail[1], tail[2], tail[3]]);
    let actual = crc32c(payload);
    ensure!(
        actual == expected,
        "Zarr crc32c checksum mismatch (expected {expected:#010x}, got {actual:#010x})"
    );
    Ok(payload)
}

fn decompress_bounded_reader(mut reader: impl Read, hint: usize) -> Result<Vec<u8>> {
    let cap = hint.min(MAX_DECODED_CHUNK_BYTES);
    let mut out = Vec::with_capacity(cap);
    let mut limited = (&mut reader).take((MAX_DECODED_CHUNK_BYTES as u64) + 1);
    limited
        .read_to_end(&mut out)
        .context("Zarr stream decompression failed")?;
    ensure!(
        out.len() <= MAX_DECODED_CHUNK_BYTES,
        "decoded Zarr chunk exceeds the limit of 1 GiB"
    );
    Ok(out)
}

fn swap_endian_inplace(buf: &mut [u8], bps: usize) {
    match bps {
        2 => {
            for c in buf.chunks_exact_mut(2) {
                c.swap(0, 1);
            }
        }
        4 => {
            for c in buf.chunks_exact_mut(4) {
                c.reverse();
            }
        }
        8 => {
            for c in buf.chunks_exact_mut(8) {
                c.reverse();
            }
        }
        _ => {}
    }
}

fn decode_bytes_codecs_reverse(
    encoded: &[u8],
    codecs: &[BytesCodec],
    expected_bytes: usize,
) -> Result<Vec<u8>> {
    if codecs.is_empty() {
        ensure!(
            encoded.len() == expected_bytes,
            "uncompressed Zarr chunk size mismatch (got {}, expected {expected_bytes})",
            encoded.len()
        );
        return Ok(encoded.to_vec());
    }

    let mut current: Option<Vec<u8>> = None;
    for (rev_idx, &codec) in codecs.iter().rev().enumerate() {
        let is_last = rev_idx + 1 == codecs.len();
        let input: &[u8] = current.as_deref().unwrap_or(encoded);
        let next = match codec {
            BytesCodec::Crc32c => verify_and_strip_crc32c(input)?.to_vec(),
            BytesCodec::Blosc => {
                let bytes = blosc::size(input)?;
                ensure!(
                    !is_last || bytes == expected_bytes,
                    "a chunk has {bytes} bytes instead of {expected_bytes}"
                );
                ensure!(
                    bytes <= MAX_DECODED_CHUNK_BYTES,
                    "a chunk exceeds the limit of 1 GiB"
                );
                let mut out = vec![0u8; bytes];
                blosc::decompress(input, &mut out)?;
                out
            }
            BytesCodec::Zstd => {
                if is_last {
                    let mut out = vec![0u8; expected_bytes];
                    fill_exactly(Codec::Zstd, input, &mut out)?;
                    out
                } else {
                    let dec = ruzstd::decoding::StreamingDecoder::new(input)
                        .map_err(|e| anyhow!("Zarr zstd header invalid: {e}"))?;
                    decompress_bounded_reader(dec, expected_bytes)?
                }
            }
            BytesCodec::Zlib => {
                if is_last {
                    let mut out = vec![0u8; expected_bytes];
                    fill_exactly(Codec::Zlib, input, &mut out)?;
                    out
                } else {
                    decompress_bounded_reader(ZlibDecoder::new(input), expected_bytes)?
                }
            }
            BytesCodec::Gzip => {
                if is_last {
                    let mut out = vec![0u8; expected_bytes];
                    fill_exactly(Codec::Gzip, input, &mut out)?;
                    out
                } else {
                    decompress_bounded_reader(GzDecoder::new(input), expected_bytes)?
                }
            }
        };
        current = Some(next);
    }

    let out = current.expect("non-empty codecs");
    ensure!(
        out.len() == expected_bytes,
        "decoded Zarr chunk size mismatch (got {}, expected {expected_bytes})",
        out.len()
    );
    Ok(out)
}

fn decode_leaf_chunk(
    encoded: &[u8],
    chunk_shape: &[usize],
    scalar_type: RawScalarType,
    pipeline: &LeafCodecPipeline,
) -> Result<Vec<u8>> {
    let bw = scalar_type.byte_width();
    let elems = chunk_shape
        .iter()
        .try_fold(1usize, |acc, &d| acc.checked_mul(d))
        .context("Zarr chunk element count overflow")?;
    let expected_bytes = elems
        .checked_mul(bw)
        .context("Zarr chunk byte size overflow")?;
    ensure!(
        expected_bytes <= MAX_DECODED_CHUNK_BYTES,
        "decoded Zarr chunk ({expected_bytes} bytes) exceeds the limit of 1 GiB"
    );

    let mut raw = decode_bytes_codecs_reverse(encoded, &pipeline.bytes_codecs, expected_bytes)?;

    if let Some(elem_size) = pipeline.byte_shuffle_elem_size {
        if elem_size > 1 {
            let mut unshuffled = vec![0u8; expected_bytes];
            blosc::join_bytes(elem_size, &raw, &mut unshuffled);
            raw = unshuffled;
        }
    }

    if pipeline.endian == Endian::Big && bw > 1 {
        swap_endian_inplace(&mut raw, bw);
    }

    if let Some(perm) = &pipeline.transpose_order {
        if !is_identity_permutation(perm) {
            raw = inverse_transpose_bytes(&raw, chunk_shape, perm, bw)?;
        }
    }

    Ok(raw)
}

fn is_identity_permutation(perm: &[usize]) -> bool {
    perm.iter().enumerate().all(|(i, &p)| i == p)
}

fn inverse_transpose_bytes(
    src: &[u8],
    logical_shape: &[usize],
    perm: &[usize],
    bw: usize,
) -> Result<Vec<u8>> {
    let ndim = logical_shape.len();
    ensure!(perm.len() == ndim, "transpose permutation rank mismatch");
    let mut dst = vec![0u8; src.len()];
    match ndim {
        1 => dst.copy_from_slice(src),
        2 => {
            // Only non-identity 2D permutation is [1, 0] (Fortran order).
            let (h, w) = (logical_shape[0], logical_shape[1]);
            for r in 0..h {
                for c in 0..w {
                    let s_off = (c * h + r) * bw;
                    let d_off = (r * w + c) * bw;
                    dst[d_off..d_off + bw].copy_from_slice(&src[s_off..s_off + bw]);
                }
            }
        }
        3 => {
            let (s0, s1, s2) = (logical_shape[0], logical_shape[1], logical_shape[2]);
            let t_shape = [
                logical_shape[perm[0]],
                logical_shape[perm[1]],
                logical_shape[perm[2]],
            ];
            let ts0 = t_shape[1] * t_shape[2];
            let ts1 = t_shape[2];
            for i0 in 0..s0 {
                for i1 in 0..s1 {
                    for i2 in 0..s2 {
                        let coords = [i0, i1, i2];
                        let s_idx = coords[perm[0]] * ts0 + coords[perm[1]] * ts1 + coords[perm[2]];
                        let d_idx = (i0 * s1 + i1) * s2 + i2;
                        let s_off = s_idx * bw;
                        let d_off = d_idx * bw;
                        dst[d_off..d_off + bw].copy_from_slice(&src[s_off..s_off + bw]);
                    }
                }
            }
        }
        _ => bail!("unsupported Zarr transpose rank {ndim}"),
    }
    Ok(dst)
}

// ============================================================================
// Cross-platform Local & Remote Object-Storage Key-Value Transport
// ============================================================================

fn validate_rel_key(rel_key: &str) -> Result<()> {
    ensure!(
        !rel_key.is_empty()
            && rel_key.len() <= 4096
            && !rel_key.starts_with('/')
            && !rel_key.contains('\\')
            && !rel_key.contains('\0'),
        "invalid Zarr storage key"
    );
    for seg in rel_key.split('/') {
        ensure!(
            !seg.is_empty() && seg != "." && seg != "..",
            "path traversal or empty segment rejected in Zarr storage key"
        );
    }
    Ok(())
}

fn join_prefix_key(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_owned()
    } else {
        format!("{}/{}", prefix.trim_matches('/'), key)
    }
}

fn update_stat_digest(digest: &mut Sha256, tag: &str, meta: &fs::Metadata) -> Result<()> {
    let is_dir = meta.is_dir();
    digest.update(tag.as_bytes());
    digest.update([0u8, u8::from(is_dir)]);
    if !is_dir {
        digest.update(meta.len().to_le_bytes());
        digest.update(format!("{:?}", meta.modified()?).as_bytes());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if is_dir {
            digest.update(format!("{:?}", meta.modified()?).as_bytes());
        }
        digest.update(meta.dev().to_le_bytes());
        digest.update(meta.ino().to_le_bytes());
        digest.update(meta.ctime().to_le_bytes());
        digest.update(meta.ctime_nsec().to_le_bytes());
    }
    Ok(())
}

/// Digest of the directories and metadata files that define how a local array is read.
fn digest_zarr_metadata(root_dir: &Path, array_prefix: &str) -> Result<String> {
    let mut digest = Sha256::new();
    let root_meta = fs::metadata(root_dir).context("Zarr root directory unavailable")?;
    ensure!(root_meta.is_dir(), "local Zarr path must be a directory");
    update_stat_digest(&mut digest, "root_dir", &root_meta)?;

    for name in [".zmetadata", ".zgroup", ".zattrs", ".zarray", "zarr.json"] {
        let p = root_dir.join(name);
        if let Ok(m) = fs::metadata(&p) {
            update_stat_digest(&mut digest, name, &m)?;
        }
    }

    if !array_prefix.is_empty() {
        validate_rel_key(array_prefix)?;
        let sub = root_dir.join(array_prefix);
        let sub_meta = fs::metadata(&sub).context("Zarr variable directory unavailable")?;
        update_stat_digest(&mut digest, &format!("array_dir:{array_prefix}"), &sub_meta)?;
        for name in [".zarray", ".zattrs", "zarr.json"] {
            let p = sub.join(name);
            if let Ok(m) = fs::metadata(&p) {
                update_stat_digest(&mut digest, &format!("{array_prefix}/{name}"), &m)?;
            }
        }
    }
    Ok(format!("{:x}", digest.finalize()))
}

/// Everything the file system reports that changes when a file is rewritten or replaced.
fn file_stamp(meta: &fs::Metadata) -> Result<[u8; 32]> {
    let mut digest = Sha256::new();
    update_stat_digest(&mut digest, "file", meta)?;
    Ok(digest.finalize().into())
}

/// Stamp every file below the array's directory, in order of its key, or return `None` if there are
/// more than `max_files`. Directories count too.
fn stamp_array_files(
    root_dir: &Path,
    array_prefix: &str,
    max_files: usize,
    cancel: &AtomicBool,
) -> Result<Option<Vec<(String, [u8; 32])>>> {
    let mut keys = Vec::new();
    let mut directories = vec![array_prefix.to_owned()];
    let mut entries = 0usize;
    while let Some(directory) = directories.pop() {
        check_cancel(cancel)?;
        let listing =
            fs::read_dir(root_dir.join(&directory)).context("cannot read Zarr array directory")?;
        for entry in listing {
            let entry = entry?;
            entries += 1;
            if entries > max_files {
                return Ok(None);
            }
            let key = join_prefix_key(&directory, &entry.file_name().to_string_lossy());
            let kind = entry.file_type()?;
            if kind.is_dir() || (kind.is_symlink() && entry.path().is_dir()) {
                directories.push(key);
            } else {
                keys.push(key);
            }
        }
    }
    keys.sort_unstable();
    let mut files = Vec::with_capacity(keys.len());
    for key in keys {
        if files.len() % 256 == 0 {
            check_cancel(cancel)?;
        }
        // The listing has these details as well, but on Windows they can be out of date.
        match fs::metadata(root_dir.join(&key)) {
            Ok(meta) => {
                let stamp = file_stamp(&meta)?;
                files.push((key, stamp));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).context("cannot stat Zarr array file"),
        }
    }
    Ok(Some(files))
}

/// When a file last changed. Programs can set a file's modification time, but not the change time
/// that Unix keeps next to it.
fn changed_at(meta: &fs::Metadata) -> Result<SystemTime> {
    #[cfg(unix)]
    {
        use std::{
            os::unix::fs::MetadataExt,
            time::{Duration, UNIX_EPOCH},
        };
        let seconds = u64::try_from(meta.ctime()).unwrap_or(0);
        let nanos = u32::try_from(meta.ctime_nsec()).unwrap_or(0);
        Ok(UNIX_EPOCH + Duration::new(seconds, nanos))
    }
    #[cfg(not(unix))]
    {
        Ok(meta.modified()?)
    }
}

/// How to tell that a chunk file is the one that was there when the source was opened.
enum ChunkFiles {
    /// `(path hash, stamp)` of every file of the array, sorted.
    Stamped(Vec<(u64, u64)>),
    /// The array has too many files to record. None may have changed after this time.
    OpenedAt(SystemTime),
}

fn path_hash(rel_key: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    rel_key.hash(&mut hasher);
    hasher.finish()
}

fn short_stamp(stamp: &[u8; 32]) -> u64 {
    u64::from_le_bytes(stamp[..8].try_into().expect("a stamp has 32 bytes"))
}

struct LocalZarrStore {
    root_dir: PathBuf,
    array_prefix: String,
    metadata_digest: String,
    chunk_files: ChunkFiles,
}

impl LocalZarrStore {
    fn new(root_dir: PathBuf) -> Self {
        Self {
            root_dir,
            array_prefix: String::new(),
            metadata_digest: String::new(),
            chunk_files: ChunkFiles::Stamped(Vec::new()),
        }
    }

    /// Record the files that later reads must still find, and return the identity they give.
    fn pin(&mut self, array_prefix: &str, max_files: usize, cancel: &AtomicBool) -> Result<String> {
        let opened_at = SystemTime::now();
        self.array_prefix = array_prefix.to_owned();
        self.metadata_digest = digest_zarr_metadata(&self.root_dir, array_prefix)?;
        let mut identity = Sha256::new();
        identity.update(&self.metadata_digest);
        self.chunk_files = match stamp_array_files(&self.root_dir, array_prefix, max_files, cancel)?
        {
            Some(files) => {
                let mut stamps = Vec::with_capacity(files.len());
                for (key, stamp) in &files {
                    identity.update((key.len() as u64).to_le_bytes());
                    identity.update(key);
                    identity.update(stamp);
                    stamps.push((path_hash(key), short_stamp(stamp)));
                }
                stamps.sort_unstable();
                ChunkFiles::Stamped(stamps)
            }
            None => {
                // Nothing here tells whether a chunk was rewritten between two openings, so they
                // must not share an identity: a saved index could be out of date.
                identity.update(format!("{opened_at:?}"));
                ChunkFiles::OpenedAt(opened_at)
            }
        };
        Ok(format!("local-zarr-stat-sha256:{:x}", identity.finalize()))
    }

    /// Fail if the metadata changed. Chunks are checked one by one, as they are used.
    fn verify_unchanged(&self) -> Result<()> {
        ensure!(
            digest_zarr_metadata(&self.root_dir, &self.array_prefix)? == self.metadata_digest,
            "local Zarr source changed since registration"
        );
        Ok(())
    }

    /// Fail unless this chunk file is, or is missing, as it was when the source was opened. Call it
    /// after reading the file, so that a change during the read is noticed too.
    fn ensure_chunk_unchanged(&self, rel_key: &str) -> Result<()> {
        let path = self.root_dir.join(rel_key);
        let current = match fs::metadata(&path) {
            Ok(meta) => Some(meta).filter(fs::Metadata::is_file),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(e).with_context(|| format!("failed to stat Zarr key {rel_key}")),
        };
        let unchanged = match &self.chunk_files {
            ChunkFiles::Stamped(files) => {
                let recorded = files
                    .binary_search_by_key(&path_hash(rel_key), |file| file.0)
                    .ok()
                    .map(|i| files[i].1);
                let current = current.map(|meta| file_stamp(&meta)).transpose()?;
                recorded == current.as_ref().map(short_stamp)
            }
            ChunkFiles::OpenedAt(opened_at) => {
                // Creating or deleting a file changes the directory that holds it.
                let meta = current
                    .or_else(|| path.ancestors().skip(1).find_map(|p| fs::metadata(p).ok()))
                    .context("Zarr root directory unavailable")?;
                changed_at(&meta)? <= *opened_at
            }
        };
        ensure!(
            unchanged,
            "local Zarr source changed since registration: {rel_key}"
        );
        Ok(())
    }

    fn get_key(
        &self,
        rel_key: &str,
        max_len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        check_cancel(cancel)?;
        validate_rel_key(rel_key)?;
        let path = self.root_dir.join(rel_key);
        let mut file = match File::open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e).with_context(|| format!("failed to open Zarr key {rel_key}")),
        };
        let meta = file.metadata()?;
        if meta.is_dir() {
            return Ok(None);
        }
        ensure!(
            meta.len() <= max_len as u64,
            "Zarr object {rel_key} ({} bytes) exceeds read budget ({max_len} bytes)",
            meta.len()
        );
        let len = meta.len() as usize;
        let mut out = Vec::with_capacity(len);
        let mut buf = [0u8; 65_536];
        loop {
            check_cancel(cancel)?;
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            ensure!(
                out.len() + n <= max_len,
                "Zarr object {rel_key} grew past declared read budget"
            );
            out.extend_from_slice(&buf[..n]);
        }
        Ok(Some(out))
    }

    fn key_len(&self, rel_key: &str) -> Result<Option<u64>> {
        validate_rel_key(rel_key)?;
        let path = self.root_dir.join(rel_key);
        match fs::metadata(&path) {
            Ok(m) if m.is_file() => Ok(Some(m.len())),
            Ok(_) => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e).with_context(|| format!("failed to stat Zarr key {rel_key}")),
        }
    }

    fn get_key_range(
        &self,
        rel_key: &str,
        offset: u64,
        len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        check_cancel(cancel)?;
        validate_rel_key(rel_key)?;
        let path = self.root_dir.join(rel_key);
        let file = match File::open(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                return Err(e).with_context(|| format!("failed to open Zarr shard {rel_key}"));
            }
        };
        let file_len = file.metadata()?.len();
        let end = offset
            .checked_add(len as u64)
            .context("Zarr shard range overflow")?;
        ensure!(
            end <= file_len,
            "Zarr shard range [{offset}..{end}] exceeds shard length {file_len}"
        );
        let mut out = vec![0u8; len];
        read_exact_at(&file, offset, &mut out)?;
        Ok(Some(out))
    }
}

/// A file or a part of it, or `None` if the server has no such file.
type Answer = Option<Vec<u8>>;

/// What to ask the server for.
enum Question {
    /// Nothing, because these chunks are not stored.
    Nothing,
    File(String),
    /// Some bytes of a shard.
    Part(String, Version, Bytes),
}

struct RemoteStoreState {
    metrics: RemoteMetrics,
    invalidated: bool,
    verified_query: bool,
    /// The last answers with chunks. As long as they are here, `chunks` finds them.
    kept: VecDeque<Arc<Answer>>,
    /// The version of each shard, or `None` if there is no such file.
    shards: HashMap<ChunkKey, Option<Version>>,
}

impl Account for Mutex<RemoteStoreState> {
    fn change(&self, change: &mut dyn FnMut(&mut RemoteMetrics)) {
        change(&mut self.lock().unwrap().metrics);
    }
}

struct RemoteZarrStore {
    server: Server,
    base_url: reqwest::Url,
    cache_capacity: usize,
    max_concurrency: usize,
    /// Bytes between two chunks of a shard that may be downloaded with them.
    gap: u64,
    /// For requests at the same time.
    permits: Arc<Permits>,
    chunks: Downloads<ChunkKey, Answer>,
    indexes: Downloads<ChunkKey, Option<ShardIndex>>,
    fused_open: bool,
    fresh_remote_open: AtomicBool,
    /// The file with the metadata, which is checked before and after each query.
    root: Option<(String, Version)>,
    source_id: String,
    state: Mutex<RemoteStoreState>,
}

impl RemoteZarrStore {
    fn new(location: &str, http: &HttpOptions) -> Result<Self> {
        let server = Server::new(RemoteLimits::from(http), Some(http))?;
        let max_concurrency = http.max_concurrency.max(env_http_concurrency());
        let permits = Arc::new(Permits::new(max_concurrency));
        Ok(Self {
            base_url: server.address(location)?,
            server,
            cache_capacity: http.cache_bytes,
            max_concurrency,
            gap: http.coalesce_gap_bytes as u64,
            chunks: Downloads::new(Arc::clone(&permits)),
            indexes: Downloads::new(Arc::clone(&permits)),
            permits,
            fused_open: http.fused_open,
            fresh_remote_open: AtomicBool::new(http.fused_open),
            root: None,
            source_id: String::new(),
            state: Mutex::new(RemoteStoreState {
                metrics: RemoteMetrics {
                    cache_capacity_bytes: http.cache_bytes,
                    ..RemoteMetrics::default()
                },
                invalidated: false,
                verified_query: false,
                kept: VecDeque::new(),
                shards: HashMap::new(),
            }),
        })
    }

    fn key_url(&self, rel_key: &str) -> Result<reqwest::Url> {
        validate_rel_key(rel_key)?;
        let mut url = self.base_url.clone();
        // In a bucket, every character of a name stands for itself.
        let rel_key = match url.scheme() {
            "http" | "https" => rel_key.to_owned(),
            _ => buckets::encode_path(rel_key),
        };
        let base_path = url.path().trim_end_matches('/');
        let new_path = if base_path.is_empty() {
            format!("/{rel_key}")
        } else {
            format!("{base_path}/{rel_key}")
        };
        url.set_path(&new_path);
        Ok(url)
    }

    /// The state of an array that can be used.
    fn valid_state(&self) -> Result<MutexGuard<'_, RemoteStoreState>> {
        let state = self.state.lock().unwrap();
        ensure!(
            !state.invalidated,
            "remote Zarr handle invalidated by an earlier failure"
        );
        Ok(state)
    }

    /// Ask the server for something about a file. If that fails, the array cannot be used any more.
    /// One of the flags in `stops` can end it.
    fn ask<T>(
        &self,
        key: &str,
        stops: &[&AtomicBool],
        question: impl FnOnce(&reqwest::Url, &Task) -> Result<T>,
    ) -> Result<T> {
        drop(self.valid_state()?);
        let url = self.key_url(key)?;
        let task = Task {
            account: &self.state,
            stops,
        };
        question(&url, &task).map_err(|error| {
            self.state.lock().unwrap().invalidated = true;
            match stops.iter().try_for_each(|stop| check_cancel(stop)) {
                Ok(()) => error.context(format!("cannot read `{key}` of the remote Zarr array")),
                Err(cancelled) => cancelled,
            }
        })
    }

    /// Remember which array this is, and give it an identity.
    fn pin(&mut self, key: String, version: Version) -> String {
        // Two arrays can have the same metadata. A signature in the address is left out, since it
        // changes while the array stays the same.
        let mut place = self.base_url.clone();
        place.set_query(None);
        let id = format!(
            "remote-zarr-{}:{}:{}",
            version.kind(),
            sha256_hex(&version.digest_input(&place)),
            version.length
        );
        self.root = Some((key, version));
        self.source_id = id.clone();
        id
    }

    fn registered_identity(&self) -> Option<RemoteIdentity> {
        let (_, version) = self.root.as_ref()?;
        Some(RemoteIdentity {
            source_id: self.source_id.clone(),
            etag: version.etag.clone(),
            byte_length: version.length,
        })
    }

    fn begin_query_budget(&self) -> Result<()> {
        let mut st = self.valid_state()?;
        ensure!(
            !st.verified_query,
            "cannot renew a budget inside a verified query"
        );
        st.metrics.budget_epoch = st
            .metrics
            .budget_epoch
            .checked_add(1)
            .context("query budget epoch overflow")?;
        st.metrics.ranges.clear();
        st.metrics.begin_query();
        Ok(())
    }

    /// Count the requests and bytes of a query from here, if it is not a part of a verified query.
    fn begin_query(&self) -> Result<()> {
        let mut state = self.valid_state()?;
        if !state.verified_query {
            state.metrics.begin_query();
        }
        Ok(())
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        if renew {
            self.begin_query_budget()?;
        }
        let mut st = self.valid_state()?;
        ensure!(!st.verified_query, "source already has a verified query");
        st.verified_query = true;
        Ok(())
    }

    fn end_verified_query(&self) -> Result<()> {
        {
            let mut st = self.state.lock().unwrap();
            ensure!(st.verified_query, "source has no verified query");
            st.verified_query = false;
        }
        self.verify_immutable()
    }

    fn verify_immutable(&self) -> Result<()> {
        if self.valid_state()?.verified_query {
            return Ok(());
        }
        let Some((key, version)) = &self.root else {
            return Ok(());
        };
        self.ask(key, &[], |url, task| self.server.verify(url, version, task))
    }

    fn get_key(
        &self,
        rel_key: &str,
        max_len: usize,
        stops: &[&AtomicBool],
    ) -> Result<Option<Vec<u8>>> {
        self.ask(rel_key, stops, |url, task| {
            match self.server.whole(url, max_len, task)? {
                Whole::File(bytes, _) => Ok(Some(bytes)),
                Whole::Missing => Ok(None),
                Whole::Hidden(why) => Err(why),
            }
        })
    }

    /// Where the chunks of a shard are, or `None` if there is no such file.
    fn shard_index(
        &self,
        shard: ChunkKey,
        file: &str,
        sharding: &ShardingPlan,
        stops: &[&AtomicBool],
    ) -> Result<Option<ShardIndex>> {
        let known = self.valid_state()?.shards.get(&shard).cloned();
        if let Some(None) = known {
            return Ok(None);
        }
        let bytes = sharding.index_encoded_bytes;
        let index = self.ask(file, stops, |url, task| {
            let found = if sharding.index_at_start {
                self.server.start(url, bytes, None, task)?
            } else {
                self.server.end(url, bytes, task)?
            };
            let Some((version, encoded)) = found else {
                return Ok(None);
            };
            ensure!(
                encoded.len() == bytes,
                "the shard has only {} bytes, and its index alone {bytes}",
                version.length
            );
            if let Some(Some(known)) = &known {
                ensure!(*known == version, "the remote source changed");
            }
            Ok(Some(ShardIndex {
                chunks: parse_shard_index_table(sharding, &encoded)?,
                version: Some(version),
            }))
        })?;
        let mut state = self.state.lock().unwrap();
        if known.is_none() && state.shards.len() < MAX_STAMPED_FILES {
            let version = index.as_ref().and_then(|index| index.version.clone());
            state.shards.insert(shard, version);
        }
        Ok(index)
    }

    /// The answer to a question about chunks.
    fn answer(&self, question: &Question, stops: &[&AtomicBool]) -> Result<Arc<Answer>> {
        let answer = Arc::new(match question {
            Question::Nothing => return Ok(Arc::new(None)),
            Question::File(file) => self.get_key(file, MAX_DECODED_CHUNK_BYTES, stops)?,
            Question::Part(file, version, (offset, length)) => {
                let step = self.server.limits.max_range_bytes;
                let mut bytes = Vec::new();
                while (bytes.len() as u64) < *length {
                    let (first, left) = (offset + bytes.len() as u64, length - bytes.len() as u64);
                    let mut part = self.ask(file, stops, |url, task| {
                        (self.server).read(url, version, first, left.min(step), task)
                    })?;
                    if bytes.is_empty() {
                        bytes = part;
                    } else {
                        bytes.append(&mut part);
                    }
                }
                Some(bytes)
            }
        });
        self.keep(&answer);
        Ok(answer)
    }

    /// Keep at most so many bytes for the next reads.
    fn limit_cache(&mut self, most: usize) {
        self.cache_capacity = self.cache_capacity.min(most);
        let state = self.state.get_mut().unwrap();
        state.kept.clear();
        state.metrics.cache_resident_bytes = 0;
        state.metrics.cache_capacity_bytes = self.cache_capacity;
    }

    /// Keep an answer for the next reads, in the place of the oldest ones.
    fn keep(&self, answer: &Arc<Answer>) {
        let size = |answer: &Answer| answer.as_ref().map_or(0, Vec::len) + 128;
        let state = &mut *self.state.lock().unwrap();
        let metrics = &mut state.metrics;
        if size(answer) > self.cache_capacity {
            return;
        }
        while metrics.cache_resident_bytes + size(answer) > self.cache_capacity {
            let Some(oldest) = state.kept.pop_front() else {
                break;
            };
            metrics.cache_resident_bytes -= size(&oldest);
            metrics.cache_evictions += 1;
        }
        metrics.cache_resident_bytes += size(answer);
        metrics.cache_peak_bytes = metrics.cache_peak_bytes.max(metrics.cache_resident_bytes);
        state.kept.push_back(Arc::clone(answer));
    }
}

enum ZarrBackend {
    Local(LocalZarrStore),
    Remote(RemoteZarrStore),
}

impl ZarrBackend {
    fn get_key(
        &self,
        rel_key: &str,
        max_len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        match self {
            Self::Local(s) => s.get_key(rel_key, max_len, cancel),
            Self::Remote(s) => s.get_key(rel_key, max_len, &[cancel]),
        }
    }
}

// ============================================================================
// Bounded LRU Caches for Decoded Chunks and Zarr v3 Shard Index Tables
// ============================================================================

type ChunkKey = (usize, usize, usize);

/// Where the chunks of a shard are in its file.
struct ShardIndex {
    /// Which file that is, if it is on a server.
    version: Option<Version>,
    /// The first byte of each chunk, and how many.
    chunks: Vec<Bytes>,
}

impl ShardIndex {
    /// The place of a chunk, unless it is not stored.
    fn place(&self, chunk: usize) -> Result<Option<Bytes>> {
        let place = self.chunks.get(chunk);
        let place = *place.context("shard inner chunk index out of bounds")?;
        if place == (u64::MAX, u64::MAX) {
            return Ok(None);
        }
        let (offset, bytes) = place;
        ensure!(
            bytes <= MAX_DECODED_CHUNK_BYTES as u64,
            "encoded shard inner chunk ({bytes} bytes) exceeds the limit of 1 GiB"
        );
        let end = offset.checked_add(bytes);
        let length = self.version.as_ref().map_or(u64::MAX, |v| v.length);
        ensure!(
            end.is_some_and(|end| end <= length),
            "shard inner chunk range exceeds shard size"
        );
        Ok(Some(place))
    }
}

/// An array can fit thousands of small chunks in the decoded cache. Index
/// them both by position and by last use so a miss does not scan the cache.
#[derive(Default)]
struct ChunkLruCache {
    entries: BTreeMap<ChunkKey, (u64, Arc<Vec<u8>>)>,
    by_time: BTreeMap<u64, ChunkKey>,
    clock: u64,
    resident_bytes: usize,
}

impl ChunkLruCache {
    // Includes both indexes and the Arc and Vec headers.
    const OVERHEAD: usize = 256;

    fn has(&self, key: ChunkKey) -> bool {
        self.entries.contains_key(&key)
    }

    fn get(&mut self, key: ChunkKey) -> Option<Arc<Vec<u8>>> {
        let (time, value) = self.entries.get_mut(&key)?;
        if *time != self.clock {
            self.by_time.remove(time);
            self.clock += 1;
            *time = self.clock;
            self.by_time.insert(*time, key);
        }
        Some(Arc::clone(value))
    }

    fn remove(&mut self, key: ChunkKey) {
        if let Some((time, value)) = self.entries.remove(&key) {
            self.by_time.remove(&time);
            self.resident_bytes -= value.len() + Self::OVERHEAD;
        }
    }

    fn insert(&mut self, key: ChunkKey, val: Arc<Vec<u8>>, limit: usize) {
        let charge = val.len().saturating_add(Self::OVERHEAD);
        if charge > limit {
            return;
        }
        self.remove(key);
        while self.resident_bytes > limit - charge {
            let &oldest = self
                .by_time
                .first_key_value()
                .expect("non-empty chunk cache")
                .1;
            self.remove(oldest);
        }
        self.resident_bytes += charge;
        self.clock += 1;
        self.entries.insert(key, (self.clock, val));
        self.by_time.insert(self.clock, key);
    }
}

/// The indexes of the shards that were used last, or `None` for those that do not exist.
struct ShardIndexLruCache {
    entries: VecDeque<(ChunkKey, Arc<Option<ShardIndex>>)>,
    resident_bytes: usize,
    limit: usize,
}

impl ShardIndexLruCache {
    fn new(limit: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            resident_bytes: 0,
            limit,
        }
    }

    fn bytes(index: &Option<ShardIndex>) -> usize {
        let chunks = index.as_ref().map_or(0, |index| index.chunks.len());
        chunks.saturating_mul(16).saturating_add(256)
    }

    fn get(&mut self, key: ChunkKey) -> Option<Arc<Option<ShardIndex>>> {
        let pos = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(pos).unwrap();
        let arc = Arc::clone(&entry.1);
        self.entries.push_back(entry);
        Some(arc)
    }

    fn insert(&mut self, key: ChunkKey, val: Arc<Option<ShardIndex>>) {
        let charge = Self::bytes(&val);
        if charge > self.limit {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            let removed = self.entries.remove(pos).unwrap();
            self.resident_bytes -= Self::bytes(&removed.1);
        }
        while self.resident_bytes + charge > self.limit {
            let Some(evicted) = self.entries.pop_front() else {
                break;
            };
            self.resident_bytes -= Self::bytes(&evicted.1);
        }
        self.resident_bytes += charge;
        self.entries.push_back((key, val));
    }
}

// ============================================================================
// Zarr v2 & v3 Metadata, Dtypes, Fill Values, Codecs & Georeferencing Parsers
// ============================================================================

#[derive(Clone, Debug)]
struct ParsedZarrArray {
    zarr_format: u8,
    array_prefix: String,
    is_3d: bool,
    source_bands: usize,
    width: usize,
    height: usize,
    /// Logical leaf chunk dimensions `(chunk_b, chunk_h, chunk_w)`.
    chunk_b: usize,
    chunk_h: usize,
    chunk_w: usize,
    scalar_type: RawScalarType,
    /// Canonical little-endian bytes for one scalar `fill_value` (`byte_width` bytes).
    fill_le_bytes: Vec<u8>,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
    unit: Option<String>,
    key_encoding: ChunkKeyEncoding,
    leaf_pipeline: LeafCodecPipeline,
    sharding: Option<ShardingPlan>,
    spatial_dims: [Option<String>; 2],
    array_attrs: Map<String, Value>,
    root_attrs: Map<String, Value>,
}

/// Row and column names are independent. In v3 any dimension can be unnamed,
/// including a band dimension in front of two named spatial dimensions.
fn spatial_dimensions(names: Option<&Value>) -> [Option<String>; 2] {
    let Some([.., rows, columns]) = names.and_then(Value::as_array).map(Vec::as_slice) else {
        return [None, None];
    };
    [rows, columns].map(|name| {
        name.as_str()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    })
}

impl ParsedZarrArray {
    /// An unqualified CF variable belongs to the group of the raster. A
    /// variable in the root group can also be shared by several groups.
    fn variable_names(&self, name: &str) -> impl Iterator<Item = String> {
        let group = self.array_prefix.rsplit_once('/').map(|(group, _)| group);
        let local = group
            .filter(|_| !name.starts_with('/'))
            .map(|group| join_prefix_key(group, name));
        let root = name.strip_prefix('/').unwrap_or(name).to_owned();
        local.into_iter().chain([root])
    }
}

fn gdal_scalar_name(st: RawScalarType) -> &'static str {
    match st {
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

fn parse_v2_dtype(dtype: &str) -> Result<(RawScalarType, Endian)> {
    Ok(match dtype.trim() {
        "|u1" | "<u1" | ">u1" | "u1" | "uint8" => (RawScalarType::Byte, Endian::Little),
        "|i1" | "<i1" | ">i1" | "i1" | "int8" => (RawScalarType::Int8, Endian::Little),
        "<u2" | "=u2" | "u2" => (RawScalarType::UInt16, Endian::Little),
        ">u2" => (RawScalarType::UInt16, Endian::Big),
        "<i2" | "=i2" | "i2" => (RawScalarType::Int16, Endian::Little),
        ">i2" => (RawScalarType::Int16, Endian::Big),
        "<u4" | "=u4" | "u4" => (RawScalarType::UInt32, Endian::Little),
        ">u4" => (RawScalarType::UInt32, Endian::Big),
        "<i4" | "=i4" | "i4" => (RawScalarType::Int32, Endian::Little),
        ">i4" => (RawScalarType::Int32, Endian::Big),
        "<f4" | "=f4" | "f4" => (RawScalarType::Float32, Endian::Little),
        ">f4" => (RawScalarType::Float32, Endian::Big),
        "<f8" | "=f8" | "f8" => (RawScalarType::Float64, Endian::Little),
        ">f8" => (RawScalarType::Float64, Endian::Big),
        other => bail!("unsupported Zarr v2 dtype '{other}'"),
    })
}

fn parse_v3_data_type(dt: &str) -> Result<RawScalarType> {
    Ok(match dt.trim() {
        "uint8" => RawScalarType::Byte,
        "int8" => RawScalarType::Int8,
        "uint16" => RawScalarType::UInt16,
        "int16" => RawScalarType::Int16,
        "uint32" => RawScalarType::UInt32,
        "int32" => RawScalarType::Int32,
        "float32" => RawScalarType::Float32,
        "float64" => RawScalarType::Float64,
        other => bail!("unsupported Zarr v3 data_type '{other}'"),
    })
}

fn parse_json_number_or_special_float(val: &Value) -> Result<Option<f64>> {
    match val {
        Value::Null => Ok(None),
        Value::Number(n) => {
            let f = n.as_f64().context("Zarr numeric value out of f64 range")?;
            Ok(Some(f))
        }
        Value::String(s) => {
            let t = s.trim();
            if t.eq_ignore_ascii_case("nan")
                || t.eq_ignore_ascii_case("+nan")
                || t.eq_ignore_ascii_case("-nan")
            {
                Ok(Some(f64::NAN))
            } else if t.eq_ignore_ascii_case("infinity")
                || t.eq_ignore_ascii_case("+infinity")
                || t.eq_ignore_ascii_case("inf")
                || t.eq_ignore_ascii_case("+inf")
            {
                Ok(Some(f64::INFINITY))
            } else if t.eq_ignore_ascii_case("-infinity") || t.eq_ignore_ascii_case("-inf") {
                Ok(Some(f64::NEG_INFINITY))
            } else if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
                if hex.len() == 8 {
                    let bits =
                        u32::from_str_radix(hex, 16).context("invalid Zarr v3 hex float32")?;
                    Ok(Some(f32::from_bits(bits) as f64))
                } else if hex.len() == 16 {
                    let bits =
                        u64::from_str_radix(hex, 16).context("invalid Zarr v3 hex float64")?;
                    Ok(Some(f64::from_bits(bits)))
                } else {
                    bail!("unsupported Zarr hex fill_value '{t}'")
                }
            } else if let Ok(f) = t.parse::<f64>() {
                Ok(Some(f))
            } else {
                bail!("unsupported Zarr fill_value string '{t}'")
            }
        }
        other => bail!("unsupported Zarr fill_value JSON token {other}"),
    }
}

fn encode_fill_le_bytes(scalar_type: RawScalarType, fill_val: Option<f64>) -> Result<Vec<u8>> {
    let Some(v) = fill_val else {
        return Ok(vec![0u8; scalar_type.byte_width()]);
    };
    Ok(match scalar_type {
        RawScalarType::Byte => {
            ensure!(
                v.is_finite() && (0.0..=255.0).contains(&v),
                "uint8 fill_value out of range"
            );
            vec![(v as u8)]
        }
        RawScalarType::Int8 => {
            ensure!(
                v.is_finite() && (-128.0..=127.0).contains(&v),
                "int8 fill_value out of range"
            );
            vec![(v as i8) as u8]
        }
        RawScalarType::UInt16 => {
            ensure!(
                v.is_finite() && (0.0..=65535.0).contains(&v),
                "uint16 fill_value out of range"
            );
            (v as u16).to_le_bytes().to_vec()
        }
        RawScalarType::Int16 => {
            ensure!(
                v.is_finite() && (-32768.0..=32767.0).contains(&v),
                "int16 fill_value out of range"
            );
            (v as i16).to_le_bytes().to_vec()
        }
        RawScalarType::UInt32 => {
            ensure!(
                v.is_finite() && (0.0..=(u32::MAX as f64)).contains(&v),
                "uint32 fill_value out of range"
            );
            (v as u32).to_le_bytes().to_vec()
        }
        RawScalarType::Int32 => {
            ensure!(
                v.is_finite() && ((i32::MIN as f64)..=(i32::MAX as f64)).contains(&v),
                "int32 fill_value out of range"
            );
            (v as i32).to_le_bytes().to_vec()
        }
        RawScalarType::Float32 => (v as f32).to_le_bytes().to_vec(),
        RawScalarType::Float64 => v.to_le_bytes().to_vec(),
    })
}

fn parse_usize_vec(val: &Value, field: &str) -> Result<Vec<usize>> {
    let arr = val
        .as_array()
        .with_context(|| format!("Zarr '{field}' must be an array"))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let u = item
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .with_context(|| format!("Zarr '{field}' entries must be non-negative integers"))?;
        out.push(u);
    }
    Ok(out)
}

/// A NoData attribute: a number, a name such as `"NaN"`, or the Base64 text of a little-endian
/// Float64, which is how xarray writes a floating-point `_FillValue` in Zarr v3.
fn parse_nodata_attribute(value: &Value) -> Result<Option<f64>> {
    // Eight bytes always give eleven characters and one `=`, so no number looks like this.
    if let Some(text) = value.as_str().filter(|t| t.len() == 12 && t.ends_with('=')) {
        if let Ok(bytes) = crate::geometry::decode_base64(text, &AtomicBool::new(false)) {
            if let Ok(bytes) = <[u8; 8]>::try_from(bytes) {
                return Ok(Some(f64::from_le_bytes(bytes)));
            }
        }
    }
    parse_json_number_or_special_float(value)
}

/// The NoData value that `fill_value` stands for when no attribute names one.
///
/// xarray (in Zarr v2) and GDAL store a raster's NoData value only there. Zero is ambiguous, because
/// it is also what other writers put there by default. xarray and GDAL write `null` instead, so
/// their zero is a NoData value. Any other zero stays data.
fn nodata_from_fill_value(
    zarr_format: u8,
    fill_value: Option<f64>,
    attrs: &Map<String, Value>,
) -> Option<f64> {
    let null_without_nodata =
        attrs.contains_key("_CRS") || (zarr_format == 2 && attrs.contains_key("_ARRAY_DIMENSIONS"));
    fill_value.filter(|&value| value != 0.0 || null_without_nodata)
}

fn extract_band_interpretation(
    attrs: &Map<String, Value>,
    scalar_type: RawScalarType,
    fill_nodata: Option<f64>,
) -> Result<(Option<f64>, f64, f64, Option<String>)> {
    let mut nodata: Option<f64> = None;
    for key in ["_FillValue", "missing_value", "nodata"] {
        let parsed = attrs.get(key).map(parse_nodata_attribute).transpose()?;
        let Some(new_nd) = parsed.flatten() else {
            continue;
        };
        let new_nd = nodata_as_stored(new_nd, scalar_type);
        if let Some(existing) = nodata {
            let same = existing == new_nd || (existing.is_nan() && new_nd.is_nan());
            ensure!(same, "conflicting Zarr NoData / _FillValue attributes");
        }
        nodata = Some(new_nd);
    }
    let nodata = nodata.or(fill_nodata.map(|value| nodata_as_stored(value, scalar_type)));

    let scale = match attrs.get("scale_factor") {
        Some(v) if !v.is_null() => v
            .as_f64()
            .context("Zarr scale_factor attribute must be finite number")?,
        _ => 1.0,
    };
    let offset = match attrs.get("add_offset") {
        Some(v) if !v.is_null() => v
            .as_f64()
            .context("Zarr add_offset attribute must be finite number")?,
        _ => 0.0,
    };
    ensure!(
        scale.is_finite() && offset.is_finite(),
        "Zarr scale_factor and add_offset must be finite"
    );

    let unit = attrs
        .get("units")
        .or_else(|| attrs.get("unit"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    if let Some(u) = &unit {
        ensure!(u.len() <= 1024, "Zarr band unit exceeds 1024 bytes");
    }

    Ok((nodata, scale, offset, unit))
}

fn parse_zarr_v2_array(
    array_prefix: String,
    zarray: &Value,
    array_attrs: Map<String, Value>,
    root_attrs: Map<String, Value>,
) -> Result<ParsedZarrArray> {
    let obj = zarray
        .as_object()
        .context("Zarr v2 .zarray must be a JSON object")?;
    ensure!(
        obj.get("zarr_format").and_then(Value::as_u64) == Some(2),
        "expected zarr_format == 2 in .zarray"
    );
    let shape = parse_usize_vec(
        obj.get("shape").context("missing 'shape' in .zarray")?,
        "shape",
    )?;
    let chunks = parse_usize_vec(
        obj.get("chunks").context("missing 'chunks' in .zarray")?,
        "chunks",
    )?;
    ensure!(
        shape.len() == chunks.len() && (shape.len() == 2 || shape.len() == 3),
        "Zarr raster array must be 2D [H, W] or 3D [B, H, W]"
    );
    ensure!(
        chunks.iter().all(|&c| c > 0),
        "Zarr chunk dimensions must be positive"
    );

    let (is_3d, source_bands, height, width, chunk_b, chunk_h, chunk_w) = if shape.len() == 2 {
        (
            false, 1usize, shape[0], shape[1], 1usize, chunks[0], chunks[1],
        )
    } else {
        ensure!(
            (1..=4096).contains(&shape[0]),
            "Zarr 3D band dimension must be in 1..=4096"
        );
        (
            true, shape[0], shape[1], shape[2], chunks[0], chunks[1], chunks[2],
        )
    };

    let dtype_str = obj
        .get("dtype")
        .and_then(Value::as_str)
        .context("Zarr v2 structured or non-string dtype is unsupported")?;
    let (scalar_type, endian) = parse_v2_dtype(dtype_str)?;

    let fill_raw = obj
        .get("fill_value")
        .map(parse_json_number_or_special_float)
        .transpose()?
        .flatten();
    let fill_le_bytes = encode_fill_le_bytes(scalar_type, fill_raw)?;

    let sep_str = obj
        .get("dimension_separator")
        .and_then(Value::as_str)
        .unwrap_or(".");
    let sep = match sep_str {
        "." => '.',
        "/" => '/',
        other => bail!("unsupported Zarr v2 dimension_separator '{other}'"),
    };
    let key_encoding = ChunkKeyEncoding::V2 { sep };

    let order = obj.get("order").and_then(Value::as_str).unwrap_or("C");
    let transpose_order = match order {
        "C" => None,
        "F" => Some(if is_3d { vec![2, 1, 0] } else { vec![1, 0] }),
        other => bail!("unsupported Zarr v2 memory order '{other}'"),
    };

    let mut byte_shuffle_elem_size = None;
    if let Some(filters_val) = obj.get("filters") {
        if !filters_val.is_null() {
            let filters = filters_val
                .as_array()
                .context("Zarr v2 'filters' must be null or array")?;
            ensure!(
                filters.len() <= 1,
                "at most one Zarr v2 filter ('shuffle') is supported"
            );
            if let Some(f) = filters.first() {
                let fobj = f.as_object().context("Zarr v2 filter must be object")?;
                let fid = fobj.get("id").and_then(Value::as_str).unwrap_or("");
                ensure!(fid == "shuffle", "unsupported Zarr v2 filter '{fid}'");
                let es = fobj
                    .get("elementsize")
                    .and_then(Value::as_u64)
                    .map(|n| n as usize)
                    .unwrap_or_else(|| scalar_type.byte_width());
                ensure!((1..=16).contains(&es), "invalid shuffle elementsize {es}");
                byte_shuffle_elem_size = Some(es);
            }
        }
    }

    let mut bytes_codecs = Vec::new();
    if let Some(comp_val) = obj.get("compressor") {
        if !comp_val.is_null() {
            let cobj = comp_val
                .as_object()
                .context("Zarr v2 'compressor' must be null or object")?;
            let cid = cobj
                .get("id")
                .and_then(Value::as_str)
                .context("Zarr v2 compressor missing 'id'")?;
            bytes_codecs.push(match cid {
                "blosc" => BytesCodec::Blosc,
                "zstd" => BytesCodec::Zstd,
                "zlib" => BytesCodec::Zlib,
                "gzip" => BytesCodec::Gzip,
                other => bail!("unsupported Zarr v2 compressor '{other}'"),
            });
        }
    }

    let spatial_dims = spatial_dimensions(array_attrs.get("_ARRAY_DIMENSIONS"));

    let fill_nodata = nodata_from_fill_value(2, fill_raw, &array_attrs);
    let (nodata, scale, offset, unit) =
        extract_band_interpretation(&array_attrs, scalar_type, fill_nodata)?;

    Ok(ParsedZarrArray {
        zarr_format: 2,
        array_prefix,
        is_3d,
        source_bands,
        width,
        height,
        chunk_b,
        chunk_h,
        chunk_w,
        scalar_type,
        fill_le_bytes,
        nodata,
        scale,
        offset,
        unit,
        key_encoding,
        leaf_pipeline: LeafCodecPipeline {
            transpose_order,
            endian,
            byte_shuffle_elem_size,
            bytes_codecs,
        },
        sharding: None,
        spatial_dims,
        array_attrs,
        root_attrs,
    })
}

fn parse_v3_transpose_order(cfg: Option<&Map<String, Value>>, ndim: usize) -> Result<Vec<usize>> {
    let cfg = cfg.context("Zarr v3 transpose codec missing configuration")?;
    let order_val = cfg
        .get("order")
        .context("Zarr v3 transpose codec missing 'order'")?;
    if let Some(s) = order_val.as_str() {
        return match s {
            "C" => Ok((0..ndim).collect()),
            "F" => Ok((0..ndim).rev().collect()),
            other => bail!("unsupported Zarr v3 transpose order '{other}'"),
        };
    }
    let perm = parse_usize_vec(order_val, "transpose.order")?;
    ensure!(perm.len() == ndim, "Zarr v3 transpose order rank mismatch");
    for d in 0..ndim {
        ensure!(perm.contains(&d), "invalid Zarr v3 transpose permutation");
    }
    Ok(perm)
}

fn parse_v3_leaf_codecs(
    codecs_arr: &[Value],
    ndim: usize,
    scalar_type: RawScalarType,
) -> Result<LeafCodecPipeline> {
    let mut transpose_order: Option<Vec<usize>> = None;
    let mut endian = Endian::Little;
    let mut saw_array_to_bytes = false;
    let mut bytes_codecs = Vec::new();

    for c in codecs_arr {
        let cobj = c
            .as_object()
            .context("Zarr v3 codec entry must be object")?;
        let name = cobj
            .get("name")
            .and_then(Value::as_str)
            .context("Zarr v3 codec missing 'name'")?;
        let cfg = cobj.get("configuration").and_then(Value::as_object);

        if !saw_array_to_bytes {
            match name {
                "transpose" => {
                    ensure!(
                        transpose_order.is_none(),
                        "multiple transpose codecs in one Zarr v3 pipeline are unsupported"
                    );
                    transpose_order = Some(parse_v3_transpose_order(cfg, ndim)?);
                }
                "bytes" | "endian" => {
                    saw_array_to_bytes = true;
                    if scalar_type.byte_width() > 1 {
                        let end_str = cfg
                            .and_then(|m| m.get("endian"))
                            .and_then(Value::as_str)
                            .unwrap_or("little");
                        endian = match end_str {
                            "little" => Endian::Little,
                            "big" => Endian::Big,
                            other => bail!("unsupported Zarr v3 bytes endian '{other}'"),
                        };
                    }
                }
                other => bail!("unsupported Zarr v3 array codec '{other}'"),
            }
        } else {
            bytes_codecs.push(match name {
                "blosc" => BytesCodec::Blosc,
                "zstd" => BytesCodec::Zstd,
                "gzip" => BytesCodec::Gzip,
                "zlib" => BytesCodec::Zlib,
                "crc32c" => BytesCodec::Crc32c,
                other => bail!("unsupported Zarr v3 bytes->bytes codec '{other}'"),
            });
        }
    }

    ensure!(
        saw_array_to_bytes,
        "Zarr v3 codec pipeline missing 'bytes' array->bytes codec"
    );

    Ok(LeafCodecPipeline {
        transpose_order,
        endian,
        byte_shuffle_elem_size: None,
        bytes_codecs,
    })
}

fn parse_zarr_v3_array(
    array_prefix: String,
    zarr_json: &Value,
    root_attrs: Map<String, Value>,
) -> Result<ParsedZarrArray> {
    let obj = zarr_json
        .as_object()
        .context("Zarr v3 zarr.json must be a JSON object")?;
    ensure!(
        obj.get("zarr_format").and_then(Value::as_u64) == Some(3),
        "expected zarr_format == 3 in zarr.json"
    );
    ensure!(
        obj.get("node_type").and_then(Value::as_str) == Some("array"),
        "expected node_type == 'array' in Zarr v3 array metadata"
    );

    let shape = parse_usize_vec(
        obj.get("shape").context("missing 'shape' in zarr.json")?,
        "shape",
    )?;
    let ndim = shape.len();
    ensure!(
        ndim == 2 || ndim == 3,
        "Zarr v3 raster array must be 2D [H, W] or 3D [B, H, W]"
    );

    let cg = obj
        .get("chunk_grid")
        .and_then(Value::as_object)
        .context("missing 'chunk_grid' in zarr.json")?;
    ensure!(
        cg.get("name").and_then(Value::as_str) == Some("regular"),
        "only 'regular' Zarr v3 chunk_grid is supported"
    );
    let outer_chunks = parse_usize_vec(
        cg.get("configuration")
            .and_then(Value::as_object)
            .and_then(|c| c.get("chunk_shape"))
            .context("missing chunk_grid.configuration.chunk_shape")?,
        "chunk_shape",
    )?;
    ensure!(
        outer_chunks.len() == ndim && outer_chunks.iter().all(|&c| c > 0),
        "invalid Zarr v3 chunk_shape"
    );

    let scalar_type = parse_v3_data_type(
        obj.get("data_type")
            .and_then(Value::as_str)
            .context("Zarr v3 data_type must be a scalar string")?,
    )?;

    let fill_raw = obj
        .get("fill_value")
        .map(parse_json_number_or_special_float)
        .transpose()?
        .flatten();
    let fill_le_bytes = encode_fill_le_bytes(scalar_type, fill_raw)?;

    let cke = obj
        .get("chunk_key_encoding")
        .and_then(Value::as_object)
        .context("missing 'chunk_key_encoding' in zarr.json")?;
    let cke_name = cke.get("name").and_then(Value::as_str).unwrap_or("default");
    let cke_cfg = cke.get("configuration").and_then(Value::as_object);
    let key_encoding = match cke_name {
        "default" => {
            let s = cke_cfg
                .and_then(|c| c.get("separator"))
                .and_then(Value::as_str)
                .unwrap_or("/");
            let sep = match s {
                "/" => '/',
                "." => '.',
                other => bail!("unsupported Zarr v3 chunk key separator '{other}'"),
            };
            ChunkKeyEncoding::V3Default { sep }
        }
        "v2" => {
            let s = cke_cfg
                .and_then(|c| c.get("separator"))
                .and_then(Value::as_str)
                .unwrap_or(".");
            let sep = match s {
                "." => '.',
                "/" => '/',
                other => bail!("unsupported Zarr v3 v2-key separator '{other}'"),
            };
            ChunkKeyEncoding::V2 { sep }
        }
        other => bail!("unsupported Zarr v3 chunk_key_encoding '{other}'"),
    };

    let codecs_arr = obj
        .get("codecs")
        .and_then(Value::as_array)
        .context("missing 'codecs' array in zarr.json")?;
    ensure!(!codecs_arr.is_empty(), "Zarr v3 'codecs' cannot be empty");

    // Check if the array->bytes stage is `sharding_indexed`.
    let sharding_pos = codecs_arr
        .iter()
        .position(|c| c.get("name").and_then(Value::as_str) == Some("sharding_indexed"));

    let (eff_chunks, leaf_pipeline, sharding) = if let Some(spos) = sharding_pos {
        ensure!(
            spos == 0,
            "outer array->array codecs before sharding_indexed are unsupported"
        );
        let scfg = codecs_arr[spos]
            .get("configuration")
            .and_then(Value::as_object)
            .context("sharding_indexed missing configuration")?;
        let inner_chunks = parse_usize_vec(
            scfg.get("chunk_shape")
                .context("sharding_indexed missing chunk_shape")?,
            "sharding_indexed.chunk_shape",
        )?;
        ensure!(
            inner_chunks.len() == ndim && inner_chunks.iter().all(|&c| c > 0),
            "invalid sharding_indexed inner chunk_shape"
        );
        let mut chunks_per_shard = Vec::with_capacity(ndim);
        for d in 0..ndim {
            ensure!(
                outer_chunks[d] % inner_chunks[d] == 0,
                "Zarr v3 shard dimension {} is not divisible by inner chunk dimension {}",
                outer_chunks[d],
                inner_chunks[d]
            );
            chunks_per_shard.push(outer_chunks[d] / inner_chunks[d]);
        }
        let n_inner = chunks_per_shard
            .iter()
            .try_fold(1usize, |a, &b| a.checked_mul(b))
            .context("sharding_indexed inner chunk count overflow")?;
        ensure!(
            n_inner <= 262_144,
            "sharding_indexed inner chunk count ({n_inner}) exceeds budget"
        );

        let inner_codecs_arr = scfg
            .get("codecs")
            .and_then(Value::as_array)
            .context("sharding_indexed missing inner 'codecs'")?;
        let inner_pipeline = parse_v3_leaf_codecs(inner_codecs_arr, ndim, scalar_type)?;

        let index_codecs_arr = scfg
            .get("index_codecs")
            .and_then(Value::as_array)
            .context("sharding_indexed missing 'index_codecs'")?;
        let index_pipeline =
            parse_v3_leaf_codecs(index_codecs_arr, ndim + 1, RawScalarType::Float64)?;
        let mut crc_overhead = 0usize;
        for &bc in &index_pipeline.bytes_codecs {
            ensure!(
                bc == BytesCodec::Crc32c,
                "Zarr v3 sharding_indexed index_codecs must use fixed-size codecs (bytes + optional crc32c)"
            );
            crc_overhead += 4;
        }
        let index_encoded_bytes = n_inner
            .checked_mul(16)
            .and_then(|b| b.checked_add(crc_overhead))
            .context("shard index byte size overflow")?;

        let index_loc = scfg
            .get("index_location")
            .and_then(Value::as_str)
            .unwrap_or("end");
        let index_at_start = match index_loc {
            "end" => false,
            "start" => true,
            other => bail!("unsupported sharding_indexed index_location '{other}'"),
        };

        let mut outer_bytes_codecs = Vec::new();
        for oc in &codecs_arr[spos + 1..] {
            let oname = oc
                .get("name")
                .and_then(Value::as_str)
                .context("codec missing name")?;
            outer_bytes_codecs.push(match oname {
                "crc32c" => BytesCodec::Crc32c,
                "blosc" => BytesCodec::Blosc,
                "zstd" => BytesCodec::Zstd,
                "gzip" => BytesCodec::Gzip,
                "zlib" => BytesCodec::Zlib,
                other => bail!("unsupported outer shard codec '{other}'"),
            });
        }

        let plan = ShardingPlan {
            outer_shard_shape: outer_chunks,
            inner_chunk_shape: inner_chunks.clone(),
            chunks_per_shard,
            inner_pipeline: inner_pipeline.clone(),
            index_pipeline,
            index_encoded_bytes,
            index_at_start,
            outer_bytes_codecs,
        };
        (inner_chunks, inner_pipeline, Some(plan))
    } else {
        let leaf = parse_v3_leaf_codecs(codecs_arr, ndim, scalar_type)?;
        (outer_chunks, leaf, None)
    };

    let (is_3d, source_bands, height, width, chunk_b, chunk_h, chunk_w) = if ndim == 2 {
        (
            false,
            1usize,
            shape[0],
            shape[1],
            1usize,
            eff_chunks[0],
            eff_chunks[1],
        )
    } else {
        ensure!(
            (1..=4096).contains(&shape[0]),
            "Zarr v3 3D band dimension must be in 1..=4096"
        );
        (
            true,
            shape[0],
            shape[1],
            shape[2],
            eff_chunks[0],
            eff_chunks[1],
            eff_chunks[2],
        )
    };

    let spatial_dims = spatial_dimensions(obj.get("dimension_names"));

    let array_attrs = obj
        .get("attributes")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let fill_nodata = nodata_from_fill_value(3, fill_raw, &array_attrs);
    let (nodata, scale, offset, unit) =
        extract_band_interpretation(&array_attrs, scalar_type, fill_nodata)?;

    Ok(ParsedZarrArray {
        zarr_format: 3,
        array_prefix,
        is_3d,
        source_bands,
        width,
        height,
        chunk_b,
        chunk_h,
        chunk_w,
        scalar_type,
        fill_le_bytes,
        nodata,
        scale,
        offset,
        unit,
        key_encoding,
        leaf_pipeline,
        sharding,
        spatial_dims,
        array_attrs,
        root_attrs,
    })
}

fn is_aux_coord_name(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "x" | "y"
            | "lon"
            | "lat"
            | "longitude"
            | "latitude"
            | "spatial_ref"
            | "crs"
            | "band"
            | "bands"
            | "time"
    )
}

fn parse_gdal_geotransform_value(val: &Value) -> Result<Option<[f64; 6]>> {
    match val {
        Value::String(s) => {
            let nums: Vec<f64> = s
                .split_whitespace()
                .map(|tok| tok.parse::<f64>())
                .collect::<std::result::Result<Vec<_>, _>>()
                .context("invalid float in Zarr GeoTransform string")?;
            ensure!(nums.len() == 6, "GeoTransform string must have 6 floats");
            Ok(Some([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]]))
        }
        Value::Array(arr) if arr.len() == 6 => {
            let mut out = [0.0f64; 6];
            for (i, item) in arr.iter().enumerate() {
                out[i] = item
                    .as_f64()
                    .context("GeoTransform array entries must be numbers")?;
            }
            Ok(Some(out))
        }
        _ => Ok(None),
    }
}

/// Parse STAC / GeoZarr / Rasterio `proj:transform` `[a, b, c, d, e, f (, 0, 0, 1)]`
/// (`x = c + a*col + b*row`, `y = f + d*col + e*row`) into Skarve's GDAL `[c, a, b, f, d, e]`.
fn parse_proj_transform_value(val: &Value) -> Result<Option<[f64; 6]>> {
    let Some(arr) = val.as_array() else {
        return Ok(None);
    };
    ensure!(
        arr.len() == 6 || arr.len() == 9,
        "proj:transform must have 6 or 9 numeric elements"
    );
    let mut nums = [0.0f64; 9];
    for (i, item) in arr.iter().enumerate() {
        nums[i] = item
            .as_f64()
            .context("proj:transform elements must be numbers")?;
    }
    if arr.len() == 9 {
        ensure!(
            nums[6] == 0.0 && nums[7] == 0.0 && (nums[8] - 1.0).abs() <= 1e-12,
            "non-affine bottom row in 9-element proj:transform"
        );
    }
    Ok(Some([nums[2], nums[0], nums[1], nums[5], nums[3], nums[4]]))
}

/// What some attributes say about the CRS, the usual ones first.
fn crs_texts(attrs: &Map<String, Value>) -> Vec<String> {
    // Notes of GDAL, of the GeoZarr conventions and of rioxarray, and names that satellite
    // products have used before there were any.
    const NAMES: [&str; 17] = [
        "proj:epsg",
        "epsg",
        "proj:code",
        "crs_wkt",
        "proj:wkt2",
        "wkt",
        "crs",
        "proj:projjson",
        "spatial_ref",
        "proj4",
        "proj4_string",
        "proj4string",
        "proj4text",
        "proj4_params",
        "srid",
        "epsg_code",
        "spatial_epsg",
    ];
    let of_gdal = attrs.get("_CRS").into_iter().flat_map(|crs| {
        let names = ["wkt", "url", "projjson", "epsg"];
        names.into_iter().filter_map(|name| crs.get(name))
    });
    let others = NAMES.iter().filter_map(|name| attrs.get(*name));
    let texts = of_gdal.chain(others).filter_map(|value| match value {
        Value::String(text) => {
            let text = text.trim();
            let is_code = text.bytes().all(|byte| byte.is_ascii_digit());
            let code = is_code.then(|| format!("EPSG:{text}"));
            (!text.is_empty()).then(|| code.unwrap_or_else(|| text.to_owned()))
        }
        Value::Object(_) => Some(value.to_string()),
        Value::Number(code) => Some(format!("EPSG:{code}")),
        _ => None,
    });
    texts.collect()
}

fn extract_transform_from_attrs(attrs: &Map<String, Value>) -> Result<Option<[f64; 6]>> {
    for key in ["GeoTransform", "geotransform", "geo_transform"] {
        if let Some(v) = attrs.get(key) {
            if let Some(gt) = parse_gdal_geotransform_value(v)? {
                return Ok(Some(gt));
            }
        }
    }
    for key in ["proj:transform", "transform"] {
        if let Some(v) = attrs.get(key) {
            if let Some(gt) = parse_proj_transform_value(v)? {
                return Ok(Some(gt));
            }
        }
    }
    Ok(None)
}

fn normalize_crs_label(raw: &str) -> String {
    let trimmed = raw.trim();
    crate::crs::code(trimmed).unwrap_or_else(|| trimmed.to_owned())
}

fn merge_resolved_crs(embedded: Option<String>, explicit: Option<&str>) -> Result<String> {
    match (embedded, explicit) {
        (Some(emb), Some(exp)) => {
            let exp_norm = normalize_crs_label(exp);
            ensure!(
                !exp_norm.is_empty() && exp_norm.len() <= 4096,
                "explicit source CRS exceeds budget"
            );
            ensure!(
                is_same(&emb, &exp_norm).unwrap_or(false),
                "explicit source CRS ({exp_norm}) conflicts with embedded Zarr CRS ({emb})"
            );
            Ok(emb)
        }
        (Some(emb), None) => Ok(emb),
        (None, Some(exp)) => {
            let exp_norm = normalize_crs_label(exp);
            ensure!(
                !exp_norm.is_empty() && exp_norm.len() <= 4096,
                "explicit source CRS exceeds budget"
            );
            Ok(exp_norm)
        }
        (None, None) => bail!(MISSING_CRS),
    }
}

/// Sample type of a coordinate variable. xarray often writes whole-number coordinates as 64-bit
/// integers, a type that rasters do not support.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CoordinateType {
    Raster(RawScalarType),
    Int64,
    UInt64,
}

impl CoordinateType {
    /// The raster type with the same width, which is all that decoding needs.
    fn layout(self) -> RawScalarType {
        match self {
            Self::Raster(scalar_type) => scalar_type,
            Self::Int64 | Self::UInt64 => RawScalarType::Float64,
        }
    }

    fn read(self, bytes: &[u8]) -> f64 {
        let word = || bytes.try_into().expect("64-bit coordinates have 8 bytes");
        match self {
            Self::Raster(scalar_type) => read_le_scalar_as_f64(bytes, scalar_type),
            Self::Int64 => i64::from_le_bytes(word()) as f64,
            Self::UInt64 => u64::from_le_bytes(word()) as f64,
        }
    }
}

/// A 1D coordinate variable (`x`/`lon` or `y`/`lat`), read one chunk at a time.
struct CoordinateArray {
    name: String,
    len: usize,
    chunk_len: usize,
    value_type: CoordinateType,
    fill: f64,
    scale: f64,
    offset: f64,
    key_encoding: ChunkKeyEncoding,
    pipeline: LeafCodecPipeline,
}

/// Keep the decoded bytes in their original type. Missing chunks use a
/// single fill value, even when the axis is very long.
struct CoordinateChunk<'a> {
    array: &'a CoordinateArray,
    bytes: Option<Vec<u8>>,
    len: usize,
}

impl CoordinateChunk<'_> {
    fn at(&self, index: usize) -> f64 {
        let a = self.array;
        let raw = match &self.bytes {
            Some(bytes) => {
                let width = a.value_type.layout().byte_width();
                let at = index * width;
                a.value_type.read(&bytes[at..at + width])
            }
            None => a.fill,
        };
        raw * a.scale + a.offset
    }
}

/// Look for a coordinate in the raster's own group before the root. A
/// same-named variable in the root must not replace a local description.
fn coordinate_metadata(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    dimension: &str,
    cancel: &AtomicBool,
) -> Result<Option<(String, Value, Map<String, Value>)>> {
    if parsed.array_prefix.is_empty() {
        return Ok(None);
    }
    for name in parsed.variable_names(dimension) {
        if validate_rel_key(&name).is_err() {
            continue;
        }
        let format = parsed.zarr_format;
        if let Some((doc, attrs)) =
            load_coordinate_metadata(backend, cons_v2, cons_v3, format, &name, cancel)?
        {
            return Ok(Some((name, doc, attrs)));
        }
    }
    Ok(None)
}

/// Array document and attributes of a coordinate variable, if the store has it.
fn load_coordinate_metadata(
    backend: &ZarrBackend,
    consolidated_v2: Option<&Map<String, Value>>,
    consolidated_v3: Option<&Map<String, Value>>,
    zarr_format: u8,
    name: &str,
    cancel: &AtomicBool,
) -> Result<Option<(Value, Map<String, Value>)>> {
    check_cancel(cancel)?;
    let load = |key: &str| backend.get_key(key, MAX_METADATA_JSON_BYTES, cancel);
    if zarr_format == 2 {
        if let Some(cons) = consolidated_v2 {
            let attrs = cons
                .get(&format!("{name}/.zattrs"))
                .and_then(Value::as_object);
            return Ok(cons
                .get(&format!("{name}/.zarray"))
                .map(|doc| (doc.clone(), attrs.cloned().unwrap_or_default())));
        }
        let Some(doc) = load(&format!("{name}/.zarray"))? else {
            return Ok(None);
        };
        let doc = serde_json::from_slice(&doc).context("invalid 1D coordinate .zarray JSON")?;
        let attrs = load(&format!("{name}/.zattrs"))?
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|v| v.as_object().cloned());
        return Ok(Some((doc, attrs.unwrap_or_default())));
    }
    let doc: Value = if let Some(cons) = consolidated_v3 {
        let Some(doc) = cons.get(name) else {
            return Ok(None);
        };
        doc.clone()
    } else {
        let Some(doc) = load(&format!("{name}/zarr.json"))? else {
            return Ok(None);
        };
        serde_json::from_slice(&doc).context("invalid 1D coordinate zarr.json")?
    };
    let attrs = doc.get("attributes").and_then(Value::as_object).cloned();
    Ok(Some((doc, attrs.unwrap_or_default())))
}

impl CoordinateArray {
    /// Interpret the metadata, or return `None` for a variable that does not label `len` cells.
    fn parse(
        zarr_format: u8,
        name: &str,
        doc: &Value,
        attrs: &Map<String, Value>,
        len: usize,
    ) -> Result<Option<Self>> {
        let obj = doc
            .as_object()
            .context("1D coordinate metadata must be a JSON object")?;
        if zarr_format == 3 && obj.get("node_type").and_then(Value::as_str) != Some("array") {
            return Ok(None);
        }
        let shape = parse_usize_vec(obj.get("shape").context("1D coord missing shape")?, "shape")?;
        if shape.len() != 1 || shape[0] != len || len == 0 {
            return Ok(None);
        }
        let chunks = if zarr_format == 2 {
            obj.get("chunks")
        } else {
            obj.get("chunk_grid")
                .and_then(|g| g.get("configuration"))
                .and_then(|c| c.get("chunk_shape"))
        };
        let chunks = parse_usize_vec(chunks.context("1D coord missing chunks")?, "chunks")?;
        ensure!(
            chunks.len() == 1 && chunks[0] > 0,
            "invalid 1D coordinate chunks"
        );
        let fill = obj
            .get("fill_value")
            .map(parse_json_number_or_special_float)
            .transpose()?
            .flatten()
            .unwrap_or(0.0);

        let (value_type, key_encoding, pipeline) = if zarr_format == 2 {
            let dtype = obj
                .get("dtype")
                .and_then(Value::as_str)
                .context("invalid 1D coord dtype")?;
            let (value_type, endian) = match dtype {
                "<i8" => (CoordinateType::Int64, Endian::Little),
                ">i8" => (CoordinateType::Int64, Endian::Big),
                "<u8" => (CoordinateType::UInt64, Endian::Little),
                ">u8" => (CoordinateType::UInt64, Endian::Big),
                _ => {
                    let (scalar_type, endian) = parse_v2_dtype(dtype)?;
                    (CoordinateType::Raster(scalar_type), endian)
                }
            };
            let sep = match obj.get("dimension_separator").and_then(Value::as_str) {
                Some("/") => '/',
                _ => '.',
            };
            let filters = obj.get("filters").filter(|f| !f.is_null());
            ensure!(
                filters.is_none_or(|f| f.as_array().is_some_and(Vec::is_empty)),
                "unsupported 1D coord filters"
            );
            let mut bytes_codecs = Vec::new();
            if let Some(comp) = obj.get("compressor").filter(|c| !c.is_null()) {
                let cid = comp
                    .get("id")
                    .and_then(Value::as_str)
                    .context("1D coord compressor missing id")?;
                bytes_codecs.push(match cid {
                    "blosc" => BytesCodec::Blosc,
                    "zstd" => BytesCodec::Zstd,
                    "zlib" => BytesCodec::Zlib,
                    "gzip" => BytesCodec::Gzip,
                    other => bail!("unsupported 1D coord compressor '{other}'"),
                });
            }
            let pipeline = LeafCodecPipeline {
                transpose_order: None,
                endian,
                byte_shuffle_elem_size: None,
                bytes_codecs,
            };
            (value_type, ChunkKeyEncoding::V2 { sep }, pipeline)
        } else {
            let value_type = match obj.get("data_type").and_then(Value::as_str) {
                Some("int64") => CoordinateType::Int64,
                Some("uint64") => CoordinateType::UInt64,
                Some(other) => CoordinateType::Raster(parse_v3_data_type(other)?),
                None => bail!("1D coord missing data_type"),
            };
            let cke = obj.get("chunk_key_encoding");
            let separator = cke
                .and_then(|c| c.get("configuration"))
                .and_then(|c| c.get("separator"))
                .and_then(Value::as_str);
            let key_encoding = match cke.and_then(|c| c.get("name")).and_then(Value::as_str) {
                Some("v2") => ChunkKeyEncoding::V2 {
                    sep: if separator == Some("/") { '/' } else { '.' },
                },
                _ => ChunkKeyEncoding::V3Default {
                    sep: if separator == Some(".") { '.' } else { '/' },
                },
            };
            let codecs = obj
                .get("codecs")
                .and_then(Value::as_array)
                .context("1D coord missing codecs")?;
            let pipeline = parse_v3_leaf_codecs(codecs, 1, value_type.layout())?;
            (value_type, key_encoding, pipeline)
        };
        let (_, scale, offset, _) = extract_band_interpretation(attrs, value_type.layout(), None)?;
        Ok(Some(Self {
            name: name.to_owned(),
            len,
            chunk_len: chunks[0],
            value_type,
            fill,
            scale,
            offset,
            key_encoding,
            pipeline,
        }))
    }

    fn read_chunk(
        &self,
        backend: &ZarrBackend,
        index: usize,
        cancel: &AtomicBool,
    ) -> Result<CoordinateChunk<'_>> {
        check_cancel(cancel)?;
        let layout = self.value_type.layout();
        ensure!(
            self.chunk_len <= MAX_DECODED_CHUNK_BYTES / layout.byte_width(),
            "decoded Zarr coordinate chunk exceeds the limit of 1 GiB"
        );
        let key = join_prefix_key(&self.name, &self.key_encoding.encode(&[index]));
        let bytes = backend
            .get_key(&key, MAX_DECODED_CHUNK_BYTES, cancel)?
            .map(|encoded| decode_leaf_chunk(&encoded, &[self.chunk_len], layout, &self.pipeline))
            .transpose()?;
        Ok(CoordinateChunk {
            array: self,
            bytes,
            len: self.chunk_len.min(self.len - index * self.chunk_len),
        })
    }

    fn precision(&self) -> f64 {
        match self.value_type {
            CoordinateType::Raster(RawScalarType::Float32) => f64::from(f32::EPSILON),
            _ => f64::EPSILON,
        }
    }

    /// Infer the step from the two endpoints, checking each chunk once.
    fn uniform_centers(
        &self,
        backend: &ZarrBackend,
        axis: &str,
        cancel: &AtomicBool,
    ) -> Result<(f64, f64)> {
        ensure!(
            self.len >= 2,
            "1D coordinate georeferencing without explicit GeoTransform requires width >= 2 and height >= 2"
        );
        ensure!(
            self.len <= 10_000_000,
            "1D coordinate array length exceeds 10,000,000 budget"
        );
        let last = (self.len - 1) / self.chunk_len;
        let first = self.read_chunk(backend, 0, cancel)?;
        let end = (last != 0)
            .then(|| self.read_chunk(backend, last, cancel))
            .transpose()?;
        let start = first.at(0);
        let tail = end.as_ref().unwrap_or(&first);
        let stop = tail.at(tail.len - 1);
        ensure!(
            start.is_finite() && stop.is_finite(),
            "1D Zarr coordinate array contains non-finite values"
        );
        let step = (stop - start) / (self.len - 1) as f64;
        ensure!(
            step.is_finite() && step != 0.,
            "degenerate 1D Zarr coordinate step"
        );
        // Both the reference line and each sample can be half a unit in the
        // last place away from the original grid. Never forgive more than
        // one percent of a cell, even for coarse Float32 coordinates.
        let rounding = self.precision() * start.abs().max(stop.abs());
        let tolerance = rounding.clamp(step.abs() * 1e-5, step.abs() * 0.01);
        let check = |chunk: usize, values: CoordinateChunk<'_>| -> Result<()> {
            for offset in 0..values.len {
                if offset % 65_536 == 0 {
                    check_cancel(cancel)?;
                }
                let i = chunk * self.chunk_len + offset;
                let value = values.at(offset);
                ensure!(
                    value.is_finite(),
                    "1D Zarr coordinate array contains non-finite values"
                );
                ensure!(
                    (value - (start + (i as f64) * step)).abs() <= tolerance,
                    "irregular/non-uniform {axis} coordinate spacing in Zarr coordinate array at index {i}"
                );
            }
            Ok(())
        };
        check(0, first)?;
        if let Some(tail) = end {
            check(last, tail)?;
        }
        for chunk in 1..last {
            check(chunk, self.read_chunk(backend, chunk, cancel)?)?;
        }
        Ok((start - 0.5 * step, step))
    }
}

/// What the attributes of a coordinate variable say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Meaning {
    unit: Option<Unit>,
    /// Whether the coordinates are longitudes or latitudes between the poles of the Earth.
    is_global: bool,
}

impl Meaning {
    /// `data_arrays.py` does the same for those of xarray.
    fn read(variable: &str, attrs: &Map<String, Value>, expected: &str) -> Result<Self> {
        let text = |name| attrs.get(name).and_then(Value::as_str).unwrap_or_default();
        let (units, standard_name) = (text("units"), text("standard_name"));
        let variable = variable.rsplit('/').next().unwrap_or(variable);
        let variable = variable.to_ascii_lowercase();
        // The layout is [rows, columns] or [bands, rows, columns]. The
        // directions of the steps alone cannot establish which axis is X.
        let axis = match standard_name {
            "longitude"
            | "grid_longitude"
            | "projection_x_coordinate"
            | "projection_x_angular_coordinate" => "X",
            "latitude"
            | "grid_latitude"
            | "projection_y_coordinate"
            | "projection_y_angular_coordinate" => "Y",
            _ if !text("axis").is_empty() => text("axis"),
            _ if units.starts_with("degrees_e") => "X",
            _ if units.starts_with("degrees_n") => "Y",
            _ => match variable.as_str() {
                "x" | "lon" | "longitude" | "easting" | "xc" | "rlon" => "X",
                "y" | "lat" | "latitude" | "northing" | "yc" | "rlat" => "Y",
                _ => expected,
            },
        };
        ensure!(
            axis.eq_ignore_ascii_case(expected),
            "Zarr coordinate '{variable}' describes axis {axis} where {expected} is expected. \
             Transpose the raster to [rows, columns] or [bands, rows, columns]"
        );
        let is_global = match standard_name {
            "" => {
                let starts = ["degrees_e", "degrees_n"];
                let names = ["longitude", "latitude", "lon", "lat"];
                starts.iter().any(|start| units.starts_with(start))
                    || names.contains(&variable.as_str())
            }
            name => ["longitude", "latitude"].contains(&name),
        };
        Ok(Self {
            unit: Unit::read(units),
            is_global,
        })
    }
}

/// A coordinate variable that can be compared with the stored transform.
struct Axis {
    array: CoordinateArray,
    meaning: Meaning,
}

/// The coordinates along both dimensions of a raster, if its own group has variables for them.
fn stored_axes(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    cancel: &AtomicBool,
) -> Result<[Option<Axis>; 2]> {
    let mut found = [None, None];
    let [y_dim, x_dim] = &parsed.spatial_dims;
    for (out, (dim, cells, axis)) in found
        .iter_mut()
        .zip([(x_dim, parsed.width, "X"), (y_dim, parsed.height, "Y")])
    {
        let Some(dim) = dim else { continue };
        let Some((name, doc, attrs)) =
            coordinate_metadata(backend, parsed, cons_v2, cons_v3, dim, cancel)?
        else {
            Meaning::read(dim, &Map::new(), axis)?;
            continue;
        };
        let meaning = Meaning::read(dim, &attrs, axis)?;
        // A variable that is not readable here, such as text, cannot contradict the transform.
        let array = CoordinateArray::parse(parsed.zarr_format, &name, &doc, &attrs, cells);
        let Ok(Some(array)) = array else {
            continue;
        };
        *out = Some(Axis { array, meaning });
    }
    Ok(found)
}

/// Check a stored transform against the coordinates, and return it in the units of the CRS with
/// the names of the variables that confirm it. `factors` has how many of these units those of the
/// coordinates are. The transform can be in either.
///
/// xarray carries attributes along when it slices, flips or coarsens, so a stored `GeoTransform` can
/// describe another raster, while coordinates always follow the data. They may name the centers of
/// the cells or their first corners, so this only settles which cells they belong to.
fn check_transform(
    backend: &ZarrBackend,
    transform: [f64; 6],
    axes: &[Option<Axis>; 2],
    factors: [f64; 2],
    cancel: &AtomicBool,
) -> Result<([f64; 6], Vec<String>)> {
    // A rotated grid cannot have coordinates along its dimensions.
    let north_up = transform[2] == 0.0 && transform[4] == 0.0;
    if !north_up || transform[1] * transform[5] == 0.0 || axes.iter().all(Option::is_none) {
        return Ok((transform, Vec::new()));
    }
    let directions = [
        ("column", transform[0], transform[1]),
        ("row", transform[3], transform[5]),
    ];
    // Both dimensions must agree on centers vs first corners, and whether
    // the transform uses the units of the CRS or those of the coordinates.
    struct Label<'a> {
        distance: f64,
        dimension: &'a str,
        index: usize,
        center: f64,
        variable: &'a str,
        coordinate: f64,
    }
    let check = |at: usize| {
        let mut fits = [[true; 2]; 2];
        let mut numbered = true;
        let mut worst: Option<Label<'_>> = None;
        let Some(info) = &axes[at] else {
            return Ok((fits, numbered, worst));
        };
        let (axis, origin, step) = directions[at];
        let array = &info.array;
        let float32 = array.value_type == CoordinateType::Raster(RawScalarType::Float32);
        // A slice or permutation can preserve both endpoints. Check each
        // coordinate while retaining at most one decoded chunk.
        for chunk in 0..array.len.div_ceil(array.chunk_len) {
            let values = array.read_chunk(backend, chunk, cancel)?;
            for offset in 0..values.len {
                if offset % 65_536 == 0 {
                    check_cancel(cancel)?;
                }
                let value = values.at(offset);
                let index = chunk * array.chunk_len + offset;
                numbered &= value == index as f64;
                ensure!(
                    value.is_finite(),
                    "Zarr transform does not match the coordinates: non-finite value in '{}' at {axis} {index}",
                    array.name
                );
                for (unit, factor) in [factors[at], 1.].into_iter().enumerate() {
                    let coordinate = value * factor;
                    let position = (coordinate - origin) / step - index as f64;
                    let distance = (position - 0.5).abs();
                    // At large eastings a Float32 unit in the last place can
                    // span entire pixels. Compare with the actual rounding
                    // of the expected coordinate instead of widening the cell.
                    let rounded = |place: f64| {
                        if !float32 || array.scale == 0. {
                            return false;
                        }
                        let expected = origin + (index as f64 + place) * step;
                        let raw = (expected / factor - array.offset) / array.scale;
                        value == f64::from(raw as f32) * array.scale + array.offset
                    };
                    let center_fits = distance <= 0.1 || rounded(0.5);
                    fits[unit][0] &= center_fits;
                    fits[unit][1] &= position.abs() <= 0.1 || rounded(0.);
                    if unit == 0
                        && !center_fits
                        && worst.as_ref().is_none_or(|old| distance > old.distance)
                    {
                        worst = Some(Label {
                            distance,
                            dimension: axis,
                            index,
                            center: origin + (index as f64 + 0.5) * step,
                            variable: &array.name,
                            coordinate,
                        });
                    }
                }
            }
        }
        Ok((fits, numbered, worst))
    };
    let ((x, x_numbers, x_worst), (y, y_numbers, y_worst)) =
        both(backend, cancel, || check(0), || check(1))?;
    // Cells that are simply numbered have no location to compare.
    if x_numbers && y_numbers {
        return Ok((transform, Vec::new()));
    }
    let fits = |unit: usize| (0..2).any(|p| x[unit][p] && y[unit][p]);
    let names = || {
        axes.iter()
            .flatten()
            .map(|axis| axis.array.name.clone())
            .collect()
    };
    if fits(0) {
        return Ok((transform, names()));
    }
    if fits(1) {
        return Ok((scaled(transform, factors), names()));
    }
    let worst = x_worst
        .into_iter()
        .chain(y_worst)
        .max_by(|a, b| a.distance.total_cmp(&b.distance))
        .context("Zarr coordinate array has no values")?;
    bail!(
        "Zarr transform does not match the coordinates: it puts the center of {} {} at {}, but '{}' \
         says {}. The transform probably describes another raster, as it does after slicing with \
         xarray. Write it again (rioxarray: `ds.rio.write_transform()`) or remove it to use the \
         coordinates",
        worst.dimension,
        worst.index,
        worst.center,
        worst.variable,
        worst.coordinate
    )
}

/// The transform of a grid without rotation in other units.
fn scaled([x, dx, a, y, b, dy]: [f64; 6], [fx, fy]: [f64; 2]) -> [f64; 6] {
    [x * fx, dx * fx, a, y * fy, b, dy * fy]
}

#[inline]
fn read_le_scalar_as_f64(bytes: &[u8], scalar_type: RawScalarType) -> f64 {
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

fn apply_nodata_mask(mask: &mut [u8], samples_le: &[u8], scalar_type: RawScalarType, nodata: f64) {
    let bw = scalar_type.byte_width();
    if nodata.is_nan() {
        if matches!(scalar_type, RawScalarType::Float32 | RawScalarType::Float64) {
            for (m, chunk) in mask.iter_mut().zip(samples_le.chunks_exact(bw)) {
                if read_le_scalar_as_f64(chunk, scalar_type).is_nan() {
                    *m = 0;
                }
            }
        }
        return;
    }
    for (m, chunk) in mask.iter_mut().zip(samples_le.chunks_exact(bw)) {
        if read_le_scalar_as_f64(chunk, scalar_type) == nodata {
            *m = 0;
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// ============================================================================
// Public `ZarrSource` Struct & Constructors
// ============================================================================

/// Pure-Rust native Zarr v2 / Zarr v3 raster source implementing [`WindowSource`].
pub struct ZarrSource {
    backend: ZarrBackend,
    zarr_format: u8,
    array_prefix: String,
    is_3d: bool,
    width: usize,
    height: usize,
    chunk_b: usize,
    tile_w: usize,
    tile_h: usize,
    tiles_x: usize,
    tiles_y: usize,
    scalar_type: RawScalarType,
    /// A chunk without data, for all chunks that are not stored.
    fill_chunk: OnceLock<Arc<Vec<u8>>>,
    fill_value: Vec<u8>,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
    mapping: Vec<usize>,
    key_encoding: ChunkKeyEncoding,
    leaf_pipeline: LeafCodecPipeline,
    sharding: Option<ShardingPlan>,
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    descriptor: Option<Value>,
    interpretation: Value,
    verified_bytes: u64,
    verification_ms: f64,
    chunk_cache: Mutex<ChunkLruCache>,
    /// Most bytes for this cache, or 0 if it was joined with others.
    chunk_cache_cap: usize,
    /// If it was joined with others, most bytes for its indexes of shards, and what it counts for
    /// the chunks that they keep together.
    kept_with_others: Option<[usize; 2]>,
    shared_chunks: SharedChunks,
    shard_index_cache: Mutex<ShardIndexLruCache>,
}

const _: fn() = || {
    fn assert_window_source_send_sync<T: WindowSource + Send + Sync>() {}
    assert_window_source_send_sync::<ZarrSource>();
};

impl ZarrSource {
    /// Returns `true` when `path` is an existing local directory containing a Zarr v2 or v3 root marker.
    pub fn is_zarr_directory(path: &Path) -> bool {
        path.is_dir()
            && (path.join("zarr.json").is_file()
                || path.join(".zmetadata").is_file()
                || path.join(".zarray").is_file()
                || path.join(".zgroup").is_file())
    }

    /// Open a local directory or remote `http(s)://` Zarr v2 / Zarr v3 dataset under default north-up rules.
    pub fn open(spec: &SourceSpec, cancel: &AtomicBool) -> Result<Self> {
        Self::open_with_options(spec, false, cancel)
    }

    /// Open a local directory or remote `http(s)://` Zarr v2 / Zarr v3 dataset with explicit
    /// `allow_rotated` planar grid admission.
    pub fn open_with_options(
        spec: &SourceSpec,
        allow_rotated: bool,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        ensure!(
            !spec.location.is_empty()
                && spec.location.len() <= 16_384
                && !spec.location.contains(['\0', '\n', '\r']),
            "invalid Zarr source location"
        );
        ensure!(
            spec.overview.is_none(),
            "TIFF overview selection is unsupported on Zarr sources"
        );
        ensure!(
            spec.longitude_shift == 0,
            "NetCDF longitude_shift is unsupported on Zarr sources"
        );
        if let Some(ids) = &spec.bands {
            ensure!(
                (1..=MAX_BANDS).contains(&ids.len()) && are_distinct(ids),
                "a selection of bands needs 1 to {MAX_BANDS} different ones"
            );
        }
        if let Some(crs) = &spec.crs {
            ensure!(
                !crs.trim().is_empty() && crs.len() <= 4096,
                "explicit source CRS exceeds budget"
            );
        }
        if let Some(var) = &spec.variable {
            validate_rel_key(var)?;
        }

        let started = Instant::now();
        let is_remote = is_url(&spec.location);

        let (mut backend, mut root_meta_bytes) = if is_remote {
            let remote = RemoteZarrStore::new(&spec.location, &spec.http)?;
            (ZarrBackend::Remote(remote), Vec::new())
        } else {
            ensure!(
                !spec.location.contains("://") && !spec.location.starts_with("/vsi"),
                "unsupported Zarr source transport"
            );
            let root_dir =
                fs::canonicalize(&spec.location).context("local Zarr path is unavailable")?;
            let meta = fs::metadata(&root_dir).context("cannot stat local Zarr path")?;
            ensure!(meta.is_dir(), "local Zarr source must be a directory");
            (
                ZarrBackend::Local(LocalZarrStore::new(root_dir)),
                Vec::new(),
            )
        };

        // Discover Zarr v2 / v3 metadata with minimum I/O (1 GET for consolidated `.zmetadata` or `zarr.json`).
        let (parsed, consolidated_v2, consolidated_v3, pinned_key, version) =
            discover_and_parse_zarr_metadata(
                &backend,
                spec.variable.as_deref(),
                &mut root_meta_bytes,
                cancel,
            )?;

        // Finalize transport identity & immutability pinning.
        let mut verified_bytes = 0u64;
        let base_id = match &mut backend {
            ZarrBackend::Local(store) => {
                ensure!(
                    spec.identity.is_none(),
                    "single-file SHA-256 ContentIdentity manifest is unsupported for multi-file local Zarr directories"
                );
                store.pin(&parsed.array_prefix, MAX_STAMPED_FILES, cancel)?
            }
            ZarrBackend::Remote(remote) => {
                let version = version
                    .context("a remote Zarr array has a version")?
                    .with_context(|| format!("cannot use `{pinned_key}`"))?;
                let etag = &version.etag;
                let meta_len = root_meta_bytes.len() as u64;
                if let Some(id) = &spec.identity {
                    ensure!(
                        id.byte_length == meta_len,
                        "remote Zarr root metadata length ({meta_len}) does not match identity ({})",
                        id.byte_length
                    );
                    if let Some(exp_etag) = &id.etag {
                        ensure!(
                            etag == exp_etag,
                            "remote Zarr ETag ({etag}) does not match manifest ({exp_etag})"
                        );
                    }
                    if id.policy == VerificationPolicy::TrustedManifest {
                        ensure!(
                            id.etag.is_some(),
                            "trusted remote manifest requires an object-scoped ETag"
                        );
                    } else {
                        ensure!(
                            sha256_hex(&root_meta_bytes) == id.sha256.to_ascii_lowercase(),
                            "remote Zarr root metadata digest does not match identity"
                        );
                        verified_bytes = meta_len;
                    }
                }
                remote.pin(pinned_key, version)
            }
        };

        // Resolve CRS and affine geotransform (from array attrs, grid_mapping `spatial_ref` node,
        // root group attrs, or 1D uniform coordinate arrays `x`/`lon` and `y`/`lat`).
        let (transform, crs, coord_receipt) = resolve_georeferencing(
            &backend,
            &parsed,
            consolidated_v2.as_ref(),
            consolidated_v3.as_ref(),
            spec.crs.as_deref(),
            cancel,
        )?;

        let grid = Grid {
            width: parsed.width,
            height: parsed.height,
            transform,
            crs,
        };
        grid.validate_with_rotation(allow_rotated)?;

        // Resolve band mapping.
        ensure!(
            spec.bands.is_some() || parsed.source_bands <= MAX_BANDS,
            "the Zarr array has {} bands; select up to {MAX_BANDS} of them",
            parsed.source_bands
        );
        let mapping: Vec<usize> = spec
            .bands
            .clone()
            .unwrap_or_else(|| (0..parsed.source_bands).collect());
        ensure!(
            !mapping.is_empty() && mapping.iter().all(|&b| b < parsed.source_bands),
            "Zarr source band index out of range"
        );

        let data_type_name = gdal_scalar_name(parsed.scalar_type).to_owned();
        let mask_flag_bits = if parsed.nodata.is_some() {
            0x08u32
        } else {
            0x01u32
        };
        let bands_meta: Vec<BandMetadata> = mapping
            .iter()
            .map(|_| BandMetadata {
                data_type: data_type_name.clone(),
                nodata: parsed.nodata,
                scale: parsed.scale,
                offset: parsed.offset,
                unit: parsed.unit.clone(),
                block_size: (parsed.chunk_w, parsed.chunk_h),
            })
            .collect();
        let raw_bands_meta: Vec<RawBandMetadata> = mapping
            .iter()
            .map(|&orig_idx| RawBandMetadata {
                scalar_type: parsed.scalar_type,
                nodata_f64_bits: parsed.nodata.map(f64::to_bits),
                scale_f64_bits: parsed.scale.to_bits(),
                offset_f64_bits: parsed.offset.to_bits(),
                unit: parsed.unit.clone(),
                mask_flags: mask_flag_bits,
                original_band_index: orig_idx,
                description: parsed.array_prefix.clone(),
            })
            .collect();

        let interpretation = json!({
            "grid": grid,
            "bands": bands_meta,
            "band_mapping": mapping,
            "format": "zarr",
            "zarr_format": parsed.zarr_format,
            "variable": if parsed.array_prefix.is_empty() { Value::Null } else { json!(parsed.array_prefix) },
            "crs_assignment": spec.crs,
            "coordinate_validation": coord_receipt,
            "axis_order": "traditional_gis_x_y",
            "numerical_contract": "native_grid_planar_v1",
            "decoding": "finite_raw_mask_nodata_then_scale_offset_v1",
        });
        let interpretation_sha256 = sha256_hex(&serde_json::to_vec(&interpretation)?);
        let descriptor = spec.identity.as_ref().map(|id| {
            json!({
                "version": 1,
                "content_sha256": id.sha256.to_ascii_lowercase(),
                "byte_length": id.byte_length,
                "interpretation_sha256": interpretation_sha256,
            })
        });
        let source_id = if let Some(desc) = &descriptor {
            format!(
                "content-interpretation-sha256:{}",
                sha256_hex(&serde_json::to_vec(desc)?)
            )
        } else {
            format!(
                "source-interpretation-sha256:{}",
                sha256_hex(&serde_json::to_vec(&json!([
                    base_id,
                    interpretation_sha256
                ]))?)
            )
        };
        if let ZarrBackend::Remote(remote) = &mut backend {
            remote.source_id = source_id.clone();
        }

        let chunk_cells = parsed
            .chunk_b
            .checked_mul(parsed.chunk_h)
            .and_then(|n| n.checked_mul(parsed.chunk_w))
            .context("Zarr chunk cell count overflow")?;
        let chunk_bytes = chunk_cells
            .checked_mul(parsed.scalar_type.byte_width())
            .context("Zarr chunk byte size overflow")?;
        ensure!(
            chunk_bytes <= MAX_DECODED_CHUNK_BYTES,
            "Zarr decoded chunk ({chunk_bytes} bytes) exceeds the limit of 1 GiB"
        );

        let tiles_x = parsed.width.div_ceil(parsed.chunk_w);
        let tiles_y = parsed.height.div_ceil(parsed.chunk_h);
        let verification_ms = started.elapsed().as_secs_f64() * 1000.0;

        let metadata = RasterMetadata {
            grid,
            bands: bands_meta,
            source_id,
        };
        let raw_metadata = RawRasterMetadata {
            bands: raw_bands_meta,
            pixel_convention: "Area".to_owned(),
            source_band_count: parsed.source_bands,
            source_overview: None,
        };

        let shard_index_bytes = match &backend {
            ZarrBackend::Local(_) => MAX_SHARD_INDEX_CACHE_BYTES / 2,
            ZarrBackend::Remote(_) => MAX_SHARD_INDEX_CACHE_BYTES,
        };
        let result = Self {
            backend,
            zarr_format: parsed.zarr_format,
            array_prefix: parsed.array_prefix,
            is_3d: parsed.is_3d,
            width: parsed.width,
            height: parsed.height,
            chunk_b: parsed.chunk_b,
            tile_w: parsed.chunk_w,
            tile_h: parsed.chunk_h,
            tiles_x,
            tiles_y,
            scalar_type: parsed.scalar_type,
            fill_chunk: OnceLock::new(),
            fill_value: parsed.fill_le_bytes,
            nodata: parsed.nodata,
            scale: parsed.scale,
            offset: parsed.offset,
            mapping,
            key_encoding: parsed.key_encoding,
            leaf_pipeline: parsed.leaf_pipeline,
            sharding: parsed.sharding,
            metadata,
            raw_metadata,
            descriptor,
            interpretation,
            verified_bytes,
            verification_ms,
            chunk_cache: Mutex::new(ChunkLruCache::default()),
            chunk_cache_cap: MAX_DECODED_CACHE_BYTES,
            kept_with_others: None,
            shared_chunks: SharedChunks::default(),
            shard_index_cache: Mutex::new(ShardIndexLruCache::new(shard_index_bytes)),
        };

        if matches!(result.backend, ZarrBackend::Local(_)) {
            result.verify_local_unchanged()?;
        }
        check_cancel(cancel)?;
        Ok(result)
    }

    fn verify_local_unchanged(&self) -> Result<()> {
        if let ZarrBackend::Local(store) = &self.backend {
            store.verify_unchanged()?;
        }
        Ok(())
    }

    #[inline]
    fn decoded_chunk_bytes(&self) -> usize {
        self.chunk_b * self.tile_h * self.tile_w * self.scalar_type.byte_width()
    }

    fn remote_transport_bound(&self) -> usize {
        match &self.backend {
            ZarrBackend::Remote(r) => {
                (r.server.limits.max_range_bytes as usize).saturating_add(65_536)
            }
            ZarrBackend::Local(_) => 0,
        }
    }

    #[inline]
    fn make_view<'a>(&self, chunk_buf: &'a [u8], phys_band: usize) -> TypedBandView<'a> {
        self.view_rows(chunk_buf, phys_band, 0..self.tile_h)
    }

    fn view_rows<'a>(
        &self,
        chunk_buf: &'a [u8],
        phys_band: usize,
        rows: Range<usize>,
    ) -> TypedBandView<'a> {
        let bw = self.scalar_type.byte_width();
        let band_in_chunk = if self.is_3d {
            phys_band % self.chunk_b
        } else {
            0
        };
        let row_bytes = self.tile_w * bw;
        let start = (band_in_chunk * self.tile_h + rows.start) * row_bytes;
        TypedBandView {
            samples_le: &chunk_buf[start..start + rows.len() * row_bytes],
            mask: None,
            width: self.tile_w,
            height: rows.len(),
            scalar_type: self.scalar_type,
            pixel_stride_bytes: bw,
            band_offset_bytes: 0,
            nodata: self.nodata,
            scale: self.scale,
            offset: self.offset,
        }
    }

    /// Rows of the tiles that a scan uses. Large chunks are used in parts.
    fn scan_rows(&self) -> usize {
        if self.decoded_chunk_bytes() <= LARGE_CHUNK_BYTES {
            return self.tile_h;
        }
        part_rows(self.tile_w, self.tile_h, false)
    }

    /// Pass some rows of the chunks at one place to `visitor`.
    fn visit_rows(
        &self,
        [tile_x, tile_y]: [usize; 2],
        rows: Range<usize>,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        check_cancel(cancel)?;
        ensure!(
            tile_x < self.tiles_x && tile_y < self.tiles_y,
            "Zarr tile index ({tile_y}, {tile_x}) out of bounds"
        );
        let started = Instant::now();
        // Each different band chunk must stay alive until the visitor
        // returns. Count it once even if the cache cannot retain it.
        // Native visits can span a whole time series. Only the normalized
        // window interface splits selections into groups of 64.
        let chunk = |physical: usize| {
            if self.is_3d {
                physical / self.chunk_b
            } else {
                0
            }
        };
        let mut first = HashMap::new();
        for (i, &band) in bands.iter().enumerate() {
            let physical = *self.mapping.get(band).context("band index out of range")?;
            if bands.len() > 1 {
                first.entry(chunk(physical)).or_insert(i);
            }
        }
        let count = if bands.len() > 1 {
            first.len()
        } else {
            bands.len()
        };
        if self.decoded_chunk_bytes().saturating_mul(count) > max_bytes {
            return Ok(None);
        }
        let cache_limit = MAX_DECODED_CACHE_BYTES.min(max_bytes);
        let mut io_calls = 0usize;
        let mut reused = 0usize;
        let mut arcs: Vec<Arc<Vec<u8>>> = Vec::with_capacity(bands.len());

        for (i, &band) in bands.iter().enumerate() {
            let bchunk = chunk(self.mapping[band]);
            if let Some(&earlier) = first.get(&bchunk).filter(|&&earlier| earlier < i) {
                arcs.push(Arc::clone(&arcs[earlier]));
                reused += 1;
                continue;
            }
            let (arc, hit, calls) =
                self.read_or_cache_leaf_chunk(bchunk, tile_y, tile_x, cache_limit, cancel)?;
            io_calls += calls;
            if hit {
                reused += 1;
            }
            arcs.push(arc);
        }
        let decode_ms = started.elapsed().as_secs_f64() * 1000.0;
        let views: Vec<TypedBandView<'_>> = bands
            .iter()
            .zip(&arcs)
            .map(|(&bi, arc)| self.view_rows(arc, self.mapping[bi], rows.clone()))
            .collect();
        visitor(&views)?;
        Ok(Some(ReadMetrics {
            read_decode_ms: decode_ms,
            normalization_ms: 0.0,
            raster_io_calls: io_calls,
            decoder_cache_flushes: 0,
            decoder_cache_reused_chunks: reused,
        }))
    }

    /// Key of the file that holds a leaf chunk: its own, or the shard it is part of.
    fn chunk_file_key(&self, (band, ty, tx): ChunkKey) -> String {
        let mut coords = if self.is_3d {
            vec![band, ty, tx]
        } else {
            vec![ty, tx]
        };
        if let Some(sharding) = &self.sharding {
            for (coord, chunks) in coords.iter_mut().zip(&sharding.chunks_per_shard) {
                *coord /= chunks;
            }
        }
        join_prefix_key(&self.array_prefix, &self.key_encoding.encode(&coords))
    }

    fn ensure_chunk_unchanged(&self, key: ChunkKey) -> Result<()> {
        match &self.backend {
            ZarrBackend::Local(store) => store.ensure_chunk_unchanged(&self.chunk_file_key(key)),
            ZarrBackend::Remote(_) => Ok(()),
        }
    }

    fn read_or_cache_leaf_chunk(
        &self,
        band_chunk_idx: usize,
        ty: usize,
        tx: usize,
        cache_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, usize)> {
        check_cancel(cancel)?;
        let effective_limit = cache_limit.min(self.chunk_cache_cap);
        let key = (band_chunk_idx, ty, tx);
        let bytes = self.decoded_chunk_bytes();
        if self.shared_chunks.are_shared(bytes) {
            let mut calls = 0;
            let (chunk, decoded) = self.shared_chunks.get(key.into(), bytes, cancel, || {
                let (chunk, io_calls) = self.decode_chunk(key, cancel)?;
                calls = io_calls;
                Ok(chunk.unwrap_or_else(|| self.empty_chunk()))
            })?;
            self.ensure_chunk_unchanged(key)?;
            return Ok((chunk, !decoded, calls));
        }
        if effective_limit > 0 {
            let hit = self.chunk_cache.lock().unwrap().get(key);
            if let Some(hit) = hit {
                self.ensure_chunk_unchanged(key)?;
                return Ok((hit, true, 0));
            }
        }

        let (decoded, io_calls) = self.decode_chunk(key, cancel)?;
        self.ensure_chunk_unchanged(key)?;
        let Some(decoded) = decoded else {
            return Ok((self.empty_chunk(), false, io_calls));
        };
        if effective_limit > 0 {
            self.chunk_cache
                .lock()
                .unwrap()
                .insert(key, Arc::clone(&decoded), effective_limit);
        }
        Ok((decoded, false, io_calls))
    }

    fn empty_chunk(&self) -> Arc<Vec<u8>> {
        let bytes = self.decoded_chunk_bytes();
        let make = || Arc::new(self.fill_value.repeat(bytes / self.fill_value.len()));
        if bytes > LARGE_CHUNK_BYTES {
            return make();
        }
        Arc::clone(self.fill_chunk.get_or_init(make))
    }

    /// The files of the array, if they are on a server and [`download`](WindowSource::download) can
    /// get chunks from them.
    fn store_for_downloads(&self) -> Option<&RemoteZarrStore> {
        let sharding = self.sharding.as_ref();
        let has_packed_shards = sharding.is_some_and(|s| !s.outer_bytes_codecs.is_empty());
        match &self.backend {
            ZarrBackend::Remote(store) if !has_packed_shards => Some(store),
            _ => None,
        }
    }

    /// The chunks that a part needs, without those that are decoded at the moment.
    fn chunks_to_download(&self, part: Wanted<'_>) -> BTreeSet<ChunkKey> {
        let mut chunks = self.chunks_in(part.window, part.bands);
        let decoded = self.chunk_cache.lock().unwrap();
        chunks.retain(|&chunk| !decoded.has(chunk) && !self.shared_chunks.has(chunk.into()));
        chunks
    }

    /// The chunks that a window needs, each once.
    fn chunks_in(&self, [x, y, width, height]: [usize; 4], bands: &[usize]) -> BTreeSet<ChunkKey> {
        if width == 0 || height == 0 {
            return BTreeSet::new();
        }
        let bands = bands.iter().map(|&band| self.mapping[band] / self.chunk_b);
        let bands: BTreeSet<usize> = bands
            .map(|band| if self.is_3d { band } else { 0 })
            .collect();
        let rows = y / self.tile_h..=(y + height - 1) / self.tile_h;
        let columns = x / self.tile_w..=(x + width - 1) / self.tile_w;
        bands
            .iter()
            .flat_map(|&band| rows.clone().map(move |row| (band, row)))
            .flat_map(|(band, row)| columns.clone().map(move |column| (band, row, column)))
            .collect()
    }

    /// The shard that holds a chunk, and the position of the chunk in it.
    fn shard_of(&self, sharding: &ShardingPlan, (band, ty, tx): ChunkKey) -> (ChunkKey, usize) {
        let [bands, rows, columns] = match sharding.chunks_per_shard[..] {
            [bands, rows, columns] => [bands, rows, columns],
            [rows, columns] => [1, rows, columns],
            _ => unreachable!("arrays have two or three dimensions"),
        };
        let place = (band % bands * rows + ty % rows) * columns + tx % columns;
        ((band / bands, ty / rows, tx / columns), place)
    }

    /// The name of the file with a shard.
    fn shard_file(&self, (band, row, column): ChunkKey) -> String {
        let all = [band, row, column];
        let coords = &all[usize::from(!self.is_3d)..];
        join_prefix_key(&self.array_prefix, &self.key_encoding.encode(coords))
    }

    fn decode_stored(&self, encoded: &[u8]) -> Result<Option<Arc<Vec<u8>>>> {
        let shape = [self.chunk_b, self.tile_h, self.tile_w];
        let (shape, pipeline) = match &self.sharding {
            Some(sharding) => (&sharding.inner_chunk_shape[..], &sharding.inner_pipeline),
            None => (&shape[usize::from(!self.is_3d)..], &self.leaf_pipeline),
        };
        let chunk = decode_leaf_chunk(encoded, shape, self.scalar_type, pipeline)?;
        Ok(Some(Arc::new(chunk)))
    }

    /// Read and decode a chunk, which is `None` if it is not stored. Also returns the number of
    /// reads.
    fn decode_chunk(
        &self,
        key: ChunkKey,
        cancel: &AtomicBool,
    ) -> Result<(Option<Arc<Vec<u8>>>, usize)> {
        let outer = self.sharding.as_ref().map(|s| &s.outer_bytes_codecs[..]);
        if let Some([_, ..]) = outer {
            return self.decode_chunk_of_packed_shard(key, cancel);
        }
        let store = match &self.backend {
            ZarrBackend::Local(store) => store,
            ZarrBackend::Remote(store) => {
                let mut reads = 0;
                let mut found = store.chunks.find(&key);
                if found.is_none() {
                    let _held;
                    (_held, reads) = self.download_chunks(store, vec![key], cancel)?;
                    found = store.chunks.find(&key);
                }
                let (answer, place) = found.context("a chunk of the array got lost")?;
                let Some(bytes) = &*answer else {
                    return Ok((None, reads));
                };
                let encoded = &bytes[place.start..place.end.min(bytes.len())];
                return Ok((self.decode_stored(encoded)?, reads));
            }
        };
        let Some(sharding) = &self.sharding else {
            let file = self.chunk_file_key(key);
            let encoded = store.get_key(&file, MAX_DECODED_CHUNK_BYTES, cancel)?;
            return match encoded {
                Some(encoded) => Ok((self.decode_stored(&encoded)?, 1)),
                None => Ok((None, 0)),
            };
        };
        let (shard, place) = self.shard_of(sharding, key);
        let file = self.shard_file(shard);
        let (index, reads) = self.local_shard_index(store, sharding, shard, &file, cancel)?;
        let Some(index) = &*index else {
            return Ok((None, reads));
        };
        let Some((offset, bytes)) = index.place(place)? else {
            return Ok((None, reads));
        };
        let encoded = store.get_key_range(&file, offset, bytes as usize, cancel)?;
        let encoded = encoded
            .with_context(|| format!("Zarr v3 shard {file} disappeared during inner chunk read"))?;
        Ok((self.decode_stored(&encoded)?, reads + 1))
    }

    /// Where the chunks of a local shard are, and the number of reads.
    fn local_shard_index(
        &self,
        store: &LocalZarrStore,
        sharding: &ShardingPlan,
        shard: ChunkKey,
        file: &str,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Option<ShardIndex>>, usize)> {
        let known = self.shard_index_cache.lock().unwrap().get(shard);
        if let Some(index) = known {
            return Ok((index, 0));
        }
        let bytes = sharding.index_encoded_bytes;
        let Some(length) = store.key_len(file)? else {
            return Ok((Arc::new(None), 0));
        };
        ensure!(
            length >= bytes as u64,
            "Zarr v3 shard {file} ({length} bytes) shorter than index ({bytes} bytes)"
        );
        let first = if sharding.index_at_start {
            0
        } else {
            length - bytes as u64
        };
        let Some(encoded) = store.get_key_range(file, first, bytes, cancel)? else {
            return Ok((Arc::new(None), 0));
        };
        let index = Arc::new(Some(ShardIndex {
            version: None,
            chunks: parse_shard_index_table(sharding, &encoded)?,
        }));
        let mut cache = self.shard_index_cache.lock().unwrap();
        cache.insert(shard, Arc::clone(&index));
        Ok((index, 1))
    }

    /// Where the chunks of some shards on a server are, and the number of requests.
    fn remote_shard_indexes(
        &self,
        store: &RemoteZarrStore,
        sharding: &ShardingPlan,
        shards: impl IntoIterator<Item = ChunkKey>,
        cancel: &AtomicBool,
    ) -> Result<(HashMap<ChunkKey, Arc<Option<ShardIndex>>>, usize)> {
        let (mut found, mut missing) = (HashMap::new(), Vec::new());
        let mut cache = self.shard_index_cache.lock().unwrap();
        for shard in shards {
            match cache.get(shard) {
                Some(index) => drop(found.insert(shard, index)),
                None => missing.push(shard),
            }
        }
        drop(cache);
        let requests = AtomicUsize::new(0);
        let order = |shard| Order {
            request: shard,
            parts: vec![(shard, 0..0)],
        };
        let _held = store.indexes.get(
            missing.clone(),
            cancel,
            |missing| Ok(missing.into_iter().map(order).collect()),
            |&shard, failed| {
                requests.fetch_add(1, Ordering::Relaxed);
                let file = self.shard_file(shard);
                let index = store.shard_index(shard, &file, sharding, &[cancel, failed])?;
                Ok(Arc::new(index))
            },
        )?;
        let mut cache = self.shard_index_cache.lock().unwrap();
        for shard in missing {
            let (index, _) = store.indexes.find(&shard).context("an index got lost")?;
            cache.insert(shard, Arc::clone(&index));
            found.insert(shard, index);
        }
        Ok((found, requests.into_inner()))
    }

    /// Download chunks, which stay in memory as long as the result exists. Also returns the number
    /// of requests.
    fn download_chunks(
        &self,
        store: &RemoteZarrStore,
        chunks: Vec<ChunkKey>,
        cancel: &AtomicBool,
    ) -> Result<(Held, usize)> {
        let here = chunks.iter().filter_map(|chunk| store.chunks.find(chunk));
        let (mut hits, mut hit_bytes) = (0, 0);
        for (answer, place) in here {
            let bytes = answer.as_ref().as_ref().map_or(0, Vec::len);
            hits += 1;
            hit_bytes += (place.end.min(bytes) - place.start.min(bytes)) as u64;
        }
        let indexes = |chunks: &[ChunkKey]| match &self.sharding {
            Some(sharding) => {
                let shards = chunks.iter().map(|&chunk| self.shard_of(sharding, chunk).0);
                let shards: BTreeSet<ChunkKey> = shards.collect();
                self.remote_shard_indexes(store, sharding, shards, cancel)
            }
            None => Ok(Default::default()),
        };
        let requests = AtomicUsize::new(0);
        let plan = |missing: Vec<ChunkKey>| {
            let (indexes, sent) = indexes(&missing)?;
            requests.fetch_add(sent, Ordering::Relaxed);
            let orders = self.orders(store, missing, &indexes)?;
            let mut state = store.state.lock().unwrap();
            state.metrics.cache_misses += orders.len() as u64;
            if orders.len() > 1 {
                state.metrics.parallel_batches += 1;
                state.metrics.parallel_requests += orders.len() as u64;
            }
            Ok(orders)
        };
        let held = store.chunks.get(chunks, cancel, plan, |question, failed| {
            if !matches!(question, Question::Nothing) {
                requests.fetch_add(1, Ordering::Relaxed);
            }
            store.answer(question, &[cancel, failed])
        })?;
        let mut state = store.state.lock().unwrap();
        state.metrics.cache_hits += hits;
        state.metrics.cache_hit_bytes += hit_bytes;
        Ok((held, requests.into_inner()))
    }

    /// Download the remote chunks for as many of `0..job_count` as fit in the download cache
    /// and `max_bytes`, batching shard-index reads and coalescing shard byte ranges.
    fn prepare_remote_chunk_jobs(
        &self,
        job_count: usize,
        decoded_cache_limit: usize,
        max_bytes: usize,
        cancel: &AtomicBool,
        mut job_chunks: impl FnMut(usize, &mut Vec<ChunkKey>),
    ) -> Result<(usize, Held, usize)> {
        let Some(store) = self.store_for_downloads() else {
            return Ok((job_count, Held::new(), 0));
        };
        if job_count == 0 || (store.cache_capacity == 0 && !self.shared_chunks.is_queried()) {
            return Ok((job_count, Held::new(), 0));
        }
        let wave_cap = if store.cache_capacity > 0 {
            store.cache_capacity.min(max_bytes)
        } else {
            max_bytes
        }
        .max(1);
        let effective_decoded = decoded_cache_limit.min(self.chunk_cache_cap);
        let decoded_bytes = self.decoded_chunk_bytes();
        let decoded_charge = decoded_bytes.saturating_add(ChunkLruCache::OVERHEAD);
        let mut held = Held::new();
        let mut io_calls = 0usize;

        let mut keys_buf = Vec::new();
        let mut scanned_jobs = 0usize;
        let mut shard_indexes: HashMap<ChunkKey, Arc<Option<ShardIndex>>> = HashMap::new();
        let mut missing_shards: BTreeSet<ChunkKey> = BTreeSet::new();
        if let Some(sharding) = &self.sharding {
            let max_new_shards = store.max_concurrency.clamp(4, 32);
            let mut known_bytes = 0usize;
            let mut seen_keys: BTreeSet<ChunkKey> = BTreeSet::new();
            while scanned_jobs < job_count {
                check_cancel(cancel)?;
                keys_buf.clear();
                job_chunks(scanned_jobs, &mut keys_buf);
                let mut job_needs_more_new_shards = false;
                for &key in &keys_buf {
                    if self.shared_chunks.has(key.into()) {
                        continue;
                    }
                    if effective_decoded > 0 && self.chunk_cache.lock().unwrap().has(key) {
                        continue;
                    }
                    if store.chunks.find(&key).is_some() {
                        continue;
                    }
                    let (shard, place) = self.shard_of(sharding, key);
                    if !shard_indexes.contains_key(&shard) && !missing_shards.contains(&shard) {
                        if let Some(idx) = self.shard_index_cache.lock().unwrap().get(shard) {
                            shard_indexes.insert(shard, idx);
                        } else if scanned_jobs > 0 && missing_shards.len() >= max_new_shards {
                            job_needs_more_new_shards = true;
                            break;
                        } else {
                            missing_shards.insert(shard);
                        }
                    }
                    if seen_keys.insert(key)
                        && let Some(idx) = shard_indexes.get(&shard)
                        && let Some(index) = idx.as_ref().as_ref()
                        && let Some((_, len)) = index.place(place)?
                    {
                        known_bytes =
                            known_bytes.saturating_add((len as usize).saturating_add(128));
                    }
                }
                if job_needs_more_new_shards {
                    break;
                }
                scanned_jobs += 1;
                if missing_shards.is_empty() && known_bytes >= wave_cap {
                    break;
                }
            }
            if !missing_shards.is_empty() {
                let (fetched, sent) =
                    self.remote_shard_indexes(store, sharding, missing_shards, cancel)?;
                io_calls += sent;
                shard_indexes.extend(fetched);
            }
        } else {
            scanned_jobs = job_count;
        }

        let mut admitted = 0usize;
        let mut wave_bytes = 0usize;
        let mut kept_decoded: BTreeSet<ChunkKey> = BTreeSet::new();
        let mut kept_decoded_bytes = 0usize;
        let mut new_decoded_bytes = 0usize;
        let mut wave_keys: BTreeSet<ChunkKey> = BTreeSet::new();
        let mut pin_keys: BTreeSet<ChunkKey> = BTreeSet::new();
        let unsharded_est = decoded_bytes.max(256);

        while admitted < scanned_jobs {
            check_cancel(cancel)?;
            keys_buf.clear();
            job_chunks(admitted, &mut keys_buf);

            let mut add_wave_bytes = 0usize;
            let mut add_kept_decoded = 0usize;
            let mut add_new_decoded = 0usize;
            let mut job_hits: Vec<ChunkKey> = Vec::new();
            let mut job_pins: Vec<ChunkKey> = Vec::new();
            let mut job_downloads: Vec<ChunkKey> = Vec::new();

            for &key in &keys_buf {
                if wave_keys.contains(&key)
                    || pin_keys.contains(&key)
                    || kept_decoded.contains(&key)
                    || job_downloads.contains(&key)
                    || job_pins.contains(&key)
                    || job_hits.contains(&key)
                    || self.shared_chunks.has(key.into())
                {
                    continue;
                }
                if effective_decoded > 0
                    && let Some(hit) = self.chunk_cache.lock().unwrap().get(key)
                {
                    held.push(hit);
                    add_kept_decoded = add_kept_decoded.saturating_add(decoded_charge);
                    job_hits.push(key);
                    continue;
                }
                add_new_decoded = add_new_decoded.saturating_add(decoded_charge);
                if store.chunks.find(&key).is_some() {
                    job_pins.push(key);
                    continue;
                }
                let enc_bytes = if let Some(sharding) = &self.sharding {
                    let (shard, place) = self.shard_of(sharding, key);
                    let idx = shard_indexes.get(&shard).context("an index got lost")?;
                    match idx.as_ref().as_ref() {
                        Some(index) => match index.place(place)? {
                            Some((_, len)) => (len as usize).saturating_add(128),
                            None => 0,
                        },
                        None => 0,
                    }
                } else {
                    unsharded_est
                };
                add_wave_bytes = add_wave_bytes.saturating_add(enc_bytes);
                job_downloads.push(key);
            }

            let next_wave_bytes = wave_bytes.saturating_add(add_wave_bytes);
            let next_kept_decoded = kept_decoded_bytes.saturating_add(add_kept_decoded);
            let next_new_decoded = new_decoded_bytes.saturating_add(add_new_decoded);
            if admitted > 0
                && (next_wave_bytes > wave_cap
                    || (next_kept_decoded > 0
                        && next_kept_decoded.saturating_add(next_new_decoded) > effective_decoded))
            {
                break;
            }
            wave_bytes = next_wave_bytes;
            kept_decoded_bytes = next_kept_decoded;
            new_decoded_bytes = next_new_decoded;
            kept_decoded.extend(job_hits);
            pin_keys.extend(job_pins);
            wave_keys.extend(job_downloads);
            admitted += 1;
        }

        pin_keys.extend(wave_keys);
        if !pin_keys.is_empty() {
            let (dl_held, sent) =
                self.download_chunks(store, pin_keys.into_iter().collect(), cancel)?;
            held.extend(dl_held);
            io_calls += sent;
        }
        Ok((admitted.max(1), held, io_calls))
    }

    fn shard_group_key(
        &self,
        bchunk: usize,
        tile_y: usize,
        tile_x: usize,
    ) -> (usize, usize, usize) {
        let Some(sharding) = &self.sharding else {
            return (bchunk, tile_y, tile_x);
        };
        let (sb, sr, sc) = match sharding.chunks_per_shard[..] {
            [bands, rows, columns] => (bands, rows, columns),
            [rows, columns] => (1, rows, columns),
            _ => (1, 1, 1),
        };
        (bchunk / sb.max(1), tile_y / sr.max(1), tile_x / sc.max(1))
    }

    #[allow(clippy::too_many_arguments)]
    fn run_remote_ordered_waves<T: Send>(
        &self,
        waves: &crate::streaming::TileWaves,
        jobs_per_tile: usize,
        workers: usize,
        cache_limit: usize,
        max_bytes: usize,
        cancel: &AtomicBool,
        sort_remote: bool,
        sort_key: impl Fn(usize) -> (usize, usize, usize),
        job_chunks: impl Fn(usize, &mut Vec<ChunkKey>),
        reduce: impl Fn(usize) -> Result<T> + Sync,
        mut merge: impl FnMut(T) -> Result<()>,
    ) -> Result<usize> {
        let mut prep_io = 0usize;
        for jobs in waves.ranges(jobs_per_tile) {
            check_cancel(cancel)?;
            if !sort_remote {
                let mut pos = jobs.start;
                while pos < jobs.end {
                    let (admitted, _held, sent) = self.prepare_remote_chunk_jobs(
                        jobs.end - pos,
                        cache_limit,
                        max_bytes,
                        cancel,
                        |i, out| job_chunks(pos + i, out),
                    )?;
                    prep_io += sent;
                    let sub = pos..pos + admitted;
                    pos = sub.end;
                    if workers <= 1 {
                        for job in sub {
                            check_cancel(cancel)?;
                            merge(reduce(job)?)?;
                        }
                    } else {
                        for res in parallel::map_indexed(workers, sub.len(), cancel, |i| {
                            reduce(sub.start + i)
                        })? {
                            merge(res)?;
                        }
                    }
                }
                continue;
            }
            let mut order: Vec<usize> = jobs.clone().collect();
            order.sort_by_key(|&job| sort_key(job));
            let mut slots: Vec<Option<T>> = (0..jobs.len()).map(|_| None).collect();
            let mut pos = 0usize;
            while pos < order.len() {
                let (admitted, _held, sent) = self.prepare_remote_chunk_jobs(
                    order.len() - pos,
                    cache_limit,
                    max_bytes,
                    cancel,
                    |i, out| job_chunks(order[pos + i], out),
                )?;
                prep_io += sent;
                let sub = &order[pos..pos + admitted];
                pos += admitted;
                if workers <= 1 {
                    for &job in sub {
                        check_cancel(cancel)?;
                        slots[job - jobs.start] = Some(reduce(job)?);
                    }
                } else {
                    for (job, res) in parallel::map_indexed(workers, sub.len(), cancel, |i| {
                        let job = sub[i];
                        Ok((job, reduce(job)?))
                    })? {
                        slots[job - jobs.start] = Some(res);
                    }
                }
            }
            for item in slots {
                merge(item.expect("every wave job completed"))?;
            }
        }
        Ok(prep_io)
    }

    /// What to ask the server for to get some chunks.
    fn orders(
        &self,
        store: &RemoteZarrStore,
        chunks: Vec<ChunkKey>,
        indexes: &HashMap<ChunkKey, Arc<Option<ShardIndex>>>,
    ) -> Result<Vec<Order<ChunkKey, Question>>> {
        let Some(sharding) = &self.sharding else {
            let file = |chunk| Order {
                request: Question::File(self.chunk_file_key(chunk)),
                parts: vec![(chunk, 0..usize::MAX)],
            };
            return Ok(chunks.into_iter().map(file).collect());
        };
        let mut nothing = Vec::new();
        let mut shards: BTreeMap<ChunkKey, Vec<(Bytes, ChunkKey)>> = BTreeMap::new();
        for chunk in chunks {
            let (shard, place) = self.shard_of(sharding, chunk);
            let index = indexes.get(&shard).context("an index got lost")?;
            match index.as_ref().as_ref().map(|index| index.place(place)) {
                Some(place) => match place? {
                    Some(bytes) => shards.entry(shard).or_default().push((bytes, chunk)),
                    None => nothing.push((chunk, 0..0)),
                },
                None => nothing.push((chunk, 0..0)),
            }
        }
        let mut orders = Vec::new();
        if !nothing.is_empty() {
            orders.push(Order {
                request: Question::Nothing,
                parts: nothing,
            });
        }
        for (shard, parts) in shards {
            let index = indexes[&shard].as_ref().as_ref();
            let version = index.and_then(|index| index.version.as_ref());
            let version = version.context("a shard has no version")?;
            let file = self.shard_file(shard);
            let most = store.server.limits.max_range_bytes;
            let joined = join(parts, store.gap, most).into_iter();
            orders.extend(joined.map(|order| Order {
                request: Question::Part(file.clone(), version.clone(), order.request),
                parts: order.parts,
            }));
        }
        Ok(orders)
    }

    /// Like [`decode_chunk`](Self::decode_chunk), if the shards are compressed as a whole (rare).
    fn decode_chunk_of_packed_shard(
        &self,
        key: ChunkKey,
        cancel: &AtomicBool,
    ) -> Result<(Option<Arc<Vec<u8>>>, usize)> {
        let sharding = self.sharding.as_ref().context("the array has no shards")?;
        let (shard, place) = self.shard_of(sharding, key);
        let file = self.shard_file(shard);
        let encoded = self
            .backend
            .get_key(&file, MAX_DECODED_CHUNK_BYTES, cancel)?;
        let Some(mut shard_bytes) = encoded else {
            return Ok((None, 0));
        };
        for &bc in sharding.outer_bytes_codecs.iter().rev() {
            shard_bytes = match bc {
                BytesCodec::Crc32c => verify_and_strip_crc32c(&shard_bytes)?.to_vec(),
                BytesCodec::Zstd => decompress_bounded_reader(
                    ruzstd::decoding::StreamingDecoder::new(shard_bytes.as_slice())
                        .map_err(|e| anyhow!("shard outer zstd invalid: {e}"))?,
                    shard_bytes.len() * 2,
                )?,
                BytesCodec::Gzip => decompress_bounded_reader(
                    GzDecoder::new(shard_bytes.as_slice()),
                    shard_bytes.len() * 2,
                )?,
                BytesCodec::Zlib => decompress_bounded_reader(
                    ZlibDecoder::new(shard_bytes.as_slice()),
                    shard_bytes.len() * 2,
                )?,
                BytesCodec::Blosc => {
                    let bytes = blosc::size(&shard_bytes)?;
                    ensure!(
                        bytes <= MAX_DECODED_CHUNK_BYTES,
                        "a shard exceeds the limit of 1 GiB"
                    );
                    let mut out = vec![0u8; bytes];
                    blosc::decompress(&shard_bytes, &mut out)?;
                    out
                }
            };
        }
        let index_bytes = sharding.index_encoded_bytes;
        ensure!(
            shard_bytes.len() >= index_bytes,
            "Zarr v3 shard shorter than index table"
        );
        let encoded = if sharding.index_at_start {
            &shard_bytes[..index_bytes]
        } else {
            &shard_bytes[shard_bytes.len() - index_bytes..]
        };
        let index = ShardIndex {
            version: None,
            chunks: parse_shard_index_table(sharding, encoded)?,
        };
        let Some((offset, bytes)) = index.place(place)? else {
            return Ok((None, 1));
        };
        let encoded = shard_bytes
            .get(offset as usize..(offset + bytes) as usize)
            .context("shard inner chunk range exceeds shard size")?;
        Ok((self.decode_stored(encoded)?, 1))
    }
}

fn parse_shard_index_table(sharding: &ShardingPlan, encoded_idx: &[u8]) -> Result<Vec<(u64, u64)>> {
    let mut index_shape = sharding.chunks_per_shard.clone();
    index_shape.push(2);
    // Use Float64 (8-byte width) so `decode_leaf_chunk` performs endianness + transpose normalization
    // on raw 64-bit words identically to uint64!
    let raw_le = decode_leaf_chunk(
        encoded_idx,
        &index_shape,
        RawScalarType::Float64,
        &sharding.index_pipeline,
    )?;
    let n_pairs = raw_le.len() / 16;
    let mut out = Vec::with_capacity(n_pairs);
    for pair in raw_le.chunks_exact(16) {
        let off = u64::from_le_bytes(pair[0..8].try_into().unwrap());
        let len = u64::from_le_bytes(pair[8..16].try_into().unwrap());
        out.push((off, len));
    }
    Ok(out)
}

/// The content of a file that may have the metadata of an array, and its version if it is remote.
type Candidate = (Vec<u8>, Option<Result<Version>>);

enum MetadataProbe {
    Found(Candidate),
    Missing,
    Hidden(anyhow::Error),
}

fn read_metadata_candidate(
    backend: &ZarrBackend,
    rel_key: &str,
    cancel: &AtomicBool,
) -> Result<MetadataProbe> {
    match backend {
        ZarrBackend::Local(s) => Ok(match s.get_key(rel_key, MAX_METADATA_JSON_BYTES, cancel)? {
            Some(b) => MetadataProbe::Found((b, None)),
            None => MetadataProbe::Missing,
        }),
        ZarrBackend::Remote(r) => r.ask(rel_key, &[cancel], |url, task| {
            Ok(match r.server.whole(url, MAX_METADATA_JSON_BYTES, task)? {
                Whole::File(bytes, version) => MetadataProbe::Found((bytes, Some(version))),
                Whole::Missing => MetadataProbe::Missing,
                Whole::Hidden(why) => MetadataProbe::Hidden(why),
            })
        }),
    }
}

/// Look for the metadata of an array in some files. On a server, all of them are asked for at the
/// same time.
fn read_metadata_candidates<const N: usize>(
    backend: &ZarrBackend,
    names: [&str; N],
    cancel: &AtomicBool,
) -> Result<([Option<Candidate>; N], Option<anyhow::Error>)> {
    let ZarrBackend::Remote(store) = backend else {
        let mut found = [const { None }; N];
        for (found, name) in found.iter_mut().zip(names) {
            if let MetadataProbe::Found(candidate) = read_metadata_candidate(backend, name, cancel)?
            {
                *found = Some(candidate);
                break;
            }
        }
        return Ok((found, None));
    };
    let all = at_once(&store.permits, N, cancel, |i, _| {
        read_metadata_candidate(backend, names[i], cancel).map(Mutex::new)
    })?;
    let mut all = all.into_iter();
    let mut hidden: Option<anyhow::Error> = None;
    let found = names.map(|_| {
        match all
            .next()
            .and_then(|found| found.into_inner().ok())
            .unwrap_or(MetadataProbe::Missing)
        {
            MetadataProbe::Found(candidate) => Some(candidate),
            MetadataProbe::Missing => None,
            MetadataProbe::Hidden(why) => {
                if hidden.is_none() {
                    hidden = Some(why);
                }
                None
            }
        }
    });
    Ok((found, hidden))
}

#[allow(clippy::type_complexity)]
fn discover_and_parse_zarr_metadata(
    backend: &ZarrBackend,
    variable: Option<&str>,
    out_pinned_bytes: &mut Vec<u8>,
    cancel: &AtomicBool,
) -> Result<(
    ParsedZarrArray,
    Option<Map<String, Value>>,
    Option<Map<String, Value>>,
    String,
    Option<Result<Version>>,
)> {
    let ([consolidated, v3], hidden_first) =
        read_metadata_candidates(backend, [".zmetadata", "zarr.json"], cancel)?;

    // 1. Try Zarr v2 consolidated `.zmetadata` first (1 HTTP GET for entire hierarchy!).
    if let Some((bytes, version)) = consolidated {
        let doc: Value =
            serde_json::from_slice(&bytes).context("invalid JSON in Zarr .zmetadata")?;
        let meta_map = doc
            .get("metadata")
            .and_then(Value::as_object)
            .context(".zmetadata missing 'metadata' object")?
            .clone();
        let root_attrs = meta_map
            .get(".zattrs")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();

        let (prefix, zarray_val) = if let Some(root_arr) = meta_map.get(".zarray") {
            ensure!(
                variable.is_none(),
                "Zarr store root is already an array; variable selector '{}' is invalid",
                variable.unwrap_or("")
            );
            (String::new(), root_arr.clone())
        } else if let Some(var) = variable {
            let trimmed = var.trim_matches('/').to_owned();
            let arr = meta_map
                .get(&format!("{trimmed}/.zarray"))
                .with_context(|| format!("Zarr variable '{trimmed}' not found in .zmetadata"))?
                .clone();
            (trimmed, arr)
        } else {
            // Auto-discover the single unambiguous 2D/3D data variable in `.zmetadata`.
            let mut candidates = Vec::new();
            for (k, v) in &meta_map {
                if let Some(var_name) = k.strip_suffix("/.zarray") {
                    if is_aux_coord_name(var_name) {
                        continue;
                    }
                    if let Some(sh) = v.get("shape").and_then(Value::as_array) {
                        if sh.len() == 2 || sh.len() == 3 {
                            candidates.push((var_name.to_owned(), v.clone()));
                        }
                    }
                }
            }
            ensure!(
                candidates.len() == 1,
                "Zarr group contains {} 2D/3D candidate data arrays; specify `variable` explicitly",
                candidates.len()
            );
            candidates.into_iter().next().unwrap()
        };

        let array_attrs = if prefix.is_empty() {
            root_attrs.clone()
        } else {
            meta_map
                .get(&format!("{prefix}/.zattrs"))
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let parsed = parse_zarr_v2_array(prefix, &zarray_val, array_attrs, root_attrs)?;
        *out_pinned_bytes = bytes;
        return Ok((
            parsed,
            Some(meta_map),
            None,
            ".zmetadata".to_owned(),
            version,
        ));
    }

    // 2. Try Zarr v3 `zarr.json` at root.
    if let Some((bytes, version)) = v3 {
        let doc: Value =
            serde_json::from_slice(&bytes).context("invalid JSON in Zarr v3 zarr.json")?;
        let obj = doc.as_object().context("zarr.json must be JSON object")?;
        ensure!(
            obj.get("zarr_format").and_then(Value::as_u64) == Some(3),
            "unsupported zarr_format in zarr.json"
        );
        let node_type = obj.get("node_type").and_then(Value::as_str).unwrap_or("");
        if node_type == "array" {
            ensure!(
                variable.is_none(),
                "Zarr v3 root is already an array; variable selector '{}' is invalid",
                variable.unwrap_or("")
            );
            let root_attrs = obj
                .get("attributes")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let parsed = parse_zarr_v3_array(String::new(), &doc, root_attrs)?;
            *out_pinned_bytes = bytes;
            return Ok((parsed, None, None, "zarr.json".to_owned(), version));
        }
        ensure!(
            node_type == "group",
            "unsupported Zarr v3 node_type '{node_type}'"
        );
        let root_attrs = obj
            .get("attributes")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let cons_v3 = obj
            .get("consolidated_metadata")
            .and_then(Value::as_object)
            .and_then(|cm| cm.get("metadata"))
            .and_then(Value::as_object)
            .cloned();

        let (prefix, arr_doc) = if let Some(var) = variable {
            let trimmed = var.trim_matches('/').to_owned();
            if let Some(cm) = &cons_v3 {
                if let Some(entry) = cm.get(&trimmed) {
                    (trimmed, entry.clone())
                } else {
                    let sub_bytes = backend
                        .get_key(
                            &format!("{trimmed}/zarr.json"),
                            MAX_METADATA_JSON_BYTES,
                            cancel,
                        )?
                        .with_context(|| format!("Zarr v3 variable '{trimmed}' not found"))?;
                    (trimmed, serde_json::from_slice(&sub_bytes)?)
                }
            } else {
                let sub_bytes = backend
                    .get_key(
                        &format!("{trimmed}/zarr.json"),
                        MAX_METADATA_JSON_BYTES,
                        cancel,
                    )?
                    .with_context(|| format!("Zarr v3 variable '{trimmed}' not found"))?;
                (trimmed, serde_json::from_slice(&sub_bytes)?)
            }
        } else if let Some(cm) = &cons_v3 {
            let mut candidates = Vec::new();
            for (k, v) in cm {
                if is_aux_coord_name(k) || k.contains('/') {
                    continue;
                }
                if v.get("node_type").and_then(Value::as_str) == Some("array") {
                    if let Some(sh) = v.get("shape").and_then(Value::as_array) {
                        if sh.len() == 2 || sh.len() == 3 {
                            candidates.push((k.clone(), v.clone()));
                        }
                    }
                }
            }
            ensure!(
                candidates.len() == 1,
                "Zarr v3 group contains {} 2D/3D candidate arrays; specify `variable` explicitly",
                candidates.len()
            );
            candidates.into_iter().next().unwrap()
        } else if let ZarrBackend::Local(store) = backend {
            discover_single_local_subarray(&store.root_dir, 3, cancel)?
        } else {
            bail!(
                "remote Zarr v3 group lacks consolidated_metadata; specify `variable` explicitly"
            );
        };

        let parsed = parse_zarr_v3_array(prefix, &arr_doc, root_attrs)?;
        *out_pinned_bytes = bytes;
        return Ok((parsed, None, cons_v3, "zarr.json".to_owned(), version));
    }

    let ([array, group], hidden_second) =
        read_metadata_candidates(backend, [".zarray", ".zgroup"], cancel)?;

    // 3. Try Zarr v2 `.zarray` directly at root.
    if let Some((bytes, version)) = array {
        ensure!(
            variable.is_none(),
            "Zarr v2 root is already an array; variable selector '{}' is invalid",
            variable.unwrap_or("")
        );
        let zarray_val: Value =
            serde_json::from_slice(&bytes).context("invalid JSON in Zarr v2 .zarray")?;
        let attrs = backend
            .get_key(".zattrs", MAX_METADATA_JSON_BYTES, cancel)?
            .map(|b| serde_json::from_slice::<Value>(&b))
            .transpose()
            .context("invalid JSON in .zattrs")?
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        let parsed = parse_zarr_v2_array(String::new(), &zarray_val, attrs.clone(), attrs)?;
        *out_pinned_bytes = bytes;
        return Ok((parsed, None, None, ".zarray".to_owned(), version));
    }

    // 4. Try Zarr v2 `.zgroup` at root + `variable` (or local auto-discovery).
    if let Some((bytes, version)) = group {
        let root_attrs = backend
            .get_key(".zattrs", MAX_METADATA_JSON_BYTES, cancel)?
            .map(|b| serde_json::from_slice::<Value>(&b))
            .transpose()
            .context("invalid JSON in root .zattrs")?
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();

        let (prefix, zarray_val) = if let Some(var) = variable {
            let trimmed = var.trim_matches('/').to_owned();
            let abytes = backend
                .get_key(
                    &format!("{trimmed}/.zarray"),
                    MAX_METADATA_JSON_BYTES,
                    cancel,
                )?
                .with_context(|| format!("Zarr v2 variable '{trimmed}' not found"))?;
            (trimmed, serde_json::from_slice(&abytes)?)
        } else if let ZarrBackend::Local(store) = backend {
            discover_single_local_subarray(&store.root_dir, 2, cancel)?
        } else {
            bail!(
                "remote Zarr v2 group lacks consolidated .zmetadata; specify `variable` explicitly"
            );
        };

        let array_attrs = backend
            .get_key(
                &format!("{prefix}/.zattrs"),
                MAX_METADATA_JSON_BYTES,
                cancel,
            )?
            .map(|b| serde_json::from_slice::<Value>(&b))
            .transpose()
            .context("invalid JSON in variable .zattrs")?
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        let parsed = parse_zarr_v2_array(prefix, &zarray_val, array_attrs, root_attrs)?;
        *out_pinned_bytes = bytes;
        return Ok((parsed, None, None, ".zgroup".to_owned(), version));
    }

    if let Some(why) = hidden_first.or(hidden_second) {
        return Err(why);
    }

    bail!(
        "source is not a recognized Zarr v2 (.zmetadata/.zarray/.zgroup) or Zarr v3 (zarr.json) dataset"
    )
}

fn discover_single_local_subarray(
    root_dir: &Path,
    zarr_version: u8,
    cancel: &AtomicBool,
) -> Result<(String, Value)> {
    let marker = if zarr_version == 2 {
        ".zarray"
    } else {
        "zarr.json"
    };
    let mut candidates = Vec::new();
    let mut scanned = 0usize;
    for entry_res in fs::read_dir(root_dir)? {
        check_cancel(cancel)?;
        let entry = entry_res?;
        scanned += 1;
        ensure!(
            scanned <= 256,
            "Zarr group contains too many entries for auto-discovery; specify `variable`"
        );
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || is_aux_coord_name(&name) {
            continue;
        }
        let meta_path = entry.path().join(marker);
        if !meta_path.is_file() {
            continue;
        }
        let bytes = fs::read(&meta_path)?;
        let val: Value = serde_json::from_slice(&bytes)?;
        if zarr_version == 3 && val.get("node_type").and_then(Value::as_str) != Some("array") {
            continue;
        }
        if let Some(sh) = val.get("shape").and_then(Value::as_array) {
            if sh.len() == 2 || sh.len() == 3 {
                candidates.push((name, val));
            }
        }
    }
    ensure!(
        candidates.len() == 1,
        "local Zarr group contains {} 2D/3D candidate arrays; specify `variable` explicitly",
        candidates.len()
    );
    Ok(candidates.into_iter().next().unwrap())
}

/// Do two things that read a few files. If these are on a server, do both at the same time.
fn both<T: Send + Sync>(
    backend: &ZarrBackend,
    cancel: &AtomicBool,
    first: impl Fn() -> Result<T> + Sync,
    second: impl Fn() -> Result<T> + Sync,
) -> Result<(T, T)> {
    let ZarrBackend::Remote(store) = backend else {
        return Ok((first()?, second()?));
    };
    let work = |i: usize, _: &AtomicBool| if i == 0 { first() } else { second() };
    let results = at_once(&store.permits, 2, cancel, work)?;
    let mut results = results.into_iter();
    results
        .next()
        .zip(results.next())
        .context("two things have two results")
}

fn load_auxiliary_node_attrs(
    backend: &ZarrBackend,
    zarr_format: u8,
    node_name: &str,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    cancel: &AtomicBool,
) -> Result<Option<Map<String, Value>>> {
    if validate_rel_key(node_name).is_err() {
        return Ok(None);
    }
    if zarr_format == 2 {
        if let Some(cm) = cons_v2 {
            return Ok(cm
                .get(&format!("{node_name}/.zattrs"))
                .and_then(Value::as_object)
                .cloned());
        }
        if let Some(bytes) = backend.get_key(
            &format!("{node_name}/.zattrs"),
            MAX_METADATA_JSON_BYTES,
            cancel,
        )? {
            let val: Value = serde_json::from_slice(&bytes)?;
            return Ok(val.as_object().cloned());
        }
    } else {
        if let Some(cm) = cons_v3 {
            return Ok(cm
                .get(node_name)
                .and_then(|v| v.get("attributes"))
                .and_then(Value::as_object)
                .cloned());
        }
        if let Some(bytes) = backend.get_key(
            &format!("{node_name}/zarr.json"),
            MAX_METADATA_JSON_BYTES,
            cancel,
        )? {
            let val: Value = serde_json::from_slice(&bytes)?;
            return Ok(val.get("attributes").and_then(Value::as_object).cloned());
        }
    }
    Ok(None)
}

/// The transform of a raster, its CRS, and which variables were used for them. `explicit` is the
/// CRS that the caller has named.
fn resolve_georeferencing(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    explicit: Option<&str>,
    cancel: &AtomicBool,
) -> Result<([f64; 6], String, Value)> {
    let is_nested = !parsed.array_prefix.is_empty();
    // The variable that describes the CRS has a name in the attributes, or the usual one.
    let named = parsed
        .array_attrs
        .get("grid_mapping")
        .and_then(Value::as_str);
    let named = named.map(|name| name.split(':').next().unwrap_or(name).trim());
    let named = named.filter(|name| !name.is_empty());
    let mut variables: Vec<_> = named.into_iter().collect();
    if is_nested && named != Some("spatial_ref") {
        variables.push("spatial_ref");
    }

    let mut holders = vec![parsed.array_attrs.clone()];
    let mut transform = extract_transform_from_attrs(&parsed.array_attrs)?;
    for name in variables {
        if transform.is_some() && known_text(&holders).is_some() {
            break;
        }
        for candidate in parsed.variable_names(name) {
            let attrs = load_auxiliary_node_attrs(
                backend,
                parsed.zarr_format,
                &candidate,
                cons_v2,
                cons_v3,
                cancel,
            )?;
            if let Some(attrs) = attrs {
                if transform.is_none() {
                    transform = extract_transform_from_attrs(&attrs)?;
                }
                holders.push(attrs);
                break;
            }
        }
    }
    if is_nested {
        transform = match transform {
            None => extract_transform_from_attrs(&parsed.root_attrs)?,
            known => known,
        };
        holders.push(parsed.root_attrs.clone());
    }

    /// Where the pixels are.
    enum Places {
        Stored([f64; 6], [Option<Axis>; 2]),
        /// The coordinates of all columns and rows.
        Centers([UniformAxis; 2]),
    }
    let places = match transform {
        Some(transform) => Some(Places::Stored(
            transform,
            stored_axes(backend, parsed, cons_v2, cons_v3, cancel)?,
        )),
        None if is_nested => {
            read_centers(backend, parsed, cons_v2, cons_v3, cancel)?.map(Places::Centers)
        }
        None => None,
    };
    let places = places.context(
        "Zarr dataset lacks affine geotransform metadata (GeoTransform, proj:transform, or uniform 1D x/y coordinate arrays)",
    )?;
    let meanings = match &places {
        Places::Stored(_, axes) => axes
            .each_ref()
            .map(|axis| axis.as_ref().map(|axis| axis.meaning).unwrap_or_default()),
        Places::Centers(axes) => axes.each_ref().map(|axis| axis.meaning),
    };

    let crs = merge_resolved_crs(crs_of(&holders, meanings)?, explicit)?;
    let mut factors = [1.; 2];
    for (factor, meaning) in factors.iter_mut().zip(meanings) {
        *factor = crate::crs::factor(&crs, meaning.unit)?;
    }
    let (transform, receipt) = match places {
        Places::Stored(transform, axes) => {
            let (transform, names) = check_transform(backend, transform, &axes, factors, cancel)?;
            let receipt = (!names.is_empty()).then(|| json!({"transform_confirmed_by": names}));
            (transform, receipt.unwrap_or_default())
        }
        Places::Centers([x, y]) => {
            let transform = scaled([x.origin, x.step, 0., y.origin, 0., y.step], factors);
            let receipt = json!({
                "x_coordinate": x.name,
                "y_coordinate": y.name,
                "uniform_centers_verified": true,
            });
            (transform, receipt)
        }
    };
    Ok((transform, crs, receipt))
}

/// The first definition or name of a CRS in some attributes that is understood.
fn known_text(holders: &[Map<String, Value>]) -> Option<String> {
    let mut texts = holders.iter().flat_map(crs_texts);
    texts.find(|text| Crs::read(text).is_ok())
}

/// The CRS that the attributes of a store describe. `meanings` belong to its coordinates.
fn crs_of(holders: &[Map<String, Value>], meanings: [Meaning; 2]) -> Result<Option<String>> {
    if let Some(text) = known_text(holders) {
        return Ok(Some(normalize_crs_label(&text)));
    }
    let mut mappings = holders
        .iter()
        .filter_map(|attrs| crate::crs::from_grid_mapping(attrs, meanings[0].unit));
    match (mappings.next(), holders.iter().flat_map(crs_texts).next()) {
        (Some(Ok(mapping)), _) => Ok(Some(mapping)),
        // Somebody else may know it.
        (_, Some(text)) => Ok(Some(text)),
        (Some(Err(fault)), None) => Err(fault),
        // As everybody takes them.
        (None, None) if meanings.iter().all(|meaning| meaning.is_global) => {
            Ok(Some("EPSG:4326".to_owned()))
        }
        (None, None) => Ok(None),
    }
}

struct UniformAxis {
    name: String,
    meaning: Meaning,
    origin: f64,
    step: f64,
}

/// Grid derived from all columns and rows, with the names of their variables.
fn read_centers(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    cancel: &AtomicBool,
) -> Result<Option<[UniformAxis; 2]>> {
    let own = parsed.spatial_dims.each_ref().map(Option::as_deref);
    let names = |own: Option<&str>, usual: [&str; 4]| {
        let others = usual.into_iter().filter(|name| Some(*name) != own);
        let names = own.into_iter().chain(others).map(str::to_owned);
        names.collect::<Vec<_>>()
    };
    let y_names = names(own[0], ["y", "lat", "latitude", "Y"]);
    let x_names = names(own[1], ["x", "lon", "longitude", "X"]);
    let find = |names: &[String], cells: usize, axis: &str| {
        let format = parsed.zarr_format;
        for dim in names {
            let Some((name, doc, attrs)) =
                coordinate_metadata(backend, parsed, cons_v2, cons_v3, dim, cancel)?
            else {
                continue;
            };
            if let Some(array) = CoordinateArray::parse(format, &name, &doc, &attrs, cells)? {
                let meaning = Meaning::read(&name, &attrs, axis)?;
                let (origin, step) = array.uniform_centers(backend, axis, cancel)?;
                return Ok(Some(UniformAxis {
                    name,
                    meaning,
                    origin,
                    step,
                }));
            }
        }
        Ok(None)
    };
    let (xs, ys) = both(
        backend,
        cancel,
        || find(&x_names, parsed.width, "X"),
        || find(&y_names, parsed.height, "Y"),
    )?;
    Ok(xs.zip(ys).map(|(xs, ys)| [xs, ys]))
}

// ============================================================================
// `WindowSource` Implementation for `ZarrSource`
// ============================================================================

impl WindowSource for ZarrSource {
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

    fn scan_chunks(&self) -> Chunks {
        Chunks {
            bands: self.chunk_b,
            bytes: self.decoded_chunk_bytes(),
        }
    }

    fn verify_immutable(&self) -> Result<()> {
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.verify_immutable(),
        }
    }

    fn verify_window(
        &self,
        [x, y, width, height]: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        if matches!(self.backend, ZarrBackend::Remote(_)) || width == 0 || height == 0 {
            return Ok(());
        }
        // Leaf chunks per file along each axis.
        let (file_b, file_y, file_x) = match &self.sharding {
            None => (1, 1, 1),
            Some(sharding) => match sharding.chunks_per_shard[..] {
                [b, y, x] => (b, y, x),
                [y, x] => (1, y, x),
                _ => bail!("unsupported Zarr shard rank"),
            },
        };
        let (file_h, file_w) = (file_y * self.tile_h, file_x * self.tile_w);
        let file_bands: BTreeSet<usize> = bands
            .iter()
            .map(|&band| self.mapping[band] / (file_b * self.chunk_b))
            .collect();
        for b in file_bands {
            for row in y / file_h..=(y + height - 1) / file_h {
                check_cancel(cancel)?;
                for column in x / file_w..=(x + width - 1) / file_w {
                    self.ensure_chunk_unchanged((b * file_b, row * file_y, column * file_x))?;
                }
            }
        }
        Ok(())
    }

    fn verify_before_query(&self) -> Result<()> {
        if let ZarrBackend::Remote(r) = &self.backend {
            r.begin_query()?;
            if r.fused_open && r.fresh_remote_open.swap(false, Ordering::AcqRel) {
                return Ok(());
            }
        }
        self.verify_immutable()
    }

    fn begin_query_budget(&self) -> Result<()> {
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.begin_query_budget(),
        }
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.begin_verified_query(renew),
        }
    }

    fn end_verified_query(&self) -> Result<()> {
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.end_verified_query(),
        }
    }

    fn registered_http_identity(&self) -> Option<RemoteIdentity> {
        match &self.backend {
            ZarrBackend::Remote(r) => r.registered_identity(),
            ZarrBackend::Local(_) => None,
        }
    }

    fn identity_descriptor(&self) -> Option<Value> {
        self.descriptor.clone()
    }

    fn access_layout(&self) -> Value {
        let mut layout = self.interpretation.clone();
        layout["reader"] = json!("skarve_native_zarr");
        layout["zarr_format"] = json!(self.zarr_format);
        layout["chunk_size"] = json!([self.tile_w, self.tile_h]);
        layout["band_chunk_size"] = json!(self.chunk_b);
        layout["sharded"] = json!(self.sharding.is_some());
        if let Some(sh) = &self.sharding {
            layout["shard_shape"] = json!(sh.outer_shard_shape);
            layout["inner_chunk_shape"] = json!(sh.inner_chunk_shape);
        }
        layout
    }

    fn diagnostics(&self) -> Value {
        let is_remote = matches!(self.backend, ZarrBackend::Remote(_));
        let remote = match &self.backend {
            ZarrBackend::Remote(r) => Some(r.state.lock().unwrap().metrics.clone()),
            ZarrBackend::Local(_) => None,
        };
        json!({
            "kind": if is_remote { "http_zarr" } else { "local_zarr" },
            "reader": "skarve_native_zarr",
            "zarr_format": self.zarr_format,
            "sharded": self.sharding.is_some(),
            "content_verification_bytes": self.verified_bytes,
            "content_verification_ms": self.verification_ms,
            "remote": remote,
            "adapter_retained_capacity_bytes": self.retained_memory_bound(),
            "physical_bytes_known": is_remote,
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        let downloads = match &self.backend {
            ZarrBackend::Remote(r) => r.cache_capacity,
            ZarrBackend::Local(_) => 0,
        };
        if let Some([indexes, chunks]) = self.kept_with_others {
            let known = 2 * described_bytes(&self.metadata, &self.raw_metadata);
            return size_of::<Self>() + known + indexes + downloads + chunks + (8 << 10);
        }
        NATIVE_SOURCE_RETAINED_BYTES.saturating_add(downloads.saturating_sub(8 << 20))
    }

    fn read_buffer_bound(&self, width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        ensure!(
            !indices.is_empty()
                && indices.len() <= 64
                && indices.iter().all(|&i| i < self.metadata.bands.len()),
            "band index out of range"
        );
        let cells = width.checked_mul(height).context("window size overflow")?;
        let out = cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(9))
            .context("window buffer overflow")?;
        out.checked_add(self.decoded_chunk_bytes())
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .and_then(|n| n.checked_add(self.remote_transport_bound()))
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
                && indices.iter().all(|&i| i < self.metadata.bands.len()),
            "band index out of range"
        );
        let cells = width.checked_mul(height).context("window size overflow")?;
        let bw = self.scalar_type.byte_width() + 1;
        let out = cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(bw))
            .context("raw window buffer overflow")?;
        out.checked_add(self.decoded_chunk_bytes())
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .and_then(|n| n.checked_add(self.remote_transport_bound()))
            .context("raw window buffer bound overflow")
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
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width).is_some_and(|end| end <= self.width)
                && y.checked_add(height).is_some_and(|end| end <= self.height),
            "window lies outside Zarr raster"
        );
        ensure!(
            self.raw_read_buffer_bound(width, height, indices)? <= max_bytes,
            "Zarr raw window exceeds memory budget"
        );

        let started = Instant::now();
        let cells = width * height;
        let bw = self.scalar_type.byte_width();
        let plane_bytes = self.tile_h * self.tile_w * bw;
        let mut out_bands: Vec<RawBandWindow> = indices
            .iter()
            .map(|_| RawBandWindow {
                samples_le: vec![0u8; cells * bw],
                mask: vec![255u8; cells],
            })
            .collect();

        let tx0 = x / self.tile_w;
        let tx1 = (x + width - 1) / self.tile_w;
        let ty0 = y / self.tile_h;
        let ty1 = (y + height - 1) / self.tile_h;

        let cache_limit = MAX_DECODED_CACHE_BYTES.min(max_bytes);
        let mut io_calls = 0usize;
        let mut reused = 0usize;

        let mut items = Vec::with_capacity(indices.len() * (ty1 - ty0 + 1) * (tx1 - tx0 + 1));
        for (out_i, &bi) in indices.iter().enumerate() {
            let phys_band = self.mapping[bi];
            let band_chunk_idx = if self.is_3d {
                phys_band / self.chunk_b
            } else {
                0
            };
            let band_in_chunk = if self.is_3d {
                phys_band % self.chunk_b
            } else {
                0
            };
            for ty in ty0..=ty1 {
                for tx in tx0..=tx1 {
                    items.push((out_i, band_chunk_idx, band_in_chunk * plane_bytes, ty, tx));
                }
            }
        }
        if self.sharding.is_some() {
            items.sort_by_key(|&(_, bc, _, ty, tx)| self.shard_group_key(bc, ty, tx));
        }

        let mut pos = 0usize;
        while pos < items.len() {
            let (admitted, _held, prep_io) = self.prepare_remote_chunk_jobs(
                items.len() - pos,
                cache_limit,
                max_bytes,
                cancel,
                |i, out| {
                    let (_, bchunk, _, ty, tx) = items[pos + i];
                    out.push((bchunk, ty, tx));
                },
            )?;
            io_calls += prep_io;
            for &(out_i, band_chunk_idx, plane_off, ty, tx) in &items[pos..pos + admitted] {
                check_cancel(cancel)?;
                let (chunk, hit, calls) =
                    self.read_or_cache_leaf_chunk(band_chunk_idx, ty, tx, cache_limit, cancel)?;
                io_calls += calls;
                if hit {
                    reused += 1;
                }
                let dst = &mut out_bands[out_i].samples_le;
                let plane = &chunk[plane_off..plane_off + plane_bytes];
                let tile_x0 = tx * self.tile_w;
                let tile_y0 = ty * self.tile_h;
                let rx0 = x.max(tile_x0);
                let ry0 = y.max(tile_y0);
                let rx1 = (x + width).min(tile_x0 + self.tile_w);
                let ry1 = (y + height).min(tile_y0 + self.tile_h);
                let cols = rx1 - rx0;
                for row in ry0..ry1 {
                    let src_off = ((row - tile_y0) * self.tile_w + (rx0 - tile_x0)) * bw;
                    let dst_off = ((row - y) * width + (rx0 - x)) * bw;
                    dst[dst_off..dst_off + cols * bw]
                        .copy_from_slice(&plane[src_off..src_off + cols * bw]);
                }
            }
            pos += admitted;
        }

        if let Some(nd) = self.nodata {
            for band in &mut out_bands {
                apply_nodata_mask(&mut band.mask, &band.samples_le, self.scalar_type, nd);
            }
        }

        Ok((
            RawWindow {
                width,
                height,
                bands: out_bands,
            },
            ReadMetrics {
                read_decode_ms: started.elapsed().as_secs_f64() * 1000.0,
                normalization_ms: 0.0,
                raster_io_calls: io_calls,
                decoder_cache_flushes: 0,
                decoder_cache_reused_chunks: reused,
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
        let (raw, mut metrics) = self.read_raw_selected_window_cancellable(
            x, y, width, height, indices, max_bytes, cancel,
        )?;
        let norm_started = Instant::now();
        let mut raster = raw.normalize(
            &self.raw_metadata,
            &self.metadata,
            x,
            y,
            indices,
            max_bytes,
            cancel,
        )?;
        // Preserve rotated/sheared window shifts when `allow_rotated` admitted a general affine grid.
        raster.grid = self.metadata.grid.shifted_window(x, y, width, height);
        metrics.normalization_ms = norm_started.elapsed().as_secs_f64() * 1000.0;
        Ok((raster, metrics))
    }

    fn join(&mut self, others: &Together) {
        // Its chunks are kept with those of the others.
        self.shared_chunks = SharedChunks::of(&others.chunks);
        self.chunk_cache_cap = 0;
        let is_local = matches!(self.backend, ZarrBackend::Local(_));
        let most = MAX_SHARD_INDEX_CACHE_BYTES / if is_local { 2 } else { 1 };
        let indexes = most.min(others.downloads_kept).max(64 << 10);
        *self.shard_index_cache.get_mut().unwrap() = ShardIndexLruCache::new(indexes);
        self.kept_with_others = Some([indexes, others.chunks_kept]);
        if let ZarrBackend::Remote(store) = &mut self.backend {
            store.permits = Arc::clone(&others.requests);
            store.chunks.share(&others.requests);
            store.indexes.share(&others.requests);
            store.limit_cache(others.downloads_kept);
        }
    }

    fn requests_at_once(&self) -> usize {
        match &self.backend {
            ZarrBackend::Remote(store) => store.max_concurrency,
            ZarrBackend::Local(_) => 0,
        }
    }

    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        let Some(store) = self.store_for_downloads() else {
            return Ok(Ahead::nothing_for(wanted.len()));
        };
        let size = |part: Wanted<'_>, counted: &mut Counted| self.bytes_to_download(part, counted);
        let (enough_for, _) = enough_for(wanted, max_bytes, size);
        let parts = wanted[..enough_for].iter();
        let all: BTreeSet<ChunkKey> = parts
            .flat_map(|&part| self.chunks_to_download(part))
            .collect();
        let (held, _) = self.download_chunks(store, all.iter().copied().collect(), cancel)?;
        let bytes = |chunk: &ChunkKey| {
            let (answer, place) = store.chunks.find(chunk)?;
            Some(place.end.min(answer.as_ref().as_ref()?.len()) - place.start)
        };
        Ok(Ahead {
            enough_for,
            bytes: all.iter().filter_map(bytes).sum(),
            held,
        })
    }

    fn bytes_to_download(&self, part: Wanted<'_>, counted: &mut Counted) -> usize {
        if self.store_for_downloads().is_none() {
            return 0;
        }
        let chunks = self.chunks_to_download(part).into_iter();
        // Nobody knows yet how small they are.
        let new = chunks.filter(|&chunk| counted.add(self, chunk.into()));
        new.count().saturating_mul(self.decoded_chunk_bytes())
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.tile_w, self.tile_h))
    }

    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.tile_w, self.scan_rows()))
    }

    fn begin_scan(&self) {
        self.shared_chunks.begin_query();
    }

    fn end_scan(&self) {
        self.shared_chunks.end_query();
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
        let rows = 0..self.tile_h;
        self.visit_rows([tile_x, tile_y], rows, bands, max_bytes, cancel, visitor)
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
        let visitor = &mut hiding(nodata, visitor);
        let rows = self.scan_rows();
        let (ty, first) = (tile_y * rows / self.tile_h, tile_y * rows % self.tile_h);
        let rows = first..first + rows;
        self.visit_rows([tile_x, ty], rows, wanted.bands, max_bytes, cancel, visitor)
    }

    fn reduce_native_tiles(
        &self,
        tasks: &[NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &Options,
        max_bytes: usize,
        cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<NativeTileReduction>> {
        check_cancel(cancel)?;
        let waves = crate::streaming::TileWaves::new(tasks, bands.len(), options, max_bytes)?;
        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            return Ok(Some(NativeTileReduction::empty(&recipe, bands.len())));
        }

        let per_chunk_bytes = self.decoded_chunk_bytes();
        let worker_scratch = per_chunk_bytes.saturating_mul(2).max(1);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let mut effective_workers = threads.min(max_workers).max(1);
        let remote_prepared = self
            .store_for_downloads()
            .is_some_and(|store| store.cache_capacity > 0 || self.shared_chunks.is_queried());
        if let ZarrBackend::Remote(r) = &self.backend
            && !remote_prepared
        {
            effective_workers = effective_workers.min(r.max_concurrency).max(1);
        }

        let cache_limit = if cache_budget_bytes > 0 {
            cache_budget_bytes.min(MAX_DECODED_CACHE_BYTES)
        } else {
            MAX_DECODED_CACHE_BYTES
        }
        .min(max_bytes);

        // Maximum parallelism across `(task_idx, band_pos)` when unweighted and band-planar (`chunk_b == 1`).
        if weight_band.is_none() && self.chunk_b == 1 {
            let reduce = |job: usize| {
                let task_idx = job / bands.len();
                let band_pos = job % bands.len();
                let task = &tasks[task_idx];
                let phys_band = self.mapping[bands[band_pos]];
                let bchunk = if self.is_3d { phys_band } else { 0 };

                let t0 = Instant::now();
                let (arc, hit, calls) = self.read_or_cache_leaf_chunk(
                    bchunk,
                    task.tile_y,
                    task.tile_x,
                    cache_limit,
                    cancel,
                )?;
                let read_ms = t0.elapsed().as_secs_f64() * 1000.0;

                let t1 = Instant::now();
                let view = self.make_view(&arc, phys_band);
                let mut acc = Acc::new(&recipe);
                reduce_typed_tile_into(&mut acc, &view, &task.spans, &task.cells, None, cancel)?;
                let agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                Ok((band_pos, acc, read_ms, agg_ms, hit, calls, arc.len()))
            };

            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut cache_hits = 0usize;
            let mut cache_misses = 0usize;
            let mut io_calls = 0usize;
            let mut decoded_bytes = 0u64;
            let mut read_decode_ms = 0.0f64;
            let mut aggregation_ms = 0.0f64;
            let mut max_res = 0usize;
            let sort_remote = remote_prepared && self.sharding.is_some();

            io_calls += self.run_remote_ordered_waves(
                &waves,
                bands.len(),
                effective_workers,
                cache_limit,
                max_bytes,
                cancel,
                sort_remote,
                |job| {
                    let task = &tasks[job / bands.len()];
                    let phys_band = self.mapping[bands[job % bands.len()]];
                    let bchunk = if self.is_3d { phys_band } else { 0 };
                    self.shard_group_key(bchunk, task.tile_y, task.tile_x)
                },
                |job, out| {
                    let task = &tasks[job / bands.len()];
                    let phys_band = self.mapping[bands[job % bands.len()]];
                    let bchunk = if self.is_3d { phys_band } else { 0 };
                    out.push((bchunk, task.tile_y, task.tile_x));
                },
                reduce,
                |(band_pos, acc, rms, ams, hit, calls, dlen)| {
                    accumulators[band_pos].merge_acc(acc)?;
                    if hit {
                        cache_hits += 1;
                    } else {
                        cache_misses += 1;
                        decoded_bytes += dlen as u64;
                    }
                    io_calls += calls;
                    read_decode_ms += rms;
                    aggregation_ms += ams;
                    max_res = max_res.max(dlen);
                    Ok(())
                },
            )?;
            return Ok(Some(NativeTileReduction {
                accumulators,
                tiles_read: cache_misses,
                cache_hits,
                cache_misses,
                decoded_bytes,
                raster_io_calls: io_calls,
                read_decode_ms,
                aggregation_ms,
                max_tile_resident_bytes: max_res,
            }));
        }

        // Multi-band 3D chunks (`chunk_b > 1`) or weighted reductions: parallelize across tile tasks.
        let reduce = |task_idx: usize| {
            let task = &tasks[task_idx];
            let mut band_accs: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut read_ms = 0.0f64;
            let mut agg_ms = 0.0f64;
            let mut hits = 0usize;
            let mut misses = 0usize;
            let mut io_calls = 0usize;
            let mut dec_bytes = 0u64;
            let mut max_res = 0usize;

            let weight_arc_and_band = if let Some(wb) = weight_band {
                let phys_wb = self.mapping[wb];
                let wb_chunk = if self.is_3d {
                    phys_wb / self.chunk_b
                } else {
                    0
                };
                let t0 = Instant::now();
                let (w_arc, hit, calls) = self.read_or_cache_leaf_chunk(
                    wb_chunk,
                    task.tile_y,
                    task.tile_x,
                    cache_limit,
                    cancel,
                )?;
                read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                if hit {
                    hits += 1;
                } else {
                    misses += 1;
                    dec_bytes += w_arc.len() as u64;
                }
                io_calls += calls;
                max_res = max_res.max(w_arc.len());
                Some((w_arc, wb_chunk, phys_wb))
            } else {
                None
            };

            let mut last_chunk: Option<(usize, Arc<Vec<u8>>)> = None;
            for (pos, &bi) in bands.iter().enumerate() {
                let phys_band = self.mapping[bi];
                let bchunk = if self.is_3d {
                    phys_band / self.chunk_b
                } else {
                    0
                };
                let tile_arc = if let Some((ref l_idx, ref l_arc)) = last_chunk
                    && *l_idx == bchunk
                {
                    Arc::clone(l_arc)
                } else if let Some((ref w_arc, wb_chunk, _)) = weight_arc_and_band
                    && wb_chunk == bchunk
                {
                    Arc::clone(w_arc)
                } else {
                    let tb = Instant::now();
                    let (arc, hit, calls) = self.read_or_cache_leaf_chunk(
                        bchunk,
                        task.tile_y,
                        task.tile_x,
                        cache_limit,
                        cancel,
                    )?;
                    read_ms += tb.elapsed().as_secs_f64() * 1000.0;
                    if hit {
                        hits += 1;
                    } else {
                        misses += 1;
                        dec_bytes += arc.len() as u64;
                    }
                    io_calls += calls;
                    max_res = max_res.max(arc.len());
                    last_chunk = Some((bchunk, Arc::clone(&arc)));
                    arc
                };

                let t1 = Instant::now();
                let view = self.make_view(&tile_arc, phys_band);
                let w_view = weight_arc_and_band
                    .as_ref()
                    .map(|(w_arc, _, phys_wb)| self.make_view(w_arc, *phys_wb));
                reduce_typed_tile_into(
                    &mut band_accs[pos],
                    &view,
                    &task.spans,
                    &task.cells,
                    w_view.as_ref(),
                    cancel,
                )?;
                agg_ms += t1.elapsed().as_secs_f64() * 1000.0;
            }

            Ok((
                band_accs, read_ms, agg_ms, hits, misses, io_calls, dec_bytes, max_res,
            ))
        };

        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut cache_hits = 0usize;
        let mut cache_misses = 0usize;
        let mut io_calls = 0usize;
        let mut decoded_bytes = 0u64;
        let mut read_decode_ms = 0.0f64;
        let mut aggregation_ms = 0.0f64;
        let mut max_res = 0usize;
        let sort_remote = remote_prepared && self.sharding.is_some();

        io_calls += self.run_remote_ordered_waves(
            &waves,
            1,
            effective_workers,
            cache_limit,
            max_bytes,
            cancel,
            sort_remote,
            |task_idx| {
                let task = &tasks[task_idx];
                self.shard_group_key(0, task.tile_y, task.tile_x)
            },
            |task_idx, out| {
                let task = &tasks[task_idx];
                if let Some(wb) = weight_band {
                    let bchunk = if self.is_3d {
                        self.mapping[wb] / self.chunk_b
                    } else {
                        0
                    };
                    out.push((bchunk, task.tile_y, task.tile_x));
                }
                for &bi in bands {
                    let bchunk = if self.is_3d {
                        self.mapping[bi] / self.chunk_b
                    } else {
                        0
                    };
                    out.push((bchunk, task.tile_y, task.tile_x));
                }
            },
            reduce,
            |(band_accs, rms, ams, h, m, calls, db, mr)| {
                for (dst, src) in accumulators.iter_mut().zip(band_accs) {
                    dst.merge_acc(src)?;
                }
                read_decode_ms += rms;
                aggregation_ms += ams;
                cache_hits += h;
                cache_misses += m;
                io_calls += calls;
                decoded_bytes += db;
                max_res = max_res.max(mr);
                Ok(())
            },
        )?;

        Ok(Some(NativeTileReduction {
            accumulators,
            tiles_read: cache_misses,
            cache_hits,
            cache_misses,
            decoded_bytes,
            raster_io_calls: io_calls,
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
        if tiles.is_empty() || bands.is_empty() {
            return Ok(Some(NativeBatchReduction::default()));
        }

        // Group batch sub-windows by physical Zarr leaf chunk `(phys_tile_y, phys_tile_x)`
        // in canonical BTreeMap order so each physical chunk is decoded once across all zones.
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

        let per_chunk_bytes = self.decoded_chunk_bytes();
        let worker_scratch = per_chunk_bytes.saturating_mul(2).max(1);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let mut effective_workers = threads.min(max_workers).max(1);
        let remote_prepared = self
            .store_for_downloads()
            .is_some_and(|store| store.cache_capacity > 0 || self.shared_chunks.is_queried());
        if let ZarrBackend::Remote(r) = &self.backend
            && !remote_prepared
        {
            effective_workers = effective_workers.min(r.max_concurrency).max(1);
        }
        let cache_limit = MAX_DECODED_CACHE_BYTES.min(max_bytes);

        let mut total_io_calls = 0usize;
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;

        let prepare_batch = |start: usize| {
            self.prepare_remote_chunk_jobs(
                groups.len() - start,
                cache_limit,
                max_bytes,
                cancel,
                |i, out| {
                    let ((pty, ptx), _) = groups[start + i];
                    for &bi in bands {
                        let bchunk = if self.is_3d {
                            self.mapping[bi] / self.chunk_b
                        } else {
                            0
                        };
                        out.push((bchunk, pty, ptx));
                    }
                },
            )
        };

        if effective_workers <= 1 || groups.len() * bands.len() < 2 {
            let mut pos = 0usize;
            while pos < groups.len() {
                let (admitted, _held, prep_io) = prepare_batch(pos)?;
                total_io_calls += prep_io;
                for &((pty, ptx), ref win_indices) in &groups[pos..pos + admitted] {
                    let mut last_chunk: Option<(usize, Arc<Vec<u8>>)> = None;
                    for (bp, &bi) in bands.iter().enumerate() {
                        check_cancel(cancel)?;
                        let phys_band = self.mapping[bi];
                        let bchunk = if self.is_3d {
                            phys_band / self.chunk_b
                        } else {
                            0
                        };
                        let arc = if let Some((l_idx, ref l_arc)) = last_chunk
                            && l_idx == bchunk
                        {
                            Arc::clone(l_arc)
                        } else {
                            let t0 = Instant::now();
                            let (a, _hit, calls) = self.read_or_cache_leaf_chunk(
                                bchunk,
                                pty,
                                ptx,
                                cache_limit,
                                cancel,
                            )?;
                            total_read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                            total_io_calls += calls;
                            last_chunk = Some((bchunk, Arc::clone(&a)));
                            a
                        };
                        let t1 = Instant::now();
                        let view = self.make_view(&arc, phys_band);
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
                        total_red_ms += t1.elapsed().as_secs_f64() * 1000.0;
                    }
                }
                pos += admitted;
            }
            return Ok(Some(NativeBatchReduction {
                raster_io_calls: total_io_calls,
                read_decode_ms: total_read_ms,
                reduction_ms: total_red_ms,
                raw_band_cell_visits: visits_per_band * (bands.len() as u64),
            }));
        }

        // Parallel multi-core batch execution with canonical group-order merge (`0.00e+00` parity).
        let recipe = Recipe::new(options);
        let mut pos = 0usize;
        while pos < groups.len() {
            let (admitted, _held, prep_io) = prepare_batch(pos)?;
            total_io_calls += prep_io;
            let partial = parallel::map_indexed(effective_workers, admitted, cancel, |wi| {
                let &((pty, ptx), ref win_indices) = &groups[pos + wi];
                let mut zone_accs: BTreeMap<usize, Vec<Acc>> = BTreeMap::new();
                for &win_i in win_indices {
                    for sel in &tiles[win_i].selections {
                        zone_accs.entry(sel.zone).or_insert_with(|| {
                            (0..bands.len()).map(|_| Acc::new(&recipe)).collect()
                        });
                    }
                }

                let mut rms = 0.0f64;
                let mut ams = 0.0f64;
                let mut calls_sum = 0usize;
                let mut last_chunk: Option<(usize, Arc<Vec<u8>>)> = None;

                for (bp, &bi) in bands.iter().enumerate() {
                    check_cancel(cancel)?;
                    let phys_band = self.mapping[bi];
                    let bchunk = if self.is_3d {
                        phys_band / self.chunk_b
                    } else {
                        0
                    };
                    let arc = if let Some((l_idx, ref l_arc)) = last_chunk
                        && l_idx == bchunk
                    {
                        Arc::clone(l_arc)
                    } else {
                        let t0 = Instant::now();
                        let (a, _hit, calls) =
                            self.read_or_cache_leaf_chunk(bchunk, pty, ptx, cache_limit, cancel)?;
                        rms += t0.elapsed().as_secs_f64() * 1000.0;
                        calls_sum += calls;
                        last_chunk = Some((bchunk, Arc::clone(&a)));
                        a
                    };

                    let t1 = Instant::now();
                    let view = self.make_view(&arc, phys_band);
                    for &win_i in win_indices {
                        let w = &tiles[win_i];
                        for sel in &w.selections {
                            let dst_band_accs = zone_accs.get_mut(&sel.zone).unwrap();
                            reduce_typed_tile_into_offset(
                                &mut dst_band_accs[bp],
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
                    ams += t1.elapsed().as_secs_f64() * 1000.0;
                }
                Ok((zone_accs, rms, ams, calls_sum))
            })?;

            for (zone_accs, rms, ams, calls) in partial {
                total_read_ms += rms;
                total_red_ms += ams;
                total_io_calls += calls;
                for (zone, band_partials) in zone_accs {
                    for (bp, part_acc) in band_partials.into_iter().enumerate() {
                        accumulators[zone][band_offset + bp].merge_acc(part_acc)?;
                    }
                }
            }
            pos += admitted;
        }

        Ok(Some(NativeBatchReduction {
            raster_io_calls: total_io_calls,
            read_decode_ms: total_read_ms,
            reduction_ms: total_red_ms,
            raw_band_cell_visits: visits_per_band * (bands.len() as u64),
        }))
    }
}

// ============================================================================
// Self-Contained Unit Tests (Zarr v2 Blosc/Zstd/Sparse + Zarr v3 Gzip/Sharding/HTTP)
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::{Cell, Span};
    use flate2::{Compression, write::GzEncoder};
    use std::{io::Write, net::TcpListener, thread, time::Duration};

    #[test]
    fn decoded_chunks_keep_the_last_used_under_the_byte_limit() {
        let mut cache = ChunkLruCache::default();
        let limit = 3 * (ChunkLruCache::OVERHEAD + 16);
        let key = |n| (0, n, 2);
        let chunk = |value| Arc::new(vec![value; 16]);
        for i in 0..3 {
            cache.insert(key(i), chunk(i as u8), limit);
        }
        // Querying existence during prefetch must not change recency.
        let first = cache.get(key(0)).unwrap();
        assert!(cache.has(key(1)));
        cache.insert(key(3), chunk(3), limit);
        assert!(cache.has(key(0)));
        assert!(!cache.has(key(1)));
        assert!(cache.has(key(2)));
        // A second worker may decode a chunk that was already inserted.
        cache.insert(key(2), chunk(42), limit);
        cache.insert(key(4), chunk(4), limit);
        assert!(!cache.has(key(0)));
        assert_eq!(*first, [0; 16]);
        assert_eq!(*cache.get(key(2)).unwrap(), [42; 16]);
        assert_eq!(cache.resident_bytes, limit);
        // An oversized entry must not evict anything. A smaller limit on
        // the next admitted entry may require evicting several at once.
        cache.insert(key(5), Arc::new(vec![5; limit]), limit);
        assert_eq!(cache.resident_bytes, limit);
        cache.insert(key(6), chunk(6), limit / 3);
        assert_eq!(cache.resident_bytes, limit / 3);
        assert_eq!(cache.entries.len(), 1);
        assert_eq!(cache.by_time.len(), 1);
        assert_eq!(*cache.get(key(6)).unwrap(), [6; 16]);
    }

    /// Minimal valid LZ4 block encoder (RLE match when possible + literal tail) for synthetic fixtures.
    fn encode_lz4_block(raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let n = raw.len();
        if n >= 16 && raw[..n - 5].iter().all(|&b| b == raw[0]) {
            // Emit 1 literal `raw[0]`, match offset=1 for `n - 6` bytes (>= 4), then final 5 literals!
            let mlen = n - 6;
            let m_nib = (mlen - 4).min(15) as u8;
            out.push((1u8 << 4) | m_nib);
            out.push(raw[0]);
            out.extend_from_slice(&1u16.to_le_bytes());
            if mlen - 4 >= 15 {
                let mut rem = (mlen - 4) - 15;
                while rem >= 255 {
                    out.push(255);
                    rem -= 255;
                }
                out.push(rem as u8);
            }
            let tail = &raw[n - 5..];
            out.push((tail.len() as u8) << 4);
            out.extend_from_slice(tail);
            return out;
        }
        let lit_nib = n.min(15) as u8;
        out.push(lit_nib << 4);
        if n >= 15 {
            let mut rem = n - 15;
            while rem >= 255 {
                out.push(255);
                rem -= 255;
            }
            out.push(rem as u8);
        }
        out.extend_from_slice(raw);
        out
    }

    /// A chunk of Blosc with one block: LZ4, with the bytes sorted by their place in the numbers.
    fn encode_blosc_lz4_shuffled(raw: &[u8], typesize: usize) -> Vec<u8> {
        assert!(raw.len() % typesize == 0);
        let nelems = raw.len() / typesize;
        let mut shuffled = vec![0u8; raw.len()];
        for k in 0..nelems {
            for p in 0..typesize {
                shuffled[p * nelems + k] = raw[k * typesize + p];
            }
        }
        let lz4 = encode_lz4_block(&shuffled);
        let body = if lz4.len() < raw.len() { lz4 } else { shuffled };
        // The versions, the flags (LZ4, one stream, sorted bytes) and the size of a number.
        let mut out = vec![2, 1, 1 << 5 | 1 << 4 | 1, typesize as u8];
        for number in [raw.len(), raw.len(), 24 + body.len(), 20, body.len()] {
            out.extend_from_slice(&(number as u32).to_le_bytes());
        }
        out.extend_from_slice(&body);
        out
    }

    /// Encode an RFC 8878 single-segment Zstd frame (Raw_Block) for pure-Rust tests.
    fn encode_zstd_raw_frame(raw: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(12 + raw.len());
        out.extend_from_slice(&[0x28, 0xB5, 0x2F, 0xFD, 0xA0]);
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        let bh = ((raw.len() as u32) << 3) | 1;
        let bh_le = bh.to_le_bytes();
        out.extend_from_slice(&bh_le[..3]);
        out.extend_from_slice(raw);
        out
    }

    fn encode_gzip(raw: &[u8]) -> Vec<u8> {
        let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
        enc.write_all(raw).unwrap();
        enc.finish().unwrap()
    }

    fn make_spec(val: Value) -> SourceSpec {
        serde_json::from_value(val).expect("valid SourceSpec JSON")
    }

    #[test]
    fn zarr_v2_blosc_lz4_shuffle_zstd_sparse_chunks_and_multithread_determinism() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // Group with consolidated `.zmetadata`, 1D `x`/`y` coordinates, `spatial_ref` CRS,
        // and two 2D variables:
        // - `dem`: 8x8 `<f4` chunked 4x4 with Blosc(LZ4+shuffle), `_FillValue: -9999.0`,
        //   chunk `1.1` intentionally omitted (sparse missing chunk -> synthesized -9999.0 -> masked!).
        // - `Pop`: 8x8 `>i2` (big-endian!) Fortran `"F"` order chunked 4x4 with Zstd.
        let xs: Vec<u8> = (0..8)
            .flat_map(|i| (500_005.0_f64 + (i as f64) * 10.0).to_le_bytes())
            .collect();
        let ys: Vec<u8> = (0..8)
            .flat_map(|j| (5_600_075.0_f64 - (j as f64) * 10.0).to_le_bytes())
            .collect();
        fs::create_dir_all(root.join("x")).unwrap();
        fs::create_dir_all(root.join("y")).unwrap();
        fs::create_dir_all(root.join("dem")).unwrap();
        fs::create_dir_all(root.join("pop")).unwrap();
        fs::write(root.join("x/0"), &xs).unwrap();
        fs::write(root.join("y/0"), &ys).unwrap();

        // Write `dem` chunks (0.0, 0.1, 1.0), omitting `1.1` to test sparse fill_value synthesis!
        let mut expected_dem_sum = 0.0_f64;
        let mut expected_dem_count = 0usize;
        for cy in 0..2usize {
            for cx in 0..2usize {
                if cy == 1 && cx == 1 {
                    continue;
                }
                let mut raw = Vec::with_capacity(16 * 4);
                for ly in 0..4usize {
                    for lx in 0..4usize {
                        let gy = cy * 4 + ly;
                        let gx = cx * 4 + lx;
                        let v: f32 = if gy == 0 && gx == 0 {
                            -9999.0
                        } else {
                            (gy * 10 + gx + 1) as f32
                        };
                        if v != -9999.0 {
                            expected_dem_sum += v as f64;
                            expected_dem_count += 1;
                        }
                        raw.extend_from_slice(&v.to_le_bytes());
                    }
                }
                let compressed = encode_blosc_lz4_shuffled(&raw, 4);
                fs::write(root.join(format!("dem/{cy}.{cx}")), compressed).unwrap();
            }
        }

        // Write `pop` chunks in Big-Endian (`>i2`) + Fortran (`"F"`) order compressed with Zstd!
        for cy in 0..2usize {
            for cx in 0..2usize {
                let mut raw_f_be = Vec::with_capacity(16 * 2);
                // Fortran order: column `lx` outer, row `ly` inner!
                for lx in 0..4usize {
                    for ly in 0..4usize {
                        let gy = cy * 4 + ly;
                        let gx = cx * 4 + lx;
                        let val = ((gy * 8 + gx) as i16) * 3;
                        raw_f_be.extend_from_slice(&val.to_be_bytes());
                    }
                }
                fs::write(
                    root.join(format!("pop/{cy}.{cx}")),
                    encode_zstd_raw_frame(&raw_f_be),
                )
                .unwrap();
            }
        }

        let zmeta = json!({
            "zarr_consolidated_format": 1,
            "metadata": {
                ".zgroup": { "zarr_format": 2 },
                ".zattrs": {},
                "spatial_ref/.zarray": {
                    "zarr_format": 2, "shape": [], "chunks": [], "dtype": "|i4",
                    "compressor": null, "fill_value": 0, "order": "C", "filters": null
                },
                "spatial_ref/.zattrs": {
                    "crs_wkt": "PROJCS[\"WGS 84 / UTM zone 31N\",AUTHORITY[\"EPSG\",\"32631\"]]"
                },
                "x/.zarray": {
                    "zarr_format": 2, "shape": [8], "chunks": [8], "dtype": "<f8",
                    "compressor": null, "fill_value": "NaN", "order": "C", "filters": null
                },
                "x/.zattrs": {},
                "y/.zarray": {
                    "zarr_format": 2, "shape": [8], "chunks": [8], "dtype": "<f8",
                    "compressor": null, "fill_value": "NaN", "order": "C", "filters": null
                },
                "y/.zattrs": {},
                "dem/.zarray": {
                    "zarr_format": 2, "shape": [8, 8], "chunks": [4, 4], "dtype": "<f4",
                    "compressor": { "id": "blosc", "cname": "lz4", "clevel": 5, "shuffle": 1 },
                    "fill_value": -9999.0, "order": "C", "filters": null, "dimension_separator": "."
                },
                "dem/.zattrs": {
                    "_ARRAY_DIMENSIONS": ["y", "x"],
                    "grid_mapping": "spatial_ref",
                    "_FillValue": -9999.0,
                    "units": "m"
                },
                "pop/.zarray": {
                    "zarr_format": 2, "shape": [8, 8], "chunks": [4, 4], "dtype": ">i2",
                    "compressor": { "id": "zstd", "level": 1 },
                    "fill_value": null, "order": "F", "filters": null, "dimension_separator": "."
                },
                "pop/.zattrs": {
                    "_ARRAY_DIMENSIONS": ["y", "x"],
                    "grid_mapping": "spatial_ref"
                }
            }
        });
        fs::write(root.join(".zmetadata"), serde_json::to_vec(&zmeta).unwrap()).unwrap();

        let cancel = AtomicBool::new(false);
        let dem_src = ZarrSource::open(
            &make_spec(json!({
                "location": root.to_str().unwrap(),
                "variable": "dem",
            })),
            &cancel,
        )
        .unwrap();

        assert_eq!(dem_src.metadata().grid.crs, "EPSG:32631");
        assert_eq!(
            dem_src.metadata().grid.transform,
            [500_000.0, 10.0, 0.0, 5_600_080.0, 0.0, -10.0]
        );
        assert_eq!(dem_src.native_tile_grid(), Some((4, 4)));

        let (rast, _) = dem_src
            .read_selected_window_cancellable(0, 0, 8, 8, &[0], 16 << 20, &cancel)
            .unwrap();
        let valid_count = rast.bands[0].valid.iter().filter(|&&v| v).count();
        let valid_sum: f64 = rast.bands[0]
            .values
            .iter()
            .zip(&rast.bands[0].valid)
            .filter(|(_, m)| **m)
            .map(|(v, _)| *v)
            .sum();
        assert_eq!(valid_count, expected_dem_count); // 48 - 1 (-9999 at 0,0) = 47; missing chunk 1.1 is masked!
        assert!((valid_sum - expected_dem_sum).abs() < 1e-9);

        // Verify 1-thread vs 4-thread bit-for-bit `0.00e+00` native tile reduction determinism!
        let tasks: Vec<NativeTileTask> = (0..2)
            .flat_map(|ty| {
                (0..2).map(move |tx| NativeTileTask {
                    tile_y: ty,
                    tile_x: tx,
                    x: tx * 4,
                    y: ty * 4,
                    width: 4,
                    height: 4,
                    spans: (0..4)
                        .map(|r| Span {
                            row: r,
                            start: 0,
                            end: 4,
                        })
                        .collect(),
                    cells: vec![],
                })
            })
            .collect();
        let opts = Options::default();
        let red_1 = dem_src
            .reduce_native_tiles(&tasks, &[0], None, &opts, 16 << 20, 16 << 20, 1, &cancel)
            .unwrap()
            .unwrap();
        let red_4 = dem_src
            .reduce_native_tiles(&tasks, &[0], None, &opts, 16 << 20, 16 << 20, 4, &cancel)
            .unwrap()
            .unwrap();
        assert_eq!(
            red_1.accumulators[0].sum.parts(),
            red_4.accumulators[0].sum.parts()
        );
        assert_eq!(red_1.accumulators[0].count, expected_dem_count);
        assert!((red_1.accumulators[0].sum.value() - expected_dem_sum).abs() < 1e-9);

        // Verify Big-Endian `>i2` + Fortran `"F"` order + Zstd normalization to LE in `pop`!
        let pop_src = ZarrSource::open(
            &make_spec(json!({
                "location": root.to_str().unwrap(),
                "variable": "pop",
            })),
            &cancel,
        )
        .unwrap();
        let (pop_rast, _) = pop_src
            .read_selected_window_cancellable(0, 0, 8, 8, &[0], 16 << 20, &cancel)
            .unwrap();
        for gy in 0..8usize {
            for gx in 0..8usize {
                assert_eq!(
                    pop_rast.bands[0].values[gy * 8 + gx],
                    ((gy * 8 + gx) * 3) as f64
                );
            }
        }

        // Verify local directory immutability fails closed if a chunk is added or modified!
        fs::write(root.join("dem/1.1"), [0u8; 4]).unwrap();
        assert!(dem_src.verify_window([0, 0, 8, 8], &[0], &cancel).is_err());
        let read = dem_src.read_selected_window_cancellable(0, 0, 8, 8, &[0], 16 << 20, &cancel);
        assert!(read.is_err());
    }

    /// Write a store from its metadata documents and chunks. The root is a group.
    fn write_store(files: &[(&str, Value)], chunks: &[(&str, Vec<u8>)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = if files.iter().any(|(key, _)| key.ends_with("zarr.json")) {
            let group = json!({"zarr_format": 3, "node_type": "group", "attributes": {}});
            ("zarr.json", group)
        } else {
            (".zgroup", json!({"zarr_format": 2}))
        };
        let documents = files
            .iter()
            .chain([&root])
            .map(|(key, doc)| (*key, serde_json::to_vec(doc).unwrap()));
        for (key, bytes) in documents.chain(chunks.iter().cloned()) {
            let path = dir.path().join(key);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        dir
    }

    fn open(dir: &tempfile::TempDir) -> Result<ZarrSource> {
        let location = dir.path().to_str().unwrap();
        let spec = json!({"location": location, "variable": "v", "crs": "EPSG:32631"});
        ZarrSource::open(&make_spec(spec), &AtomicBool::new(false))
    }

    fn array_v2(shape: &[usize], chunks: &[usize], dtype: &str, fill: Value) -> Value {
        json!({
            "zarr_format": 2, "shape": shape, "chunks": chunks, "dtype": dtype, "fill_value": fill,
            "order": "C", "filters": null, "dimension_separator": ".", "compressor": null
        })
    }

    fn array_v3(
        shape: &[usize],
        chunks: &[usize],
        dtype: &str,
        fill: Value,
        dims: Value,
        attributes: Value,
    ) -> Value {
        json!({
            "zarr_format": 3, "node_type": "array", "shape": shape, "data_type": dtype,
            "chunk_grid": {"name": "regular", "configuration": {"chunk_shape": chunks}},
            "chunk_key_encoding": {"name": "default", "configuration": {"separator": "/"}},
            "fill_value": fill, "attributes": attributes, "dimension_names": dims,
            "codecs": [{"name": "bytes", "configuration": {"endian": "little"}}],
            "storage_transformers": []
        })
    }

    fn le<const N: usize, T: Copy>(values: &[T], bytes: fn(T) -> [u8; N]) -> Vec<u8> {
        values.iter().flat_map(|&value| bytes(value)).collect()
    }

    const TRANSFORM: &str = "500000 10 0 6000000 0 -10";

    #[test]
    fn a_typed_visit_can_share_a_chunk_across_a_long_time_series() {
        let meta = array_v2(&[150, 2, 2], &[50, 2, 2], "<f4", json!(1));
        let attrs = json!({"GeoTransform": TRANSFORM});
        let dir = write_store(&[("v/.zarray", meta), ("v/.zattrs", attrs)], &[]);
        let source = open(&dir).unwrap();
        let bands: Vec<_> = (0..150).rev().collect();
        let bytes = bands.len() * 2 * 2 * 4;
        for limit in [bytes - 1, bytes] {
            let mut observed = 0;
            let read = source
                .visit_native_tile(0, 0, &bands, limit, &AtomicBool::new(false), &mut |views| {
                    observed = views.len();
                    Ok(())
                })
                .unwrap();
            if limit < bytes {
                assert!(read.is_none());
                assert_eq!(observed, 0);
            } else {
                assert_eq!(read.unwrap().decoder_cache_reused_chunks, 147);
                assert_eq!(observed, bands.len());
            }
        }
    }

    #[test]
    fn a_typed_visit_must_fit_the_distinct_band_chunks() {
        let meta = array_v2(&[4, 16, 16], &[2, 16, 16], "<f4", json!(1));
        let attrs = json!({"GeoTransform": TRANSFORM});
        let dir = write_store(&[("v/.zarray", meta), ("v/.zattrs", attrs)], &[]);
        let source = open(&dir).unwrap();
        let chunk = 2 * 16 * 16 * 4;
        for (bands, bytes, fits) in [
            ([1, 0], chunk, true),
            ([1, 2], chunk, false),
            ([3, 0], 2 * chunk, true),
        ] {
            let mut visited = false;
            let read = source
                .visit_native_tile(0, 0, &bands, bytes, &AtomicBool::new(false), &mut |views| {
                    visited = true;
                    assert_eq!(views.len(), 2);
                    Ok(())
                })
                .unwrap();
            assert_eq!((visited, read.is_some()), (fits, fits));
        }
    }

    #[test]
    fn nodata_is_found_where_each_writer_puts_it() {
        let xarray = json!({"_ARRAY_DIMENSIONS": ["y", "x"], "GeoTransform": TRANSFORM});
        let gdal = json!({
            "_CRS": {"url": "http://www.opengis.net/def/crs/EPSG/0/32631"},
            "_ARRAY_DIMENSIONS": ["Y", "X"], "GeoTransform": TRANSFORM
        });
        let bare = json!({"GeoTransform": TRANSFORM});
        let with = |base: &Value, name: &str, value: Value| {
            let mut attributes = base.clone();
            attributes[name] = value;
            attributes
        };
        let float = f64::from(-9999.9_f32);
        for (format, dtype, fill, attributes, expected) in [
            // xarray and GDAL keep a v2 NoData value in `fill_value`, and write null without one.
            (2, "<i2", json!(-9999), &xarray, Some(-9999.0)),
            (2, "<i2", json!(0), &xarray, Some(0.0)),
            (2, "<i2", json!(null), &xarray, None),
            (2, "<f4", json!(-9999.9), &gdal, Some(float)),
            // zarr-python fills with zero unless it is told otherwise.
            (2, "<i2", json!(0), &bare, None),
            (2, "<i2", json!(-1), &bare, Some(-1.0)),
            // GDAL does the same in v3.
            (3, "int16", json!(-9999), &gdal, Some(-9999.0)),
            (3, "int16", json!(0), &gdal, Some(0.0)),
            (3, "int16", json!(null), &gdal, None),
            // xarray v3 has an attribute, in Base64 for floats. Its `fill_value` means nothing.
            (3, "int16", json!(0), &bare, None),
            (
                3,
                "int16",
                json!(0),
                &with(&bare, "_FillValue", json!(-9999)),
                Some(-9999.0),
            ),
            (
                3,
                "float32",
                json!("NaN"),
                &with(&bare, "_FillValue", json!("AAAAAICHw8A=")),
                Some(-9999.0),
            ),
            (
                3,
                "float64",
                json!(0.0),
                &with(&bare, "_FillValue", json!("AAAAAAAAAAA=")),
                Some(0.0),
            ),
            // An attribute wins over `fill_value`.
            (
                2,
                "<i2",
                json!(0),
                &with(&xarray, "missing_value", json!(5)),
                Some(5.0),
            ),
        ] {
            let what = format!("v{format} {dtype} fill_value {fill} {attributes}");
            let metadata = if format == 2 {
                vec![
                    ("v/.zarray", array_v2(&[2, 2], &[2, 2], dtype, fill)),
                    ("v/.zattrs", attributes.clone()),
                ]
            } else {
                let dims = json!(["y", "x"]);
                let array = array_v3(&[2, 2], &[2, 2], dtype, fill, dims, attributes.clone());
                vec![("v/zarr.json", array)]
            };
            // One NoData cell, or a plain -9999 where there is none.
            let cells = [expected.unwrap_or(-9999.0), 7.0, 8.0, 9.0];
            let samples = match &dtype[dtype.len() - 2..] {
                "i2" | "16" => le(&cells.map(|v| v as i16), i16::to_le_bytes),
                "f4" | "32" => le(&cells.map(|v| v as f32), f32::to_le_bytes),
                _ => le(&cells, f64::to_le_bytes),
            };
            let key = if format == 2 { "v/0.0" } else { "v/c/0/0" };
            let store = write_store(&metadata, &[(key, samples)]);
            let source = open(&store).expect(&what);
            let band = &source.metadata().bands[0];
            assert_eq!(band.nodata, expected, "{what}");
            let (read, _) = source
                .read_selected_window_cancellable(
                    0,
                    0,
                    2,
                    2,
                    &[0],
                    1 << 20,
                    &AtomicBool::new(false),
                )
                .expect(&what);
            assert_eq!(
                read.bands[0].valid,
                [expected.is_none(), true, true, true],
                "{what}"
            );
        }

        // NaN is not equal to itself, so it needs its own check.
        let attributes = with(&bare, "_FillValue", json!("AAAAAAAA+H8="));
        let array = array_v3(
            &[2, 2],
            &[2, 2],
            "float32",
            json!(0),
            json!(null),
            attributes,
        );
        let source = open(&write_store(&[("v/zarr.json", array)], &[])).unwrap();
        assert!(source.metadata().bands[0].nodata.unwrap().is_nan());

        let mut conflict = with(&bare, "_FillValue", json!(1));
        conflict["missing_value"] = json!(2);
        for attributes in [conflict, with(&bare, "_FillValue", json!("no number"))] {
            let array = array_v2(&[2, 2], &[2, 2], "<i2", json!(null));
            let store = write_store(&[("v/.zarray", array), ("v/.zattrs", attributes)], &[]);
            assert!(open(&store).is_err());
        }
    }

    #[test]
    fn a_stored_transform_must_match_the_coordinates() {
        let store = |transform: Option<&str>, x: (&str, Vec<u8>), y: (&str, Vec<u8>)| {
            let dims = json!({"_ARRAY_DIMENSIONS": ["y", "x"], "grid_mapping": "spatial_ref"});
            let mut grid_mapping = json!({"crs_wkt": "EPSG:32631"});
            if let Some(transform) = transform {
                grid_mapping["GeoTransform"] = json!(transform);
            }
            write_store(
                &[
                    ("v/.zarray", array_v2(&[2, 3], &[2, 3], "|u1", json!(null))),
                    ("v/.zattrs", dims),
                    (
                        "spatial_ref/.zarray",
                        array_v2(&[], &[], "<i8", json!(null)),
                    ),
                    ("spatial_ref/.zattrs", grid_mapping),
                    ("x/.zarray", array_v2(&[3], &[2], x.0, json!(null))),
                    ("x/.zattrs", json!({"_ARRAY_DIMENSIONS": ["x"]})),
                    ("y/.zarray", array_v2(&[2], &[2], y.0, json!(null))),
                    ("y/.zattrs", json!({"_ARRAY_DIMENSIONS": ["y"]})),
                ],
                &[
                    ("x/0", x.1[..x.1.len() / 3 * 2].to_vec()),
                    // The last chunk is written in full, with a cell that does not exist.
                    ("x/1", x.1[x.1.len() / 3 * 2..].repeat(2)),
                    ("y/0", y.1),
                    ("v/0.0", vec![1, 2, 3, 4, 5, 6]),
                ],
            )
        };
        let ints = |values: &[i64]| ("<i8", le(values, i64::to_le_bytes));
        let floats = |values: &[f32]| ("<f4", le(values, f32::to_le_bytes));
        let grid = [500_000.0, 10.0, 0.0, 6_000_000.0, 0.0, -10.0];
        let centers_x = [500_005, 500_015, 500_025];
        let centers_y = [5_999_995, 5_999_985];

        let matching = open(&store(Some(TRANSFORM), ints(&centers_x), ints(&centers_y))).unwrap();
        assert_eq!(matching.metadata().grid.transform, grid);
        assert_eq!(
            matching.access_layout()["coordinate_validation"],
            json!({"transform_confirmed_by": ["x", "y"]})
        );
        // 64-bit integers are what xarray writes for whole numbers.
        let derived = open(&store(None, ints(&centers_x), ints(&centers_y))).unwrap();
        assert_eq!(derived.metadata().grid.transform, grid);

        for (what, transform, x, y) in [
            (
                "labels at the first corner",
                TRANSFORM,
                ints(&[500_000, 500_010, 500_020]),
                ints(&[6_000_000, 5_999_990]),
            ),
            ("numbered cells", TRANSFORM, ints(&[0, 1, 2]), ints(&[0, 1])),
            (
                "Float32 coordinates that cannot hold the northing",
                "500000 0.25 0 6000000 0 -0.25",
                floats(&[500_000.12, 500_000.38, 500_000.62]),
                floats(&[5_999_999.9, 5_999_999.6]),
            ),
            (
                "text",
                TRANSFORM,
                ("|S1", b"abc".to_vec()),
                ("|S1", b"ab".to_vec()),
            ),
        ] {
            assert!(open(&store(Some(transform), x, y)).is_ok(), "{what}");
        }
        for (what, x, y) in [
            (
                "one column sliced off",
                ints(&[500_015, 500_025, 500_035]),
                ints(&centers_y),
            ),
            (
                "one row sliced off",
                ints(&centers_x),
                ints(&[5_999_985, 5_999_975]),
            ),
            (
                "every second column kept",
                ints(&[500_005, 500_025, 500_045]),
                ints(&centers_y),
            ),
            (
                "rows flipped",
                ints(&centers_x),
                ints(&[5_999_985, 5_999_995]),
            ),
            (
                "coarsened",
                ints(&[500_010, 500_030, 500_050]),
                ints(&[5_999_990, 5_999_970]),
            ),
        ] {
            let error = open(&store(Some(TRANSFORM), x, y)).err().expect(what);
            assert!(
                error.to_string().contains("does not match the coordinates"),
                "{what}: {error}"
            );
        }
    }

    #[test]
    fn climate_data_have_their_own_ways_to_say_where_they_are() {
        // Three columns and two rows, with the attributes of the data, of the variable `crs`, and
        // of both coordinates.
        let store = |array: Value, mapping: Value, x: (&[f64], &str), y: (&[f64], &str)| {
            let mut array = array;
            array["_ARRAY_DIMENSIONS"] = json!(["y", "x"]);
            let coordinates =
                |dim: &str, units: &str| json!({"_ARRAY_DIMENSIONS": [dim], "units": units});
            write_store(
                &[
                    ("v/.zarray", array_v2(&[2, 3], &[2, 3], "|u1", json!(null))),
                    ("v/.zattrs", array),
                    ("crs/.zarray", array_v2(&[], &[], "<i4", json!(null))),
                    ("crs/.zattrs", mapping),
                    ("x/.zarray", array_v2(&[3], &[3], "<f8", json!(null))),
                    ("x/.zattrs", coordinates("x", x.1)),
                    ("y/.zarray", array_v2(&[2], &[2], "<f8", json!(null))),
                    ("y/.zattrs", coordinates("y", y.1)),
                ],
                &[
                    ("x/0", le(x.0, f64::to_le_bytes)),
                    ("y/0", le(y.0, f64::to_le_bytes)),
                    ("v/0.0", vec![1, 2, 3, 4, 5, 6]),
                ],
            )
        };
        let mapped = || json!({"grid_mapping": "crs"});
        let ice = || {
            json!({
                "grid_mapping_name": "polar_stereographic", "latitude_of_projection_origin": 90.,
                "straight_vertical_longitude_from_pole": -45., "standard_parallel": 70.,
            })
        };
        // Nobody else says what the CRS is.
        let open = |store: &tempfile::TempDir| {
            let spec = json!({"location": store.path().to_str().unwrap(), "variable": "v"});
            ZarrSource::open(&make_spec(spec), &AtomicBool::new(false))
        };
        let grid = |store: &tempfile::TempDir| {
            let source = open(store).unwrap();
            let Grid { crs, transform, .. } = source.metadata().grid.clone();
            (crs, transform)
        };
        let (x, y): (&[f64], &[f64]) = (&[5., 15., 25.], &[95., 85.]);

        // In metres, and in kilometres.
        let metres = store(mapped(), ice(), (x, "m"), (y, "m"));
        assert_eq!(
            grid(&metres),
            ("EPSG:3413".into(), [0., 10., 0., 100., 0., -10.])
        );
        let expected = ("EPSG:3413".to_owned(), [0., 1e4, 0., 1e5, 0., -1e4]);
        assert_eq!(
            grid(&store(mapped(), ice(), (x, "km"), (y, "km"))),
            expected
        );
        // The CRS can be a text of any kind, and what is no CRS does not count.
        let mapping = json!({"crs": "polar stereographic", "proj4_string": "EPSG:3413"});
        assert_eq!(
            grid(&store(mapped(), mapping, (x, "km"), (y, "km"))),
            expected
        );
        // A stored transform can be in either unit.
        for transform in ["0 10 0 100 0 -10", "0 10000 0 100000 0 -10000"] {
            let array = json!({"grid_mapping": "crs", "GeoTransform": transform});
            assert_eq!(grid(&store(array, ice(), (x, "km"), (y, "km"))), expected);
        }
        let array = json!({"grid_mapping": "crs", "GeoTransform": "0 1 0 10 0 -1"});
        let error = open(&store(array, ice(), (x, "km"), (y, "km")))
            .err()
            .unwrap();
        assert!(
            error.to_string().contains("does not match the coordinates"),
            "{error}"
        );
        let error = open(&store(mapped(), ice(), (x, "degrees"), (y, "degrees")))
            .err()
            .unwrap();
        assert_eq!(
            format!("{error:#}"),
            "the units of the coordinates do not match the CRS EPSG:3413: coordinates in degrees \
             do not belong to this map"
        );

        // A satellite measures angles in radians.
        let goes = json!({
            "grid_mapping_name": "geostationary", "perspective_point_height": 1000.,
            "longitude_of_projection_origin": -75., "sweep_angle_axis": "x",
        });
        let (crs, transform) = grid(&store(mapped(), goes, (x, "rad"), (y, "rad")));
        assert!(crs.contains("Geostationary Satellite (Sweep X)"), "{crs}");
        let expected = [0., 1e4, 0., 1e5, 0., -1e4];
        let is_near = |(one, other): (&f64, f64)| (one - other).abs() < 1e-6;
        assert!(transform.iter().zip(expected).all(is_near), "{transform:?}");

        // Longitudes and latitudes need no description, but others do.
        let nothing = || json!({});
        let (east, north) = ((x, "degrees_east"), (y, "degrees_north"));
        let global = store(
            nothing(),
            nothing(),
            (&[4., 5., 6.], "degrees_east"),
            (&[51., 50.], "degrees_north"),
        );
        assert_eq!(
            grid(&global),
            ("EPSG:4326".into(), [3.5, 1., 0., 51.5, 0., -1.])
        );
        for (x, y) in [
            ((x, "degrees"), (y, "degrees")),
            (east, (y, "m")),
            ((x, "m"), north),
        ] {
            let error = open(&store(nothing(), nothing(), x, y)).err().unwrap();
            assert!(error.to_string().contains(MISSING_CRS), "{error}");
        }
        let unclear = json!({"grid_mapping_name": "polar_stereographic", "standard_parallel": 70.});
        let error = open(&store(mapped(), unclear, (x, "m"), (y, "m")))
            .err()
            .unwrap();
        assert_eq!(
            format!("{error:#}"),
            "the grid mapping polar_stereographic is not understood: its \
             longitude_of_projection_origin is missing"
        );
    }

    /// Rewrite a file, with a time that differs on file systems with coarse clocks too.
    fn rewrite(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
        let file = File::options().write(true).open(path).unwrap();
        file.set_modified(SystemTime::now() + Duration::from_secs(10))
            .unwrap();
    }

    #[test]
    fn a_changed_chunk_fails_where_it_is_used_and_nowhere_else() {
        let cancel = AtomicBool::new(false);
        let attributes = json!({"GeoTransform": TRANSFORM, "_FillValue": 0});
        let dims = json!(["y", "x"]);
        let flat = [
            ("v/.zarray", array_v2(&[2, 8], &[2, 2], "|u1", json!(0))),
            ("v/.zattrs", attributes.clone()),
        ];
        let nested = [(
            "v/zarr.json",
            array_v3(&[2, 8], &[2, 2], "uint8", json!(0), dims, attributes),
        )];
        for (metadata, keys) in [
            (&flat[..], ["v/0.0", "v/0.1", "v/0.2", "v/0.3"]),
            (&nested[..], ["v/c/0/0", "v/c/0/1", "v/c/0/2", "v/c/0/3"]),
        ] {
            // The last chunk is missing, which stands for NoData.
            let chunks: Vec<_> = keys[..3].iter().map(|key| (*key, vec![7; 4])).collect();
            let store = write_store(metadata, &chunks);
            let path = |column: usize| store.path().join(keys[column]);
            let read = |source: &ZarrSource, column: usize| {
                source
                    .read_selected_window_cancellable(column * 2, 0, 2, 2, &[0], 1 << 20, &cancel)
                    .map(|(raster, _)| raster.bands[0].valid[0].then(|| raster.bands[0].values[0]))
            };
            let check = |source: &ZarrSource, changed: usize| {
                for column in 0..4 {
                    let window = [column * 2, 0, 2, 2];
                    let kept = source.verify_window(window, &[0], &cancel);
                    let result = read(source, column);
                    if column == changed {
                        let error = result.expect_err(keys[column]).to_string();
                        assert!(error.contains("changed since registration"), "{error}");
                        assert!(kept.is_err());
                    } else {
                        let expected = (column < 3).then_some(7.0);
                        assert_eq!(result.unwrap(), expected, "{}", keys[column]);
                        kept.unwrap();
                    }
                }
                assert!(source.verify_window([0, 0, 8, 2], &[0], &cancel).is_err());
            };

            // Overwritten, both before its first use and after it was decoded and kept.
            let (fresh, used) = (open(&store).unwrap(), open(&store).unwrap());
            for column in 0..4 {
                read(&used, column).unwrap();
            }
            used.verify_window([0, 0, 8, 2], &[0], &cancel).unwrap();
            rewrite(&path(1), &[8; 4]);
            check(&fresh, 1);
            check(&used, 1);
            rewrite(&path(1), &[7; 4]);

            // Deleted. A missing chunk would otherwise read as NoData.
            let source = open(&store).unwrap();
            fs::remove_file(path(1)).unwrap();
            check(&source, 1);

            // Replaced by renaming another file over it.
            rewrite(&path(1), &[7; 4]);
            let source = open(&store).unwrap();
            let elsewhere = tempfile::tempdir().unwrap();
            rewrite(&elsewhere.path().join("new"), &[8; 4]);
            fs::rename(elsewhere.path().join("new"), path(1)).unwrap();
            check(&source, 1);
            rewrite(&path(1), &[7; 4]);

            // Written where there was none.
            let source = open(&store).unwrap();
            rewrite(&path(3), &[8; 4]);
            check(&source, 3);
        }
    }

    #[test]
    fn a_shard_is_checked_as_one_file() {
        let cancel = AtomicBool::new(false);
        let attributes = json!({"GeoTransform": TRANSFORM});
        let mut array = array_v3(
            &[3, 4, 8],
            &[2, 4, 4],
            "uint8",
            json!(0),
            json!(["t", "y", "x"]),
            attributes,
        );
        let codec = json!({"name": "bytes", "configuration": {"endian": "little"}});
        array["codecs"] = json!([{"name": "sharding_indexed", "configuration": {
            "chunk_shape": [1, 2, 2], "codecs": [codec], "index_codecs": [codec],
            "index_location": "end"
        }}]);
        // Eight chunks of four cells, then an offset and a length for each.
        let shard = |value: u8| {
            let index = (0..8_u64).flat_map(|i| [i * 4, 4]).collect::<Vec<_>>();
            [vec![value; 32], le(&index, u64::to_le_bytes)].concat()
        };
        let keys = ["v/c/0/0/0", "v/c/0/0/1", "v/c/1/0/0", "v/c/1/0/1"];
        let chunks: Vec<_> = keys.iter().map(|key| (*key, shard(7))).collect();
        let store = write_store(&[("v/zarr.json", array)], &chunks);
        let source = open(&store).unwrap();
        let read = |x: usize, band: usize| {
            source
                .read_selected_window_cancellable(x, 1, 2, 2, &[band], 1 << 20, &cancel)
                .map(|(raster, _)| raster.bands[0].values.clone())
        };
        for (x, band) in [(0, 0), (4, 0), (0, 2), (4, 2)] {
            assert_eq!(read(x, band).unwrap(), [7.0; 4]);
        }
        rewrite(&store.path().join(keys[1]), &shard(8));
        for band in 0..3 {
            for x in 0..7 {
                let touched = band < 2 && x + 2 > 4;
                let kept = source.verify_window([x, 1, 2, 2], &[band], &cancel);
                assert_eq!(read(x, band).is_err(), touched, "x {x}, band {band}");
                assert_eq!(kept.is_err(), touched, "x {x}, band {band}");
            }
        }
    }

    #[test]
    fn every_chunk_counts_for_the_identity_of_a_large_array() {
        // The files were once counted instead of examined when there were more than 2,048.
        let array = array_v2(&[2100, 1], &[1, 1], "|u1", json!(null));
        let attributes = json!({"GeoTransform": TRANSFORM});
        let store = write_store(&[("v/.zarray", array), ("v/.zattrs", attributes)], &[]);
        for row in 0..2100 {
            fs::write(store.path().join(format!("v/{row}.0")), [7]).unwrap();
        }
        let identity = || open(&store).unwrap().metadata().source_id.clone();
        let before = identity();
        assert_eq!(identity(), before);
        rewrite(&store.path().join("v/2099.0"), &[8]);
        assert_ne!(identity(), before);
    }

    #[test]
    fn too_many_files_to_record_are_checked_by_their_time() {
        let cancel = AtomicBool::new(false);
        let chunks: Vec<_> = ["v/0/0", "v/0/1", "v/1/0"]
            .iter()
            .map(|key| (*key, vec![7; 4]))
            .collect();
        let store = write_store(&[], &chunks);
        let pin = |max_files| {
            let mut local = LocalZarrStore::new(store.path().to_owned());
            let identity = local.pin("v", max_files, &cancel).unwrap();
            (local, identity)
        };
        // Two directories and three files.
        assert!(matches!(pin(5).0.chunk_files, ChunkFiles::Stamped(files) if files.len() == 3));
        assert_eq!(pin(5).1, pin(5).1);

        let (local, identity) = pin(4);
        assert!(matches!(local.chunk_files, ChunkFiles::OpenedAt(_)));
        assert_ne!(
            identity,
            pin(4).1,
            "nothing proves that no chunk was rewritten"
        );
        let changed = |key: &str| local.ensure_chunk_unchanged(key).is_err();
        for key in ["v/0/0", "v/0/1", "v/1/0", "v/1/1", "v/9/9"] {
            assert!(!changed(key), "{key}");
        }
        // The clock behind file times can lag a little.
        thread::sleep(Duration::from_millis(50));
        rewrite(&store.path().join("v/0/0"), &[8; 4]);
        assert!(changed("v/0/0") && !changed("v/0/1") && !changed("v/1/1"));
        rewrite(&store.path().join("v/1/1"), &[8; 4]);
        assert!(changed("v/1/1") && !changed("v/1/0"));
        #[cfg(unix)]
        {
            fs::remove_file(store.path().join("v/1/0")).unwrap();
            assert!(changed("v/1/0") && !changed("v/0/1"));
        }
    }

    #[test]
    fn zarr_v3_sharding_indexed_gzip_crc32c_local_and_http_range_transport() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("c/0")).unwrap();

        // Build an 8x8 `float32` Zarr v3 array with:
        // - outer shard shape `[8, 8]` (1 shard at `c/0/0`, plus a second shard column `[8, 16]` where `c/0/1` is 404 sparse!)
        // - inner chunk shape `[4, 4]` -> 2x2 = 4 inner chunks inside shard `c/0/0`:
        //   - inner (0, 0), (0, 1), (1, 0): gzip-compressed little-endian float32
        //   - inner (1, 1): empty `(u64::MAX, u64::MAX)` -> synthesized `fill_value = "NaN"` -> masked!
        // - `index_codecs`: `[{"name": "bytes", "configuration": {"endian": "little"}}, {"name": "crc32c"}]`
        // - `index_location`: `"end"`
        let mut shard_file = Vec::new();
        let mut index_entries = Vec::with_capacity(4);
        let mut expected_sum = 0.0_f64;
        let mut expected_valid = 0usize;

        for iy in 0..2usize {
            for ix in 0..2usize {
                if iy == 1 && ix == 1 {
                    index_entries.push((u64::MAX, u64::MAX));
                    continue;
                }
                let mut raw = Vec::with_capacity(16 * 4);
                for r in 0..4usize {
                    for c in 0..4usize {
                        let gy = iy * 4 + r;
                        let gx = ix * 4 + c;
                        let val = ((gy * 16 + gx + 1) as f32) * 0.5;
                        expected_sum += val as f64;
                        expected_valid += 1;
                        raw.extend_from_slice(&val.to_le_bytes());
                    }
                }
                let gz = encode_gzip(&raw);
                let off = shard_file.len() as u64;
                let len = gz.len() as u64;
                shard_file.extend_from_slice(&gz);
                index_entries.push((off, len));
            }
        }
        let mut idx_raw = Vec::with_capacity(4 * 16 + 4);
        for (off, len) in index_entries {
            idx_raw.extend_from_slice(&off.to_le_bytes());
            idx_raw.extend_from_slice(&len.to_le_bytes());
        }
        let idx_crc = crc32c(&idx_raw);
        idx_raw.extend_from_slice(&idx_crc.to_le_bytes());
        shard_file.extend_from_slice(&idx_raw);
        fs::write(root.join("c/0/0"), &shard_file).unwrap();

        // Use STAC/GeoZarr `proj:epsg` + `proj:transform` `[dx, 0, x0, 0, dy, y0]`!
        let zarr_json = json!({
            "zarr_format": 3,
            "node_type": "array",
            "shape": [8, 16],
            "data_type": "float32",
            "chunk_grid": {
                "name": "regular",
                "configuration": { "chunk_shape": [8, 8] }
            },
            "chunk_key_encoding": {
                "name": "default",
                "configuration": { "separator": "/" }
            },
            "fill_value": "NaN",
            "codecs": [
                {
                    "name": "sharding_indexed",
                    "configuration": {
                        "chunk_shape": [4, 4],
                        "codecs": [
                            { "name": "bytes", "configuration": { "endian": "little" } },
                            { "name": "gzip", "configuration": { "level": 1 } }
                        ],
                        "index_codecs": [
                            { "name": "bytes", "configuration": { "endian": "little" } },
                            { "name": "crc32c" }
                        ],
                        "index_location": "end"
                    }
                }
            ],
            "attributes": {
                "proj:epsg": 3857,
                "proj:transform": [20.0, 0.0, 480000.0, 0.0, -20.0, 6600000.0]
            }
        });
        let zarr_json_bytes = serde_json::to_vec(&zarr_json).unwrap();
        fs::write(root.join("zarr.json"), &zarr_json_bytes).unwrap();

        // 1. Test Local Zarr v3 sharding_indexed execution.
        let cancel = AtomicBool::new(false);
        let local_src = ZarrSource::open(
            &make_spec(json!({ "location": root.to_str().unwrap() })),
            &cancel,
        )
        .unwrap();
        assert_eq!(local_src.native_tile_grid(), Some((4, 4)));
        assert_eq!(local_src.metadata().grid.crs, "EPSG:3857");
        assert_eq!(
            local_src.metadata().grid.transform,
            [480_000.0, 20.0, 0.0, 6_600_000.0, 0.0, -20.0]
        );
        let (local_rast, _) = local_src
            .read_selected_window_cancellable(0, 0, 16, 8, &[0], 16 << 20, &cancel)
            .unwrap();
        let l_valid = local_rast.bands[0].valid.iter().filter(|&&v| v).count();
        let l_sum: f64 = local_rast.bands[0]
            .values
            .iter()
            .zip(&local_rast.bands[0].valid)
            .filter(|(_, m)| **m)
            .map(|(v, _)| *v)
            .sum();
        assert_eq!(l_valid, expected_valid); // 48 valid cells across 3 populated 4x4 inner chunks; inner (1,1) + missing shard c/0/1 are NaN-masked!
        assert!((l_sum - expected_sum).abs() < 1e-9);

        // 2. Test Remote HTTP Zarr v3 sharding_indexed execution (strong ETag + If-Match byte ranges + 404 sparse shard).
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let base_url = format!("http://{}/store.zarr", listener.local_addr().unwrap());
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);
        let objects: Arc<HashMap<String, (Vec<u8>, &'static str)>> = Arc::new(HashMap::from([
            (
                "/store.zarr/zarr.json".to_owned(),
                (zarr_json_bytes, "\"v3-meta-1\""),
            ),
            (
                "/store.zarr/c/0/0".to_owned(),
                (shard_file, "\"v3-shard-0\""),
            ),
        ]));
        let objects_bg = Arc::clone(&objects);

        let server = thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                let mut stream = match listener.accept() {
                    Ok((s, _)) => s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1));
                        continue;
                    }
                    Err(e) => panic!("{e}"),
                };
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                let mut req = Vec::new();
                let mut closed = false;
                while !req.ends_with(b"\r\n\r\n") {
                    let mut b = [0u8; 1];
                    match stream.read_exact(&mut b) {
                        Ok(()) => req.push(b[0]),
                        Err(_) => {
                            closed = true;
                            break;
                        }
                    }
                }
                if closed {
                    continue;
                }
                let text = String::from_utf8_lossy(&req);
                let mut lines = text.lines();
                let first = lines.next().unwrap_or("");
                let mut parts = first.split_whitespace();
                let method = parts.next().unwrap_or("");
                let path = parts.next().unwrap_or("");

                let Some((payload, etag)) = objects_bg.get(path) else {
                    let _ = stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                    continue;
                };

                let range_hdr = text.lines().find_map(|l| {
                    let lower = l.to_ascii_lowercase();
                    lower
                        .strip_prefix("range: bytes=")
                        .map(|s| s.trim().to_owned())
                });
                let if_match = text.lines().find_map(|l| {
                    if l.to_ascii_lowercase().starts_with("if-match:") {
                        Some(l.split_once(':').unwrap().1.trim().to_owned())
                    } else {
                        None
                    }
                });

                if let Some(im) = if_match {
                    if im != *etag {
                        let _ = stream.write_all(b"HTTP/1.1 412 Precondition Failed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        continue;
                    }
                }

                if method == "HEAD" {
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: {etag}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                        payload.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                } else if let Some(r) = range_hdr {
                    let (s_str, e_str) = r.split_once('-').unwrap();
                    let last = payload.len() - 1;
                    let end: usize = e_str.parse().unwrap();
                    let (start, end) = match s_str.parse() {
                        Ok(start) => (start, end),
                        // The last bytes of the file.
                        Err(_) => (last + 1 - end, last),
                    };
                    let slice = &payload[start..=end];
                    let hdr = format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{end}/{}\r\nETag: {etag}\r\nConnection: close\r\n\r\n",
                        slice.len(),
                        payload.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(slice);
                } else {
                    let hdr = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: {etag}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n\r\n",
                        payload.len()
                    );
                    let _ = stream.write_all(hdr.as_bytes());
                    let _ = stream.write_all(payload);
                }
            }
        });

        let remote_src = ZarrSource::open(
            &make_spec(json!({
                "location": base_url,
                "http": { "allow_http": true, "fused_open": true }
            })),
            &cancel,
        )
        .unwrap();

        remote_src.verify_before_query().unwrap();
        let mut accs = vec![vec![Acc::new(&Recipe::new(&Options::default()))]];
        let batch_spans = [Span {
            row: 0,
            start: 0,
            end: 4,
        }];
        let batch_cells = [Cell {
            row: 1,
            col: 0,
            fraction: 0.5,
        }];
        let batch_tiles = [NativeBatchTile {
            phys_tile_y: 0,
            phys_tile_x: 0,
            local_y: 0,
            local_x: 0,
            width: 4,
            height: 4,
            selections: vec![crate::source::NativeBatchSelection {
                zone: 0,
                spans: &batch_spans,
                cells: &batch_cells,
            }],
        }];
        let batch_red = remote_src
            .reduce_native_batch_tiles(
                &batch_tiles,
                &[0],
                0,
                &Options::default(),
                16 << 20,
                2,
                &mut accs,
                &cancel,
            )
            .unwrap()
            .unwrap();
        assert!(batch_red.raster_io_calls >= 2); // 1 shard index range + 1 inner chunk range!
        let (rem_rast, _) = remote_src
            .read_selected_window_cancellable(0, 0, 16, 8, &[0], 16 << 20, &cancel)
            .unwrap();
        assert_eq!(rem_rast.bands[0].values, local_rast.bands[0].values);
        assert_eq!(rem_rast.bands[0].valid, local_rast.bands[0].valid);
        remote_src.verify_immutable().unwrap();

        stop.store(true, Ordering::Relaxed);
        server.join().unwrap();
    }
}
