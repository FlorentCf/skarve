//! Pure-Rust native Zarr v2 & Zarr v3 reader and zero-copy native-tile executor.
//!
//! Supports both local filesystem Zarr directories and remote `http://` / `https://`
//! object-storage prefix URLs without GDAL or C codec dependencies:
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
    io::{
        RemoteIdentity, RemoteLimits, RemoteMetrics, RemoteRange, env_http_concurrency,
        geotiff_native::{unshuffle_2_planes, unshuffle_4_planes},
    },
    large_chunks::{LARGE_CHUNK_BYTES, LargeChunks, MAX_CHUNK_BYTES, part_rows},
    model::{Grid, Raster, check_cancel},
    parallel,
    proj_native::{canonical_crs, crs_equivalent},
    source::{
        BandMetadata, Chunks, HttpOptions, MAX_BANDS, MAX_HTTP_DOWNLOAD_BYTES, MAX_HTTP_REQUESTS,
        MISSING_CRS, NATIVE_SOURCE_RETAINED_BYTES, NativeBatchReduction, NativeBatchTile,
        NativeTileReduction, NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow,
        RawRasterMetadata, RawScalarType, RawWindow, ReadMetrics, SourceSpec, VerificationPolicy,
        WindowSource, are_distinct, nodata_as_stored, source_window_overhead,
    },
    typed_reduce::{TypedBandView, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use flate2::read::{GzDecoder, ZlibDecoder};
use reqwest::{blocking::Client, header};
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
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime},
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

// Blosc v1 header flag bits (`blosc.h` / `blosc-common.h`).
const BLOSC_DOSHUFFLE: u8 = 0x01;
const BLOSC_MEMCPYED: u8 = 0x02;
const BLOSC_DOBITSHUFFLE: u8 = 0x04;
const BLOSC_DODELTA: u8 = 0x08;
const BLOSC_NOSPLIT: u8 = 0x10;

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

/// Safe, bounds-checked pure-Rust LZ4 raw block decompressor.
pub(crate) fn lz4_decompress_block(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    let mut ip = 0usize;
    let mut op = 0usize;
    while ip < src.len() {
        let token = src[ip];
        ip += 1;

        let mut literal_len = (token >> 4) as usize;
        if literal_len == 15 {
            loop {
                ensure!(ip < src.len(), "truncated LZ4 literal length");
                let extra = src[ip] as usize;
                ip += 1;
                literal_len = literal_len
                    .checked_add(extra)
                    .context("LZ4 literal length overflow")?;
                if extra != 255 {
                    break;
                }
            }
        }

        let ip_end = ip
            .checked_add(literal_len)
            .context("LZ4 input offset overflow")?;
        let op_end = op
            .checked_add(literal_len)
            .context("LZ4 output offset overflow")?;
        ensure!(
            ip_end <= src.len() && op_end <= dst.len(),
            "LZ4 literal run exceeds bounds"
        );
        dst[op..op_end].copy_from_slice(&src[ip..ip_end]);
        ip = ip_end;
        op = op_end;

        // Per LZ4 block specification, the final sequence terminates right after literals.
        if ip == src.len() {
            break;
        }

        ensure!(ip + 2 <= src.len(), "truncated LZ4 match offset");
        let offset = u16::from_le_bytes([src[ip], src[ip + 1]]) as usize;
        ip += 2;
        ensure!(
            offset > 0 && offset <= op,
            "invalid LZ4 match offset {offset} at output position {op}"
        );

        let match_base = (token & 0x0F) as usize;
        let mut match_len = match_base + 4;
        if match_base == 15 {
            loop {
                ensure!(ip < src.len(), "truncated LZ4 match length");
                let extra = src[ip] as usize;
                ip += 1;
                match_len = match_len
                    .checked_add(extra)
                    .context("LZ4 match length overflow")?;
                if extra != 255 {
                    break;
                }
            }
        }

        let match_end = op
            .checked_add(match_len)
            .context("LZ4 match output overflow")?;
        ensure!(match_end <= dst.len(), "LZ4 match exceeds output buffer");

        if offset >= match_len {
            let src_start = op - offset;
            dst.copy_within(src_start..src_start + match_len, op);
            op = match_end;
        } else if offset == 1 {
            let repeated = dst[op - 1];
            dst[op..match_end].fill(repeated);
            op = match_end;
        } else {
            let mut mpos = op - offset;
            while op < match_end {
                dst[op] = dst[mpos];
                op += 1;
                mpos += 1;
            }
        }
    }
    Ok(op)
}

/// Byte-unshuffle `typesize` planes back into interleaved scalar elements, reusing
/// Skarve's SIMD `unshuffle_2_planes` / `unshuffle_4_planes` kernels for 16-bit and 32-bit types.
fn byte_unshuffle(shuf: &[u8], dst: &mut [u8], typesize: usize) {
    debug_assert_eq!(shuf.len(), dst.len());
    if typesize <= 1 || shuf.len() < typesize {
        dst.copy_from_slice(shuf);
        return;
    }
    let nelems = shuf.len() / typesize;
    let shaped = nelems * typesize;
    match typesize {
        2 => {
            let (b0, rest) = shuf[..shaped].split_at(nelems);
            unshuffle_2_planes(b0, rest, &mut dst[..shaped]);
        }
        4 => {
            let (b0, rest) = shuf[..shaped].split_at(nelems);
            let (b1, rest) = rest.split_at(nelems);
            let (b2, b3) = rest.split_at(nelems);
            unshuffle_4_planes(b0, b1, b2, b3, &mut dst[..shaped]);
        }
        _ => {
            for k in 0..nelems {
                let base = k * typesize;
                for p in 0..typesize {
                    dst[base + p] = shuf[p * nelems + k];
                }
            }
        }
    }
    if shaped < shuf.len() {
        dst[shaped..].copy_from_slice(&shuf[shaped..]);
    }
}

/// Bit-unshuffle a C-Blosc v1 block (`bshuf_untrans_bit_elem` layout).
fn bit_unshuffle_blosc1(shuf: &[u8], dst: &mut [u8], typesize: usize) {
    debug_assert_eq!(shuf.len(), dst.len());
    if typesize == 0 {
        dst.copy_from_slice(shuf);
        return;
    }
    let nelems = shuf.len() / typesize;
    // C-Blosc v1 `bshuf_trans_bit_elem` requires `nelems` to be a positive multiple of 8;
    // when `nelems % 8 != 0`, C-Blosc leaves the block unshuffled.
    if nelems == 0 || (nelems & 7) != 0 {
        dst.copy_from_slice(shuf);
        return;
    }
    let shaped = nelems * typesize;
    let bytes_per_plane = nelems / 8;
    dst[..shaped].fill(0);

    for byte_in_elem in 0..typesize {
        for bit_in_byte in 0..8usize {
            let plane = byte_in_elem * 8 + bit_in_byte;
            let plane_slice = &shuf[plane * bytes_per_plane..(plane + 1) * bytes_per_plane];
            let bit_mask = 1u8 << bit_in_byte;
            for (grp, &packed) in plane_slice.iter().enumerate() {
                if packed == 0 {
                    continue;
                }
                let base_elem = grp * 8;
                for b in 0..8usize {
                    if ((packed >> b) & 1) != 0 {
                        dst[(base_elem + b) * typesize + byte_in_elem] |= bit_mask;
                    }
                }
            }
        }
    }
    if shaped < shuf.len() {
        dst[shaped..].copy_from_slice(&shuf[shaped..]);
    }
}

fn decompress_zlib_exact(src: &[u8], dst: &mut [u8]) -> Result<()> {
    let mut dec = ZlibDecoder::new(src);
    dec.read_exact(dst)
        .context("Zarr zlib decompression failed or truncated")?;
    let mut extra = [0u8; 1];
    ensure!(
        dec.read(&mut extra)
            .context("Zarr zlib trailing read failed")?
            == 0,
        "Zarr zlib stream produced more bytes than expected"
    );
    Ok(())
}

fn decompress_zstd_exact(src: &[u8], dst: &mut [u8]) -> Result<()> {
    let mut dec = ruzstd::decoding::StreamingDecoder::new(src)
        .map_err(|e| anyhow!("Zarr zstd header invalid: {e}"))?;
    dec.read_exact(dst)
        .map_err(|e| anyhow!("Zarr zstd decompression failed or truncated: {e}"))?;
    let mut extra = [0u8; 1];
    let trailing = dec
        .read(&mut extra)
        .map_err(|e| anyhow!("Zarr zstd trailing read failed: {e}"))?;
    ensure!(
        trailing == 0,
        "Zarr zstd stream produced more bytes than expected"
    );
    Ok(())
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

/// Pure-Rust C-Blosc v1 container decompressor supporting multi-block streams, split & non-split
/// blocks, `BLOSC_MEMCPYED`, `lz4`/`lz4hc`, `zlib`, `zstd`, byte-shuffle, and bit-shuffle.
pub(crate) fn blosc_decompress(src: &[u8], out: &mut [u8]) -> Result<()> {
    ensure!(
        src.len() >= 16,
        "Blosc container shorter than 16-byte header"
    );
    let version = src[0];
    let _versionlz = src[1];
    let flags = src[2];
    let typesize = src[3] as usize;
    let nbytes = u32::from_le_bytes([src[4], src[5], src[6], src[7]]) as usize;
    let blocksize = u32::from_le_bytes([src[8], src[9], src[10], src[11]]) as usize;
    let ctbytes = u32::from_le_bytes([src[12], src[13], src[14], src[15]]) as usize;

    ensure!(
        (1..=2).contains(&version),
        "unsupported Blosc container format version {version}"
    );
    ensure!(typesize >= 1, "invalid Blosc typesize 0");
    ensure!(
        nbytes <= MAX_DECODED_CHUNK_BYTES,
        "Blosc uncompressed size {nbytes} exceeds the limit of 1 GiB"
    );
    ensure!(
        nbytes == out.len(),
        "Blosc uncompressed size mismatch (header {nbytes} vs expected {})",
        out.len()
    );
    ensure!(
        ctbytes >= 16 && ctbytes <= src.len(),
        "Blosc ctbytes {ctbytes} out of bounds for input length {}",
        src.len()
    );
    ensure!(
        (flags & BLOSC_DODELTA) == 0,
        "Blosc delta filter is unsupported"
    );

    if nbytes == 0 {
        return Ok(());
    }

    if (flags & BLOSC_MEMCPYED) != 0 {
        let end = 16usize
            .checked_add(nbytes)
            .context("Blosc memcpy offset overflow")?;
        ensure!(end <= ctbytes, "truncated Blosc memcpy payload");
        out.copy_from_slice(&src[16..end]);
        return Ok(());
    }

    ensure!(blocksize > 0, "invalid Blosc blocksize 0");
    let compcode = (flags >> 5) & 0x07;
    let do_shuffle = (flags & BLOSC_DOSHUFFLE) != 0;
    let do_bitshuffle = (flags & BLOSC_DOBITSHUFFLE) != 0;
    ensure!(
        !(do_shuffle && do_bitshuffle),
        "Blosc header sets both byte-shuffle and bit-shuffle"
    );
    let dont_split = (flags & BLOSC_NOSPLIT) != 0;

    let nblocks = nbytes.div_ceil(blocksize);
    let bstarts_end = 16usize
        .checked_add(nblocks.checked_mul(4).context("Blosc bstarts overflow")?)
        .context("Blosc header overflow")?;
    ensure!(bstarts_end <= ctbytes, "truncated Blosc block offset table");

    let leftover_block = (nbytes % blocksize) != 0;
    let mut block_scratch = if do_shuffle || do_bitshuffle {
        vec![0u8; blocksize.min(nbytes)]
    } else {
        Vec::new()
    };

    for j in 0..nblocks {
        let out_offset = j * blocksize;
        let bsize = blocksize.min(nbytes - out_offset);
        let bstart_pos = 16 + j * 4;
        let mut pos = u32::from_le_bytes([
            src[bstart_pos],
            src[bstart_pos + 1],
            src[bstart_pos + 2],
            src[bstart_pos + 3],
        ]) as usize;
        ensure!(
            pos >= bstarts_end && pos <= ctbytes,
            "invalid Blosc block start offset {pos}"
        );

        let is_leftover = leftover_block && j + 1 == nblocks;
        let nstreams = if !dont_split && typesize > 1 && bsize >= typesize && !is_leftover {
            ensure!(
                bsize % typesize == 0,
                "Blosc split block size {bsize} is not divisible by typesize {typesize}"
            );
            typesize
        } else {
            1
        };
        let neblock = bsize / nstreams;

        let decode_target: &mut [u8] = if do_shuffle || do_bitshuffle {
            if block_scratch.len() < bsize {
                block_scratch.resize(bsize, 0);
            }
            &mut block_scratch[..bsize]
        } else {
            &mut out[out_offset..out_offset + bsize]
        };

        for s in 0..nstreams {
            ensure!(pos + 4 <= ctbytes, "truncated Blosc sub-stream length");
            let cbytes =
                u32::from_le_bytes([src[pos], src[pos + 1], src[pos + 2], src[pos + 3]]) as usize;
            pos += 4;
            let cend = pos
                .checked_add(cbytes)
                .context("Blosc sub-stream offset overflow")?;
            ensure!(cend <= ctbytes, "truncated Blosc sub-stream payload");

            let dst_slice = &mut decode_target[s * neblock..(s + 1) * neblock];
            let cslice = &src[pos..cend];
            pos = cend;

            if cbytes == neblock {
                // C-Blosc stores uncompressible individual sub-streams verbatim.
                dst_slice.copy_from_slice(cslice);
            } else {
                ensure!(cbytes > 0, "empty compressed Blosc sub-stream");
                match compcode {
                    1 => {
                        let written = lz4_decompress_block(cslice, dst_slice)?;
                        ensure!(
                            written == neblock,
                            "Blosc LZ4 sub-stream decoded {written} bytes, expected {neblock}"
                        );
                    }
                    3 => decompress_zlib_exact(cslice, dst_slice)?,
                    4 => decompress_zstd_exact(cslice, dst_slice)?,
                    0 => bail!("Blosc BloscLZ inner codec is unsupported; use lz4, zlib, or zstd"),
                    2 => bail!("Blosc Snappy inner codec is unsupported; use lz4, zlib, or zstd"),
                    other => bail!("unknown Blosc inner compressor format code {other}"),
                }
            }
        }

        let final_dst = &mut out[out_offset..out_offset + bsize];
        if do_shuffle {
            byte_unshuffle(&block_scratch[..bsize], final_dst, typesize);
        } else if do_bitshuffle {
            bit_unshuffle_blosc1(&block_scratch[..bsize], final_dst, typesize);
        }
    }

    Ok(())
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
                ensure!(
                    input.len() >= 16,
                    "Blosc stream shorter than 16-byte header"
                );
                let nbytes = u32::from_le_bytes([input[4], input[5], input[6], input[7]]) as usize;
                if is_last {
                    ensure!(
                        nbytes == expected_bytes,
                        "Blosc chunk uncompressed size {nbytes} != expected {expected_bytes}"
                    );
                }
                ensure!(
                    nbytes <= MAX_DECODED_CHUNK_BYTES,
                    "Blosc chunk exceeds the limit of 1 GiB"
                );
                let mut out = vec![0u8; nbytes];
                blosc_decompress(input, &mut out)?;
                out
            }
            BytesCodec::Zstd => {
                if is_last {
                    let mut out = vec![0u8; expected_bytes];
                    decompress_zstd_exact(input, &mut out)?;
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
                    decompress_zlib_exact(input, &mut out)?;
                    out
                } else {
                    decompress_bounded_reader(ZlibDecoder::new(input), expected_bytes)?
                }
            }
            BytesCodec::Gzip => {
                let mut dec = GzDecoder::new(input);
                if is_last {
                    let mut out = vec![0u8; expected_bytes];
                    dec.read_exact(&mut out)
                        .context("Zarr gzip decompression failed or truncated")?;
                    let mut extra = [0u8; 1];
                    ensure!(
                        dec.read(&mut extra)
                            .context("Zarr gzip trailing read failed")?
                            == 0,
                        "Zarr gzip stream produced more bytes than expected"
                    );
                    out
                } else {
                    decompress_bounded_reader(dec, expected_bytes)?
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
            byte_unshuffle(&raw, &mut unshuffled, elem_size);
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

fn read_exact_at_file(file: &File, offset: u64, dst: &mut [u8]) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(dst, offset)
            .with_context(|| format!("Zarr pread failed at offset {offset} len {}", dst.len()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut pos = 0usize;
        while pos < dst.len() {
            let n = file
                .seek_read(&mut dst[pos..], offset + pos as u64)
                .with_context(|| {
                    format!("Zarr seek_read failed at offset {offset} len {}", dst.len())
                })?;
            ensure!(n > 0, "unexpected EOF reading Zarr shard");
            pos += n;
        }
        Ok(())
    }
    #[cfg(not(any(unix, windows)))]
    {
        use std::io::{Seek, SeekFrom};
        let mut clone = file
            .try_clone()
            .context("failed to clone Zarr shard file")?;
        clone.seek(SeekFrom::Start(offset))?;
        clone.read_exact(dst)?;
        Ok(())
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
        use std::{os::unix::fs::MetadataExt, time::UNIX_EPOCH};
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
        read_exact_at_file(&file, offset, &mut out)?;
        Ok(Some(out))
    }
}

struct RemoteStoreState {
    metrics: RemoteMetrics,
    invalidated: bool,
    verified_query: bool,
    range_cache: VecDeque<((String, u64, u64), Vec<u8>)>,
    /// Pinned `(strong_etag, byte_length)` per shard key for conditional `If-Match` range reads.
    shard_validators: HashMap<String, Option<(String, u64)>>,
}

struct RemoteZarrStore {
    client: Client,
    base_url: reqwest::Url,
    headers: header::HeaderMap,
    limits: RemoteLimits,
    cache_capacity: usize,
    max_concurrency: usize,
    fused_open: bool,
    fresh_remote_open: AtomicBool,
    root_meta_key: String,
    root_etag: String,
    root_byte_length: u64,
    source_id: String,
    state: Mutex<RemoteStoreState>,
}

fn parse_strong_etag(headers: &header::HeaderMap) -> Result<String> {
    let val = headers
        .get(header::ETAG)
        .context("remote Zarr resource missing required ETag header")?
        .to_str()
        .context("remote Zarr ETag header is not valid ASCII/UTF-8")?;
    ensure!(
        val.starts_with('"') && val.ends_with('"') && val.len() >= 2 && !val.starts_with("W/"),
        "remote Zarr resource requires a strong ETag (got {val})"
    );
    Ok(val.to_owned())
}

fn build_http_headers(config: &HttpOptions) -> Result<header::HeaderMap> {
    ensure!(
        config.headers.len() + config.header_env.len() <= 32,
        "too many HTTP authentication headers"
    );
    let mut headers = header::HeaderMap::new();
    let mut insert = |name: &str, value: &str| -> Result<()> {
        ensure!(
            name.len() <= 128 && value.len() <= 8192,
            "HTTP header exceeds budget"
        );
        ensure!(
            ![
                "range",
                "if-match",
                "accept-encoding",
                "host",
                "content-length",
            ]
            .contains(&name.to_ascii_lowercase().as_str()),
            "reserved HTTP header cannot be overridden"
        );
        let hname =
            header::HeaderName::from_bytes(name.as_bytes()).context("invalid HTTP header name")?;
        let hval = header::HeaderValue::from_str(value)
            .map_err(|_| anyhow!("invalid HTTP header value"))?;
        ensure!(!headers.contains_key(&hname), "duplicate HTTP header");
        headers.insert(hname, hval);
        Ok(())
    };
    for (name, value) in &config.headers {
        insert(name, value)?;
    }
    for (name, env_var) in &config.header_env {
        ensure!(
            !env_var.is_empty()
                && env_var.len() <= 128
                && env_var
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_'),
            "invalid HTTP header environment variable name"
        );
        let resolved =
            std::env::var(env_var).map_err(|_| anyhow!("required HTTP header env var missing"))?;
        insert(name, &resolved)?;
    }
    Ok(headers)
}

impl RemoteZarrStore {
    fn open_unpinned(location: &str, http: &HttpOptions) -> Result<Self> {
        ensure!(
            (1..=MAX_HTTP_REQUESTS).contains(&http.max_requests)
                && (1..=MAX_HTTP_DOWNLOAD_BYTES).contains(&http.max_download_bytes)
                && http.max_range_bytes > 0
                && http.max_range_bytes <= 8 * 1024 * 1024
                && http.timeout_seconds > 0
                && http.timeout_seconds <= 30
                && (1..=8).contains(&http.max_concurrency)
                && http.cache_bytes <= 16 * 1024 * 1024,
            "Zarr HTTP transport limits exceed supported budget"
        );
        let url = reqwest::Url::parse(location).context("invalid remote Zarr URL")?;
        ensure!(
            matches!(url.scheme(), "http" | "https"),
            "remote Zarr source must use HTTP(S)"
        );
        ensure!(
            url.scheme() == "https" || http.allow_http,
            "plain HTTP Zarr source requires explicit allow_http"
        );
        ensure!(
            url.username().is_empty() && url.password().is_none() && url.fragment().is_none(),
            "credential-bearing or fragment Zarr URLs are unsupported"
        );
        let headers = build_http_headers(http)?;
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .tcp_nodelay(true)
            .timeout(Duration::from_secs(http.timeout_seconds))
            .pool_max_idle_per_host(8)
            .pool_idle_timeout(Duration::from_secs(30))
            .build()
            .context("failed to initialize Zarr HTTP client")?;
        let limits = RemoteLimits {
            max_requests: http.max_requests,
            max_download_bytes: http.max_download_bytes,
            max_range_bytes: http.max_range_bytes,
            timeout_seconds: http.timeout_seconds,
        };
        let max_concurrency = http.max_concurrency.max(env_http_concurrency()).clamp(1, 8);
        Ok(Self {
            client,
            base_url: url,
            headers,
            limits,
            cache_capacity: http.cache_bytes,
            max_concurrency,
            fused_open: http.fused_open,
            fresh_remote_open: AtomicBool::new(http.fused_open),
            root_meta_key: String::new(),
            root_etag: String::new(),
            root_byte_length: 0,
            source_id: String::new(),
            state: Mutex::new(RemoteStoreState {
                metrics: RemoteMetrics {
                    cache_capacity_bytes: http.cache_bytes,
                    ..RemoteMetrics::default()
                },
                invalidated: false,
                verified_query: false,
                range_cache: VecDeque::new(),
                shard_validators: HashMap::new(),
            }),
        })
    }

    fn key_url(&self, rel_key: &str) -> Result<reqwest::Url> {
        validate_rel_key(rel_key)?;
        let mut url = self.base_url.clone();
        let base_path = url.path().trim_end_matches('/');
        let new_path = if base_path.is_empty() {
            format!("/{rel_key}")
        } else {
            format!("{base_path}/{rel_key}")
        };
        url.set_path(&new_path);
        Ok(url)
    }

    fn registered_identity(&self) -> RemoteIdentity {
        RemoteIdentity {
            source_id: self.source_id.clone(),
            etag: self.root_etag.clone(),
            byte_length: self.root_byte_length,
        }
    }

    fn begin_query_budget(&self, cancel: &AtomicBool) -> Result<()> {
        check_cancel(cancel)?;
        let mut st = self.state.lock().unwrap();
        ensure!(
            !st.verified_query,
            "cannot renew a budget inside a verified query"
        );
        ensure!(
            !st.invalidated,
            "remote Zarr handle invalidated by an earlier failure"
        );
        st.metrics.budget_epoch = st
            .metrics
            .budget_epoch
            .checked_add(1)
            .context("query budget epoch overflow")?;
        st.metrics.budget_requests_base = st.metrics.requests;
        st.metrics.budget_received_bytes_base = st.metrics.received_bytes;
        st.metrics.ranges.clear();
        Ok(())
    }

    fn begin_verified_query(&self, renew: bool, cancel: &AtomicBool) -> Result<()> {
        check_cancel(cancel)?;
        if renew {
            self.begin_query_budget(cancel)?;
        }
        let mut st = self.state.lock().unwrap();
        ensure!(!st.verified_query, "source already has a verified query");
        ensure!(
            !st.invalidated,
            "remote Zarr handle invalidated by an earlier failure"
        );
        st.verified_query = true;
        Ok(())
    }

    fn end_verified_query(&self, cancel: &AtomicBool) -> Result<()> {
        {
            let mut st = self.state.lock().unwrap();
            ensure!(st.verified_query, "source has no verified query");
            st.verified_query = false;
        }
        self.verify_remote_now(cancel)
    }

    fn verify_immutable(&self, cancel: &AtomicBool) -> Result<()> {
        check_cancel(cancel)?;
        {
            let st = self.state.lock().unwrap();
            ensure!(
                !st.invalidated,
                "remote Zarr handle invalidated by an earlier failure"
            );
            if st.verified_query {
                return Ok(());
            }
        }
        self.verify_remote_now(cancel)
    }

    fn verify_remote_now(&self, cancel: &AtomicBool) -> Result<()> {
        check_cancel(cancel)?;
        let url = self.key_url(&self.root_meta_key)?;
        let use_get = url.query().is_some() && self.root_byte_length > 0;
        {
            let mut st = self.state.lock().unwrap();
            ensure!(
                !st.invalidated,
                "remote Zarr handle invalidated by an earlier failure"
            );
            let qreq = st
                .metrics
                .requests
                .saturating_sub(st.metrics.budget_requests_base);
            if qreq >= self.limits.max_requests {
                st.invalidated = true;
                bail!("remote Zarr request budget exceeded");
            }
            st.metrics.requests += 1;
            if use_get {
                st.metrics.get_requests += 1;
            } else {
                st.metrics.head_requests += 1;
            }
        }

        let started = Instant::now();
        let mut req = if use_get {
            self.client
                .get(url)
                .header(header::RANGE, "bytes=0-0")
                .header(header::IF_MATCH, &self.root_etag)
        } else {
            self.client.head(url)
        };
        for (k, v) in &self.headers {
            req = req.header(k, v);
        }
        req = req.header(header::ACCEPT_ENCODING, "identity");

        let resp = match req.send() {
            Ok(r) => r,
            Err(e) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(e).context("remote Zarr verification request failed");
            }
        };
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let status = resp.status();
        let expected_code = if use_get { 206 } else { 200 };
        if status.as_u16() != expected_code {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!("remote Zarr changed or failed verification (HTTP {status})");
        }
        let etag = match parse_strong_etag(resp.headers()) {
            Ok(e) => e,
            Err(err) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.request_ms += elapsed_ms;
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(err);
            }
        };
        if etag != self.root_etag {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!(
                "remote Zarr root ETag changed since registration ({} -> {etag})",
                self.root_etag
            );
        }
        if use_get {
            let mut body = [0u8; 2];
            let n = resp.take(2).read(&mut body).unwrap_or(0);
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.received_bytes += n as u64;
            if n == 1 {
                st.metrics.accepted_bytes += 1;
            } else {
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                bail!("remote Zarr verification range response length mismatch");
            }
        } else {
            if let Some(cl) = resp
                .headers()
                .get(header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
            {
                if cl != self.root_byte_length {
                    let mut st = self.state.lock().unwrap();
                    st.metrics.request_ms += elapsed_ms;
                    st.metrics.failed_requests += 1;
                    st.invalidated = true;
                    bail!("remote Zarr root Content-Length changed since registration");
                }
            }
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
        }
        Ok(())
    }

    fn get_key_with_etag(
        &self,
        rel_key: &str,
        max_len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<(Vec<u8>, Option<String>)>> {
        check_cancel(cancel)?;
        let url = self.key_url(rel_key)?;
        let remaining_dl = {
            let mut st = self.state.lock().unwrap();
            ensure!(
                !st.invalidated,
                "remote Zarr handle invalidated by an earlier failure"
            );
            let qreq = st
                .metrics
                .requests
                .saturating_sub(st.metrics.budget_requests_base);
            if qreq >= self.limits.max_requests {
                st.invalidated = true;
                bail!("remote Zarr HTTP request budget exceeded");
            }
            let qbytes = st
                .metrics
                .received_bytes
                .saturating_sub(st.metrics.budget_received_bytes_base);
            if qbytes >= self.limits.max_download_bytes {
                st.invalidated = true;
                bail!("remote Zarr HTTP download budget exceeded");
            }
            st.metrics.requests += 1;
            st.metrics.get_requests += 1;
            self.limits.max_download_bytes - qbytes
        };

        let started = Instant::now();
        let mut req = self
            .client
            .get(url)
            .header(header::ACCEPT_ENCODING, "identity");
        for (k, v) in &self.headers {
            req = req.header(k, v);
        }

        let mut resp = match req.send() {
            Ok(r) => r,
            Err(e) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(e).with_context(|| format!("HTTP GET failed for Zarr key {rel_key}"));
            }
        };
        let status = resp.status();
        if status.as_u16() == 404 {
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            return Ok(None);
        }
        if status.as_u16() != 200 {
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!("HTTP GET for Zarr key {rel_key} returned unexpected status {status}");
        }

        let etag = parse_strong_etag(resp.headers()).ok();
        let cap_bytes = (max_len as u64).min(remaining_dl);
        if let Some(cl) = resp
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
        {
            if cl > cap_bytes {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                bail!("remote Zarr object {rel_key} ({cl} bytes) exceeds download budget");
            }
        }

        let mut body = Vec::new();
        let mut scratch = [0u8; 65_536];
        loop {
            if let Err(cancel_err) = check_cancel(cancel) {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(cancel_err);
            }
            let n = match resp.read(&mut scratch) {
                Ok(n) => n,
                Err(e) => {
                    let mut st = self.state.lock().unwrap();
                    st.metrics.failed_requests += 1;
                    st.invalidated = true;
                    return Err(e).context("HTTP body read error");
                }
            };
            if n == 0 {
                break;
            }
            if (body.len() + n) as u64 > cap_bytes {
                let mut st = self.state.lock().unwrap();
                st.metrics.received_bytes += (body.len() + n) as u64;
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                bail!("remote Zarr object {rel_key} exceeded download budget during read");
            }
            body.extend_from_slice(&scratch[..n]);
        }
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let received = body.len() as u64;
        {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.received_bytes += received;
            st.metrics.accepted_bytes += received;
            if st.metrics.ranges.len() < 1024 {
                st.metrics.ranges.push(RemoteRange {
                    offset: 0,
                    length: received,
                    accepted: true,
                });
            }
        }
        Ok(Some((body, etag)))
    }

    fn ensure_shard_validator(
        &self,
        rel_key: &str,
        cancel: &AtomicBool,
    ) -> Result<Option<(String, u64)>> {
        check_cancel(cancel)?;
        {
            let st = self.state.lock().unwrap();
            ensure!(
                !st.invalidated,
                "remote Zarr handle invalidated by an earlier failure"
            );
            if let Some(cached) = st.shard_validators.get(rel_key) {
                return Ok(cached.clone());
            }
        }

        let url = self.key_url(rel_key)?;
        {
            let mut st = self.state.lock().unwrap();
            let qreq = st
                .metrics
                .requests
                .saturating_sub(st.metrics.budget_requests_base);
            if qreq >= self.limits.max_requests {
                st.invalidated = true;
                bail!("remote Zarr HTTP request budget exceeded");
            }
            st.metrics.requests += 1;
            st.metrics.head_requests += 1;
        }

        let started = Instant::now();
        let mut req = self
            .client
            .head(url)
            .header(header::ACCEPT_ENCODING, "identity");
        for (k, v) in &self.headers {
            req = req.header(k, v);
        }
        let resp = match req.send() {
            Ok(r) => r,
            Err(e) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(e)
                    .with_context(|| format!("HTTP HEAD failed for Zarr shard {rel_key}"));
            }
        };
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let status = resp.status();
        if status.as_u16() == 404 {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.shard_validators.insert(rel_key.to_owned(), None);
            return Ok(None);
        }
        if status.as_u16() != 200 {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!("HTTP HEAD for Zarr shard {rel_key} returned {status}");
        }
        let etag = match parse_strong_etag(resp.headers()) {
            Ok(e) => e,
            Err(err) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.request_ms += elapsed_ms;
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(err);
            }
        };
        let Some(byte_len) = resp
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok())
        else {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!("remote Zarr shard {rel_key} HEAD missing Content-Length");
        };

        let mut st = self.state.lock().unwrap();
        st.metrics.request_ms += elapsed_ms;
        if st.shard_validators.len() < 4096 {
            st.shard_validators
                .insert(rel_key.to_owned(), Some((etag.clone(), byte_len)));
        }
        Ok(Some((etag, byte_len)))
    }

    fn get_key_range(
        &self,
        rel_key: &str,
        offset: u64,
        len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        check_cancel(cancel)?;
        if len == 0 {
            return Ok(Some(Vec::new()));
        }
        let Some((etag, shard_len)) = self.ensure_shard_validator(rel_key, cancel)? else {
            return Ok(None);
        };
        let end = offset
            .checked_add(len as u64)
            .context("Zarr HTTP shard range overflow")?;
        ensure!(
            end <= shard_len,
            "Zarr HTTP shard range [{offset}..{end}] exceeds shard length {shard_len}"
        );

        let mut out = Vec::with_capacity(len);
        let mut cur = offset;
        let mut rem = len as u64;
        while rem > 0 {
            let step = rem.min(self.limits.max_range_bytes);
            let piece =
                self.fetch_conditional_range(rel_key, &etag, shard_len, cur, step, cancel)?;
            out.extend_from_slice(&piece);
            cur += step;
            rem -= step;
        }
        Ok(Some(out))
    }

    fn fetch_conditional_range(
        &self,
        rel_key: &str,
        etag: &str,
        total_len: u64,
        offset: u64,
        len: u64,
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        // Check bounded range cache (exact or contained hit).
        {
            let mut st = self.state.lock().unwrap();
            ensure!(
                !st.invalidated,
                "remote Zarr handle invalidated by an earlier failure"
            );
            if let Some(pos) = st.range_cache.iter().position(|((k, co, cl), _)| {
                k == rel_key && *co <= offset && offset + len <= *co + *cl
            }) {
                let entry = st.range_cache.remove(pos).unwrap();
                let start = (offset - entry.0.1) as usize;
                let slice = entry.1[start..start + (len as usize)].to_vec();
                let exact = entry.0.1 == offset && entry.0.2 == len;
                st.range_cache.push_back(entry);
                st.metrics.cache_hits += 1;
                if !exact {
                    st.metrics.cache_contained_hits += 1;
                }
                st.metrics.cache_hit_bytes += len;
                return Ok(slice);
            }
            st.metrics.cache_misses += 1;
            let qreq = st
                .metrics
                .requests
                .saturating_sub(st.metrics.budget_requests_base);
            if qreq >= self.limits.max_requests {
                st.invalidated = true;
                bail!("remote Zarr HTTP request budget exceeded");
            }
            let qbytes = st
                .metrics
                .received_bytes
                .saturating_sub(st.metrics.budget_received_bytes_base);
            if qbytes.saturating_add(len) > self.limits.max_download_bytes {
                st.invalidated = true;
                bail!("remote Zarr HTTP download budget exceeded");
            }
            st.metrics.requests += 1;
            st.metrics.get_requests += 1;
        }

        let url = self.key_url(rel_key)?;
        let last_byte = offset + len - 1;
        let expected_content_range = format!("bytes {offset}-{last_byte}/{total_len}");
        let started = Instant::now();
        let mut req = self
            .client
            .get(url)
            .header(header::RANGE, format!("bytes={offset}-{last_byte}"))
            .header(header::IF_MATCH, etag)
            .header(header::ACCEPT_ENCODING, "identity");
        for (k, v) in &self.headers {
            req = req.header(k, v);
        }

        let mut resp = match req.send() {
            Ok(r) => r,
            Err(e) => {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(e).context("HTTP range GET failed for Zarr shard");
            }
        };
        let status = resp.status();
        if status.as_u16() != 206 {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += started.elapsed().as_secs_f64() * 1000.0;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!("remote Zarr shard range GET expected 206 Partial Content, got {status}");
        }
        let cr = resp
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if cr != expected_content_range {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += started.elapsed().as_secs_f64() * 1000.0;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!(
                "remote Zarr shard Content-Range mismatch (expected {expected_content_range}, got {cr})"
            );
        }
        if let Ok(resp_etag) = parse_strong_etag(resp.headers()) {
            if resp_etag != etag {
                let mut st = self.state.lock().unwrap();
                st.metrics.request_ms += started.elapsed().as_secs_f64() * 1000.0;
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                bail!("remote Zarr shard ETag changed mid-query");
            }
        }

        let target_len = len as usize;
        let mut buf = Vec::with_capacity(target_len);
        let mut scratch = [0u8; 65_536];
        loop {
            if let Err(cancel_err) = check_cancel(cancel) {
                let mut st = self.state.lock().unwrap();
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                return Err(cancel_err);
            }
            let n = match resp.read(&mut scratch) {
                Ok(n) => n,
                Err(e) => {
                    let mut st = self.state.lock().unwrap();
                    st.metrics.failed_requests += 1;
                    st.invalidated = true;
                    return Err(e).context("HTTP range body read failed");
                }
            };
            if n == 0 {
                break;
            }
            if buf.len() + n > target_len {
                let mut st = self.state.lock().unwrap();
                st.metrics.received_bytes += (buf.len() + n) as u64;
                st.metrics.failed_requests += 1;
                st.invalidated = true;
                bail!("remote Zarr shard range returned more bytes than requested");
            }
            buf.extend_from_slice(&scratch[..n]);
        }
        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        if buf.len() != target_len {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.received_bytes += buf.len() as u64;
            st.metrics.failed_requests += 1;
            st.invalidated = true;
            bail!(
                "remote Zarr shard range truncated (got {}, expected {target_len})",
                buf.len()
            );
        }

        {
            let mut st = self.state.lock().unwrap();
            st.metrics.request_ms += elapsed_ms;
            st.metrics.received_bytes += len;
            st.metrics.accepted_bytes += len;
            if st.metrics.ranges.len() < 1024 {
                st.metrics.ranges.push(RemoteRange {
                    offset,
                    length: len,
                    accepted: true,
                });
            }
            let charge = target_len.saturating_add(rel_key.len()).saturating_add(128);
            if charge <= self.cache_capacity {
                while st.metrics.cache_resident_bytes + charge > self.cache_capacity {
                    let Some((old_k, old_v)) = st.range_cache.pop_front() else {
                        break;
                    };
                    let old_charge = old_v
                        .len()
                        .saturating_add(old_k.0.len())
                        .saturating_add(128);
                    st.metrics.cache_resident_bytes =
                        st.metrics.cache_resident_bytes.saturating_sub(old_charge);
                    st.metrics.cache_evictions += 1;
                }
                st.range_cache
                    .push_back(((rel_key.to_owned(), offset, len), buf.clone()));
                st.metrics.cache_resident_bytes += charge;
                st.metrics.cache_peak_bytes = st
                    .metrics
                    .cache_peak_bytes
                    .max(st.metrics.cache_resident_bytes);
            }
        }
        Ok(buf)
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
            Self::Remote(s) => Ok(s
                .get_key_with_etag(rel_key, max_len, cancel)?
                .map(|(b, _)| b)),
        }
    }

    fn key_len(&self, rel_key: &str, cancel: &AtomicBool) -> Result<Option<u64>> {
        match self {
            Self::Local(s) => s.key_len(rel_key),
            Self::Remote(s) => Ok(s.ensure_shard_validator(rel_key, cancel)?.map(|(_, l)| l)),
        }
    }

    fn get_key_range(
        &self,
        rel_key: &str,
        offset: u64,
        len: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        match self {
            Self::Local(s) => s.get_key_range(rel_key, offset, len, cancel),
            Self::Remote(s) => s.get_key_range(rel_key, offset, len, cancel),
        }
    }
}

// ============================================================================
// Bounded LRU Caches for Decoded Chunks and Zarr v3 Shard Index Tables
// ============================================================================

type ChunkKey = (usize, usize, usize);

struct ChunkLruCache {
    entries: VecDeque<(ChunkKey, Arc<Vec<u8>>)>,
    resident_bytes: usize,
}

impl ChunkLruCache {
    fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            resident_bytes: 0,
        }
    }

    fn get(&mut self, key: ChunkKey) -> Option<Arc<Vec<u8>>> {
        let pos = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(pos).unwrap();
        let arc = Arc::clone(&entry.1);
        self.entries.push_back(entry);
        Some(arc)
    }

    fn insert(&mut self, key: ChunkKey, val: Arc<Vec<u8>>, limit: usize) {
        let charge = val.len().saturating_add(128);
        if charge > limit {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            let removed = self.entries.remove(pos).unwrap();
            self.resident_bytes = self
                .resident_bytes
                .saturating_sub(removed.1.len().saturating_add(128));
        }
        while self.resident_bytes + charge > limit {
            let Some(evicted) = self.entries.pop_front() else {
                break;
            };
            self.resident_bytes = self
                .resident_bytes
                .saturating_sub(evicted.1.len().saturating_add(128));
        }
        self.resident_bytes += charge;
        self.entries.push_back((key, val));
    }
}

struct ShardIndexLruCache {
    entries: VecDeque<(ChunkKey, Arc<Vec<(u64, u64)>>)>,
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

    fn get(&mut self, key: ChunkKey) -> Option<Arc<Vec<(u64, u64)>>> {
        let pos = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(pos).unwrap();
        let arc = Arc::clone(&entry.1);
        self.entries.push_back(entry);
        Some(arc)
    }

    fn insert(&mut self, key: ChunkKey, val: Arc<Vec<(u64, u64)>>) {
        let charge = val.len().saturating_mul(16).saturating_add(128);
        if charge > self.limit {
            return;
        }
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            let removed = self.entries.remove(pos).unwrap();
            self.resident_bytes = self
                .resident_bytes
                .saturating_sub(removed.1.len().saturating_mul(16).saturating_add(128));
        }
        while self.resident_bytes + charge > self.limit {
            let Some(evicted) = self.entries.pop_front() else {
                break;
            };
            self.resident_bytes = self
                .resident_bytes
                .saturating_sub(evicted.1.len().saturating_mul(16).saturating_add(128));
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
    dim_names: Option<Vec<String>>,
    array_attrs: Map<String, Value>,
    root_attrs: Map<String, Value>,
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

    let dim_names = array_attrs
        .get("_ARRAY_DIMENSIONS")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .map(|v| v.as_str().map(ToOwned::to_owned))
                .collect::<Option<Vec<_>>>()
        });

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
        dim_names,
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

    let dim_names = obj
        .get("dimension_names")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .map(|v| v.as_str().map(ToOwned::to_owned))
                .collect::<Option<Vec<_>>>()
        });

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
        dim_names,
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

fn extract_crs_from_attrs(attrs: &Map<String, Value>) -> Result<Option<String>> {
    if let Some(crs_obj) = attrs.get("_CRS").and_then(Value::as_object) {
        if let Some(wkt) = crs_obj.get("wkt").and_then(Value::as_str) {
            if !wkt.trim().is_empty() {
                return Ok(Some(normalize_crs_label(wkt)));
            }
        }
        if let Some(url) = crs_obj.get("url").and_then(Value::as_str) {
            if !url.trim().is_empty() {
                return Ok(Some(normalize_crs_label(url)));
            }
        }
        if let Some(pjson) = crs_obj.get("projjson") {
            if pjson.is_object() {
                let s = serde_json::to_string(pjson)?;
                return Ok(Some(normalize_crs_label(&s)));
            } else if let Some(s) = pjson.as_str() {
                if !s.trim().is_empty() {
                    return Ok(Some(normalize_crs_label(s)));
                }
            }
        }
        if let Some(code) = crs_obj.get("epsg").and_then(Value::as_u64) {
            return Ok(Some(normalize_crs_label(&format!("EPSG:{code}"))));
        }
    }

    if let Some(epsg_val) = attrs.get("proj:epsg").or_else(|| attrs.get("epsg")) {
        if let Some(code) = epsg_val.as_u64() {
            return Ok(Some(normalize_crs_label(&format!("EPSG:{code}"))));
        }
        if let Some(s) = epsg_val.as_str() {
            let t = s.trim();
            if !t.is_empty() {
                let label = if t.bytes().all(|b| b.is_ascii_digit()) {
                    format!("EPSG:{t}")
                } else {
                    t.to_owned()
                };
                return Ok(Some(normalize_crs_label(&label)));
            }
        }
    }

    if let Some(code_str) = attrs.get("proj:code").and_then(Value::as_str) {
        if !code_str.trim().is_empty() {
            return Ok(Some(normalize_crs_label(code_str)));
        }
    }

    for key in ["crs_wkt", "proj:wkt2", "wkt", "crs"] {
        if let Some(s) = attrs.get(key).and_then(Value::as_str) {
            let t = s.trim();
            if !t.is_empty() {
                return Ok(Some(normalize_crs_label(t)));
            }
        }
    }

    if let Some(pjson) = attrs.get("proj:projjson") {
        if pjson.is_object() {
            let s = serde_json::to_string(pjson)?;
            return Ok(Some(normalize_crs_label(&s)));
        }
    }

    // `spatial_ref` in `.zattrs`: string WKT/EPSG when inline (as opposed to `"grid_mapping": "spatial_ref"`).
    if let Some(sr) = attrs.get("spatial_ref").and_then(Value::as_str) {
        let t = sr.trim();
        if t.contains('[') || t.contains(':') || t.starts_with('+') {
            return Ok(Some(normalize_crs_label(t)));
        }
    }

    Ok(None)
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
    canonical_crs(trimmed).unwrap_or_else(|| trimmed.to_owned())
}

fn merge_resolved_crs(embedded: Option<String>, explicit: Option<&str>) -> Result<String> {
    match (embedded, explicit) {
        (Some(emb), Some(exp)) => {
            let exp_norm = normalize_crs_label(exp);
            ensure!(
                !exp_norm.is_empty() && exp_norm.len() <= 4096,
                "explicit source CRS exceeds budget"
            );
            match crs_equivalent(&emb, &exp_norm) {
                Some(true) => Ok(emb),
                Some(false) => bail!(
                    "explicit source CRS ({exp_norm}) conflicts with embedded Zarr CRS ({emb})"
                ),
                None => {
                    ensure!(
                        emb == exp_norm,
                        "explicit source CRS ({exp_norm}) conflicts with embedded Zarr CRS ({emb})"
                    );
                    Ok(emb)
                }
            }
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
    ) -> Result<Vec<f64>> {
        check_cancel(cancel)?;
        let cells = self.chunk_len.min(self.len - index * self.chunk_len);
        let key = join_prefix_key(&self.name, &self.key_encoding.encode(&[index]));
        let Some(encoded) = backend.get_key(&key, MAX_DECODED_CHUNK_BYTES, cancel)? else {
            return Ok(vec![self.fill * self.scale + self.offset; cells]);
        };
        let layout = self.value_type.layout();
        let decoded = decode_leaf_chunk(&encoded, &[self.chunk_len], layout, &self.pipeline)?;
        Ok(decoded
            .chunks_exact(layout.byte_width())
            .take(cells)
            .map(|bytes| self.value_type.read(bytes) * self.scale + self.offset)
            .collect())
    }

    fn read_all(&self, backend: &ZarrBackend, cancel: &AtomicBool) -> Result<Vec<f64>> {
        ensure!(
            self.len <= 10_000_000,
            "1D coordinate array length exceeds 10,000,000 budget"
        );
        let mut values = Vec::with_capacity(self.len);
        for index in 0..self.len.div_ceil(self.chunk_len) {
            values.extend(self.read_chunk(backend, index, cancel)?);
        }
        Ok(values)
    }

    /// The first and the last coordinate.
    fn read_ends(&self, backend: &ZarrBackend, cancel: &AtomicBool) -> Result<(f64, f64)> {
        let first = self.read_chunk(backend, 0, cancel)?;
        let last_index = (self.len - 1) / self.chunk_len;
        let end = |values: &[f64]| *values.last().expect("a coordinate chunk has values");
        if last_index == 0 {
            return Ok((first[0], end(&first)));
        }
        Ok((
            first[0],
            end(&self.read_chunk(backend, last_index, cancel)?),
        ))
    }
}

/// Check a stored transform against the coordinate variables of the raster's own dimensions, and
/// return the names of those that confirm it.
///
/// xarray carries attributes along when it slices, flips or coarsens, so a stored `GeoTransform` can
/// describe another raster, while coordinates always follow the data. They may name the centers of
/// the cells or their first corners, so this only settles which cells they belong to.
fn check_transform_against_coordinates(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    transform: &[f64; 6],
    cancel: &AtomicBool,
) -> Result<Vec<String>> {
    let Some([.., y_dim, x_dim]) = parsed.dim_names.as_deref() else {
        return Ok(Vec::new());
    };
    // Only variables in the same group label this array, and a rotated grid cannot have any.
    let north_up = transform[2] == 0.0 && transform[4] == 0.0;
    if parsed.array_prefix.is_empty() || !north_up || transform[1] * transform[5] == 0.0 {
        return Ok(Vec::new());
    }
    /// The coordinate that names one cell, and where it lies in that cell according to the
    /// transform: 0 for the first corner, 0.5 for the center.
    struct Label {
        variable: String,
        cell: String,
        coordinate: f64,
        center: f64,
        position: f64,
        tolerance: f64,
    }
    let group = parsed.array_prefix.rsplit_once('/').map_or("", |g| g.0);
    let mut labels = Vec::new();
    let mut names = Vec::new();
    let mut only_numbered = true;
    for (dim, axis, cells, origin, step) in [
        (x_dim, "column", parsed.width, transform[0], transform[1]),
        (y_dim, "row", parsed.height, transform[3], transform[5]),
    ] {
        let name = join_prefix_key(group, dim);
        if validate_rel_key(&name).is_err() {
            continue;
        }
        let Some((doc, attrs)) =
            load_coordinate_metadata(backend, cons_v2, cons_v3, parsed.zarr_format, &name, cancel)?
        else {
            continue;
        };
        // A variable that is not readable here, such as text, cannot contradict the transform.
        let Ok(Some(array)) =
            CoordinateArray::parse(parsed.zarr_format, &name, &doc, &attrs, cells)
        else {
            continue;
        };
        let (first, last) = array.read_ends(backend, cancel)?;
        if !first.is_finite() || !last.is_finite() {
            continue;
        }
        let rounding = match array.value_type {
            CoordinateType::Raster(RawScalarType::Float32) => f64::from(f32::EPSILON),
            _ => f64::EPSILON,
        };
        for (index, coordinate) in [(0, first), (cells - 1, last)] {
            only_numbered &= coordinate == index as f64;
            labels.push(Label {
                variable: name.clone(),
                cell: format!("{axis} {index}"),
                coordinate,
                center: origin + (index as f64 + 0.5) * step,
                position: (coordinate - origin) / step - index as f64,
                tolerance: 0.1 + (coordinate.abs().max(origin.abs()) * rounding / step).abs(),
            });
        }
        names.push(name);
    }
    // Cells that are simply numbered have no location to compare.
    if only_numbered {
        return Ok(Vec::new());
    }
    let all_at = |position: f64| {
        labels
            .iter()
            .all(|label| (label.position - position).abs() <= label.tolerance)
    };
    if all_at(0.5) || all_at(0.0) {
        return Ok(names);
    }
    let distance = |label: &Label| (label.position - 0.5).abs();
    let worst = labels
        .iter()
        .max_by(|a, b| distance(a).total_cmp(&distance(b)))
        .expect("without labels all cells count as numbered");
    bail!(
        "Zarr transform does not match the coordinates: it puts the center of {} at {}, but '{}' \
         says {}. The transform probably describes another raster, as it does after slicing with \
         xarray. Write it again (rioxarray: `ds.rio.write_transform()`) or remove it to use the \
         coordinates",
        worst.cell,
        worst.center,
        worst.variable,
        worst.coordinate
    )
}

fn affine_from_1d_centers(xs: &[f64], ys: &[f64]) -> Result<[f64; 6]> {
    ensure!(
        xs.len() >= 2 && ys.len() >= 2,
        "1D coordinate georeferencing without explicit GeoTransform requires width >= 2 and height >= 2"
    );
    ensure!(
        xs.iter().all(|v| v.is_finite()) && ys.iter().all(|v| v.is_finite()),
        "1D Zarr coordinate array contains non-finite values"
    );
    let dx = (xs[xs.len() - 1] - xs[0]) / ((xs.len() - 1) as f64);
    let dy = (ys[ys.len() - 1] - ys[0]) / ((ys.len() - 1) as f64);
    ensure!(
        dx.is_finite() && dy.is_finite() && dx != 0.0 && dy != 0.0,
        "degenerate 1D Zarr coordinate step"
    );
    let tol_x = dx.abs() * 1e-5;
    for (i, &x) in xs.iter().enumerate() {
        let expected = xs[0] + (i as f64) * dx;
        ensure!(
            (x - expected).abs() <= tol_x,
            "irregular/non-uniform X coordinate spacing in Zarr coordinate array at index {i}"
        );
    }
    let tol_y = dy.abs() * 1e-5;
    for (j, &y) in ys.iter().enumerate() {
        let expected = ys[0] + (j as f64) * dy;
        ensure!(
            (y - expected).abs() <= tol_y,
            "irregular/non-uniform Y coordinate spacing in Zarr coordinate array at index {j}"
        );
    }
    Ok([xs[0] - 0.5 * dx, dx, 0.0, ys[0] - 0.5 * dy, 0.0, dy])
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
    large_chunks: LargeChunks,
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
        let is_remote =
            spec.location.starts_with("https://") || spec.location.starts_with("http://");

        let (mut backend, mut root_meta_bytes) = if is_remote {
            let remote = RemoteZarrStore::open_unpinned(&spec.location, &spec.http)?;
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
        let (parsed, consolidated_v2, consolidated_v3, pinned_key, pinned_etag) =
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
                let etag = pinned_etag.ok_or_else(|| {
                    anyhow!("remote Zarr metadata key '{pinned_key}' requires a strong ETag")
                })?;
                let meta_len = root_meta_bytes.len() as u64;
                if let Some(id) = &spec.identity {
                    ensure!(
                        id.byte_length == meta_len,
                        "remote Zarr root metadata length ({meta_len}) does not match identity ({})",
                        id.byte_length
                    );
                    if let Some(exp_etag) = &id.etag {
                        ensure!(
                            &etag == exp_etag,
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
                remote.root_meta_key = pinned_key;
                remote.root_etag = etag.clone();
                remote.root_byte_length = meta_len;
                let id = format!(
                    "remote-zarr-etag:{}:{}",
                    sha256_hex(etag.as_bytes()),
                    meta_len
                );
                remote.source_id = id.clone();
                id
            }
        };

        // Resolve CRS and affine geotransform (from array attrs, grid_mapping `spatial_ref` node,
        // root group attrs, or 1D uniform coordinate arrays `x`/`lon` and `y`/`lat`).
        let (transform, embedded_crs, coord_receipt) = resolve_georeferencing(
            &backend,
            &parsed,
            consolidated_v2.as_ref(),
            consolidated_v3.as_ref(),
            cancel,
        )?;
        let crs = merge_resolved_crs(embedded_crs, spec.crs.as_deref())?;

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
            chunk_cache: Mutex::new(ChunkLruCache::new()),
            large_chunks: LargeChunks::default(),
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
            ZarrBackend::Remote(r) => (r.limits.max_range_bytes as usize).saturating_add(65_536),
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
        let cache_limit = MAX_DECODED_CACHE_BYTES.min(max_bytes);
        let mut io_calls = 0usize;
        let mut reused = 0usize;
        let mut arcs: Vec<Arc<Vec<u8>>> = Vec::with_capacity(bands.len());

        for &bi in bands {
            ensure!(bi < self.mapping.len(), "band index out of range");
            let phys_band = self.mapping[bi];
            let bchunk = if self.is_3d {
                phys_band / self.chunk_b
            } else {
                0
            };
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
        let effective_limit = cache_limit.min(MAX_DECODED_CACHE_BYTES);
        let key = (band_chunk_idx, ty, tx);
        let bytes = self.decoded_chunk_bytes();
        if self.large_chunks.are_shared(bytes) {
            let mut calls = 0;
            let (chunk, decoded) = self.large_chunks.get(key.into(), bytes, cancel, || {
                let (chunk, io_calls) = self.decode_chunk(key, cancel)?;
                calls = io_calls;
                self.ensure_chunk_unchanged(key)?;
                Ok(chunk.unwrap_or_else(|| self.empty_chunk()))
            })?;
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

    /// Read and decode a chunk, which is `None` if it is not stored. Also returns the number of
    /// reads.
    fn decode_chunk(
        &self,
        key: ChunkKey,
        cancel: &AtomicBool,
    ) -> Result<(Option<Arc<Vec<u8>>>, usize)> {
        if let Some(sharding) = &self.sharding {
            return self.decode_sharded_inner_chunk(sharding, key, cancel);
        }
        let file = self.chunk_file_key(key);
        let Some(encoded) = self
            .backend
            .get_key(&file, MAX_DECODED_CHUNK_BYTES, cancel)?
        else {
            return Ok((None, 0));
        };
        let shape = [self.chunk_b, self.tile_h, self.tile_w];
        let shape = &shape[usize::from(!self.is_3d)..];
        let chunk = decode_leaf_chunk(&encoded, shape, self.scalar_type, &self.leaf_pipeline)?;
        Ok((Some(Arc::new(chunk)), 1))
    }

    fn decode_sharded_inner_chunk(
        &self,
        sharding: &ShardingPlan,
        (band_chunk_idx, ty, tx): ChunkKey,
        cancel: &AtomicBool,
    ) -> Result<(Option<Arc<Vec<u8>>>, usize)> {
        let (shard_key_tuple, shard_coords, inner_linear_idx) = if self.is_3d {
            let cps_b = sharding.chunks_per_shard[0];
            let cps_y = sharding.chunks_per_shard[1];
            let cps_x = sharding.chunks_per_shard[2];
            let sb = band_chunk_idx / cps_b;
            let sy = ty / cps_y;
            let sx = tx / cps_x;
            let ib = band_chunk_idx % cps_b;
            let iy = ty % cps_y;
            let ix = tx % cps_x;
            let lin = (ib * cps_y + iy) * cps_x + ix;
            ((sb, sy, sx), vec![sb, sy, sx], lin)
        } else {
            let cps_y = sharding.chunks_per_shard[0];
            let cps_x = sharding.chunks_per_shard[1];
            let sy = ty / cps_y;
            let sx = tx / cps_x;
            let iy = ty % cps_y;
            let ix = tx % cps_x;
            let lin = iy * cps_x + ix;
            ((0, sy, sx), vec![sy, sx], lin)
        };

        let shard_rel_key =
            join_prefix_key(&self.array_prefix, &self.key_encoding.encode(&shard_coords));

        let inner_shape = &sharding.inner_chunk_shape;

        // If the entire shard is wrapped in an outer bytes->bytes codec (rare), decode the outer
        // shard once and slice the inner chunk directly.
        if !sharding.outer_bytes_codecs.is_empty() {
            let Some(outer_enc) =
                self.backend
                    .get_key(&shard_rel_key, MAX_DECODED_CHUNK_BYTES, cancel)?
            else {
                return Ok((None, 0));
            };
            let mut shard_bytes = outer_enc;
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
                        ensure!(shard_bytes.len() >= 16, "truncated outer Blosc shard");
                        let nb = u32::from_le_bytes([
                            shard_bytes[4],
                            shard_bytes[5],
                            shard_bytes[6],
                            shard_bytes[7],
                        ]) as usize;
                        ensure!(nb <= MAX_DECODED_CHUNK_BYTES, "outer Blosc shard too large");
                        let mut out = vec![0u8; nb];
                        blosc_decompress(&shard_bytes, &mut out)?;
                        out
                    }
                };
            }
            ensure!(
                shard_bytes.len() >= sharding.index_encoded_bytes,
                "Zarr v3 shard shorter than index table"
            );
            let idx_slice = if sharding.index_at_start {
                &shard_bytes[..sharding.index_encoded_bytes]
            } else {
                &shard_bytes[shard_bytes.len() - sharding.index_encoded_bytes..]
            };
            let table = parse_shard_index_table(sharding, idx_slice)?;
            let (off, nbytes) = table[inner_linear_idx];
            if off == u64::MAX && nbytes == u64::MAX {
                return Ok((None, 1));
            }
            let end = off
                .checked_add(nbytes)
                .context("shard inner chunk range overflow")?;
            ensure!(
                end <= shard_bytes.len() as u64,
                "shard inner chunk range exceeds shard size"
            );
            let inner_enc = &shard_bytes[off as usize..end as usize];
            let decoded = decode_leaf_chunk(
                inner_enc,
                inner_shape,
                self.scalar_type,
                &sharding.inner_pipeline,
            )?;
            return Ok((Some(Arc::new(decoded)), 1));
        }

        // Fast random-access shard path: cache the compact `(offset, nbytes)` table and fetch
        // ONLY the requested inner chunk's exact byte range!
        let mut io_calls = 0usize;
        let index_table = if let Some(cached) =
            self.shard_index_cache.lock().unwrap().get(shard_key_tuple)
        {
            cached
        } else {
            let Some(shard_len) = self.backend.key_len(&shard_rel_key, cancel)? else {
                return Ok((None, 0));
            };
            ensure!(
                shard_len >= sharding.index_encoded_bytes as u64,
                "Zarr v3 shard {shard_rel_key} ({shard_len} bytes) shorter than index ({} bytes)",
                sharding.index_encoded_bytes
            );
            let idx_offset = if sharding.index_at_start {
                0
            } else {
                shard_len - (sharding.index_encoded_bytes as u64)
            };
            let Some(idx_bytes) = self.backend.get_key_range(
                &shard_rel_key,
                idx_offset,
                sharding.index_encoded_bytes,
                cancel,
            )?
            else {
                return Ok((None, 0));
            };
            io_calls += 1;
            let parsed_table = Arc::new(parse_shard_index_table(sharding, &idx_bytes)?);
            self.shard_index_cache
                .lock()
                .unwrap()
                .insert(shard_key_tuple, Arc::clone(&parsed_table));
            parsed_table
        };

        let (offset, nbytes) = *index_table
            .get(inner_linear_idx)
            .context("shard inner chunk index out of bounds")?;
        if offset == u64::MAX && nbytes == u64::MAX {
            return Ok((None, io_calls));
        }
        let nbytes_usize =
            usize::try_from(nbytes).context("shard inner chunk byte count overflow")?;
        ensure!(
            nbytes_usize <= MAX_DECODED_CHUNK_BYTES,
            "encoded shard inner chunk ({nbytes_usize} bytes) exceeds the limit of 1 GiB"
        );
        let Some(inner_enc) =
            self.backend
                .get_key_range(&shard_rel_key, offset, nbytes_usize, cancel)?
        else {
            bail!("Zarr v3 shard {shard_rel_key} disappeared during inner chunk read");
        };
        io_calls += 1;
        let decoded = decode_leaf_chunk(
            &inner_enc,
            inner_shape,
            self.scalar_type,
            &sharding.inner_pipeline,
        )?;
        Ok((Some(Arc::new(decoded)), io_calls))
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

fn read_metadata_candidate(
    backend: &ZarrBackend,
    rel_key: &str,
    cancel: &AtomicBool,
) -> Result<Option<(Vec<u8>, Option<String>)>> {
    match backend {
        ZarrBackend::Local(s) => Ok(s
            .get_key(rel_key, MAX_METADATA_JSON_BYTES, cancel)?
            .map(|b| (b, None))),
        ZarrBackend::Remote(r) => r.get_key_with_etag(rel_key, MAX_METADATA_JSON_BYTES, cancel),
    }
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
    Option<String>,
)> {
    // 1. Try Zarr v2 consolidated `.zmetadata` first (1 HTTP GET for entire hierarchy!).
    if let Some((bytes, etag)) = read_metadata_candidate(backend, ".zmetadata", cancel)? {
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
        return Ok((parsed, Some(meta_map), None, ".zmetadata".to_owned(), etag));
    }

    // 2. Try Zarr v3 `zarr.json` at root.
    if let Some((bytes, etag)) = read_metadata_candidate(backend, "zarr.json", cancel)? {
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
            return Ok((parsed, None, None, "zarr.json".to_owned(), etag));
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
        return Ok((parsed, None, cons_v3, "zarr.json".to_owned(), etag));
    }

    // 3. Try Zarr v2 `.zarray` directly at root.
    if let Some((bytes, etag)) = read_metadata_candidate(backend, ".zarray", cancel)? {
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
        return Ok((parsed, None, None, ".zarray".to_owned(), etag));
    }

    // 4. Try Zarr v2 `.zgroup` at root + `variable` (or local auto-discovery).
    if let Some((bytes, etag)) = read_metadata_candidate(backend, ".zgroup", cancel)? {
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
        return Ok((parsed, None, None, ".zgroup".to_owned(), etag));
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

fn resolve_georeferencing(
    backend: &ZarrBackend,
    parsed: &ParsedZarrArray,
    cons_v2: Option<&Map<String, Value>>,
    cons_v3: Option<&Map<String, Value>>,
    cancel: &AtomicBool,
) -> Result<([f64; 6], Option<String>, Value)> {
    let mut transform = extract_transform_from_attrs(&parsed.array_attrs)?;
    let mut crs = extract_crs_from_attrs(&parsed.array_attrs)?;

    // Inspect CF `grid_mapping` target node (e.g. `"spatial_ref"` or `"crs"`), plus standard
    // `"spatial_ref"` node when the array lives inside a Zarr group.
    let mut gm_candidates = Vec::new();
    if let Some(gm) = parsed
        .array_attrs
        .get("grid_mapping")
        .and_then(Value::as_str)
    {
        let gm_clean = gm.split(':').next().unwrap_or(gm).trim();
        if !gm_clean.is_empty() {
            gm_candidates.push(gm_clean.to_owned());
        }
    }
    if !parsed.array_prefix.is_empty() && !gm_candidates.iter().any(|c| c == "spatial_ref") {
        gm_candidates.push("spatial_ref".to_owned());
    }

    for gm_name in gm_candidates {
        if let Some(gm_attrs) = load_auxiliary_node_attrs(
            backend,
            parsed.zarr_format,
            &gm_name,
            cons_v2,
            cons_v3,
            cancel,
        )? {
            if transform.is_none() {
                transform = extract_transform_from_attrs(&gm_attrs)?;
            }
            if crs.is_none() {
                crs = extract_crs_from_attrs(&gm_attrs)?;
            }
        }
    }

    // Also inspect root group attributes when the array is nested inside a group.
    if !parsed.array_prefix.is_empty() {
        if transform.is_none() {
            transform = extract_transform_from_attrs(&parsed.root_attrs)?;
        }
        if crs.is_none() {
            crs = extract_crs_from_attrs(&parsed.root_attrs)?;
        }
    }

    let mut coord_receipt = Value::Null;
    if let Some(stored) = &transform {
        let names =
            check_transform_against_coordinates(backend, parsed, cons_v2, cons_v3, stored, cancel)?;
        if !names.is_empty() {
            coord_receipt = json!({"transform_confirmed_by": names});
        }
    } else if !parsed.array_prefix.is_empty() {
        // Attempt 1D coordinate array discovery (`x`/`lon`/`longitude` and `y`/`lat`/`latitude`).
        let mut y_names = Vec::new();
        let mut x_names = Vec::new();
        if let Some(dims) = &parsed.dim_names {
            if dims.len() >= 2 {
                y_names.push(dims[dims.len() - 2].clone());
                x_names.push(dims[dims.len() - 1].clone());
            }
        }
        for fallback_y in ["y", "lat", "latitude", "Y"] {
            if !y_names.iter().any(|s| s == fallback_y) {
                y_names.push(fallback_y.to_owned());
            }
        }
        for fallback_x in ["x", "lon", "longitude", "X"] {
            if !x_names.iter().any(|s| s == fallback_x) {
                x_names.push(fallback_x.to_owned());
            }
        }

        let find = |names: &[String], cells: usize| -> Result<Option<(String, Vec<f64>)>> {
            for name in names {
                let Some((doc, attrs)) = load_coordinate_metadata(
                    backend,
                    cons_v2,
                    cons_v3,
                    parsed.zarr_format,
                    name,
                    cancel,
                )?
                else {
                    continue;
                };
                let array = CoordinateArray::parse(parsed.zarr_format, name, &doc, &attrs, cells)?;
                if let Some(array) = array {
                    return Ok(Some((name.clone(), array.read_all(backend, cancel)?)));
                }
            }
            Ok(None)
        };
        let xs_found = find(&x_names, parsed.width)?;
        let ys_found = find(&y_names, parsed.height)?;

        if let (Some((x_axis, xs)), Some((y_axis, ys))) = (xs_found, ys_found) {
            let derived = affine_from_1d_centers(&xs, &ys)?;
            transform = Some(derived);
            coord_receipt = json!({
                "x_coordinate": x_axis,
                "y_coordinate": y_axis,
                "uniform_centers_verified": true,
            });
        }
    }

    let final_transform = transform.context(
        "Zarr dataset lacks affine geotransform metadata (GeoTransform, proj:transform, or uniform 1D x/y coordinate arrays)",
    )?;
    Ok((final_transform, crs, coord_receipt))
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
        let uncancelled = AtomicBool::new(false);
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.verify_immutable(&uncancelled),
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
            if r.fused_open && r.fresh_remote_open.swap(false, Ordering::AcqRel) {
                return Ok(());
            }
        }
        self.verify_immutable()
    }

    fn begin_query_budget(&self) -> Result<()> {
        let uncancelled = AtomicBool::new(false);
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.begin_query_budget(&uncancelled),
        }
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        let uncancelled = AtomicBool::new(false);
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.begin_verified_query(renew, &uncancelled),
        }
    }

    fn end_verified_query(&self) -> Result<()> {
        let uncancelled = AtomicBool::new(false);
        match &self.backend {
            ZarrBackend::Local(s) => s.verify_unchanged(),
            ZarrBackend::Remote(r) => r.end_verified_query(&uncancelled),
        }
    }

    fn registered_http_identity(&self) -> Option<RemoteIdentity> {
        match &self.backend {
            ZarrBackend::Remote(r) => Some(r.registered_identity()),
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
        let extra_remote_cache = match &self.backend {
            ZarrBackend::Remote(r) => r.cache_capacity.saturating_sub(8 * 1024 * 1024),
            ZarrBackend::Local(_) => 0,
        };
        NATIVE_SOURCE_RETAINED_BYTES.saturating_add(extra_remote_cache)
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
            let plane_off = band_in_chunk * plane_bytes;
            let dst = &mut out_bands[out_i].samples_le;

            for ty in ty0..=ty1 {
                for tx in tx0..=tx1 {
                    check_cancel(cancel)?;
                    let (chunk, hit, calls) =
                        self.read_or_cache_leaf_chunk(band_chunk_idx, ty, tx, cache_limit, cancel)?;
                    io_calls += calls;
                    if hit {
                        reused += 1;
                    }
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
            }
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

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.tile_w, self.tile_h))
    }

    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.tile_w, self.scan_rows()))
    }

    fn begin_scan(&self) {
        self.large_chunks.begin_query();
    }

    fn end_scan(&self) {
        self.large_chunks.end_query();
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
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let rows = self.scan_rows();
        let (ty, first) = (tile_y * rows / self.tile_h, tile_y * rows % self.tile_h);
        let rows = first..first + rows;
        self.visit_rows([tile_x, ty], rows, bands, max_bytes, cancel, visitor)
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
        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            return Ok(Some(NativeTileReduction::empty(&recipe, bands.len())));
        }

        let per_chunk_bytes = self.decoded_chunk_bytes();
        let worker_scratch = per_chunk_bytes.saturating_mul(2).max(1);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let mut effective_workers = threads.min(max_workers).max(1);
        if let ZarrBackend::Remote(r) = &self.backend {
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
            let total_jobs = tasks.len() * bands.len();
            let partial = parallel::map_indexed(effective_workers, total_jobs, cancel, |job| {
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
            })?;

            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut cache_hits = 0usize;
            let mut cache_misses = 0usize;
            let mut io_calls = 0usize;
            let mut decoded_bytes = 0u64;
            let mut read_decode_ms = 0.0f64;
            let mut aggregation_ms = 0.0f64;
            let mut max_res = 0usize;

            // Merge strictly in canonical task index order 0..total_jobs (`0.00e+00` 1-thread vs N-thread parity).
            for (band_pos, acc, rms, ams, hit, calls, dlen) in partial {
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
            }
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
        let partial = parallel::map_indexed(effective_workers, tasks.len(), cancel, |task_idx| {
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
        })?;

        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut cache_hits = 0usize;
        let mut cache_misses = 0usize;
        let mut io_calls = 0usize;
        let mut decoded_bytes = 0u64;
        let mut read_decode_ms = 0.0f64;
        let mut aggregation_ms = 0.0f64;
        let mut max_res = 0usize;

        for (band_accs, rms, ams, h, m, calls, db, mr) in partial {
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
        }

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
        if let ZarrBackend::Remote(r) = &self.backend {
            effective_workers = effective_workers.min(r.max_concurrency).max(1);
        }
        let cache_limit = MAX_DECODED_CACHE_BYTES.min(max_bytes);

        let mut total_io_calls = 0usize;
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;

        if effective_workers <= 1 || groups.len() * bands.len() < 2 {
            for &((pty, ptx), ref win_indices) in &groups {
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
            return Ok(Some(NativeBatchReduction {
                raster_io_calls: total_io_calls,
                read_decode_ms: total_read_ms,
                reduction_ms: total_red_ms,
                raw_band_cell_visits: visits_per_band * (bands.len() as u64),
            }));
        }

        // Parallel multi-core batch execution with canonical group-order merge (`0.00e+00` parity).
        let recipe = Recipe::new(options);
        let partial = parallel::map_indexed(effective_workers, groups.len(), cancel, |gi| {
            let &((pty, ptx), ref win_indices) = &groups[gi];
            let mut zone_accs: BTreeMap<usize, Vec<Acc>> = BTreeMap::new();
            for &wi in win_indices {
                for sel in &tiles[wi].selections {
                    zone_accs
                        .entry(sel.zone)
                        .or_insert_with(|| (0..bands.len()).map(|_| Acc::new(&recipe)).collect());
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
                for &wi in win_indices {
                    let w = &tiles[wi];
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
    use std::{io::Write, net::TcpListener, thread};

    /// Real C-Blosc 1.21.5 compressed test vectors for `[f32; 64]` (`i * 1.5 - 10.0` for `i in 0..64`):
    /// 1) `NOSPLIT` + LZ4 + byte-shuffle (`flags = 0x31`)
    const CBLOSC_LZ4_SHUF_64F: &[u8] = &[
        2, 1, 49, 4, 0, 1, 0, 0, 0, 1, 0, 0, 125, 0, 0, 0, 20, 0, 0, 0, 101, 0, 0, 0, 31, 0, 1, 0,
        108, 247, 66, 32, 8, 224, 176, 128, 32, 128, 0, 0, 96, 160, 208, 0, 24, 48, 72, 96, 120,
        136, 148, 160, 172, 184, 196, 208, 220, 232, 244, 0, 6, 12, 18, 24, 30, 36, 42, 48, 54, 60,
        66, 72, 78, 84, 90, 96, 102, 108, 114, 120, 126, 130, 133, 136, 139, 142, 145, 148, 151,
        154, 157, 160, 163, 166, 169, 193, 193, 192, 192, 192, 192, 191, 63, 64, 64, 64, 64, 65,
        65, 65, 65, 65, 5, 0, 31, 66, 1, 0, 11, 80, 66, 66, 66, 66, 66,
    ];
    /// 2) `SPLIT` + LZ4 + byte-shuffle (`flags = 0x21`, 4 split sub-streams including per-stream memcpy!)
    const CBLOSC_LZ4_SPLIT_SHUF_64F: &[u8] = &[
        2, 1, 33, 4, 0, 1, 0, 0, 0, 1, 0, 0, 154, 0, 0, 0, 20, 0, 0, 0, 11, 0, 0, 0, 31, 0, 1, 0,
        39, 80, 0, 0, 0, 0, 0, 11, 0, 0, 0, 31, 0, 1, 0, 39, 80, 0, 0, 0, 0, 0, 64, 0, 0, 0, 32, 8,
        224, 176, 128, 32, 128, 0, 0, 96, 160, 208, 0, 24, 48, 72, 96, 120, 136, 148, 160, 172,
        184, 196, 208, 220, 232, 244, 0, 6, 12, 18, 24, 30, 36, 42, 48, 54, 60, 66, 72, 78, 84, 90,
        96, 102, 108, 114, 120, 126, 130, 133, 136, 139, 142, 145, 148, 151, 154, 157, 160, 163,
        166, 169, 32, 0, 0, 0, 247, 2, 193, 193, 192, 192, 192, 192, 191, 63, 64, 64, 64, 64, 65,
        65, 65, 65, 65, 5, 0, 31, 66, 1, 0, 11, 80, 66, 66, 66, 66, 66,
    ];
    /// 3) `NOSPLIT` + LZ4 + bit-shuffle (`flags = 0x34`)
    const CBLOSC_LZ4_BITSHUF_64F: &[u8] = &[
        2, 1, 52, 4, 0, 1, 0, 0, 0, 1, 0, 0, 138, 0, 0, 0, 20, 0, 0, 0, 114, 0, 0, 0, 31, 0, 1, 0,
        114, 240, 47, 168, 170, 0, 0, 0, 160, 170, 170, 102, 102, 0, 0, 168, 106, 102, 102, 74, 75,
        2, 160, 102, 70, 75, 75, 115, 140, 8, 104, 74, 139, 115, 140, 131, 15, 45, 70, 115, 12,
        124, 240, 3, 240, 4, 138, 131, 15, 128, 255, 3, 0, 92, 12, 252, 15, 0, 0, 252, 255, 195,
        240, 255, 15, 195, 0, 195, 192, 0, 0, 240, 255, 255, 255, 255, 192, 0, 0, 0, 16, 0, 1, 2,
        0, 17, 192, 6, 0, 6, 8, 0, 240, 1, 63, 255, 255, 255, 255, 255, 255, 255, 127, 0, 0, 0, 0,
        0, 0, 0,
    ];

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

    /// Encode a C-Blosc v1 container with byte-shuffle + split LZ4 streams.
    fn encode_blosc_lz4_shuffled(raw: &[u8], typesize: usize) -> Vec<u8> {
        assert!(raw.len() % typesize == 0);
        let nelems = raw.len() / typesize;
        let mut shuffled = vec![0u8; raw.len()];
        for k in 0..nelems {
            for p in 0..typesize {
                shuffled[p * nelems + k] = raw[k * typesize + p];
            }
        }
        let mut body = Vec::new();
        for p in 0..typesize {
            let plane = &shuffled[p * nelems..(p + 1) * nelems];
            let lz4 = encode_lz4_block(plane);
            if lz4.len() < nelems {
                body.extend_from_slice(&(lz4.len() as u32).to_le_bytes());
                body.extend_from_slice(&lz4);
            } else {
                body.extend_from_slice(&(nelems as u32).to_le_bytes());
                body.extend_from_slice(plane);
            }
        }
        let ctbytes = 20 + body.len();
        let mut out = Vec::with_capacity(ctbytes);
        out.push(2); // version
        out.push(1); // versionlz
        out.push((1u8 << 5) | BLOSC_DOSHUFFLE); // compcode=1 (LZ4), split, byte-shuffle
        out.push(typesize as u8);
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&(ctbytes as u32).to_le_bytes());
        out.extend_from_slice(&20u32.to_le_bytes()); // bstarts[0] = 20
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
    fn blosc_v1_matches_upstream_cblosc_vectors_across_split_nosplit_and_bitshuffle() {
        let expected: Vec<u8> = (0..64)
            .flat_map(|i| ((i as f32) * 1.5 - 10.0).to_le_bytes())
            .collect();

        for (label, payload) in [
            ("nosplit_byteshuffle", CBLOSC_LZ4_SHUF_64F),
            ("split_byteshuffle", CBLOSC_LZ4_SPLIT_SHUF_64F),
            ("nosplit_bitshuffle", CBLOSC_LZ4_BITSHUF_64F),
        ] {
            let mut decoded = vec![0u8; expected.len()];
            blosc_decompress(payload, &mut decoded).expect(label);
            assert_eq!(decoded, expected, "Blosc mismatch for {label}");
        }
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
                    let start: usize = s_str.parse().unwrap();
                    let end: usize = e_str.parse().unwrap();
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
