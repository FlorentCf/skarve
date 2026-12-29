//! Pure-Rust parallel zero-copy GeoTIFF / COG reader and native-tile executor.
//!
//! Bypasses GDAL's single-threaded C++ block cache, `f64`/mask copies, and `/vsi`
//! probe overhead for standard north-up GeoTIFF and Cloud Optimized GeoTIFF sources
//! (Classic TIFF & BigTIFF, tiled & stripped, Band & Pixel interleave, Uncompressed,
//! Deflate via `libdeflate` or `zlib-rs`, LZW via `weezl`, ZSTD via `zstd` or `ruzstd`,
//! PackBits, and Predictors 1/2/3), with internal and external masks, alpha bands, the scale,
//! offset and NoData of each band, `.aux.xml` files and world files. Anything else is
//! [`Unsupported`], so that `open_source` falls back to GDAL if this build has it.
use super::*;
use crate::{
    aggregate::{Acc, Options, Recipe},
    decompress::{Codec, fill},
    downloads::Downloads,
    gdal_metadata::{self, Notes},
    geotiff_crs::{GeoKeys, find_crs},
    model::{Grid, Raster, check_cancel},
    open_files::OpenFile,
    packed_samples::{Packed, nearest_half},
    parallel,
    shared_chunks::{LARGE_CHUNK_BYTES, MAX_CHUNK_BYTES, SharedChunks, part_rows},
    source::{
        Ahead, BandMetadata, Chunks, Counted, MAX_BANDS, NativeBatchReduction, NativeBatchTile,
        NativeTileReduction, NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow,
        RawRasterMetadata, RawScalarType, RawWindow, ReadMetrics, SourceSpec, Wanted, WindowSource,
        described_bytes, enough_for, nodata_as_stored,
    },
    together::Together,
    typed_reduce::{TypedBandView, hiding, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    fs::File,
    io::Read,
    ops::Range,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, atomic::AtomicBool},
    time::{Duration, Instant},
};

const TAG_NEW_SUBFILE_TYPE: u16 = 254;
const TAG_IMAGE_WIDTH: u16 = 256;
const TAG_IMAGE_LENGTH: u16 = 257;
const TAG_BITS_PER_SAMPLE: u16 = 258;
const TAG_COMPRESSION: u16 = 259;
const TAG_FILL_ORDER: u16 = 266;
const TAG_STRIP_OFFSETS: u16 = 273;
const TAG_SAMPLES_PER_PIXEL: u16 = 277;
const TAG_ROWS_PER_STRIP: u16 = 278;
const TAG_STRIP_BYTE_COUNTS: u16 = 279;
const TAG_PLANAR_CONFIGURATION: u16 = 284;
const TAG_PREDICTOR: u16 = 317;
const TAG_TILE_WIDTH: u16 = 322;
const TAG_TILE_LENGTH: u16 = 323;
const TAG_TILE_OFFSETS: u16 = 324;
const TAG_TILE_BYTE_COUNTS: u16 = 325;
const TAG_EXTRA_SAMPLES: u16 = 338;
const TAG_SAMPLE_FORMAT: u16 = 339;
const TAG_MODEL_PIXEL_SCALE: u16 = 33550;
const TAG_MODEL_TIEPOINT: u16 = 33922;
const TAG_MODEL_TRANSFORMATION: u16 = 34264;
const TAG_GEO_KEY_DIRECTORY: u16 = 34735;
const TAG_GEO_DOUBLE_PARAMS: u16 = 34736;
const TAG_GEO_ASCII_PARAMS: u16 = 34737;
const TAG_GDAL_METADATA: u16 = 42112;
const TAG_GDAL_NODATA: u16 = 42113;

const MAX_IFDS_TO_SCAN: usize = 4096;
const MAX_TAG_ARRAY_BYTES: usize = 32 * 1024 * 1024;
/// Most entries that the tables of the chunks can have after large ones were divided.
const MAX_PARTS: usize = 1 << 22;

/// Why this reader cannot read a raster. GDAL may still be able to.
#[derive(Debug)]
pub(crate) struct Unsupported(String);

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unsupported {}

macro_rules! unsupported {
    ($($reason:tt)*) => {{
        let reason = format!($($reason)*);
        let reason = format!("{reason}, which needs a build of Skarve with GDAL");
        return Err(Unsupported(reason).into());
    }};
}

const UNUSUAL_HEADER: &str = "the raster has an unusual TIFF header";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Endian {
    Little,
    Big,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compression {
    None,
    Lzw,
    Deflate,
    PackBits,
    Zstd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Predictor {
    None,
    Horizontal,
    FloatingPoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanarConfig {
    Pixel,
    Band,
}

#[derive(Clone, Debug)]
struct TiffLayout {
    endian: Endian,
    width: usize,
    height: usize,
    samples_per_pixel: usize,
    /// Type of the numbers in decoded chunks.
    scalar_type: RawScalarType,
    /// How the file has them, if differently.
    packed: Option<Packed>,
    compression: Compression,
    predictor: Predictor,
    planar: PlanarConfig,
    is_tiled: bool,
    tile_w: usize,
    tile_h: usize,
    tiles_x: usize,
    tiles_y: usize,
    tile_offsets: Vec<u64>,
    tile_byte_counts: Vec<u64>,
    cog_leader_bytes: u64,
    cog_trailer_bytes: u64,
    file_len: u64,
}

impl TiffLayout {
    #[inline]
    fn tile_index(&self, band: usize, ty: usize, tx: usize) -> usize {
        match self.planar {
            PlanarConfig::Pixel => ty * self.tiles_x + tx,
            PlanarConfig::Band => band * (self.tiles_x * self.tiles_y) + ty * self.tiles_x + tx,
        }
    }

    #[inline]
    fn samples_in_chunk(&self) -> usize {
        match self.planar {
            PlanarConfig::Pixel => self.samples_per_pixel,
            PlanarConfig::Band => 1,
        }
    }

    #[inline]
    fn chunk_rows(&self, ty: usize) -> usize {
        if self.is_tiled {
            self.tile_h
        } else {
            self.tile_h
                .min(self.height.saturating_sub(ty * self.tile_h))
        }
    }

    #[inline]
    fn expected_decoded_bytes(&self, ty: usize) -> usize {
        self.chunk_rows(ty) * self.row_bytes()
    }

    /// Bytes of a decoded row of a chunk.
    fn row_bytes(&self) -> usize {
        self.tile_w * self.samples_in_chunk() * self.scalar_type.byte_width()
    }

    /// Bytes of the same row in the file, apart from compression.
    fn stored_row_bytes(&self) -> usize {
        let samples = self.tile_w * self.samples_in_chunk();
        self.packed
            .map_or_else(|| self.row_bytes(), |packed| packed.row_bytes(samples))
    }

    /// The band and the place in the grid of chunks that belong to the number of a chunk. For
    /// chunks with all bands, this is the first band.
    fn place(&self, chunk: usize) -> [usize; 3] {
        let plane = self.tiles_x * self.tiles_y;
        let place = chunk % plane;
        [chunk / plane, place / self.tiles_x, place % self.tiles_x]
    }

    /// The number of missing values in decoded chunks, and in a file with 64-bit integers.
    fn parse_nodata(&self, text: &str) -> Result<(f64, Option<i128>)> {
        let Some(number) = parse_gdal_nodata(text) else {
            unsupported!("the NoData value {text:?} is not a number");
        };
        Ok(match self.packed {
            Some(Packed::Int64 | Packed::UInt64) => {
                let rounded = (number.fract() == 0.).then_some(number as i128);
                match text.trim().parse().ok().or(rounded) {
                    // Values that a Float64 cannot hold are decoded as NaN.
                    Some(whole) if whole as f64 as i128 != whole => (f64::NAN, Some(whole)),
                    whole => (number, whole),
                }
            }
            Some(Packed::Half) => (nearest_half(number), None),
            _ => (nodata_as_stored(number, self.scalar_type), None),
        })
    }

    /// Chunks of cloud-optimized files can have their size before and their last bytes after them.
    /// If these are read as well, neighbors can be read at once.
    fn find_cog_frames(&mut self, has_leader: bool, has_trailer: bool) {
        let chunks = self.tile_offsets.iter().zip(&self.tile_byte_counts);
        let chunks = chunks.filter(|(_, bytes)| **bytes > 0);
        if chunks.clone().any(|(start, _)| *start < 4) {
            return;
        }
        (self.cog_leader_bytes, self.cog_trailer_bytes) = match (has_leader, has_trailer) {
            (true, true) => (4, 4),
            (true, false) => (4, 0),
            _ => {
                let ends = chunks.clone().map(|(start, bytes)| start + bytes);
                let gaps = ends.zip(chunks.skip(1));
                let mut gaps = gaps.map(|(end, (start, _))| start.checked_sub(end));
                if gaps.clone().any(|gap| gap == Some(8)) {
                    (4, 4)
                } else if gaps.any(|gap| gap == Some(4)) {
                    (4, 0)
                } else {
                    (0, 0)
                }
            }
        };
    }

    /// Rows of the tiles that a scan uses. Large chunks are used in parts.
    fn scan_rows(&self) -> usize {
        if self.expected_decoded_bytes(0) <= LARGE_CHUNK_BYTES {
            return self.tile_h;
        }
        let only_one = !self.is_tiled && self.tiles_y == 1;
        part_rows(self.tile_w, self.tile_h, only_one)
    }

    /// Rows of a chunk that is not compressed can be read without the others. So a large one is
    /// treated as several chunks, such as a single strip that holds the whole raster.
    fn divide_plain_chunks(&mut self) {
        let (rows, stored) = (self.scan_rows(), self.tile_h);
        if self.compression != Compression::None || rows == stored {
            return;
        }
        let planes = match self.planar {
            PlanarConfig::Pixel => 1,
            PlanarConfig::Band => self.samples_per_pixel,
        };
        let tiles_y = self.height.div_ceil(rows);
        let count = (planes.checked_mul(tiles_y)).and_then(|n| n.checked_mul(self.tiles_x));
        let is_short = |(i, &bytes): (usize, &u64)| {
            let [_, ty, _] = self.place(i);
            bytes != 0 && bytes < (self.chunk_rows(ty) * self.stored_row_bytes()) as u64
        };
        if count.is_none_or(|n| n > MAX_PARTS)
            || self.tile_byte_counts.iter().enumerate().any(is_short)
        {
            return;
        }
        let part_bytes = (rows * self.stored_row_bytes()) as u64;
        let (mut offsets, mut counts) = (Vec::new(), Vec::new());
        for plane in 0..planes {
            for ty in 0..tiles_y {
                let (chunk, part) = (ty * rows / stored, (ty * rows % stored / rows) as u64);
                for tx in 0..self.tiles_x {
                    let chunk = self.tile_index(plane, chunk, tx);
                    let bytes = self.tile_byte_counts[chunk];
                    offsets.push(self.tile_offsets[chunk] + part * part_bytes);
                    counts.push(bytes.saturating_sub(part * part_bytes).min(part_bytes));
                }
            }
        }
        (self.tile_offsets, self.tile_byte_counts) = (offsets, counts);
        (self.tile_h, self.tiles_y) = (rows, tiles_y);
        (self.cog_leader_bytes, self.cog_trailer_bytes) = (0, 0);
    }
}

// ============================================================================
// Compression that no library handles for all files
// ============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
struct TiffLzwEntry {
    /// First up to 8 decoded bytes in little-endian order (`inline as u8` is the first byte).
    inline: u64,
    off: u32,
    len: u16,
    _pad: u16,
}

thread_local! {
    static TL_LZW_TABLE: RefCell<Box<[TiffLzwEntry; 4096]>> = RefCell::new({
        let mut tbl = Box::new(
            [TiffLzwEntry {
                inline: 0,
                off: 0,
                len: 0,
                _pad: 0,
            }; 4096],
        );
        for (i, slot) in tbl[..256].iter_mut().enumerate() {
            slot.inline = i as u64;
            slot.len = 1;
        }
        tbl
    });
}

fn decompress_lzw_into(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    TL_LZW_TABLE.with(|cell| decompress_lzw_with_table(src, dst, &mut cell.borrow_mut()))
}

fn decompress_lzw_with_table(
    src: &[u8],
    dst: &mut [u8],
    table: &mut [TiffLzwEntry; 4096],
) -> Result<usize> {
    const CLEAR: u16 = 256;
    const EOI: u16 = 257;

    let dst_len = dst.len();
    if dst_len == 0 {
        return Ok(0);
    }
    ensure!(
        dst_len <= u32::MAX as usize,
        "GeoTIFF LZW chunk exceeds 4 GiB"
    );

    let mut bit_buf: u64 = 0;
    let mut bits_in_buf: u32 = 0;
    let mut in_pos: usize = 0;
    let mut out_pos: usize = 0;

    let mut code_size: u32 = 9;
    let mut next_code: u16 = 258;
    let mut switch_at: u16 = 511;
    let mut has_prev = false;
    let mut prev_off: u32 = 0;
    let mut prev_len: u16 = 0;
    let mut prev_inline: u64 = 0;

    'outer: while out_pos + 16 <= dst_len && in_pos + 8 <= src.len() {
        if !has_prev {
            if bits_in_buf < 12 {
                let w = u64::from_be_bytes(src[in_pos..in_pos + 8].try_into().unwrap()) >> 16;
                bit_buf |= w << (16 - bits_in_buf);
                bits_in_buf += 48;
                in_pos += 6;
            }
            let code = (bit_buf >> (64 - code_size)) as u16;
            bit_buf <<= code_size;
            bits_in_buf -= code_size;
            if code == CLEAR {
                code_size = 9;
                next_code = 258;
                switch_at = 511;
                continue;
            }
            if code == EOI {
                return Ok(out_pos);
            }
            if code >= CLEAR {
                bail!("GeoTIFF LZW decode failed: invalid initial code {code}");
            }
            let b = code as u8;
            dst[out_pos] = b;
            prev_off = out_pos as u32;
            prev_len = 1;
            prev_inline = b as u64;
            has_prev = true;
            out_pos += 1;
            continue;
        }

        // Steady-state hot loop: `has_prev == true` is invariant.
        // Table entries 0..256 hold literals with `len == 1`; entries 256/257 hold `len == 0`.
        while out_pos + 16 <= dst_len && in_pos + 8 <= src.len() {
            if bits_in_buf < 12 {
                let w = u64::from_be_bytes(src[in_pos..in_pos + 8].try_into().unwrap()) >> 16;
                bit_buf |= w << (16 - bits_in_buf);
                bits_in_buf += 48;
                in_pos += 6;
            }
            let code = (bit_buf >> (64 - code_size)) as u16;
            bit_buf <<= code_size;
            bits_in_buf -= code_size;

            if code < next_code {
                let entry = table[(code & 0x0FFF) as usize];
                let len = entry.len as usize;
                if len == 0 {
                    if code == CLEAR {
                        code_size = 9;
                        next_code = 258;
                        switch_at = 511;
                        has_prev = false;
                        continue 'outer;
                    }
                    return Ok(out_pos);
                }
                let cur_off = out_pos as u32;
                let cur_inline = entry.inline;
                if len <= 8 {
                    dst[out_pos..out_pos + 8].copy_from_slice(&cur_inline.to_le_bytes());
                    out_pos += len;
                } else if len <= 16 {
                    let src_off = (entry.off as usize + 8).min(dst_len - 8);
                    let hi: [u8; 8] = dst[src_off..src_off + 8].try_into().unwrap();
                    dst[out_pos..out_pos + 8].copy_from_slice(&cur_inline.to_le_bytes());
                    dst[out_pos + 8..out_pos + 16].copy_from_slice(&hi);
                    out_pos += len;
                } else {
                    let src_off = entry.off as usize;
                    let copy_len = len.min(dst_len - out_pos);
                    dst.copy_within(src_off..src_off + copy_len, out_pos);
                    out_pos += copy_len;
                }
                if next_code < 4096 {
                    let cur_first = cur_inline as u8;
                    let new_inline = if prev_len < 8 {
                        prev_inline | ((cur_first as u64) << (prev_len << 3))
                    } else {
                        prev_inline
                    };
                    table[(next_code & 0x0FFF) as usize] = TiffLzwEntry {
                        inline: new_inline,
                        off: prev_off,
                        len: prev_len + 1,
                        _pad: 0,
                    };
                    next_code += 1;
                    if next_code == switch_at && code_size < 12 {
                        code_size += 1;
                        switch_at = (1u16 << code_size) - 1;
                    }
                }
                prev_off = cur_off;
                prev_len = entry.len;
                prev_inline = cur_inline;
                continue;
            }

            if code != next_code || next_code >= 4096 {
                bail!("GeoTIFF LZW decode failed: invalid code {code}");
            }
            let cur_off = out_pos as u32;
            let plen = prev_len as usize;
            let cur_first = prev_inline as u8;
            let cur_len = prev_len + 1;
            let new_inline = if prev_len < 8 {
                prev_inline | ((cur_first as u64) << (prev_len << 3))
            } else {
                prev_inline
            };
            if cur_len <= 8 {
                dst[out_pos..out_pos + 8].copy_from_slice(&new_inline.to_le_bytes());
                out_pos += cur_len as usize;
            } else {
                let poff = prev_off as usize;
                let avail = dst_len - out_pos;
                if avail > plen {
                    dst.copy_within(poff..poff + plen, out_pos);
                    dst[out_pos + plen] = cur_first;
                    out_pos += plen + 1;
                } else {
                    dst.copy_within(poff..poff + avail, out_pos);
                    out_pos += avail;
                }
            }
            table[(next_code & 0x0FFF) as usize] = TiffLzwEntry {
                inline: new_inline,
                off: prev_off,
                len: cur_len,
                _pad: 0,
            };
            next_code += 1;
            if next_code == switch_at && code_size < 12 {
                code_size += 1;
                switch_at = (1u16 << code_size) - 1;
            }
            prev_off = cur_off;
            prev_len = cur_len;
            prev_inline = new_inline;
        }
    }

    while out_pos < dst_len {
        if bits_in_buf <= 32 {
            if in_pos + 4 <= src.len() {
                let w = u32::from_be_bytes([
                    src[in_pos],
                    src[in_pos + 1],
                    src[in_pos + 2],
                    src[in_pos + 3],
                ]) as u64;
                bit_buf |= w << (32 - bits_in_buf);
                bits_in_buf += 32;
                in_pos += 4;
            } else {
                while in_pos < src.len() {
                    bit_buf |= (src[in_pos] as u64) << (56 - bits_in_buf);
                    bits_in_buf += 8;
                    in_pos += 1;
                }
            }
        }
        if bits_in_buf < code_size {
            bail!("GeoTIFF LZW stream truncated");
        }
        let code = (bit_buf >> (64 - code_size)) as u16;
        bit_buf <<= code_size;
        bits_in_buf -= code_size;

        if code == CLEAR {
            code_size = 9;
            next_code = 258;
            switch_at = 511;
            has_prev = false;
            continue;
        }
        if code == EOI {
            return Ok(out_pos);
        }

        if !has_prev {
            ensure!(
                code < CLEAR,
                "GeoTIFF LZW decode failed: invalid initial code {code}"
            );
            let b = code as u8;
            dst[out_pos] = b;
            prev_off = out_pos as u32;
            prev_len = 1;
            prev_inline = b as u64;
            has_prev = true;
            out_pos += 1;
            continue;
        }

        let cur_off = out_pos as u32;
        let cur_len: u16;
        let cur_inline: u64;

        if code < CLEAR {
            let b = code as u8;
            dst[out_pos] = b;
            cur_len = 1;
            cur_inline = b as u64;
            out_pos += 1;
        } else if code < next_code {
            let entry = table[(code & 0x0FFF) as usize];
            let len = entry.len as usize;
            cur_inline = entry.inline;
            cur_len = entry.len;
            let avail = dst_len - out_pos;
            let copy_len = len.min(avail);
            if len <= 8 {
                dst[out_pos..out_pos + copy_len]
                    .copy_from_slice(&cur_inline.to_le_bytes()[..copy_len]);
                out_pos += copy_len;
            } else {
                let src_off = entry.off as usize;
                dst.copy_within(src_off..src_off + copy_len, out_pos);
                out_pos += copy_len;
            }
        } else if code == next_code && next_code < 4096 {
            let plen = prev_len as usize;
            let cur_first = prev_inline as u8;
            cur_len = prev_len + 1;
            cur_inline = if prev_len < 8 {
                prev_inline | ((cur_first as u64) << (prev_len << 3))
            } else {
                prev_inline
            };
            let avail = dst_len - out_pos;
            if cur_len <= 8 {
                let copy_len = (cur_len as usize).min(avail);
                dst[out_pos..out_pos + copy_len]
                    .copy_from_slice(&cur_inline.to_le_bytes()[..copy_len]);
                out_pos += copy_len;
            } else {
                let poff = prev_off as usize;
                if avail > plen {
                    dst.copy_within(poff..poff + plen, out_pos);
                    dst[out_pos + plen] = cur_first;
                    out_pos += plen + 1;
                } else {
                    dst.copy_within(poff..poff + avail, out_pos);
                    out_pos += avail;
                }
            }
        } else {
            bail!("GeoTIFF LZW decode failed: invalid code {code}");
        }

        if next_code < 4096 {
            let cur_first = cur_inline as u8;
            let new_inline = if prev_len < 8 {
                prev_inline | ((cur_first as u64) << (prev_len << 3))
            } else {
                prev_inline
            };
            table[(next_code & 0x0FFF) as usize] = TiffLzwEntry {
                inline: new_inline,
                off: prev_off,
                len: prev_len + 1,
                _pad: 0,
            };
            next_code += 1;
            if next_code == switch_at && code_size < 12 {
                code_size += 1;
                switch_at = (1u16 << code_size) - 1;
            }
        }

        prev_off = cur_off;
        prev_len = cur_len;
        prev_inline = cur_inline;
    }
    Ok(out_pos)
}

fn decompress_packbits_into(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    let mut si = 0usize;
    let mut di = 0usize;
    while si < src.len() && di < dst.len() {
        let n = src[si] as i8;
        si += 1;
        if n >= 0 {
            let count = (n as usize) + 1;
            ensure!(
                si + count <= src.len() && di + count <= dst.len(),
                "GeoTIFF PackBits literal run out of bounds"
            );
            dst[di..di + count].copy_from_slice(&src[si..si + count]);
            si += count;
            di += count;
        } else if n != -128 {
            let count = (-(n as isize) + 1) as usize;
            ensure!(
                si < src.len() && di + count <= dst.len(),
                "GeoTIFF PackBits repeat run out of bounds"
            );
            let val = src[si];
            si += 1;
            dst[di..di + count].fill(val);
            di += count;
        }
    }
    Ok(di)
}

// ============================================================================
// SIMD-friendly TIFF Predictor decoding & Endianness normalization to LE
// ============================================================================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn prefix_sum_bytes_ssse3(row: &mut [u8]) {
    use std::arch::x86_64::*;
    let len = row.len();
    let ptr = row.as_mut_ptr();
    let mut carry = _mm_setzero_si128();
    let bcast15 = _mm_set1_epi8(15);
    let mut i = 0usize;
    while i + 16 <= len {
        let mut v = unsafe { _mm_loadu_si128(ptr.add(i).cast()) };
        v = _mm_add_epi8(v, _mm_slli_si128::<1>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<2>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<4>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<8>(v));
        v = _mm_add_epi8(v, carry);
        unsafe { _mm_storeu_si128(ptr.add(i).cast(), v) };
        carry = _mm_shuffle_epi8(v, bcast15);
        i += 16;
    }
    if i < len {
        let mut acc = if i > 0 { row[i - 1] } else { 0u8 };
        for b in &mut row[i..] {
            acc = acc.wrapping_add(*b);
            *b = acc;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn prefix_sum_bytes_sse2(row: &mut [u8]) {
    use std::arch::x86_64::*;
    let len = row.len();
    let ptr = row.as_mut_ptr();
    let mut carry = _mm_setzero_si128();
    let mut i = 0usize;
    while i + 16 <= len {
        let mut v = unsafe { _mm_loadu_si128(ptr.add(i).cast()) };
        v = _mm_add_epi8(v, _mm_slli_si128::<1>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<2>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<4>(v));
        v = _mm_add_epi8(v, _mm_slli_si128::<8>(v));
        v = _mm_add_epi8(v, carry);
        unsafe { _mm_storeu_si128(ptr.add(i).cast(), v) };
        let last = ((_mm_extract_epi16::<7>(v) >> 8) & 0xFF) as i8;
        carry = _mm_set1_epi8(last);
        i += 16;
    }
    if i < len {
        let mut acc = if i > 0 { row[i - 1] } else { 0u8 };
        for b in &mut row[i..] {
            acc = acc.wrapping_add(*b);
            *b = acc;
        }
    }
}

#[inline]
pub(crate) fn prefix_sum_bytes_stride1(row: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    {
        if row.len() >= 32 {
            if is_x86_feature_detected!("ssse3") {
                unsafe { prefix_sum_bytes_ssse3(row) };
                return;
            }
            unsafe { prefix_sum_bytes_sse2(row) };
            return;
        }
    }
    let mut acc = 0u8;
    for b in row.iter_mut() {
        acc = acc.wrapping_add(*b);
        *b = acc;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn unshuffle_4_planes_avx2(b0: &[u8], b1: &[u8], b2: &[u8], b3: &[u8], dst: &mut [u8]) {
    use std::arch::x86_64::*;
    let samples = b0.len();
    let mut k = 0usize;
    let dptr = dst.as_mut_ptr();
    while k + 32 <= samples {
        let v0 = unsafe { _mm256_loadu_si256(b0.as_ptr().add(k).cast()) };
        let v1 = unsafe { _mm256_loadu_si256(b1.as_ptr().add(k).cast()) };
        let v2 = unsafe { _mm256_loadu_si256(b2.as_ptr().add(k).cast()) };
        let v3 = unsafe { _mm256_loadu_si256(b3.as_ptr().add(k).cast()) };
        let lo01 = _mm256_unpacklo_epi8(v0, v1);
        let hi01 = _mm256_unpackhi_epi8(v0, v1);
        let lo23 = _mm256_unpacklo_epi8(v2, v3);
        let hi23 = _mm256_unpackhi_epi8(v2, v3);
        let t0 = _mm256_unpacklo_epi16(lo01, lo23);
        let t1 = _mm256_unpackhi_epi16(lo01, lo23);
        let t2 = _mm256_unpacklo_epi16(hi01, hi23);
        let t3 = _mm256_unpackhi_epi16(hi01, hi23);
        let out0 = _mm256_permute2x128_si256::<0x20>(t0, t1);
        let out1 = _mm256_permute2x128_si256::<0x20>(t2, t3);
        let out2 = _mm256_permute2x128_si256::<0x31>(t0, t1);
        let out3 = _mm256_permute2x128_si256::<0x31>(t2, t3);
        let base = k * 4;
        unsafe {
            _mm256_storeu_si256(dptr.add(base).cast(), out0);
            _mm256_storeu_si256(dptr.add(base + 32).cast(), out1);
            _mm256_storeu_si256(dptr.add(base + 64).cast(), out2);
            _mm256_storeu_si256(dptr.add(base + 96).cast(), out3);
        }
        k += 32;
    }
    if k < samples {
        unsafe {
            unshuffle_4_planes_sse2(&b0[k..], &b1[k..], &b2[k..], &b3[k..], &mut dst[k * 4..])
        };
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn unshuffle_4_planes_sse2(b0: &[u8], b1: &[u8], b2: &[u8], b3: &[u8], dst: &mut [u8]) {
    use std::arch::x86_64::*;
    let samples = b0.len();
    let mut k = 0usize;
    let dptr = dst.as_mut_ptr();
    while k + 16 <= samples {
        let v0 = unsafe { _mm_loadu_si128(b0.as_ptr().add(k).cast()) };
        let v1 = unsafe { _mm_loadu_si128(b1.as_ptr().add(k).cast()) };
        let v2 = unsafe { _mm_loadu_si128(b2.as_ptr().add(k).cast()) };
        let v3 = unsafe { _mm_loadu_si128(b3.as_ptr().add(k).cast()) };
        let lo01 = _mm_unpacklo_epi8(v0, v1);
        let hi01 = _mm_unpackhi_epi8(v0, v1);
        let lo23 = _mm_unpacklo_epi8(v2, v3);
        let hi23 = _mm_unpackhi_epi8(v2, v3);
        let out0 = _mm_unpacklo_epi16(lo01, lo23);
        let out1 = _mm_unpackhi_epi16(lo01, lo23);
        let out2 = _mm_unpacklo_epi16(hi01, hi23);
        let out3 = _mm_unpackhi_epi16(hi01, hi23);
        let base = k * 4;
        unsafe {
            _mm_storeu_si128(dptr.add(base).cast(), out0);
            _mm_storeu_si128(dptr.add(base + 16).cast(), out1);
            _mm_storeu_si128(dptr.add(base + 32).cast(), out2);
            _mm_storeu_si128(dptr.add(base + 48).cast(), out3);
        }
        k += 16;
    }
    while k < samples {
        let idx = k * 4;
        dst[idx] = b0[k];
        dst[idx + 1] = b1[k];
        dst[idx + 2] = b2[k];
        dst[idx + 3] = b3[k];
        k += 1;
    }
}

/// Interleave 4 byte planes `(b0, b1, b2, b3)` into contiguous 4-byte elements
/// `[b0[k], b1[k], b2[k], b3[k]]` using AVX2 -> SSE2 -> unrolled scalar.
#[inline]
pub(crate) fn unshuffle_4_planes(b0: &[u8], b1: &[u8], b2: &[u8], b3: &[u8], dst: &mut [u8]) {
    let samples = b0.len();
    debug_assert_eq!(b1.len(), samples);
    debug_assert_eq!(b2.len(), samples);
    debug_assert_eq!(b3.len(), samples);
    debug_assert!(dst.len() >= samples * 4);
    #[cfg(target_arch = "x86_64")]
    {
        if samples >= 32 && is_x86_feature_detected!("avx2") {
            unsafe { unshuffle_4_planes_avx2(b0, b1, b2, b3, dst) };
            return;
        }
        unsafe { unshuffle_4_planes_sse2(b0, b1, b2, b3, dst) };
        return;
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        let mut k = 0usize;
        while k + 8 <= samples {
            for j in 0..8 {
                let idx = (k + j) * 4;
                dst[idx] = b0[k + j];
                dst[idx + 1] = b1[k + j];
                dst[idx + 2] = b2[k + j];
                dst[idx + 3] = b3[k + j];
            }
            k += 8;
        }
        while k < samples {
            let idx = k * 4;
            dst[idx] = b0[k];
            dst[idx + 1] = b1[k];
            dst[idx + 2] = b2[k];
            dst[idx + 3] = b3[k];
            k += 1;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn unshuffle_2_planes_sse2(b0: &[u8], b1: &[u8], dst: &mut [u8]) {
    use std::arch::x86_64::*;
    let samples = b0.len();
    let mut k = 0usize;
    let dptr = dst.as_mut_ptr();
    while k + 16 <= samples {
        let v0 = unsafe { _mm_loadu_si128(b0.as_ptr().add(k).cast()) };
        let v1 = unsafe { _mm_loadu_si128(b1.as_ptr().add(k).cast()) };
        let out0 = _mm_unpacklo_epi8(v0, v1);
        let out1 = _mm_unpackhi_epi8(v0, v1);
        let base = k * 2;
        unsafe {
            _mm_storeu_si128(dptr.add(base).cast(), out0);
            _mm_storeu_si128(dptr.add(base + 16).cast(), out1);
        }
        k += 16;
    }
    while k < samples {
        let idx = k * 2;
        dst[idx] = b0[k];
        dst[idx + 1] = b1[k];
        k += 1;
    }
}

/// Interleave 2 byte planes `(b0, b1)` into contiguous 2-byte elements `[b0[k], b1[k]]`.
#[inline]
pub(crate) fn unshuffle_2_planes(b0: &[u8], b1: &[u8], dst: &mut [u8]) {
    let samples = b0.len();
    debug_assert_eq!(b1.len(), samples);
    debug_assert!(dst.len() >= samples * 2);
    #[cfg(target_arch = "x86_64")]
    {
        unsafe { unshuffle_2_planes_sse2(b0, b1, dst) };
        return;
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        for k in 0..samples {
            let idx = k * 2;
            dst[idx] = b0[k];
            dst[idx + 1] = b1[k];
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn prefix_sum_and_unshuffle_4_row_ssse3(
    r0: &[u8],
    r1: &[u8],
    r2: &[u8],
    r3: &[u8],
    dst: &mut [u8],
) {
    use std::arch::x86_64::*;
    let width = r0.len();
    let bcast15 = _mm_set1_epi8(15);
    let mut c0 = _mm_setzero_si128();
    let mut c1 = _mm_setzero_si128();
    let mut c2 = _mm_setzero_si128();
    let mut c3 = _mm_setzero_si128();
    let dptr = dst.as_mut_ptr();
    let mut k = 0usize;
    while k + 16 <= width {
        let mut v0 = unsafe { _mm_loadu_si128(r0.as_ptr().add(k).cast()) };
        let mut v1 = unsafe { _mm_loadu_si128(r1.as_ptr().add(k).cast()) };
        let mut v2 = unsafe { _mm_loadu_si128(r2.as_ptr().add(k).cast()) };
        let mut v3 = unsafe { _mm_loadu_si128(r3.as_ptr().add(k).cast()) };

        v0 = _mm_add_epi8(v0, _mm_slli_si128::<1>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<1>(v1));
        v2 = _mm_add_epi8(v2, _mm_slli_si128::<1>(v2));
        v3 = _mm_add_epi8(v3, _mm_slli_si128::<1>(v3));

        v0 = _mm_add_epi8(v0, _mm_slli_si128::<2>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<2>(v1));
        v2 = _mm_add_epi8(v2, _mm_slli_si128::<2>(v2));
        v3 = _mm_add_epi8(v3, _mm_slli_si128::<2>(v3));

        v0 = _mm_add_epi8(v0, _mm_slli_si128::<4>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<4>(v1));
        v2 = _mm_add_epi8(v2, _mm_slli_si128::<4>(v2));
        v3 = _mm_add_epi8(v3, _mm_slli_si128::<4>(v3));

        v0 = _mm_add_epi8(v0, _mm_slli_si128::<8>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<8>(v1));
        v2 = _mm_add_epi8(v2, _mm_slli_si128::<8>(v2));
        v3 = _mm_add_epi8(v3, _mm_slli_si128::<8>(v3));

        v0 = _mm_add_epi8(v0, c0);
        v1 = _mm_add_epi8(v1, c1);
        v2 = _mm_add_epi8(v2, c2);
        v3 = _mm_add_epi8(v3, c3);

        c0 = _mm_shuffle_epi8(v0, bcast15);
        c1 = _mm_shuffle_epi8(v1, bcast15);
        c2 = _mm_shuffle_epi8(v2, bcast15);
        c3 = _mm_shuffle_epi8(v3, bcast15);

        let lo01 = _mm_unpacklo_epi8(v0, v1);
        let hi01 = _mm_unpackhi_epi8(v0, v1);
        let lo23 = _mm_unpacklo_epi8(v2, v3);
        let hi23 = _mm_unpackhi_epi8(v2, v3);
        let out0 = _mm_unpacklo_epi16(lo01, lo23);
        let out1 = _mm_unpackhi_epi16(lo01, lo23);
        let out2 = _mm_unpacklo_epi16(hi01, hi23);
        let out3 = _mm_unpackhi_epi16(hi01, hi23);
        let base = k * 4;
        unsafe {
            _mm_storeu_si128(dptr.add(base).cast(), out0);
            _mm_storeu_si128(dptr.add(base + 16).cast(), out1);
            _mm_storeu_si128(dptr.add(base + 32).cast(), out2);
            _mm_storeu_si128(dptr.add(base + 48).cast(), out3);
        }
        k += 16;
    }
    if k < width {
        let (mut a0, mut a1, mut a2, mut a3) = if k > 0 {
            let p = (k - 1) * 4;
            (dst[p], dst[p + 1], dst[p + 2], dst[p + 3])
        } else {
            (0, 0, 0, 0)
        };
        while k < width {
            a0 = a0.wrapping_add(r0[k]);
            a1 = a1.wrapping_add(r1[k]);
            a2 = a2.wrapping_add(r2[k]);
            a3 = a3.wrapping_add(r3[k]);
            let base = k * 4;
            dst[base] = a0;
            dst[base + 1] = a1;
            dst[base + 2] = a2;
            dst[base + 3] = a3;
            k += 1;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn prefix_sum_and_unshuffle_2_row_ssse3(r0: &[u8], r1: &[u8], dst: &mut [u8]) {
    use std::arch::x86_64::*;
    let width = r0.len();
    let bcast15 = _mm_set1_epi8(15);
    let mut c0 = _mm_setzero_si128();
    let mut c1 = _mm_setzero_si128();
    let dptr = dst.as_mut_ptr();
    let mut k = 0usize;
    while k + 16 <= width {
        let mut v0 = unsafe { _mm_loadu_si128(r0.as_ptr().add(k).cast()) };
        let mut v1 = unsafe { _mm_loadu_si128(r1.as_ptr().add(k).cast()) };
        v0 = _mm_add_epi8(v0, _mm_slli_si128::<1>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<1>(v1));
        v0 = _mm_add_epi8(v0, _mm_slli_si128::<2>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<2>(v1));
        v0 = _mm_add_epi8(v0, _mm_slli_si128::<4>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<4>(v1));
        v0 = _mm_add_epi8(v0, _mm_slli_si128::<8>(v0));
        v1 = _mm_add_epi8(v1, _mm_slli_si128::<8>(v1));
        v0 = _mm_add_epi8(v0, c0);
        v1 = _mm_add_epi8(v1, c1);
        c0 = _mm_shuffle_epi8(v0, bcast15);
        c1 = _mm_shuffle_epi8(v1, bcast15);
        let out0 = _mm_unpacklo_epi8(v0, v1);
        let out1 = _mm_unpackhi_epi8(v0, v1);
        let base = k * 2;
        unsafe {
            _mm_storeu_si128(dptr.add(base).cast(), out0);
            _mm_storeu_si128(dptr.add(base + 16).cast(), out1);
        }
        k += 16;
    }
    if k < width {
        let (mut a0, mut a1) = if k > 0 {
            let p = (k - 1) * 2;
            (dst[p], dst[p + 1])
        } else {
            (0, 0)
        };
        while k < width {
            a0 = a0.wrapping_add(r0[k]);
            a1 = a1.wrapping_add(r1[k]);
            let base = k * 2;
            dst[base] = a0;
            dst[base + 1] = a1;
            k += 1;
        }
    }
}

/// Fused single-pass row-wise byte prefix sum + 4-plane interleave for SKV `byte_delta_v1` decode.
#[inline]
pub(crate) fn prefix_sum_and_unshuffle_4_planes(
    p0: &[u8],
    p1: &[u8],
    p2: &[u8],
    p3: &[u8],
    width: usize,
    height: usize,
    dst: &mut [u8],
) {
    let cells = width * height;
    debug_assert_eq!(p0.len(), cells);
    debug_assert_eq!(p1.len(), cells);
    debug_assert_eq!(p2.len(), cells);
    debug_assert_eq!(p3.len(), cells);
    debug_assert!(dst.len() >= cells * 4);
    #[cfg(target_arch = "x86_64")]
    {
        if width >= 16 && is_x86_feature_detected!("ssse3") {
            for row in 0..height {
                let s = row * width;
                let d = s * 4;
                unsafe {
                    prefix_sum_and_unshuffle_4_row_ssse3(
                        &p0[s..s + width],
                        &p1[s..s + width],
                        &p2[s..s + width],
                        &p3[s..s + width],
                        &mut dst[d..d + width * 4],
                    );
                }
            }
            return;
        }
    }
    for row in 0..height {
        let s = row * width;
        let (mut a0, mut a1, mut a2, mut a3) = (0u8, 0u8, 0u8, 0u8);
        for col in 0..width {
            let idx = s + col;
            a0 = a0.wrapping_add(p0[idx]);
            a1 = a1.wrapping_add(p1[idx]);
            a2 = a2.wrapping_add(p2[idx]);
            a3 = a3.wrapping_add(p3[idx]);
            let base = idx * 4;
            dst[base] = a0;
            dst[base + 1] = a1;
            dst[base + 2] = a2;
            dst[base + 3] = a3;
        }
    }
}

/// Fused single-pass row-wise byte prefix sum + 2-plane interleave for SKV `byte_delta_v1` decode.
#[inline]
pub(crate) fn prefix_sum_and_unshuffle_2_planes(
    p0: &[u8],
    p1: &[u8],
    width: usize,
    height: usize,
    dst: &mut [u8],
) {
    let cells = width * height;
    debug_assert_eq!(p0.len(), cells);
    debug_assert_eq!(p1.len(), cells);
    debug_assert!(dst.len() >= cells * 2);
    #[cfg(target_arch = "x86_64")]
    {
        if width >= 16 && is_x86_feature_detected!("ssse3") {
            for row in 0..height {
                let s = row * width;
                let d = s * 2;
                unsafe {
                    prefix_sum_and_unshuffle_2_row_ssse3(
                        &p0[s..s + width],
                        &p1[s..s + width],
                        &mut dst[d..d + width * 2],
                    );
                }
            }
            return;
        }
    }
    for row in 0..height {
        let s = row * width;
        let (mut a0, mut a1) = (0u8, 0u8);
        for col in 0..width {
            let idx = s + col;
            a0 = a0.wrapping_add(p0[idx]);
            a1 = a1.wrapping_add(p1[idx]);
            let base = idx * 2;
            dst[base] = a0;
            dst[base + 1] = a1;
        }
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn prefix_sum_u16_stride1_sse2(row: &mut [u8]) {
    use std::arch::x86_64::*;
    let len = row.len() & !1;
    let ptr = row.as_mut_ptr();
    let mut carry = _mm_setzero_si128();
    let mut i = 0usize;
    while i + 16 <= len {
        let mut v = unsafe { _mm_loadu_si128(ptr.add(i).cast()) };
        v = _mm_add_epi16(v, _mm_slli_si128::<2>(v));
        v = _mm_add_epi16(v, _mm_slli_si128::<4>(v));
        v = _mm_add_epi16(v, _mm_slli_si128::<8>(v));
        v = _mm_add_epi16(v, carry);
        unsafe { _mm_storeu_si128(ptr.add(i).cast(), v) };
        let hi = _mm_shufflehi_epi16::<0xFF>(v);
        carry = _mm_shuffle_epi32::<0xFF>(hi);
        i += 16;
    }
    if i < len {
        let mut acc = if i >= 2 {
            u16::from_le_bytes([row[i - 2], row[i - 1]])
        } else {
            0u16
        };
        for chunk in row[i..len].chunks_exact_mut(2) {
            acc = acc.wrapping_add(u16::from_le_bytes([chunk[0], chunk[1]]));
            let b = acc.to_le_bytes();
            chunk[0] = b[0];
            chunk[1] = b[1];
        }
    }
}

#[inline]
fn prefix_sum_u16_stride1(row: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    {
        if row.len() >= 16 {
            unsafe { prefix_sum_u16_stride1_sse2(row) };
            return;
        }
    }
    let mut acc = 0u16;
    for chunk in row.chunks_exact_mut(2) {
        acc = acc.wrapping_add(u16::from_le_bytes([chunk[0], chunk[1]]));
        let b = acc.to_le_bytes();
        chunk[0] = b[0];
        chunk[1] = b[1];
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
unsafe fn prefix_sum_u32_stride1_sse2(row: &mut [u8]) {
    use std::arch::x86_64::*;
    let len = row.len() & !3;
    let ptr = row.as_mut_ptr();
    let mut carry = _mm_setzero_si128();
    let mut i = 0usize;
    while i + 16 <= len {
        let mut v = unsafe { _mm_loadu_si128(ptr.add(i).cast()) };
        v = _mm_add_epi32(v, _mm_slli_si128::<4>(v));
        v = _mm_add_epi32(v, _mm_slli_si128::<8>(v));
        v = _mm_add_epi32(v, carry);
        unsafe { _mm_storeu_si128(ptr.add(i).cast(), v) };
        carry = _mm_shuffle_epi32::<0xFF>(v);
        i += 16;
    }
    if i < len {
        let mut acc = if i >= 4 {
            u32::from_le_bytes(row[i - 4..i].try_into().unwrap())
        } else {
            0u32
        };
        for chunk in row[i..len].chunks_exact_mut(4) {
            acc = acc.wrapping_add(u32::from_le_bytes(chunk.try_into().unwrap()));
            chunk.copy_from_slice(&acc.to_le_bytes());
        }
    }
}

#[inline]
fn prefix_sum_u32_stride1(row: &mut [u8]) {
    #[cfg(target_arch = "x86_64")]
    {
        if row.len() >= 16 {
            unsafe { prefix_sum_u32_stride1_sse2(row) };
            return;
        }
    }
    let mut acc = 0u32;
    for chunk in row.chunks_exact_mut(4) {
        acc = acc.wrapping_add(u32::from_le_bytes(chunk.try_into().unwrap()));
        chunk.copy_from_slice(&acc.to_le_bytes());
    }
}

/// Turn rows of a chunk into little-endian numbers that follow each other.
fn undo_predictor_and_endian_rows(
    buf: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
    layout: &TiffLayout,
    rows: Range<usize>,
) -> Result<()> {
    let width = layout.tile_w;
    let spp = layout.samples_in_chunk();
    let bps = match layout.packed {
        None => layout.scalar_type.byte_width(),
        Some(Packed::Half) => 2,
        Some(Packed::Int64 | Packed::UInt64) => 8,
        // They have neither a predictor nor an order of bytes.
        Some(Packed::Bits(_)) => return Ok(()),
    };
    let row_bytes = layout.stored_row_bytes();
    let (r_lo, r_hi) = (rows.start, rows.end);
    ensure!(
        buf.len() >= r_hi * row_bytes,
        "decoded TIFF chunk shorter than expected"
    );

    match layout.predictor {
        Predictor::None => {
            if layout.endian == Endian::Big && bps > 1 {
                swap_endian_inplace(&mut buf[r_lo * row_bytes..r_hi * row_bytes], bps);
            }
        }
        Predictor::Horizontal => match bps {
            1 => {
                for r in r_lo..r_hi {
                    let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
                    if spp == 1 {
                        prefix_sum_bytes_stride1(row);
                    } else {
                        for i in spp..row_bytes {
                            row[i] = row[i].wrapping_add(row[i - spp]);
                        }
                    }
                }
            }
            2 => {
                if layout.endian == Endian::Big {
                    swap_endian_inplace(&mut buf[r_lo * row_bytes..r_hi * row_bytes], 2);
                }
                if spp == 1 {
                    for r in r_lo..r_hi {
                        prefix_sum_u16_stride1(&mut buf[r * row_bytes..(r + 1) * row_bytes]);
                    }
                } else {
                    let stride = spp * 2;
                    for r in r_lo..r_hi {
                        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
                        for i in (stride..row_bytes).step_by(2) {
                            let prev = u16::from_le_bytes([row[i - stride], row[i - stride + 1]]);
                            let cur = u16::from_le_bytes([row[i], row[i + 1]]);
                            let sum = cur.wrapping_add(prev).to_le_bytes();
                            row[i] = sum[0];
                            row[i + 1] = sum[1];
                        }
                    }
                }
            }
            4 => {
                if layout.endian == Endian::Big {
                    swap_endian_inplace(&mut buf[r_lo * row_bytes..r_hi * row_bytes], 4);
                }
                if spp == 1 {
                    for r in r_lo..r_hi {
                        prefix_sum_u32_stride1(&mut buf[r * row_bytes..(r + 1) * row_bytes]);
                    }
                } else {
                    let stride = spp * 4;
                    for r in r_lo..r_hi {
                        let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
                        for i in (stride..row_bytes).step_by(4) {
                            let prev = u32::from_le_bytes([
                                row[i - stride],
                                row[i - stride + 1],
                                row[i - stride + 2],
                                row[i - stride + 3],
                            ]);
                            let cur =
                                u32::from_le_bytes([row[i], row[i + 1], row[i + 2], row[i + 3]]);
                            let sum = cur.wrapping_add(prev).to_le_bytes();
                            row[i..i + 4].copy_from_slice(&sum);
                        }
                    }
                }
            }
            8 => {
                if layout.endian == Endian::Big {
                    swap_endian_inplace(&mut buf[r_lo * row_bytes..r_hi * row_bytes], 8);
                }
                let stride = spp * 8;
                for r in r_lo..r_hi {
                    let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
                    for i in (stride..row_bytes).step_by(8) {
                        let prev =
                            u64::from_le_bytes(row[i - stride..i - stride + 8].try_into().unwrap());
                        let cur = u64::from_le_bytes(row[i..i + 8].try_into().unwrap());
                        let sum = cur.wrapping_add(prev).to_le_bytes();
                        row[i..i + 8].copy_from_slice(&sum);
                    }
                }
            }
            _ => bail!("unsupported predictor byte width {bps}"),
        },
        Predictor::FloatingPoint => {
            scratch.resize(buf.len(), 0);
            let samples = width * spp;
            for r in r_lo..r_hi {
                let row = &mut buf[r * row_bytes..(r + 1) * row_bytes];
                // Step 1: horizontal byte undifferencing across full row with stride = spp.
                if spp == 1 {
                    prefix_sum_bytes_stride1(row);
                } else {
                    for i in spp..row_bytes {
                        row[i] = row[i].wrapping_add(row[i - spp]);
                    }
                }
                // Step 2: unshuffle MSB-first byte planes directly into destination tile buffer.
                let dst = &mut scratch[r * row_bytes..(r + 1) * row_bytes];
                if bps == 2 {
                    let (high, low) = row.split_at(samples);
                    unshuffle_2_planes(low, high, dst);
                } else if bps == 4 {
                    let (p0, rest) = row.split_at(samples);
                    let (p1, rest) = rest.split_at(samples);
                    let (p2, p3) = rest.split_at(samples);
                    unshuffle_4_planes(p3, p2, p1, p0, dst);
                } else {
                    for k in 0..samples {
                        let idx = k * 8;
                        for plane in 0..8 {
                            dst[idx + (7 - plane)] = row[plane * samples + k];
                        }
                    }
                }
            }
            std::mem::swap(buf, scratch);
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

// ============================================================================
// Positioned cross-platform file read & TIFF header/IFD parser
// ============================================================================

enum HeaderReader<'a> {
    Local {
        file: &'a File,
        len: u64,
    },
    Remote {
        source: &'a mut RangeSource,
        page_bytes: usize,
        recorded: Vec<(u64, u64)>,
    },
}

impl HeaderReader<'_> {
    fn len(&self) -> u64 {
        match self {
            Self::Local { len, .. } => *len,
            Self::Remote { source, .. } => source.length,
        }
    }

    fn read_bytes(&mut self, offset: u64, len: usize, cancel: &AtomicBool) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        let end = offset
            .checked_add(len as u64)
            .context("TIFF read overflow")?;
        ensure!(end <= self.len(), "TIFF offset/length outside file");
        match self {
            Self::Local { file, .. } => {
                let mut buf = vec![0u8; len];
                read_exact_at(file, offset, &mut buf)?;
                Ok(buf)
            }
            Self::Remote {
                source,
                page_bytes,
                recorded,
            } => {
                if len > 0 {
                    recorded.push((offset, len as u64));
                }
                if *page_bytes > 0 && len <= 4096 {
                    return source.read_small_page_range(offset, len as u64, *page_bytes);
                }
                let mut out = Vec::with_capacity(len);
                let mut cur = offset;
                let mut rem = len as u64;
                while rem > 0 {
                    let step = rem.min(source.max_range_bytes());
                    out.extend_from_slice(&source.read_range_cancellable(cur, step, cancel)?);
                    cur += step;
                    rem -= step;
                }
                Ok(out)
            }
        }
    }
}

#[inline]
fn rd_u16(b: &[u8], endian: Endian) -> u16 {
    let arr: [u8; 2] = b[..2].try_into().unwrap();
    match endian {
        Endian::Little => u16::from_le_bytes(arr),
        Endian::Big => u16::from_be_bytes(arr),
    }
}

#[inline]
fn rd_u32(b: &[u8], endian: Endian) -> u32 {
    let arr: [u8; 4] = b[..4].try_into().unwrap();
    match endian {
        Endian::Little => u32::from_le_bytes(arr),
        Endian::Big => u32::from_be_bytes(arr),
    }
}

#[inline]
fn rd_u64(b: &[u8], endian: Endian) -> u64 {
    let arr: [u8; 8] = b[..8].try_into().unwrap();
    match endian {
        Endian::Little => u64::from_le_bytes(arr),
        Endian::Big => u64::from_be_bytes(arr),
    }
}

#[inline]
fn rd_f64(b: &[u8], endian: Endian) -> f64 {
    let arr: [u8; 8] = b[..8].try_into().unwrap();
    match endian {
        Endian::Little => f64::from_le_bytes(arr),
        Endian::Big => f64::from_be_bytes(arr),
    }
}

fn tiff_type_size(ty: u16) -> Option<usize> {
    match ty {
        1 | 2 | 6 | 7 => Some(1),              // BYTE, ASCII, SBYTE, UNDEFINED
        3 | 8 => Some(2),                      // SHORT, SSHORT
        4 | 9 | 11 | 13 => Some(4),            // LONG, SLONG, FLOAT, IFD
        5 | 10 | 12 | 16 | 17 | 18 => Some(8), // RATIONAL, SRATIONAL, DOUBLE, LONG8, SLONG8, IFD8
        _ => None,
    }
}

struct IfdEntry {
    tag: u16,
    ty: u16,
    count: u64,
    inline_bytes: [u8; 8],
    inline_len: usize,
}

impl IfdEntry {
    fn read_value_bytes(
        &self,
        reader: &mut HeaderReader<'_>,
        endian: Endian,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u8>>> {
        let Some(elem_size) = tiff_type_size(self.ty) else {
            return Ok(None);
        };
        let Some(total) = (self.count as usize).checked_mul(elem_size) else {
            return Ok(None);
        };
        if total > MAX_TAG_ARRAY_BYTES {
            return Ok(None);
        }
        if total <= self.inline_len {
            return Ok(Some(self.inline_bytes[..total].to_vec()));
        }
        let off = if self.inline_len == 4 {
            rd_u32(&self.inline_bytes[..4], endian) as u64
        } else {
            rd_u64(&self.inline_bytes, endian)
        };
        Ok(Some(reader.read_bytes(off, total, cancel)?))
    }

    fn out_of_line_span(&self, endian: Endian) -> Option<(u64, u64)> {
        let elem_size = tiff_type_size(self.ty)?;
        let total = (self.count as usize).checked_mul(elem_size)?;
        if total == 0 || total > MAX_TAG_ARRAY_BYTES || total <= self.inline_len {
            return None;
        }
        let off = if self.inline_len == 4 {
            rd_u32(&self.inline_bytes[..4], endian) as u64
        } else {
            rd_u64(&self.inline_bytes, endian)
        };
        Some((off, total as u64))
    }

    fn read_u64_vec(
        &self,
        reader: &mut HeaderReader<'_>,
        endian: Endian,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<u64>>> {
        let Some(bytes) = self.read_value_bytes(reader, endian, cancel)? else {
            return Ok(None);
        };
        let count = self.count as usize;
        let mut out = Vec::with_capacity(count);
        match self.ty {
            1 => {
                for &b in &bytes[..count] {
                    out.push(b as u64);
                }
            }
            3 => {
                for c in bytes.chunks_exact(2).take(count) {
                    out.push(rd_u16(c, endian) as u64);
                }
            }
            4 | 13 => {
                for c in bytes.chunks_exact(4).take(count) {
                    out.push(rd_u32(c, endian) as u64);
                }
            }
            16 | 18 => {
                for c in bytes.chunks_exact(8).take(count) {
                    out.push(rd_u64(c, endian));
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(out))
    }

    fn read_f64_vec(
        &self,
        reader: &mut HeaderReader<'_>,
        endian: Endian,
        cancel: &AtomicBool,
    ) -> Result<Option<Vec<f64>>> {
        if self.ty != 12 {
            return Ok(None);
        }
        let Some(bytes) = self.read_value_bytes(reader, endian, cancel)? else {
            return Ok(None);
        };
        let count = self.count as usize;
        let mut out = Vec::with_capacity(count);
        for c in bytes.chunks_exact(8).take(count) {
            out.push(rd_f64(c, endian));
        }
        Ok(Some(out))
    }

    fn read_ascii(
        &self,
        reader: &mut HeaderReader<'_>,
        endian: Endian,
        cancel: &AtomicBool,
    ) -> Result<Option<String>> {
        if self.ty != 2 {
            return Ok(None);
        }
        let Some(bytes) = self.read_value_bytes(reader, endian, cancel)? else {
            return Ok(None);
        };
        let trimmed = bytes.split(|&b| b == 0).next().unwrap_or(&bytes);
        Ok(std::str::from_utf8(trimmed).ok().map(str::to_owned))
    }
}

fn read_ifd_entries(
    reader: &mut HeaderReader<'_>,
    offset: u64,
    endian: Endian,
    bigtiff: bool,
    cancel: &AtomicBool,
) -> Result<Option<(Vec<IfdEntry>, u64)>> {
    if offset == 0 || offset >= reader.len() {
        return Ok(None);
    }
    let (count_bytes, entry_size, next_size) = if bigtiff { (8, 20, 8) } else { (2, 12, 4) };
    if offset + (count_bytes as u64) > reader.len() {
        return Ok(None);
    }
    let cnt_buf = reader.read_bytes(offset, count_bytes, cancel)?;
    let count = if bigtiff {
        rd_u64(&cnt_buf, endian)
    } else {
        rd_u16(&cnt_buf, endian) as u64
    };
    if count == 0 || count > 4096 {
        return Ok(None);
    }
    let table_len = (count as usize) * entry_size + next_size;
    let body = reader.read_bytes(offset + count_bytes as u64, table_len, cancel)?;
    let mut entries = Vec::with_capacity(count as usize);
    for i in 0..count as usize {
        let e = &body[i * entry_size..(i + 1) * entry_size];
        let tag = rd_u16(&e[0..2], endian);
        let ty = rd_u16(&e[2..4], endian);
        let (ecount, mut inline, inline_len) = if bigtiff {
            let mut arr = [0u8; 8];
            arr.copy_from_slice(&e[12..20]);
            (rd_u64(&e[4..12], endian), arr, 8)
        } else {
            let mut arr = [0u8; 8];
            arr[..4].copy_from_slice(&e[8..12]);
            (rd_u32(&e[4..8], endian) as u64, arr, 4)
        };
        let _ = &mut inline;
        entries.push(IfdEntry {
            tag,
            ty,
            count: ecount,
            inline_bytes: inline,
            inline_len,
        });
    }
    let next_slice = &body[(count as usize) * entry_size..];
    let next_ifd = if bigtiff {
        rd_u64(next_slice, endian)
    } else {
        rd_u32(next_slice, endian) as u64
    };
    Ok(Some((entries, next_ifd)))
}

fn parse_gdal_nodata(text: &str) -> Option<f64> {
    let s = text.trim();
    if s.is_empty() {
        return None;
    }
    if s.eq_ignore_ascii_case("nan") {
        return Some(f64::NAN);
    }
    if s.eq_ignore_ascii_case("inf") || s.eq_ignore_ascii_case("+inf") {
        return Some(f64::INFINITY);
    }
    if s.eq_ignore_ascii_case("-inf") {
        return Some(f64::NEG_INFINITY);
    }
    s.parse::<f64>().ok()
}

/// What the numbers in a band mean.
#[derive(Clone, Debug)]
struct BandInfo {
    /// The number of missing values in a decoded chunk.
    nodata: Option<f64>,
    /// The same number in a file with 64-bit integers.
    missing: Option<i128>,
    scale: f64,
    offset: f64,
    unit: Option<String>,
    description: Option<String>,
    mask: Mask,
}

/// What else tells which pixels of a band are missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Mask {
    Nothing,
    /// An image of its own.
    Image,
    /// This band, in which pixels that cannot be seen are 0.
    Alpha(usize),
}

impl BandInfo {
    /// GDAL's flags for "all valid", "same for all bands", "alpha" and "NoData".
    fn mask_flags(&self) -> [bool; 4] {
        match self.mask {
            Mask::Nothing => [self.nodata.is_none(), false, false, self.nodata.is_some()],
            Mask::Image => [false, true, false, false],
            Mask::Alpha(_) => [false, true, true, false],
        }
    }
}

/// An image that tells which pixels of the raster are missing.
struct MaskImage {
    layout: TiffLayout,
    /// The file, unless it is that of the raster.
    file: Option<OpenFile>,
}

struct ParsedHeader {
    layout: TiffLayout,
    /// Size of the chunks in the file.
    block_size: (usize, usize),
    bands: Vec<BandInfo>,
    mask: Option<MaskImage>,
    grid: Grid,
    pixel_convention: String,
    is_cog_ghost: bool,
    source_overview: Option<usize>,
    world_file: Option<WorldFile>,
}

/// The file that says where the raster is, and its fingerprint.
type WorldFile = (PathBuf, String);

fn coalesce_remote_tag_pair(
    reader: &mut HeaderReader<'_>,
    a: &IfdEntry,
    b: &IfdEntry,
    endian: Endian,
    gap_bytes: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let HeaderReader::Remote { source, .. } = reader else {
        return Ok(());
    };
    let (Some((o_a, l_a)), Some((o_b, l_b))) =
        (a.out_of_line_span(endian), b.out_of_line_span(endian))
    else {
        return Ok(());
    };
    let ((o0, l0), (o1, l1)) = if o_a <= o_b {
        ((o_a, l_a), (o_b, l_b))
    } else {
        ((o_b, l_b), (o_a, l_a))
    };
    let end0 = o0.saturating_add(l0);
    let end1 = o1.saturating_add(l1);
    if end0 > o1 || end1 > source.length {
        return Ok(());
    }
    let gap = o1 - end0;
    let total_span = end1 - o0;
    let cap = source.cache_byte_capacity();
    if gap <= gap_bytes as u64
        && total_span <= source.max_range_bytes()
        && (total_span as usize).saturating_add(384) <= cap
    {
        let scratch = (source.max_range_bytes() as usize + crate::io::HTTP_SCRATCH_BYTES)
            .saturating_sub(4096);
        if gap == 0 {
            let _ = source.prefetch_exact_ranges(&[(o0, l0), (o1, l1)], scratch, cancel)?;
        } else {
            let _ = source.prefetch_exact_ranges(
                &[(o0, l0), (end0, gap), (o1, l1)],
                scratch,
                cancel,
            )?;
        }
    }
    Ok(())
}

/// The images of a TIFF file.
struct Images {
    raster: Directory,
    /// Smaller versions of the raster.
    overviews: Vec<Directory>,
    /// Masks of the raster and its overviews.
    masks: Vec<Directory>,
}

/// The tags of an image.
struct Directory(Vec<IfdEntry>);

impl Directory {
    fn find(&self, tag: u16) -> Option<&IfdEntry> {
        self.0.iter().find(|entry| entry.tag == tag)
    }
}

/// Reads the tags of a TIFF file.
struct TagReader<'a, 'b> {
    reader: &'a mut HeaderReader<'b>,
    endian: Endian,
    bigtiff: bool,
    /// How many bytes may be read in vain to save a request.
    gap_bytes: usize,
    cancel: &'a AtomicBool,
}

impl TagReader<'_, '_> {
    /// The tags of the image at `offset`, and where those of the next image are.
    fn directory(&mut self, offset: u64) -> Result<(Directory, u64)> {
        let (reader, cancel) = (&mut *self.reader, self.cancel);
        match read_ifd_entries(reader, offset, self.endian, self.bigtiff, cancel)? {
            Some((entries, next)) => Ok((Directory(entries), next)),
            None => unsupported!("{UNUSUAL_HEADER}"),
        }
    }

    fn numbers(&mut self, entry: &IfdEntry) -> Result<Vec<u64>> {
        match entry.read_u64_vec(self.reader, self.endian, self.cancel)? {
            Some(numbers) if !numbers.is_empty() => Ok(numbers),
            _ => unsupported!("{UNUSUAL_HEADER}"),
        }
    }

    /// The number in a tag, or `missing` if there is no such tag.
    fn number(&mut self, tags: &Directory, tag: u16, missing: Option<u64>) -> Result<u64> {
        let numbers = tags
            .find(tag)
            .map(|entry| self.numbers(entry))
            .transpose()?;
        match (numbers.as_deref(), missing) {
            (Some(&[number]), _) | (None, Some(number)) => Ok(number),
            _ => unsupported!("{UNUSUAL_HEADER}"),
        }
    }

    /// The number in a tag that has one for each band, which must all be the same.
    fn common_number(&mut self, tags: &Directory, tag: u16, missing: u64) -> Result<u64> {
        let numbers = tags
            .find(tag)
            .map(|entry| self.numbers(entry))
            .transpose()?;
        let numbers = numbers.unwrap_or_else(|| vec![missing]);
        if numbers.iter().any(|number| *number != numbers[0]) {
            unsupported!("the bands of the raster have different data types");
        }
        Ok(numbers[0])
    }

    fn text(&mut self, tags: &Directory, tag: u16) -> Result<Option<String>> {
        let Some(entry) = tags.find(tag) else {
            return Ok(None);
        };
        match entry.read_ascii(self.reader, self.endian, self.cancel)? {
            Some(text) => Ok(Some(text)),
            None => unsupported!("{UNUSUAL_HEADER}"),
        }
    }

    fn doubles(&mut self, tags: &Directory, tag: u16) -> Result<Option<Vec<f64>>> {
        let Some(entry) = tags.find(tag) else {
            return Ok(None);
        };
        match entry.read_f64_vec(self.reader, self.endian, self.cancel)? {
            Some(numbers) => Ok(Some(numbers)),
            None => unsupported!("{UNUSUAL_HEADER}"),
        }
    }

    /// What GDAL has written about the bands of an image.
    fn notes(&mut self, tags: &Directory, bands: usize) -> Result<Notes> {
        let text = self.text(tags, TAG_GDAL_METADATA)?;
        Ok(Notes::from_tag(&text.unwrap_or_default(), bands))
    }

    fn geo_keys(&mut self, tags: &Directory) -> Result<Option<GeoKeys>> {
        let Some(entry) = tags.find(TAG_GEO_KEY_DIRECTORY) else {
            return Ok(None);
        };
        let directory = self.numbers(entry)?.into_iter().map(|v| v as u16).collect();
        let mut keys = GeoKeys {
            directory,
            doubles: Vec::new(),
            text: String::new(),
        };
        if !keys.is_whole() {
            unsupported!("{UNUSUAL_HEADER}");
        }
        let (reader, endian, cancel) = (&mut *self.reader, self.endian, self.cancel);
        if let Some(entry) = tags.find(TAG_GEO_DOUBLE_PARAMS) {
            keys.doubles = (entry.read_f64_vec(reader, endian, cancel)?).unwrap_or_default();
        }
        if let Some(entry) = tags.find(TAG_GEO_ASCII_PARAMS) {
            keys.text = (entry.read_ascii(reader, endian, cancel)?).unwrap_or_default();
        }
        Ok(Some(keys))
    }

    /// The affine transform of an image, if it has one.
    fn transform(&mut self, tags: &Directory, is_point: bool) -> Result<Option<[f64; 6]>> {
        let scale = self.doubles(tags, TAG_MODEL_PIXEL_SCALE)?;
        let points = self.doubles(tags, TAG_MODEL_TIEPOINT)?;
        let matrix = match (&scale, &points) {
            (Some(_), Some(_)) => None,
            _ => self.doubles(tags, TAG_MODEL_TRANSFORMATION)?,
        };
        let mut transform = match (scale.as_deref(), points.as_deref(), matrix.as_deref()) {
            (_, _, Some(&[a, b, _, x, d, e, _, y, ..])) => [x, a, b, y, d, e],
            (Some(&[dx, dy, ..]), Some(&[column, row, _, x, y, _]), _) if dx > 0. && dy > 0. => {
                [x - column * dx, dx, 0., y + row * dy, 0., -dy]
            }
            (_, None, None) => return Ok(None),
            (None, Some(_), None) => unsupported!("the raster is positioned by control points"),
            _ => unsupported!("{UNUSUAL_HEADER}"),
        };
        if is_point {
            // The coordinates are those of the centers of pixels.
            transform[0] -= 0.5 * transform[1] + 0.5 * transform[2];
            transform[3] -= 0.5 * transform[4] + 0.5 * transform[5];
        }
        Ok(Some(transform))
    }

    /// How an image is stored. Its chunks are still missing.
    fn format(&mut self, tags: &Directory) -> Result<TiffLayout> {
        let width = self.number(tags, TAG_IMAGE_WIDTH, None)? as usize;
        let height = self.number(tags, TAG_IMAGE_LENGTH, None)? as usize;
        let samples_per_pixel = self.number(tags, TAG_SAMPLES_PER_PIXEL, Some(1))? as usize;
        if width == 0 || height == 0 || samples_per_pixel == 0 {
            unsupported!("{UNUSUAL_HEADER}");
        }
        ensure!(
            samples_per_pixel <= MAX_BANDS,
            "a raster needs 1 to {MAX_BANDS} bands"
        );
        let bits = self.common_number(tags, TAG_BITS_PER_SAMPLE, 1)?;
        let kind = self.common_number(tags, TAG_SAMPLE_FORMAT, 1)?;
        let (scalar_type, packed) = match (kind, bits) {
            // 4 means that the kind is unknown. Then it is an unsigned integer for GDAL as well.
            (1 | 4, 8) => (RawScalarType::Byte, None),
            (1 | 4, 16) => (RawScalarType::UInt16, None),
            (1 | 4, 32) => (RawScalarType::UInt32, None),
            (2, 8) => (RawScalarType::Int8, None),
            (2, 16) => (RawScalarType::Int16, None),
            (2, 32) => (RawScalarType::Int32, None),
            (3, 32) => (RawScalarType::Float32, None),
            (3, 64) => (RawScalarType::Float64, None),
            _ => {
                let packed = match (kind, bits) {
                    (1 | 4, 1..=15) => Packed::Bits(bits as u8),
                    (1 | 4, 64) => Packed::UInt64,
                    (2, 64) => Packed::Int64,
                    (3, 16) => Packed::Half,
                    (5 | 6, _) => unsupported!("the raster has complex numbers"),
                    _ => unsupported!("the raster has numbers of {bits} bits"),
                };
                (packed.unpacked(), Some(packed))
            }
        };
        let compression = match self.number(tags, TAG_COMPRESSION, Some(1))? {
            1 => Compression::None,
            5 => Compression::Lzw,
            8 | 32946 => Compression::Deflate,
            32773 => Compression::PackBits,
            50000 => Compression::Zstd,
            code => {
                let name = match code {
                    2..=4 => "CCITT",
                    6 | 7 => "JPEG",
                    34712 => "JPEG 2000",
                    34887 => "LERC",
                    34925 => "LZMA",
                    50001 => "WebP",
                    50002 | 52546 => "JPEG XL",
                    _ => unsupported!("the raster has the unknown TIFF compression {code}"),
                };
                unsupported!("the raster is compressed with {name}");
            }
        };
        if self.number(tags, TAG_FILL_ORDER, Some(1))? != 1 {
            unsupported!("the bits of the raster are in reverse order");
        }
        let predictor = match (self.number(tags, TAG_PREDICTOR, Some(1))?, packed) {
            // Like libtiff.
            _ if matches!(compression, Compression::None | Compression::PackBits) => {
                Predictor::None
            }
            (1, _) => Predictor::None,
            (2, None | Some(Packed::Half | Packed::Int64 | Packed::UInt64)) => {
                Predictor::Horizontal
            }
            (3, None | Some(Packed::Half)) if kind == 3 => Predictor::FloatingPoint,
            _ => unsupported!("the raster has an unusual TIFF predictor"),
        };
        let planar = match self.number(tags, TAG_PLANAR_CONFIGURATION, Some(1))? {
            1 if samples_per_pixel > 1 => PlanarConfig::Pixel,
            1 | 2 => PlanarConfig::Band,
            _ => unsupported!("{UNUSUAL_HEADER}"),
        };
        Ok(TiffLayout {
            endian: self.endian,
            width,
            height,
            samples_per_pixel,
            scalar_type,
            packed,
            compression,
            predictor,
            planar,
            is_tiled: false,
            tile_w: 0,
            tile_h: 0,
            tiles_x: 0,
            tiles_y: 0,
            tile_offsets: Vec::new(),
            tile_byte_counts: Vec::new(),
            cog_leader_bytes: 0,
            cog_trailer_bytes: 0,
            file_len: self.reader.len(),
        })
    }

    /// Find out where the chunks of an image are.
    fn read_chunks(&mut self, tags: &Directory, layout: &mut TiffLayout) -> Result<()> {
        let tiles = (tags.find(TAG_TILE_OFFSETS)).zip(tags.find(TAG_TILE_BYTE_COUNTS));
        let strips = (tags.find(TAG_STRIP_OFFSETS)).zip(tags.find(TAG_STRIP_BYTE_COUNTS));
        layout.is_tiled = tiles.is_some() && tags.find(TAG_TILE_WIDTH).is_some();
        (layout.tile_w, layout.tile_h) = if layout.is_tiled {
            let width = self.number(tags, TAG_TILE_WIDTH, None)?;
            (
                width as usize,
                self.number(tags, TAG_TILE_LENGTH, None)? as usize,
            )
        } else {
            let rows = self.number(tags, TAG_ROWS_PER_STRIP, Some(layout.height as u64))?;
            (layout.width, (rows as usize).min(layout.height))
        };
        let tables = if layout.is_tiled { tiles } else { strips };
        let Some((offsets, counts)) = tables.filter(|_| layout.tile_w > 0 && layout.tile_h > 0)
        else {
            unsupported!("{UNUSUAL_HEADER}");
        };
        layout.tiles_x = layout.width.div_ceil(layout.tile_w);
        layout.tiles_y = layout.height.div_ceil(layout.tile_h);
        coalesce_remote_tag_pair(
            self.reader,
            offsets,
            counts,
            self.endian,
            self.gap_bytes,
            self.cancel,
        )?;
        layout.tile_offsets = self.numbers(offsets)?;
        layout.tile_byte_counts = self.numbers(counts)?;

        let planes = layout.samples_per_pixel / layout.samples_in_chunk();
        let count =
            (layout.tiles_x.checked_mul(layout.tiles_y)).and_then(|n| n.checked_mul(planes));
        if count != Some(layout.tile_offsets.len()) || count != Some(layout.tile_byte_counts.len())
        {
            unsupported!("{UNUSUAL_HEADER}");
        }
        let sample = layout.scalar_type.byte_width().max(8);
        let bytes = (layout.tile_w.checked_mul(layout.tile_h))
            .and_then(|n| n.checked_mul(layout.samples_in_chunk()));
        let bytes = bytes.filter(|n| n.checked_mul(sample).is_some());
        if bytes.is_none_or(|n| n * layout.scalar_type.byte_width() > MAX_CHUNK_BYTES) {
            unsupported!("a tile or strip of the raster has more than 1 GiB");
        }
        let mut chunks = layout.tile_offsets.iter().zip(&layout.tile_byte_counts);
        let is_outside = |(&start, &bytes): (&u64, &u64)| {
            bytes > 0 && (start.checked_add(bytes)).is_none_or(|end| end > layout.file_len)
        };
        if chunks.any(is_outside) {
            unsupported!("a part of the raster is not in the file");
        }
        Ok(())
    }

    fn images(&mut self, first: u64) -> Result<Images> {
        let (raster, mut next) = self.directory(first)?;
        let mut images = Images {
            raster,
            overviews: Vec::new(),
            masks: Vec::new(),
        };
        let mut count = 1;
        while next != 0 {
            check_cancel(self.cancel)?;
            if count == MAX_IFDS_TO_SCAN {
                unsupported!("the raster is a TIFF file with more than {MAX_IFDS_TO_SCAN} images");
            }
            let (tags, after) = self.directory(next)?;
            let kind = match tags.find(TAG_NEW_SUBFILE_TYPE) {
                Some(entry) => self.numbers(entry)?[0],
                None => 0,
            };
            if kind & 4 != 0 {
                images.masks.push(tags);
            } else if kind & 1 != 0 {
                images.overviews.push(tags);
            }
            next = after;
            count += 1;
        }
        Ok(images)
    }

    /// How the mask for an image of this `size` is stored.
    fn mask(&mut self, masks: &[Directory], size: [usize; 2]) -> Result<Option<TiffLayout>> {
        for tags in masks {
            let width = self.number(tags, TAG_IMAGE_WIDTH, None)? as usize;
            if [width, self.number(tags, TAG_IMAGE_LENGTH, None)? as usize] != size {
                continue;
            }
            let mut layout = self.format(tags)?;
            let is_simple = layout.samples_per_pixel == 1
                && layout.scalar_type == RawScalarType::Byte
                && matches!(layout.packed, None | Some(Packed::Bits(1)));
            if !is_simple {
                unsupported!("the raster has an unusual mask");
            }
            self.read_chunks(tags, &mut layout)?;
            return Ok(Some(layout));
        }
        Ok(None)
    }
}

/// Bytes of the longest file `.aux.xml` that is read.
const MAX_SIDECAR_BYTES: u64 = 256 << 20;

/// The text of a file next to a raster, if there is one.
fn read_sidecar(path: &Path) -> Result<Option<String>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).context(format!("cannot open {}", path.display())),
    };
    let mut text = Vec::new();
    file.take(MAX_SIDECAR_BYTES + 1).read_to_end(&mut text)?;
    if text.len() as u64 > MAX_SIDECAR_BYTES {
        unsupported!("{} is very large", path.display());
    }
    Ok(Some(String::from_utf8_lossy(&text).into_owned()))
}

/// Read the header of a TIFF file, and what the files next to it say about the raster if there is a
/// `path`.
fn parse_geotiff_header(
    reader: &mut HeaderReader<'_>,
    spec: &SourceSpec,
    path: Option<&Path>,
    cancel: &AtomicBool,
) -> Result<ParsedHeader> {
    let probe_len = reader.len().min(1024) as usize;
    let head = reader.read_bytes(0, probe_len, cancel)?;
    let (mut file, first) = tiff_start(reader, &head, spec.http.coalesce_gap_bytes, cancel)?;
    let has_text = |text: &str| head.windows(text.len()).any(|w| w == text.as_bytes());
    let is_cog_ghost = has_text("GDAL_STRUCTURAL_METADATA_SIZE");

    let images = file.images(first)?;
    let base = &images.raster;
    let tags = match spec.overview {
        Some(overview) => (images.overviews.get(overview))
            .with_context(|| format!("requested GeoTIFF overview {overview} is unavailable"))?,
        None => base,
    };
    let mut layout = file.format(tags)?;
    let count = layout.samples_per_pixel;

    let mut notes = file.notes(base, count)?;
    if spec.overview.is_some() {
        // What the overview does not say itself is the same as for the raster.
        let own = file.notes(tags, count)?;
        for (own, base) in own.bands.iter().zip(&notes.bands) {
            let base_scaling = base.scaling.unwrap_or([1., 0.]);
            ensure!(
                own.scaling.is_none_or(|scaling| scaling == base_scaling),
                "overview has conflicting scale or offset"
            );
            ensure!(
                own.unit.is_none() || own.unit == base.unit,
                "overview has conflicting unit"
            );
        }
        notes = notes.updated(own);
    }
    if let Some(path) = path
        && let Some(text) = read_sidecar(&gdal_metadata::sidecar(path, ".aux.xml"))?
    {
        notes = notes.updated(Notes::from_sidecar(&text, count));
    }
    if let Some(obstacle) = notes.obstacle {
        unsupported!("{obstacle}");
    }

    let keys = file.geo_keys(base)?;
    let is_point = keys.as_ref().map_or(Some(false), GeoKeys::is_point);
    let Some(is_point) = is_point else {
        unsupported!("{UNUSUAL_HEADER}");
    };
    let Some(crs) = find_crs(notes.crs.as_deref(), keys.as_ref(), spec.crs.as_deref())? else {
        return Err(Unsupported(crate::source::MISSING_CRS.to_owned()).into());
    };
    let mut world_file = None;
    let mut transform = match (notes.transform, file.transform(base, is_point)?) {
        (Some(transform), _) | (None, Some(transform)) => transform,
        (None, None) => {
            let mut files = path.map(gdal_metadata::world_files).unwrap_or_default();
            files.retain(|file| file.is_file());
            let mut transform = None;
            if let Some(file) = files.into_iter().next() {
                let print = fingerprint(&file)?;
                let text = read_sidecar(&file)?.unwrap_or_default();
                transform = gdal_metadata::read_world_file(&text);
                world_file = Some((file, print));
            }
            let Some(transform) = transform else {
                return Err(Unsupported(crate::source::MISSING_POSITION.to_owned()).into());
            };
            transform
        }
    };
    if spec.overview.is_some() {
        let [width, height] = [TAG_IMAGE_WIDTH, TAG_IMAGE_LENGTH];
        let across = file.number(base, width, None)? as f64 / layout.width as f64;
        let down = file.number(base, height, None)? as f64 / layout.height as f64;
        for (i, factor) in [(1, across), (2, down), (4, across), (5, down)] {
            transform[i] *= factor;
        }
    }
    let grid = Grid {
        width: layout.width,
        height: layout.height,
        transform,
        crs,
    };
    grid.validate_with_rotation(spec.allow_rotated)?;

    let mut nodata = file.text(tags, TAG_GDAL_NODATA)?;
    if spec.overview.is_some() {
        let base = file.text(base, TAG_GDAL_NODATA)?;
        let number = |text: &Option<String>| text.as_deref().map(parse_gdal_nodata);
        ensure!(
            nodata.is_none() || number(&nodata) == number(&base),
            "overview has conflicting NoData"
        );
        nodata = nodata.or(base);
    }
    file.read_chunks(tags, &mut layout)?;
    if layout.is_tiled && is_cog_ghost {
        layout.find_cog_frames(
            has_text("BLOCK_LEADER=SIZE_AS_UINT4"),
            has_text("BLOCK_TRAILER=LAST_4_BYTES_REPEATED"),
        );
    }

    let size = [layout.width, layout.height];
    let mask = match path.map(|path| gdal_metadata::sidecar(path, ".msk")) {
        _ if !images.masks.is_empty() => {
            let layout = file.mask(&images.masks, size)?;
            Some(layout.map(|layout| MaskImage { layout, file: None }))
        }
        Some(path) if path.exists() => Some(external_mask(&path, size, count, cancel)?),
        _ => None,
    };
    let mask = match mask {
        // GDAL would take all pixels for valid.
        Some(None) if spec.overview.is_some() => {
            bail!("the raster has a mask, but this overview does not")
        }
        Some(None) => bail!("the mask of the raster has another size"),
        mask => mask.flatten(),
    };

    // GDAL uses alpha only like this.
    let mut alpha = None;
    if matches!(count, 2 | 4)
        && matches!(
            layout.scalar_type,
            RawScalarType::Byte | RawScalarType::UInt16
        )
    {
        let extra = tags
            .find(TAG_EXTRA_SAMPLES)
            .map(|entry| file.numbers(entry));
        let last = extra.transpose()?.and_then(|extra| extra.last().copied());
        let is_alpha = notes.bands[count - 1].is_alpha;
        alpha = Some(count - 1).filter(|_| is_alpha.unwrap_or(matches!(last, Some(1 | 2))));
    }
    let bands = notes.bands.into_iter().enumerate();
    let bands = bands
        .map(|(band, notes)| {
            let nodata = notes.nodata.as_deref().or(nodata.as_deref());
            let nodata = nodata.map(|text| layout.parse_nodata(text)).transpose()?;
            let [scale, offset] = notes.scaling.unwrap_or([1., 0.]);
            ensure!(
                scale.is_finite() && offset.is_finite(),
                "nonfinite scale or offset"
            );
            for (name, text) in [("unit", &notes.unit), ("description", &notes.description)] {
                ensure!(
                    text.as_ref().is_none_or(|text| text.len() <= 1024),
                    "band {name} exceeds 1024 bytes"
                );
            }
            let mask = match (&mask, nodata, alpha) {
                (Some(_), ..) => Mask::Image,
                (None, None, Some(alpha)) if alpha != band => Mask::Alpha(alpha),
                _ => Mask::Nothing,
            };
            Ok(BandInfo {
                nodata: nodata.map(|(nodata, _)| nodata),
                missing: nodata.and_then(|(_, missing)| missing),
                scale,
                offset,
                unit: notes.unit,
                description: notes.description,
                mask,
            })
        })
        .collect::<Result<_>>()?;

    let block_size = (layout.tile_w, layout.tile_h);
    layout.divide_plain_chunks();
    Ok(ParsedHeader {
        layout,
        block_size,
        bands,
        mask,
        grid,
        pixel_convention: if is_point { "Point" } else { "Area" }.to_owned(),
        is_cog_ghost,
        source_overview: spec.overview,
        world_file,
    })
}

/// Look at the first bytes of a TIFF file. Returns where its first image is described.
fn tiff_start<'a, 'b>(
    reader: &'a mut HeaderReader<'b>,
    head: &[u8],
    gap_bytes: usize,
    cancel: &'a AtomicBool,
) -> Result<(TagReader<'a, 'b>, u64)> {
    let endian = match head.get(..2) {
        Some(b"II") => Endian::Little,
        Some(b"MM") => Endian::Big,
        _ => bail!("the raster is not a TIFF file"),
    };
    let (bigtiff, first) = match head.get(2..16).map(|head| (rd_u16(head, endian), head)) {
        Some((42, head)) => (false, u64::from(rd_u32(&head[2..], endian))),
        Some((43, head)) if [&head[2..], &head[4..]].map(|b| rd_u16(b, endian)) == [8, 0] => {
            (true, rd_u64(&head[6..], endian))
        }
        _ => unsupported!("{UNUSUAL_HEADER}"),
    };
    let reader = TagReader {
        reader,
        endian,
        bigtiff,
        gap_bytes,
        cancel,
    };
    Ok((reader, first))
}

/// Read the mask of an image from the file that GDAL writes next to a raster.
fn external_mask(
    path: &Path,
    size: [usize; 2],
    bands: usize,
    cancel: &AtomicBool,
) -> Result<Option<MaskImage>> {
    let file = File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let len = file.metadata()?.len();
    let mut reader = HeaderReader::Local { file: &file, len };
    let head = reader.read_bytes(0, len.min(16) as usize, cancel)?;
    let (mut reader, first) = tiff_start(&mut reader, &head, 0, cancel)?;
    let images = reader.images(first)?;
    let text = reader.text(&images.raster, TAG_GDAL_METADATA)?;
    // 2 means that there is one mask for all bands.
    let is_common = text.is_some_and(|text| {
        (1..=bands).all(|band| {
            let name = format!("INTERNAL_MASK_FLAGS_{band}");
            gdal_metadata::item(&text, &name).as_deref() == Some("2")
        })
    });
    if !is_common {
        unsupported!("the bands of the raster have different masks");
    }
    let mut masks = images.overviews;
    masks.push(images.raster);
    let layout = reader.mask(&masks, size)?;
    Ok(layout.map(|layout| MaskImage {
        layout,
        file: Some(OpenFile::new(path, file)),
    }))
}

// ============================================================================
// Bounded compact decoded-tile LRU cache (stores raw typed bytes, 4x-9x denser)
// ============================================================================

#[derive(Default)]
struct CompactTileCache {
    /// `(key, valid_rows, decoded_bytes)`
    entries: VecDeque<(usize, usize, Arc<Vec<u8>>)>,
    resident_bytes: usize,
    /// Chunks currently being decoded by a worker thread: `key -> target_valid_rows`.
    in_flight: HashMap<usize, usize>,
}

impl CompactTileCache {
    const MAX_ENTRIES: usize = 1024;

    fn has(&self, key: usize) -> bool {
        self.entries.iter().any(|(k, _, _)| *k == key)
    }

    fn get_at_least(&mut self, key: usize, min_rows: usize) -> Option<Arc<Vec<u8>>> {
        let pos = self
            .entries
            .iter()
            .position(|(k, valid_rows, _)| *k == key && *valid_rows >= min_rows)?;
        let entry = self.entries.remove(pos).unwrap();
        let val = Arc::clone(&entry.2);
        self.entries.push_back(entry);
        Some(val)
    }

    fn insert(
        &mut self,
        key: usize,
        valid_rows: usize,
        data: Arc<Vec<u8>>,
        limit: usize,
    ) -> Option<Vec<u8>> {
        let charge = data.len().saturating_add(64);
        if limit == 0 || charge > limit {
            return None;
        }
        let mut recycled = None;
        if let Some(pos) = self.entries.iter().position(|(k, _, _)| *k == key) {
            let old = self.entries.remove(pos).unwrap();
            self.resident_bytes = self.resident_bytes.saturating_sub(old.2.len() + 64);
            if let Ok(v) = Arc::try_unwrap(old.2) {
                recycled = Some(v);
            }
        }
        while self.resident_bytes + charge > limit || self.entries.len() >= Self::MAX_ENTRIES {
            if let Some(old) = self.entries.pop_front() {
                self.resident_bytes = self.resident_bytes.saturating_sub(old.2.len() + 64);
                if recycled.is_none() {
                    if let Ok(v) = Arc::try_unwrap(old.2) {
                        recycled = Some(v);
                    }
                }
            } else {
                break;
            }
        }
        self.resident_bytes += charge;
        self.entries.push_back((key, valid_rows, data));
        recycled
    }
}

enum NativeBackend {
    Local {
        file: OpenFile,
        path: PathBuf,
        sig: String,
        world_file: Option<WorldFile>,
    },
    Remote {
        source: Mutex<RangeSource>,
        /// Pieces of the stored chunks, for queries that read many tiles. A piece has `piece`
        /// bytes, and mostly it is the whole chunk.
        pieces: Downloads<(usize, usize), Vec<u8>>,
        piece: usize,
    },
}

/// An image that belongs to a raster: the one with its bands, or its mask.
#[derive(Clone, Copy)]
struct Image<'a> {
    layout: &'a TiffLayout,
    /// The file, unless it is that of the raster.
    file: Option<&'a OpenFile>,
    bands: &'a [BandInfo],
    /// Under which number the first chunk is kept.
    first_key: usize,
}

impl Image<'_> {
    /// The bands of the samples that a chunk has for each pixel.
    fn bands_of(&self, chunk: usize) -> &[BandInfo] {
        let [first, ..] = self.layout.place(chunk);
        let bands = first..first + self.layout.samples_in_chunk();
        self.bands.get(bands).unwrap_or_default()
    }

    /// Fill a chunk that the file does not have.
    fn fill_missing(&self, chunk: usize, out: &mut [u8]) {
        let kind = self.layout.scalar_type;
        let numbers = self.bands_of(chunk).iter();
        let numbers = numbers.map(|band| stored_bytes(band.nodata.unwrap_or(0.), kind));
        let pixel: Vec<u8> = numbers.flatten().collect();
        if pixel.iter().all(|byte| *byte == 0) {
            out.fill(0);
        } else {
            let pixels = out.chunks_exact_mut(pixel.len());
            pixels.for_each(|out| out.copy_from_slice(&pixel));
        }
    }

    /// Decode some rows of a chunk with these bytes in the file. If it is not compressed, they are
    /// only those of the rows. `out` has the size of the whole chunk.
    fn decode(
        &self,
        chunk: usize,
        rows: Range<usize>,
        stored: &[u8],
        out: &mut Vec<u8>,
        scratch: &mut Vec<u8>,
    ) -> Result<()> {
        let layout = self.layout;
        let row_bytes = layout.stored_row_bytes();
        let mut unpacked = Vec::new();
        let decoded = if layout.packed.is_some() {
            unpacked.resize(out.len() / layout.row_bytes() * row_bytes, 0);
            &mut unpacked
        } else {
            &mut *out
        };
        if layout.compression == Compression::None {
            decoded[rows.start * row_bytes..rows.end * row_bytes].copy_from_slice(stored);
        } else if matches!(layout.compression, Compression::Lzw | Compression::PackBits) {
            decompress(
                stored,
                &mut decoded[..rows.end * row_bytes],
                layout.compression,
            )?;
        } else {
            decompress(stored, decoded, layout.compression)?;
        }
        undo_predictor_and_endian_rows(decoded, scratch, layout, rows.clone())?;
        if let Some(packed) = layout.packed {
            let bands = self.bands_of(chunk);
            let missing = |sample: usize| bands.get(sample % bands.len().max(1))?.missing;
            let size = layout.row_bytes();
            let from = unpacked
                .chunks_exact(row_bytes)
                .zip(out.chunks_exact_mut(size));
            for (from, to) in from.take(rows.end).skip(rows.start) {
                packed.unpack_row(from, to, missing)?;
            }
        }
        Ok(())
    }
}

pub(crate) struct NativeGeoTiff {
    backend: NativeBackend,
    layout: TiffLayout,
    /// All bands of the file.
    bands: Vec<BandInfo>,
    mask: Option<MaskImage>,
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    mapping: Vec<usize>,
    descriptor: Option<Value>,
    interpretation: Value,
    verified_bytes: u64,
    verification_ms: f64,
    format_probe_bytes: u64,
    metadata_prefix_seed_bytes: u64,
    is_cog_ghost: bool,
    tile_cache_cap: usize,
    tile_cache: Mutex<CompactTileCache>,
    tile_cache_notify: Condvar,
    shared_chunks: SharedChunks,
    /// If it was joined with others, what it counts for the chunks that they keep together.
    kept_with_others: Option<usize>,
    fused_open: bool,
    fresh_remote_open: AtomicBool,
    coalesce_gap_bytes: usize,
    /// Canonical credential-free remote location (when opened from HTTP/bucket), for SKHD export.
    remote_location: Option<String>,
    /// Coalesced metadata byte intervals read during `parse_geotiff_header`, for SKHD export.
    header_ranges: Vec<(u64, u64)>,
}

thread_local! {
    static TL_DECODE_SCRATCH: RefCell<(Vec<u8>, Vec<u8>, Vec<u8>)> =
        const { RefCell::new((Vec::new(), Vec::new(), Vec::new())) };
}

fn scalar_type_gdal_name(st: RawScalarType) -> &'static str {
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

/// The bytes of a number that is stored with this type.
fn stored_bytes(number: f64, scalar_type: RawScalarType) -> Vec<u8> {
    match scalar_type {
        RawScalarType::Byte => (number as u8).to_le_bytes().to_vec(),
        RawScalarType::Int8 => (number as i8).to_le_bytes().to_vec(),
        RawScalarType::UInt16 => (number as u16).to_le_bytes().to_vec(),
        RawScalarType::Int16 => (number as i16).to_le_bytes().to_vec(),
        RawScalarType::UInt32 => (number as u32).to_le_bytes().to_vec(),
        RawScalarType::Int32 => (number as i32).to_le_bytes().to_vec(),
        RawScalarType::Float32 => (number as f32).to_le_bytes().to_vec(),
        RawScalarType::Float64 => number.to_le_bytes().to_vec(),
    }
}

fn apply_nodata_mask(mask: &mut [u8], samples_le: &[u8], scalar: RawScalarType, nd: f64) {
    match scalar {
        RawScalarType::Byte => {
            if nd.is_finite() && nd.fract() == 0.0 && (0.0..=255.0).contains(&nd) {
                let target = nd as u8;
                for (m, &v) in mask.iter_mut().zip(samples_le) {
                    if v == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::Int8 => {
            if nd.is_finite() && nd.fract() == 0.0 && (-128.0..=127.0).contains(&nd) {
                let target = (nd as i8) as u8;
                for (m, &v) in mask.iter_mut().zip(samples_le) {
                    if v == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::UInt16 => {
            if nd.is_finite() && nd.fract() == 0.0 && (0.0..=65535.0).contains(&nd) {
                let target = (nd as u16).to_le_bytes();
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(2)) {
                    if c == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::Int16 => {
            if nd.is_finite() && nd.fract() == 0.0 && (-32768.0..=32767.0).contains(&nd) {
                let target = (nd as i16).to_le_bytes();
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(2)) {
                    if c == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::UInt32 => {
            if nd.is_finite() && nd.fract() == 0.0 && (0.0..=(u32::MAX as f64)).contains(&nd) {
                let target = (nd as u32).to_le_bytes();
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(4)) {
                    if c == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::Int32 => {
            if nd.is_finite()
                && nd.fract() == 0.0
                && ((i32::MIN as f64)..=(i32::MAX as f64)).contains(&nd)
            {
                let target = (nd as i32).to_le_bytes();
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(4)) {
                    if c == target {
                        *m = 0;
                    }
                }
            }
        }
        RawScalarType::Float32 => {
            if nd.is_nan() {
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(4)) {
                    let v = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                    if v.is_nan() {
                        *m = 0;
                    }
                }
            } else {
                let f = nd as f32;
                if (f as f64) == nd {
                    for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(4)) {
                        let v = f32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                        if v == f {
                            *m = 0;
                        }
                    }
                }
            }
        }
        RawScalarType::Float64 => {
            if nd.is_nan() {
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(8)) {
                    let v = f64::from_le_bytes(c.try_into().unwrap());
                    if v.is_nan() {
                        *m = 0;
                    }
                }
            } else {
                for (m, c) in mask.iter_mut().zip(samples_le.chunks_exact(8)) {
                    let v = f64::from_le_bytes(c.try_into().unwrap());
                    if v == nd {
                        *m = 0;
                    }
                }
            }
        }
    }
}

/// Decompress a chunk into `out`, which has the right size.
fn decompress(compressed: &[u8], out: &mut [u8], compression: Compression) -> Result<()> {
    let bytes = match compression {
        Compression::None => bail!("the chunk is not compressed"),
        Compression::Deflate => fill(Codec::Zlib, compressed, out)?.bytes,
        Compression::Lzw => decompress_lzw_into(compressed, out)?,
        Compression::Zstd => fill(Codec::Zstd, compressed, out)?.bytes,
        Compression::PackBits => decompress_packbits_into(compressed, out)?,
    };
    ensure!(
        bytes >= out.len(),
        "a {compression:?} chunk of the raster has {bytes} bytes instead of {}",
        out.len()
    );
    Ok(())
}

#[inline]
fn selection_row_bounds(
    spans: &[crate::coverage::Span],
    cells: &[crate::coverage::Cell],
    rows: usize,
) -> (usize, usize) {
    let mut lo = rows;
    let mut hi = 0usize;
    for s in spans {
        lo = lo.min(s.row);
        hi = hi.max(s.row + 1);
    }
    for c in cells {
        lo = lo.min(c.row);
        hi = hi.max(c.row + 1);
    }
    if lo >= hi { (0, 0) } else { (lo, hi.min(rows)) }
}

/// Memory for the places of all chunks.
fn table_bytes(layout: &TiffLayout, mask: Option<&MaskImage>) -> usize {
    let mask = mask.map_or(0, |mask| mask.layout.tile_offsets.len());
    (layout.tile_offsets.len() + mask) * 16
}

impl NativeGeoTiff {
    #[cfg(not(feature = "gdal"))]
    pub(crate) fn remote_metrics(&self) -> Result<RemoteMetrics> {
        match &self.backend {
            NativeBackend::Remote { source, .. } => Ok(source
                .lock()
                .map_err(|_| anyhow!("remote source lock poisoned"))?
                .metrics
                .clone()),
            NativeBackend::Local { .. } => bail!("not a remote NativeGeoTiff"),
        }
    }

    /// Open a raster on disk. `None` means that only GDAL can read it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_open_local(
        spec: &SourceSpec,
        path: &Path,
        sig: &str,
        base_id: &str,
        verified_bytes: u64,
        verification_ms: f64,
        format_probe_bytes: u64,
        cancel: &AtomicBool,
    ) -> Result<Option<Self>> {
        let has_sidecar = |suffix: &&str| gdal_metadata::sidecar(path, suffix).exists();
        ensure!(
            spec.overview.is_none() || ![".ovr", ".msk.ovr", ".aux"].iter().any(has_sidecar),
            "explicit overview views currently require internal TIFF overviews"
        );
        let file = File::open(path).context("cannot open GeoTIFF source")?;
        let file_len = file.metadata()?.len();
        let mut reader = HeaderReader::Local {
            file: &file,
            len: file_len,
        };
        let mut parsed = match parse_geotiff_header(&mut reader, spec, Some(path), cancel) {
            Err(error) if cfg!(feature = "gdal") && error.is::<Unsupported>() => return Ok(None),
            parsed => parsed?,
        };
        let world_file = parsed.world_file.take();
        Self::finish_open(
            spec,
            parsed,
            NativeBackend::Local {
                file: OpenFile::new(path, file),
                path: path.to_path_buf(),
                sig: sig.to_owned(),
                world_file,
            },
            base_id,
            verified_bytes,
            verification_ms,
            format_probe_bytes,
            0,
            None,
            Vec::new(),
        )
        .map(Some)
    }

    /// Open a raster on a server. If only GDAL can read it, its `source` is given back.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn try_open_remote(
        spec: &SourceSpec,
        mut source: RangeSource,
        base_id: &str,
        verified_bytes: u64,
        verification_ms: f64,
        format_probe_bytes: u64,
        metadata_prefix_seed_bytes: u64,
        cancel: &AtomicBool,
    ) -> Result<std::result::Result<Self, RangeSource>> {
        let (parsed_res, recorded) = {
            let mut reader = HeaderReader::Remote {
                source: &mut source,
                page_bytes: spec.http.small_read_page_bytes,
                recorded: Vec::new(),
            };
            let parsed_res = parse_geotiff_header(&mut reader, spec, None, cancel);
            let recorded = match reader {
                HeaderReader::Remote { recorded, .. } => recorded,
                HeaderReader::Local { .. } => Vec::new(),
            };
            (parsed_res, recorded)
        };
        let parsed = match parsed_res {
            Err(_) if cfg!(feature = "gdal") && !source.is_invalidated() => {
                return Ok(Err(source));
            }
            parsed => parsed?,
        };
        let header_ranges = crate::header_cache::coalesce_intervals(&recorded, 0);
        let remote_location = crate::header_cache::canonical_cache_key(&spec.location).ok();
        Self::finish_open(
            spec,
            parsed,
            NativeBackend::Remote {
                pieces: Downloads::new(source.permits()),
                piece: source.max_range_bytes() as usize,
                source: Mutex::new(source),
            },
            base_id,
            verified_bytes,
            verification_ms,
            format_probe_bytes,
            metadata_prefix_seed_bytes,
            remote_location,
            header_ranges,
        )
        .map(Ok)
    }

    #[allow(clippy::too_many_arguments)]
    fn finish_open(
        spec: &SourceSpec,
        parsed: ParsedHeader,
        backend: NativeBackend,
        base_id: &str,
        verified_bytes: u64,
        verification_ms: f64,
        format_probe_bytes: u64,
        metadata_prefix_seed_bytes: u64,
        remote_location: Option<String>,
        header_ranges: Vec<(u64, u64)>,
    ) -> Result<Self> {
        let count = parsed.layout.samples_per_pixel;
        let mapping: Vec<usize> = match &spec.bands {
            Some(ids) => {
                ensure!(
                    !ids.is_empty() && ids.iter().all(|&i| i < count),
                    "source band mapping out of range"
                );
                ids.clone()
            }
            None => (0..count).collect(),
        };
        let data_type = scalar_type_gdal_name(parsed.layout.scalar_type).to_owned();
        let block_size = parsed.block_size;
        let bands: Vec<BandMetadata> = mapping
            .iter()
            .map(|&orig| BandMetadata {
                data_type: data_type.clone(),
                nodata: parsed.bands[orig].nodata,
                scale: parsed.bands[orig].scale,
                offset: parsed.bands[orig].offset,
                unit: parsed.bands[orig].unit.clone(),
                block_size,
            })
            .collect();
        let raw_bands: Vec<RawBandMetadata> = mapping
            .iter()
            .map(|&orig| {
                let band = &parsed.bands[orig];
                let flags = band.mask_flags().map(u32::from);
                RawBandMetadata {
                    scalar_type: parsed.layout.scalar_type,
                    nodata_f64_bits: band.nodata.map(f64::to_bits),
                    scale_f64_bits: band.scale.to_bits(),
                    offset_f64_bits: band.offset.to_bits(),
                    unit: band.unit.clone(),
                    mask_flags: flags[0] | flags[1] << 1 | flags[2] << 2 | flags[3] << 3,
                    original_band_index: orig,
                    description: band.description.clone().unwrap_or_default(),
                }
            })
            .collect();
        let mask_flags = mapping.iter().map(|&i| parsed.bands[i].mask_flags());
        let mask_flags: Vec<[bool; 4]> = mask_flags.collect();
        let coordinates: Option<Value> = None;
        let mut interpretation = json!({
            "grid": parsed.grid,
            "bands": bands,
            "band_mapping": mapping,
            "format": spec.format,
            "variable": spec.variable,
            "crs_assignment": spec.crs,
            "longitude_shift": spec.longitude_shift,
            "mask_flags": mask_flags,
            "registration": parsed.pixel_convention,
            "axis_order": "traditional_gis_x_y",
            "coordinate_validation": coordinates,
            "numerical_contract": "native_grid_planar_v1",
            "decoding": "finite_raw_mask_nodata_then_scale_offset_v1",
        });
        if let Some(overview) = spec.overview {
            interpretation["source_overview"] = json!(overview);
            interpretation["source_view_policy"] =
                json!("explicit_existing_overview_inherit_missing_band_metadata_v1");
        }
        let interpretation_sha256 = format!(
            "{:x}",
            Sha256::digest(&serde_json::to_vec(&interpretation)?)
        );
        let descriptor = spec.identity.as_ref().map(|id| {
            json!({
                "version": 1,
                "content_sha256": id.sha256.to_ascii_lowercase(),
                "byte_length": id.byte_length,
                "interpretation_sha256": interpretation_sha256,
            })
        });
        let source_id = if let Some(id) = &descriptor {
            format!(
                "content-interpretation-sha256:{:x}",
                Sha256::digest(&serde_json::to_vec(id)?)
            )
        } else {
            format!(
                "source-interpretation-sha256:{:x}",
                Sha256::digest(&serde_json::to_vec(&json!([
                    base_id,
                    interpretation_sha256
                ]))?)
            )
        };
        let metadata = RasterMetadata {
            grid: parsed.grid,
            bands,
            source_id,
        };
        let raw_metadata = RawRasterMetadata {
            bands: raw_bands,
            pixel_convention: parsed.pixel_convention,
            source_band_count: count,
            source_overview: parsed.source_overview,
        };
        let table_bytes = table_bytes(&parsed.layout, parsed.mask.as_ref());
        let remote_cache = match &backend {
            NativeBackend::Remote { source, .. } => source.lock().unwrap().cache_byte_capacity(),
            NativeBackend::Local { .. } => 0,
        };
        let remote_in_base = remote_cache.min(8 * 1024 * 1024);
        let tile_cache_cap = if matches!(backend, NativeBackend::Remote { .. }) && remote_cache == 0
        {
            0
        } else {
            crate::source::NATIVE_SOURCE_RETAINED_BYTES
                .saturating_sub(table_bytes)
                .saturating_sub(remote_in_base)
        };
        let is_remote = matches!(backend, NativeBackend::Remote { .. });
        let fused = is_remote && (spec.http.fused_open || spec.http.has_header_cache());
        Ok(Self {
            backend,
            layout: parsed.layout,
            bands: parsed.bands,
            mask: parsed.mask,
            metadata,
            raw_metadata,
            mapping,
            descriptor,
            interpretation,
            verified_bytes,
            verification_ms,
            format_probe_bytes,
            metadata_prefix_seed_bytes,
            is_cog_ghost: parsed.is_cog_ghost,
            tile_cache_cap,
            tile_cache: Mutex::new(CompactTileCache::default()),
            tile_cache_notify: Condvar::new(),
            shared_chunks: SharedChunks::default(),
            kept_with_others: None,
            fused_open: fused,
            fresh_remote_open: AtomicBool::new(fused),
            coalesce_gap_bytes: spec.http.coalesce_gap_bytes,
            remote_location,
            header_ranges,
        })
    }

    fn verify_local_unchanged(&self) -> Result<()> {
        if let NativeBackend::Local {
            path,
            sig,
            world_file,
            ..
        } = &self.backend
        {
            let world_file = world_file.iter().map(|(path, sig)| (path, sig));
            for (path, sig) in world_file.chain([(path, sig)]) {
                ensure!(
                    fingerprint(path)? == *sig,
                    "source changed since registration"
                );
            }
        }
        Ok(())
    }

    fn image(&self) -> Image<'_> {
        Image {
            layout: &self.layout,
            file: None,
            bands: &self.bands,
            first_key: 0,
        }
    }

    /// Whether some of these bands have a mask. Then their tiles are read, and not reduced here.
    fn are_masked<'a>(&self, bands: impl IntoIterator<Item = &'a usize>) -> bool {
        let mut bands = bands.into_iter();
        bands.any(|&band| self.bands[self.mapping[band]].mask != Mask::Nothing)
    }

    /// The image that masks the raster.
    fn mask_image(&self) -> Option<Image<'_>> {
        self.mask.as_ref().map(|mask| Image {
            layout: &mask.layout,
            file: mask.file.as_ref(),
            bands: &[],
            first_key: self.layout.tile_offsets.len(),
        })
    }

    /// The chunks with the mask of the pixels of the chunks at one place. Like in the cache, those of
    /// the image that masks the raster follow those of the raster.
    fn masks_at(&self, bands: &[usize], [tx, ty]: [usize; 2]) -> Vec<usize> {
        let layout = &self.layout;
        let mut masks: Vec<Mask> = (bands.iter())
            .map(|&band| self.bands[self.mapping[band]].mask)
            .collect();
        masks.sort_unstable();
        masks.dedup();
        let mut chunks = Vec::new();
        for mask in masks {
            match (mask, self.mask_image()) {
                (Mask::Alpha(band), _) => chunks.push(layout.tile_index(band, ty, tx)),
                (Mask::Image, Some(image)) => {
                    let (width, height) = (image.layout.tile_w, image.layout.tile_h);
                    let (left, top) = (tx * layout.tile_w, ty * layout.tile_h);
                    let right = (left + layout.tile_w).min(layout.width);
                    let bottom = (top + layout.tile_h).min(layout.height);
                    for row in top / height..bottom.div_ceil(height) {
                        for column in left / width..right.div_ceil(width) {
                            chunks.push(image.first_key + image.layout.tile_index(0, row, column));
                        }
                    }
                }
                _ => {}
            }
        }
        chunks
    }

    /// Like [`decode_chunk`](Self::decode_chunk), for rows of a chunk of a local raster.
    #[allow(clippy::too_many_arguments)]
    fn decode_physical_chunk_local_rows(
        &self,
        chunk_idx: usize,
        ty: usize,
        row_lo: usize,
        row_hi: usize,
        out: &mut Vec<u8>,
        comp_buf: &mut Vec<u8>,
        pred_scratch: &mut Vec<u8>,
        cancel: &AtomicBool,
    ) -> Result<bool> {
        out.resize(self.layout.expected_decoded_bytes(ty), 0);
        let (image, rows) = (self.image(), row_lo..row_hi);
        self.decode_chunk(image, chunk_idx, rows, out, comp_buf, pred_scratch, cancel)
    }

    fn read_or_cache_chunk(
        &self,
        chunk_idx: usize,
        cache_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        self.read_or_cache_chunk_with_probe(self.image(), chunk_idx, cache_limit, true, cancel)
    }

    fn read_or_cache_chunk_rows(
        &self,
        chunk_idx: usize,
        req_rows: usize,
        cache_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        self.read_or_cache_chunk_rows_with_probe(
            self.image(),
            chunk_idx,
            req_rows,
            cache_limit,
            true,
            cancel,
        )
    }

    fn read_or_cache_chunk_with_probe(
        &self,
        image: Image<'_>,
        chunk_idx: usize,
        cache_limit: usize,
        probe_cache: bool,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        let [_, ty, _] = image.layout.place(chunk_idx);
        let total_rows = image.layout.chunk_rows(ty);
        self.read_or_cache_chunk_rows_with_probe(
            image,
            chunk_idx,
            total_rows,
            cache_limit,
            probe_cache,
            cancel,
        )
    }

    fn read_or_cache_chunk_rows_with_probe(
        &self,
        image: Image<'_>,
        chunk_idx: usize,
        req_rows: usize,
        cache_limit: usize,
        probe_cache: bool,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        struct InFlightGuard<'a> {
            cache: &'a Mutex<CompactTileCache>,
            notify: &'a Condvar,
            key: usize,
            active: bool,
        }
        impl Drop for InFlightGuard<'_> {
            fn drop(&mut self) {
                if self.active {
                    self.cache.lock().unwrap().in_flight.remove(&self.key);
                    self.notify.notify_all();
                }
            }
        }

        let effective_cache = cache_limit.min(self.tile_cache_cap);
        let key = image.first_key + chunk_idx;
        let [_, ty, _] = image.layout.place(chunk_idx);
        let total_rows = image.layout.chunk_rows(ty);
        let req_rows = req_rows.clamp(usize::from(total_rows > 0), total_rows);
        let expected = image.layout.expected_decoded_bytes(ty);

        if self.shared_chunks.are_shared(expected) {
            let rows = 0..total_rows;
            let (chunk, read) = self.shared_chunks.get([key, 0, 0], expected, cancel, || {
                let mut out = vec![0; expected];
                let (mut stored, mut scratch) = (Vec::new(), Vec::new());
                self.decode_chunk(
                    image,
                    chunk_idx,
                    rows,
                    &mut out,
                    &mut stored,
                    &mut scratch,
                    cancel,
                )?;
                Ok(Arc::new(out))
            })?;
            return Ok((chunk, !read, read));
        }

        let can_partial = matches!(self.backend, NativeBackend::Local { .. })
            && matches!(
                image.layout.compression,
                Compression::Lzw | Compression::PackBits | Compression::None
            );

        let (decode_rows, mut guard) = if effective_cache > 0 {
            let mut cache = self.tile_cache.lock().unwrap();
            loop {
                check_cancel(cancel)?;
                if (probe_cache || cache.has(key))
                    && let Some(hit) = cache.get_at_least(key, req_rows)
                {
                    return Ok((hit, true, false));
                }
                if cache.in_flight.contains_key(&key) {
                    let (next_cache, _) = self
                        .tile_cache_notify
                        .wait_timeout(cache, Duration::from_millis(50))
                        .unwrap();
                    cache = next_cache;
                    continue;
                }
                let decode_rows = if !can_partial
                    || cache.has(key)
                    || req_rows.saturating_mul(4) >= total_rows.saturating_mul(3)
                {
                    total_rows
                } else {
                    req_rows
                };
                cache.in_flight.insert(key, decode_rows);
                break (
                    decode_rows,
                    InFlightGuard {
                        cache: &self.tile_cache,
                        notify: &self.tile_cache_notify,
                        key,
                        active: true,
                    },
                );
            }
        } else {
            let decode_rows =
                if can_partial && req_rows.saturating_mul(4) < total_rows.saturating_mul(3) {
                    req_rows
                } else {
                    total_rows
                };
            (
                decode_rows,
                InFlightGuard {
                    cache: &self.tile_cache,
                    notify: &self.tile_cache_notify,
                    key,
                    active: false,
                },
            )
        };

        let alloc_bytes = if decode_rows < total_rows && image.layout.packed.is_none() {
            decode_rows * image.layout.row_bytes()
        } else {
            expected
        };
        let mut out = TL_DECODE_SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let mut buf = std::mem::take(&mut scratch.0);
            if buf.capacity() >= alloc_bytes && buf.capacity() <= expected.saturating_mul(2) {
                buf.resize(alloc_bytes, 0);
                buf
            } else {
                vec![0u8; alloc_bytes]
            }
        });
        let did_io = TL_DECODE_SCRATCH.with(|cell| {
            let (_, stored, scratch) = &mut *cell.borrow_mut();
            self.decode_chunk(
                image,
                chunk_idx,
                0..decode_rows,
                &mut out,
                stored,
                scratch,
                cancel,
            )
        })?;
        let arc = Arc::new(out);
        if effective_cache > 0 {
            let mut cache = self.tile_cache.lock().unwrap();
            let evicted = cache.insert(key, decode_rows, Arc::clone(&arc), effective_cache);
            cache.in_flight.remove(&key);
            guard.active = false;
            drop(cache);
            self.tile_cache_notify.notify_all();
            if let Some(evicted) = evicted {
                TL_DECODE_SCRATCH.with(|cell| {
                    cell.borrow_mut().0 = evicted;
                });
            }
        }
        Ok((arc, false, did_io))
    }

    /// Read some rows of a chunk into `out`, which has the size of the whole chunk. Returns `false`
    /// if the file does not have this chunk, so that it is empty.
    #[allow(clippy::too_many_arguments)]
    fn decode_chunk(
        &self,
        image: Image<'_>,
        chunk: usize,
        rows: Range<usize>,
        out: &mut Vec<u8>,
        stored: &mut Vec<u8>,
        scratch: &mut Vec<u8>,
        cancel: &AtomicBool,
    ) -> Result<bool> {
        check_cancel(cancel)?;
        let layout = image.layout;
        let mut start = 0;
        let mut bytes = layout.tile_byte_counts[chunk] as usize;
        if bytes == 0 {
            image.fill_missing(chunk, out);
            return Ok(false);
        }
        if rows.is_empty() {
            return Ok(false);
        }
        if layout.compression == Compression::None {
            let row_bytes = layout.stored_row_bytes();
            let part = rows.start * row_bytes..rows.end * row_bytes;
            ensure!(
                bytes >= part.end,
                "a chunk of the raster has {bytes} bytes instead of {}",
                part.end
            );
            start = part.start;
            bytes = part.len();
            if layout.packed.is_none() {
                self.read_stored(image, chunk, start, &mut out[part], cancel)?;
                undo_predictor_and_endian_rows(out, scratch, layout, rows)?;
                return Ok(true);
            }
        }
        stored.resize(bytes, 0);
        self.read_stored(image, chunk, start, stored, cancel)?;
        image.decode(chunk, rows, stored, out, scratch)?;
        Ok(true)
    }

    /// Read a stored chunk from the byte `first` on.
    fn read_stored(
        &self,
        image: Image<'_>,
        chunk: usize,
        first: usize,
        buffer: &mut [u8],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let start = image.layout.tile_offsets[chunk] + first as u64;
        let (source, step) = match (image.file, &self.backend) {
            (Some(file), _) | (None, NativeBackend::Local { file, .. }) => {
                return file.read_exact_at(start, buffer);
            }
            (None, NativeBackend::Remote { source, piece, .. }) => (source, *piece),
        };
        if self.shared_chunks.is_queried() {
            let chunk = image.first_key + chunk;
            if !self.copy_downloaded(chunk, first, buffer) {
                let _held = self.download_chunks([chunk], cancel)?;
                let is_here = self.copy_downloaded(chunk, first, buffer);
                ensure!(is_here, "a chunk of the raster got lost");
            }
            return Ok(());
        }
        let mut source = source.lock().unwrap();
        for (i, part) in buffer.chunks_mut(step).enumerate() {
            let start = start + (i * step) as u64;
            let bytes = source.read_range_cancellable(start, part.len() as u64, cancel)?;
            part.copy_from_slice(&bytes);
        }
        Ok(())
    }

    /// Download chunks, which stay in memory as long as the result exists.
    fn download_chunks(
        &self,
        chunks: impl IntoIterator<Item = usize>,
        cancel: &AtomicBool,
    ) -> Result<Held> {
        let NativeBackend::Remote {
            source,
            pieces,
            piece,
        } = &self.backend
        else {
            return Ok(Held::new());
        };
        let count = |chunk: usize| (self.place_of(chunk).1 as usize).div_ceil(*piece);
        let wanted = (chunks.into_iter())
            .flat_map(|chunk| (0..count(chunk)).map(move |i| (chunk, i)))
            .collect();
        let place = |&(chunk, i): &(usize, usize)| {
            let (start, bytes) = self.place_of(chunk);
            let first = (i * piece) as u64;
            (start + first, (bytes - first).min(*piece as u64))
        };
        // Between the tiles of a COG are a few bytes with their size.
        let between = self.layout.cog_leader_bytes + self.layout.cog_trailer_bytes;
        let gap = between.max(self.coalesce_gap_bytes as u64);
        RangeSource::download(source, pieces, wanted, place, gap, cancel)
    }

    /// Copy a stored chunk from the byte `first` on, if it was downloaded.
    fn copy_downloaded(&self, chunk: usize, mut first: usize, mut to: &mut [u8]) -> bool {
        let NativeBackend::Remote { pieces, piece, .. } = &self.backend else {
            return false;
        };
        while !to.is_empty() {
            let Some((answer, place)) = pieces.find(&(chunk, first / piece)) else {
                return false;
            };
            let from = &answer[place][first % piece..];
            let (part, rest) = to.split_at_mut(from.len().min(to.len()));
            if part.is_empty() {
                return false;
            }
            part.copy_from_slice(&from[..part.len()]);
            first += part.len();
            to = rest;
        }
        true
    }

    /// The first byte of a stored chunk, and how many it has. The chunks of the image that masks
    /// the raster follow those of the raster.
    fn place_of(&self, chunk: usize) -> (u64, u64) {
        let of_mask = chunk.checked_sub(self.layout.tile_offsets.len());
        let (layout, chunk) = match (self.mask_image(), of_mask) {
            (Some(image), Some(chunk)) => (image.layout, chunk),
            _ => (&self.layout, chunk),
        };
        (layout.tile_offsets[chunk], layout.tile_byte_counts[chunk])
    }

    /// The chunks that a part needs, without those that are decoded at the moment.
    fn chunks_to_download(&self, part: Wanted<'_>) -> Vec<usize> {
        let mut chunks = self.chunks_in(part.window, part.bands);
        let decoded = self.tile_cache.lock().unwrap();
        chunks.retain(|&chunk| !decoded.has(chunk) && !self.shared_chunks.has([chunk, 0, 0]));
        chunks
    }

    /// The chunks that a window needs, each once.
    fn chunks_in(&self, [x, y, width, height]: [usize; 4], bands: &[usize]) -> Vec<usize> {
        let mut chunks = Vec::new();
        if width == 0 || height == 0 {
            return chunks;
        }
        let layout = &self.layout;
        let is_masked = self.are_masked(bands);
        for ty in y / layout.tile_h..=(y + height - 1) / layout.tile_h {
            for tx in x / layout.tile_w..=(x + width - 1) / layout.tile_w {
                match layout.planar {
                    PlanarConfig::Pixel => chunks.push(layout.tile_index(0, ty, tx)),
                    PlanarConfig::Band => {
                        let bands = bands.iter().map(|&band| self.mapping[band]);
                        chunks.extend(bands.map(|band| layout.tile_index(band, ty, tx)));
                    }
                }
                if is_masked {
                    chunks.extend(self.masks_at(bands, [tx, ty]));
                }
            }
        }
        chunks.sort_unstable();
        chunks.dedup();
        chunks
    }

    /// Read which pixels of a window `[column, row, width, height]` are missing: they get a 0. The
    /// window can be larger than the raster.
    fn read_mask(
        &self,
        mask: Mask,
        [x, y, width, height]: [usize; 4],
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        let mut window = vec![0; width * height];
        let (image, band) = match (mask, self.mask_image()) {
            (Mask::Image, Some(image)) => (image, 0),
            (Mask::Alpha(band), _) => (self.image(), band),
            _ => bail!("the raster has no mask"),
        };
        let layout = image.layout;
        let (x_end, y_end) = (
            (x + width).min(layout.width),
            (y + height).min(layout.height),
        );
        for ty in y / layout.tile_h..y_end.div_ceil(layout.tile_h) {
            for tx in x / layout.tile_w..x_end.div_ceil(layout.tile_w) {
                let chunk = layout.tile_index(band, ty, tx);
                let (data, ..) =
                    self.read_or_cache_chunk_with_probe(image, chunk, 16 << 20, true, cancel)?;
                let (left, top) = (tx * layout.tile_w, ty * layout.tile_h);
                let columns = x.max(left)..x_end.min(left + layout.tile_w);
                for row in y.max(top)..y_end.min(top + layout.chunk_rows(ty)) {
                    let first = (row - y) * width + columns.start - x;
                    let to = &mut window[first..first + columns.len()];
                    let first = (row - top) * layout.tile_w + columns.start - left;
                    self.copy_mask(mask, &data, first, to);
                }
            }
        }
        Ok(window)
    }

    /// Copy the mask of pixels that follow each other, beginning with the pixel `first` of a chunk
    /// with it.
    fn copy_mask(&self, mask: Mask, chunk: &[u8], first: usize, to: &mut [u8]) {
        match mask {
            Mask::Nothing => to.fill(255),
            Mask::Image => {
                // Like GDAL, which has 255 for the 1 in a mask of single bits.
                let is_bit = (self.mask.as_ref()).is_some_and(|mask| mask.layout.packed.is_some());
                let one = if is_bit { 255 } else { 1 };
                let pairs = to.iter_mut().zip(&chunk[first..]);
                pairs.for_each(|(to, stored)| *to = stored * one);
            }
            Mask::Alpha(band) => {
                let sample = self.layout.scalar_type.byte_width();
                let samples = self.layout.samples_in_chunk();
                let place = if samples == 1 { 0 } else { band * sample };
                let pixels = chunk.chunks_exact(samples * sample).skip(first);
                for (to, pixel) in to.iter_mut().zip(pixels) {
                    *to = match pixel[place..place + sample] {
                        [low, high] => {
                            // Like GDAL, which keeps apart 0 and anything else.
                            let number = u32::from(u16::from_le_bytes([low, high]));
                            ((number * 255 / 65535) as u8).max(u8::from(number > 0))
                        }
                        ref bytes => bytes[0],
                    };
                }
            }
        }
    }

    /// Pass some rows of the chunks at one place to `visitor`.
    fn visit_rows(
        &self,
        [tx, ty]: [usize; 2],
        rows: Range<usize>,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        check_cancel(cancel)?;
        let started = Instant::now();
        let layout = &self.layout;
        let size = layout.expected_decoded_bytes(ty);
        ensure!(
            size <= max_bytes,
            "a tile of the raster has {size} bytes, more than the limit of {max_bytes}"
        );
        // A planar view holds all selected chunks at once. The window
        // reader can decode them one at a time when the views do not fit.
        ensure!(
            bands.iter().all(|&b| b < self.mapping.len()),
            "band index out of range"
        );
        let chunks = match layout.planar {
            PlanarConfig::Pixel => 1,
            PlanarConfig::Band => bands.len(),
        };
        let masks = self.mask_bound(layout.tile_w.saturating_mul(rows.len()), bands);
        if size.saturating_mul(chunks).saturating_add(masks) > max_bytes {
            return Ok(None);
        }
        let read = |band: usize| {
            let chunk = layout.tile_index(band, ty, tx);
            let limit = (16 << 20).min(max_bytes);
            let (data, _, read) = self.read_or_cache_chunk_rows(chunk, rows.end, limit, cancel)?;
            Ok((data, read))
        };
        let chunks: Vec<(Arc<Vec<u8>>, bool)> = match layout.planar {
            PlanarConfig::Pixel => vec![read(0)?],
            PlanarConfig::Band => {
                let chunks = bands.iter().map(|&band| read(self.mapping[band]));
                chunks.collect::<Result<_>>()?
            }
        };
        let mut masks = BTreeMap::new();
        for &band in bands {
            let mask = self.bands[self.mapping[band]].mask;
            if mask == Mask::Nothing || masks.contains_key(&mask) {
                continue;
            }
            let pixels = if layout.planar == PlanarConfig::Pixel && mask != Mask::Image {
                let mut pixels = vec![0; layout.tile_w * rows.len()];
                self.copy_mask(mask, &chunks[0].0, rows.start * layout.tile_w, &mut pixels);
                pixels
            } else {
                let (x, y) = (tx * layout.tile_w, ty * layout.tile_h + rows.start);
                self.read_mask(mask, [x, y, layout.tile_w, rows.len()], cancel)?
            };
            masks.insert(mask, pixels);
        }
        // Without a mask it is faster.
        masks.retain(|_, pixels| pixels.contains(&0));
        let bytes = rows.start * layout.row_bytes()..rows.end * layout.row_bytes();
        let views: Vec<TypedBandView<'_>> = (bands.iter().zip(chunks.iter().cycle()))
            .map(|(&band, (data, _))| {
                let band = self.mapping[band];
                let mask = masks.get(&self.bands[band].mask);
                TypedBandView {
                    mask: mask.map(Vec::as_slice),
                    ..self.make_view(&data[bytes.clone()], band, rows.len())
                }
            })
            .collect();
        let read_decode_ms = started.elapsed().as_secs_f64() * 1000.0;
        visitor(&views)?;
        Ok(Some(ReadMetrics {
            read_decode_ms,
            normalization_ms: 0.0,
            raster_io_calls: chunks.iter().filter(|(_, read)| *read).count(),
            decoder_cache_flushes: 0,
            decoder_cache_reused_chunks: 0,
        }))
    }

    /// Bytes that it takes to read the mask of so many pixels.
    fn mask_bound(&self, cells: usize, bands: &[usize]) -> usize {
        if !self.are_masked(bands) {
            return 0;
        }
        let chunk = |mask: Image| mask.layout.expected_decoded_bytes(0);
        cells.saturating_add(self.mask_image().map_or(0, chunk))
    }

    fn remote_transport_bound(&self) -> usize {
        match &self.backend {
            NativeBackend::Remote { source, .. } => {
                (source.lock().unwrap().max_range_bytes() as usize).saturating_add(65536)
            }
            NativeBackend::Local { .. } => 0,
        }
    }

    fn remote_cache_wave_cap(&self) -> Option<usize> {
        match &self.backend {
            NativeBackend::Remote { source, .. } => {
                let cap = source.lock().unwrap().cache_byte_capacity();
                (cap > 0).then(|| (cap * 3 / 4).max(1))
            }
            NativeBackend::Local { .. } => None,
        }
    }

    /// The first tiles that fit together in the download cache. Each task
    /// needs one interleaved chunk or a set of planes including its weights.
    fn prepare_tile_group(
        &self,
        tasks: &[NativeTileTask],
        bands: &[usize],
        wave_cap: Option<usize>,
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(usize, Held)> {
        if !matches!(self.backend, NativeBackend::Remote { .. })
            || (wave_cap.is_none() && !self.shared_chunks.is_queried())
        {
            return Ok((tasks.len(), Held::new()));
        }
        let cap = wave_cap.unwrap_or(max_bytes).min(max_bytes);
        let mut chunks = Vec::new();
        let mut bytes = 0usize;
        let mut count = 0;
        let framing = self.layout.cog_leader_bytes + self.layout.cog_trailer_bytes;
        for tile in tasks {
            check_cancel(cancel)?;
            let needed = self.chunks_to_download(Wanted {
                window: [tile.x, tile.y, tile.width, tile.height],
                bands,
            });
            let size = needed.iter().fold(0usize, |total, &key| {
                let encoded = self.place_of(key).1;
                total
                    .saturating_add(encoded as usize)
                    .saturating_add(framing as usize + 128)
            });
            if count > 0 && bytes.saturating_add(size) > cap {
                break;
            }
            bytes = bytes.saturating_add(size);
            count += 1;
            chunks.extend(needed);
        }
        let held = self.prefetch_remote_chunks(&chunks, max_bytes, cancel)?;
        Ok((count, held))
    }

    /// Read chunks of the raster, and of the image that masks it, with few requests. They are here
    /// as long as the result exists, and may stay longer in the cache.
    fn prefetch_remote_chunks(
        &self,
        chunk_indices: &[usize],
        _scratch_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<Held> {
        let NativeBackend::Remote { source, .. } = &self.backend else {
            return Ok(Held::new());
        };
        if chunk_indices.is_empty() {
            return Ok(Held::new());
        }
        if self.shared_chunks.is_queried() {
            // Most of them were downloaded before.
            return self.download_chunks(chunk_indices.iter().copied(), cancel);
        }
        let (cap, max_range) = {
            let guard = source.lock().unwrap();
            (guard.cache_byte_capacity(), guard.max_range_bytes())
        };
        if cap == 0 {
            return Ok(Held::new());
        }
        let leader = self.layout.cog_leader_bytes;
        let trailer = self.layout.cog_trailer_bytes;
        let file_len = self.layout.file_len;
        let mut ranges: Vec<(u64, u64)> = Vec::with_capacity(chunk_indices.len());
        for &idx in chunk_indices {
            let (off, cnt) = self.place_of(idx);
            if cnt == 0 {
                continue;
            }
            let (start, len) = if leader > 0 && off >= leader {
                let s = off - leader;
                let e = off
                    .saturating_add(cnt)
                    .saturating_add(trailer)
                    .min(file_len);
                let span = e.saturating_sub(s);
                if span > 0 && span <= max_range {
                    (s, span)
                } else if cnt <= max_range {
                    (off, cnt)
                } else {
                    continue;
                }
            } else if cnt <= max_range {
                (off, cnt)
            } else {
                continue;
            };
            ranges.push((start, len));
        }
        if ranges.len() < 2 {
            return Ok(Held::new());
        }
        ranges.sort_unstable();
        // Clip overlapping leader/trailer edges into strictly non-overlapping touching
        // intervals so `prefetch_exact_ranges` sees >=2 touching demands and coalesces
        // them into a single HTTP GET (even when only 2 tiles touch/overlap by trailer bytes).
        let gap_cap = self.coalesce_gap_bytes as u64;
        let mut deduped: Vec<(u64, u64)> = Vec::with_capacity(ranges.len() * 2);
        let mut run_start = 0u64;
        for (off, len) in ranges {
            if let Some(&(po, pl)) = deduped.last() {
                let pend = po + pl;
                if off < pend {
                    let end = off + len;
                    if end > pend {
                        deduped.push((pend, end - pend));
                    }
                    continue;
                }
                if off == pend {
                    deduped.push((off, len));
                    continue;
                }
                let gap = off - pend;
                if gap_cap > 0
                    && gap <= gap_cap
                    && (off + len).saturating_sub(run_start) <= max_range
                {
                    deduped.push((pend, gap));
                    deduped.push((off, len));
                    continue;
                }
            }
            run_start = off;
            deduped.push((off, len));
        }
        if deduped.len() < 2 {
            return Ok(Held::new());
        }
        // Only prefetch ranges that fit simultaneously inside RangeSource's cache so
        // earlier prefetched entries are never evicted before consumption. Within that
        // cache-safe prefix, issue <=128-demand batches (RangeSource::MAX_PREFETCH_DEMANDS)
        // without splitting contiguous touching runs when avoidable.
        let wave_cap = (cap * 3 / 4).max(1);
        let mut total_end = 0usize;
        let mut wave_bytes = 0usize;
        while total_end < deduped.len() {
            let b = (deduped[total_end].1 as usize).saturating_add(128);
            if total_end > 0 && wave_bytes.saturating_add(b) > wave_cap {
                break;
            }
            wave_bytes = wave_bytes.saturating_add(b);
            total_end += 1;
        }
        if total_end < 2 {
            return Ok(Held::new());
        }
        let mut guard = source.lock().unwrap();
        let scratch = (guard.max_range_bytes() as usize + crate::io::HTTP_SCRATCH_BYTES)
            .saturating_sub(128 * 16 + 4096);
        let mut pos = 0usize;
        while pos < total_end {
            check_cancel(cancel)?;
            let mut end = (pos + 128).min(total_end);
            if end < total_end {
                // Back up slightly if we would otherwise split a contiguous touching run.
                let mut back = end;
                while back > pos + 2 && deduped[back - 1].0 + deduped[back - 1].1 == deduped[back].0
                {
                    back -= 1;
                }
                if back > pos + 2 && deduped[back - 1].0 + deduped[back - 1].1 != deduped[back].0 {
                    end = back;
                }
            }
            if end - pos >= 2 {
                let _ = guard.prefetch_exact_ranges(&deduped[pos..end], scratch, cancel)?;
            }
            pos = end;
        }
        Ok(Held::new())
    }

    fn make_view<'a>(&self, buf: &'a [u8], phys_band: usize, rows: usize) -> TypedBandView<'a> {
        let bw = self.layout.scalar_type.byte_width();
        let (stride, offset) = match self.layout.planar {
            PlanarConfig::Band => (bw, 0),
            PlanarConfig::Pixel => (self.layout.samples_per_pixel * bw, phys_band * bw),
        };
        TypedBandView {
            samples_le: buf,
            mask: None,
            width: self.layout.tile_w,
            height: rows,
            scalar_type: self.layout.scalar_type,
            pixel_stride_bytes: stride,
            band_offset_bytes: offset,
            nodata: self.bands[phys_band].nodata,
            scale: self.bands[phys_band].scale,
            offset: self.bands[phys_band].offset,
        }
    }
}

impl WindowSource for NativeGeoTiff {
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
            bands: self.layout.samples_in_chunk(),
            bytes: self.layout.expected_decoded_bytes(0),
        }
    }

    fn verify_immutable(&self) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source, .. } => source.lock().unwrap().verify_remote(),
        }
    }
    fn verify_after_failure(&self) -> Result<()> {
        self.verify_local_unchanged()
    }

    fn verify_before_query(&self) -> Result<()> {
        if let NativeBackend::Remote { source, .. } = &self.backend {
            source.lock().unwrap().begin_query();
        }
        if self.fused_open
            && self
                .fresh_remote_open
                .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            return Ok(());
        }
        self.verify_immutable()
    }

    fn begin_query_budget(&self) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source, .. } => source.lock().unwrap().begin_query_budget(),
        }
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source, .. } => {
                source.lock().unwrap().begin_verified_query(renew)
            }
        }
    }

    fn end_verified_query(&self) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source, .. } => source.lock().unwrap().end_verified_query(),
        }
    }

    fn identity_descriptor(&self) -> Option<Value> {
        self.descriptor.clone()
    }

    fn registered_http_identity(&self) -> Option<crate::io::RemoteIdentity> {
        match &self.backend {
            NativeBackend::Remote { source, .. } => {
                Some(source.lock().unwrap().registered_identity())
            }
            NativeBackend::Local { .. } => None,
        }
    }

    fn export_header(
        &self,
        max_bytes: usize,
        _include_directory: bool,
        cancel: &AtomicBool,
    ) -> Result<crate::header_cache::HeaderSnapshot> {
        let NativeBackend::Remote { source, .. } = &self.backend else {
            bail!("header cache export is only supported for remote GeoTIFF/COG sources");
        };
        let canonical_location = self
            .remote_location
            .clone()
            .context("remote canonical location unavailable for header export")?;
        let mut src = source.lock().unwrap();
        src.check_valid()?;
        let version = src.version().clone();
        ensure!(
            !self.header_ranges.is_empty(),
            "no TIFF metadata header ranges recorded for export"
        );
        let max_bytes = max_bytes.min(crate::header_cache::MAX_HEADER_CACHE_BYTES);
        let total_needed: u64 = self
            .header_ranges
            .iter()
            .try_fold(0u64, |acc, &(_, len)| acc.checked_add(len))
            .context("header export size overflow")?;
        ensure!(
            total_needed <= max_bytes as u64,
            "TIFF header ({total_needed} bytes) exceeds export max_bytes ({max_bytes})"
        );
        ensure!(
            self.header_ranges.len() <= crate::header_cache::MAX_RANGES,
            "TIFF header range count exceeds export limit"
        );
        let mut ranges = Vec::with_capacity(self.header_ranges.len());
        let max_req = src.max_range_bytes();
        for &(offset, len) in &self.header_ranges {
            check_cancel(cancel)?;
            let mut buf = Vec::with_capacity(len as usize);
            let mut cur = offset;
            let mut rem = len;
            while rem > 0 {
                let step = rem.min(max_req);
                buf.extend_from_slice(&src.read_range_cancellable(cur, step, cancel)?);
                cur += step;
                rem -= step;
            }
            ranges.push((offset, buf));
        }
        Ok(crate::header_cache::HeaderSnapshot {
            format: crate::header_cache::HeaderFormat::Geotiff,
            canonical_location,
            byte_length: version.length,
            etag: version.etag,
            modified: version.modified,
            ranges,
        })
    }

    fn access_layout(&self) -> Value {
        let mut layout = self.interpretation.clone();
        layout["reader"] = json!("skarve_native_geotiff");
        layout["tiled"] = json!(self.layout.is_tiled);
        layout["tile_size"] = json!([self.layout.tile_w, self.layout.tile_h]);
        layout["planar"] = json!(match self.layout.planar {
            PlanarConfig::Band => "BAND",
            PlanarConfig::Pixel => "PIXEL",
        });
        layout["cog_framed_tiles"] = json!(self.layout.cog_leader_bytes > 0);
        layout["cog_ghost_header"] = json!(self.is_cog_ghost);
        layout
    }

    fn diagnostics(&self) -> Value {
        let is_remote = matches!(self.backend, NativeBackend::Remote { .. });
        let remote = match &self.backend {
            NativeBackend::Remote { source, .. } => Some(source.lock().unwrap().metrics.clone()),
            NativeBackend::Local { .. } => None,
        };
        json!({
            "kind": if is_remote { "http_original" } else { "local_original" },
            "reader": "skarve_native_geotiff",
            "content_verification_bytes": self.verified_bytes,
            "content_verification_ms": self.verification_ms,
            "format_probe_bytes": self.format_probe_bytes,
            "metadata_prefix_seed_bytes": self.metadata_prefix_seed_bytes,
            "identity_policy": if self.descriptor.is_some() {
                if self.verified_bytes > 0 { "verified_registration" } else { "trusted_manifest" }
            } else {
                "session_stat_or_object_validator"
            },
            "remote": remote,
            "adapter_retained_capacity_bytes": self.retained_memory_bound(),
            "physical_bytes_known": is_remote,
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        let downloads = match &self.backend {
            NativeBackend::Remote { source, .. } => source.lock().unwrap().cache_byte_capacity(),
            NativeBackend::Local { .. } => 0,
        };
        let table = table_bytes(&self.layout, self.mask.as_ref());
        if let Some(chunks) = self.kept_with_others {
            let bands = self.bands.len() * size_of::<BandInfo>();
            // What describes the raster is there twice, in some form.
            let known = 2 * described_bytes(&self.metadata, &self.raw_metadata) + bands;
            return size_of::<Self>() + table + known + downloads + chunks + (8 << 10);
        }
        crate::source::NATIVE_SOURCE_RETAINED_BYTES
            .max(table)
            .saturating_add(downloads.saturating_sub(8 << 20))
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
        let chunk = self.layout.expected_decoded_bytes(0);
        out.checked_add(chunk)
            .and_then(|n| n.checked_add(self.mask_bound(cells, indices)))
            .and_then(|n| n.checked_add(crate::source::source_window_overhead(indices.len())))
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
        let bw = self.layout.scalar_type.byte_width() + 1;
        let out = cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(bw))
            .context("raw window buffer overflow")?;
        let chunk = self.layout.expected_decoded_bytes(0);
        out.checked_add(chunk)
            .and_then(|n| n.checked_add(self.mask_bound(cells, indices)))
            .and_then(|n| n.checked_add(crate::source::source_window_overhead(indices.len())))
            .and_then(|n| n.checked_add(self.remote_transport_bound()))
            .context("raw window buffer bound overflow")
    }

    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if !matches!(self.backend, NativeBackend::Remote { .. }) || windows.is_empty() {
            return Ok(());
        }
        let mut chunks: Vec<usize> = (windows.iter())
            .flat_map(|&window| self.chunks_in(window, bands))
            .collect();
        chunks.sort_unstable();
        chunks.dedup();
        let _held = self.prefetch_remote_chunks(&chunks, max_bytes, cancel)?;
        Ok(())
    }

    fn join(&mut self, others: &Together) {
        // Its chunks are kept with those of the others.
        self.shared_chunks = SharedChunks::of(&others.chunks);
        self.tile_cache_cap = 0;
        self.kept_with_others = Some(others.chunks_kept);
        match &mut self.backend {
            NativeBackend::Local { file, .. } => file.join(&others.files),
            NativeBackend::Remote { source, pieces, .. } => {
                let source = source.get_mut().unwrap();
                source.share_requests(&others.requests);
                source.limit_cache(others.downloads_kept);
                pieces.share(&others.requests);
            }
        }
        let mask = self.mask.as_mut().and_then(|mask| mask.file.as_mut());
        mask.into_iter().for_each(|file| file.join(&others.files));
    }

    fn requests_at_once(&self) -> usize {
        match &self.backend {
            NativeBackend::Remote { source, .. } => source.lock().unwrap().max_concurrency(),
            NativeBackend::Local { .. } => 0,
        }
    }

    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        if !matches!(self.backend, NativeBackend::Remote { .. }) {
            return Ok(Ahead::nothing_for(wanted.len()));
        }
        let size = |part: Wanted<'_>, counted: &mut Counted| self.bytes_to_download(part, counted);
        let (enough_for, bytes) = enough_for(wanted, max_bytes, size);
        let parts = wanted[..enough_for].iter();
        let chunks: BTreeSet<usize> = parts
            .flat_map(|&part| self.chunks_to_download(part))
            .collect();
        Ok(Ahead {
            enough_for,
            bytes,
            held: self.download_chunks(chunks, cancel)?,
        })
    }

    fn bytes_to_download(&self, part: Wanted<'_>, counted: &mut Counted) -> usize {
        if !matches!(self.backend, NativeBackend::Remote { .. }) {
            return 0;
        }
        let chunks = self.chunks_to_download(part).into_iter();
        let new = chunks.filter(|&chunk| counted.add(self, [chunk, 0, 0]));
        new.map(|chunk| self.place_of(chunk).1 as usize).sum()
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
        self.verify_local_unchanged()?;
        ensure!(
            width > 0
                && height > 0
                && x + width <= self.layout.width
                && y + height <= self.layout.height,
            "window lies outside raster"
        );
        ensure!(
            self.raw_read_buffer_bound(width, height, indices)? <= max_bytes,
            "raw window exceeds memory budget"
        );
        let started = Instant::now();
        let cells = width * height;
        let bw = self.layout.scalar_type.byte_width();
        let mut out_bands: Vec<RawBandWindow> = indices
            .iter()
            .map(|_| RawBandWindow {
                samples_le: vec![0u8; cells * bw],
                mask: vec![255u8; cells],
            })
            .collect();

        let tx0 = x / self.layout.tile_w;
        let tx1 = (x + width - 1) / self.layout.tile_w;
        let ty0 = y / self.layout.tile_h;
        let ty1 = (y + height - 1) / self.layout.tile_h;

        let mut io_calls = 0usize;
        let cache_limit = 16 << 20;
        let remote_wave_cap = self.remote_cache_wave_cap();
        let is_masked = self.are_masked(indices);

        match self.layout.planar {
            PlanarConfig::Band => {
                if let Some(wave_cap) = remote_wave_cap {
                    let mut items =
                        Vec::with_capacity(indices.len() * (ty1 - ty0 + 1) * (tx1 - tx0 + 1));
                    for (out_i, &bi) in indices.iter().enumerate() {
                        let pb = self.mapping[bi];
                        for ty in ty0..=ty1 {
                            for tx in tx0..=tx1 {
                                items.push((out_i, ty, tx, self.layout.tile_index(pb, ty, tx)));
                            }
                        }
                    }
                    let mut wave_cidxs = Vec::new();
                    let mut pos = 0usize;
                    while pos < items.len() {
                        check_cancel(cancel)?;
                        wave_cidxs.clear();
                        let mut end = pos;
                        let mut bytes = 0usize;
                        while end < items.len() && wave_cidxs.len() < 128 {
                            let cidx = items[end].3;
                            let enc =
                                (self.layout.tile_byte_counts[cidx] as usize).saturating_add(128);
                            if end > pos && bytes.saturating_add(enc) > wave_cap {
                                break;
                            }
                            bytes = bytes.saturating_add(enc);
                            wave_cidxs.push(cidx);
                            end += 1;
                        }
                        if is_masked {
                            for &(_, ty, tx, _) in &items[pos..end] {
                                wave_cidxs.extend(self.masks_at(indices, [tx, ty]));
                            }
                        }
                        let _held = self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                        for &(out_i, ty, tx, cidx) in &items[pos..end] {
                            check_cancel(cancel)?;
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                            if did_io {
                                io_calls += 1;
                            }
                            let dst = &mut out_bands[out_i].samples_le;
                            let tile_x0 = tx * self.layout.tile_w;
                            let tile_y0 = ty * self.layout.tile_h;
                            let rx0 = x.max(tile_x0);
                            let ry0 = y.max(tile_y0);
                            let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                            let ry1 = (y + height).min(tile_y0 + self.layout.tile_h);
                            let cols = rx1 - rx0;
                            for row in ry0..ry1 {
                                let src_off =
                                    ((row - tile_y0) * self.layout.tile_w + (rx0 - tile_x0)) * bw;
                                let dst_off = ((row - y) * width + (rx0 - x)) * bw;
                                dst[dst_off..dst_off + cols * bw]
                                    .copy_from_slice(&tile[src_off..src_off + cols * bw]);
                            }
                        }
                        pos = end;
                    }
                } else if matches!(self.backend, NativeBackend::Local { .. })
                    && indices.len() * (ty1 - ty0 + 1) * (tx1 - tx0 + 1) >= 2
                {
                    let mut jobs =
                        Vec::with_capacity(indices.len() * (ty1 - ty0 + 1) * (tx1 - tx0 + 1));
                    for (out_i, &bi) in indices.iter().enumerate() {
                        let pb = self.mapping[bi];
                        for ty in ty0..=ty1 {
                            for tx in tx0..=tx1 {
                                jobs.push((out_i, ty, tx, self.layout.tile_index(pb, ty, tx)));
                            }
                        }
                    }
                    let per_tile = self.layout.expected_decoded_bytes(ty0).max(1);
                    let max_w = ((max_bytes / 2) / per_tile).clamp(1, parallel::MAX_THREADS);
                    let workers = parallel::effective_threads(None).min(max_w).max(1);
                    if workers > 1 {
                        let decoded_tiles =
                            parallel::map_indexed(workers, jobs.len(), cancel, |ji| {
                                let (out_i, ty, tx, cidx) = jobs[ji];
                                let tile_y0 = ty * self.layout.tile_h;
                                let rows = self.layout.chunk_rows(ty);
                                let ry0 = y.max(tile_y0);
                                let ry1 = (y + height).min(tile_y0 + rows);
                                let row_lo = ry0 - tile_y0;
                                let row_hi = ry1 - tile_y0;
                                TL_DECODE_SCRATCH.with(|cell| {
                                    let mut scratch = cell.borrow_mut();
                                    let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                    let did_io = self.decode_physical_chunk_local_rows(
                                        cidx,
                                        ty,
                                        row_lo,
                                        row_hi,
                                        tile_buf,
                                        comp_buf,
                                        pred_scratch,
                                        cancel,
                                    )?;
                                    let tile_x0 = tx * self.layout.tile_w;
                                    let rx0 = x.max(tile_x0);
                                    let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                                    let cols = rx1 - rx0;
                                    let sub_rows = ry1 - ry0;
                                    let mut rect = vec![0u8; sub_rows * cols * bw];
                                    for r in 0..sub_rows {
                                        let src_off = ((row_lo + r) * self.layout.tile_w
                                            + (rx0 - tile_x0))
                                            * bw;
                                        rect[r * cols * bw..(r + 1) * cols * bw].copy_from_slice(
                                            &tile_buf[src_off..src_off + cols * bw],
                                        );
                                    }
                                    Ok((out_i, rx0, ry0, cols, sub_rows, rect, did_io))
                                })
                            })?;
                        for (out_i, rx0, ry0, cols, sub_rows, rect, did_io) in decoded_tiles {
                            if did_io {
                                io_calls += 1;
                            }
                            let dst = &mut out_bands[out_i].samples_le;
                            for r in 0..sub_rows {
                                let dst_off = ((ry0 + r - y) * width + (rx0 - x)) * bw;
                                dst[dst_off..dst_off + cols * bw]
                                    .copy_from_slice(&rect[r * cols * bw..(r + 1) * cols * bw]);
                            }
                        }
                    } else {
                        for (out_i, ty, tx, cidx) in jobs {
                            check_cancel(cancel)?;
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                            if did_io {
                                io_calls += 1;
                            }
                            let dst = &mut out_bands[out_i].samples_le;
                            let tile_x0 = tx * self.layout.tile_w;
                            let tile_y0 = ty * self.layout.tile_h;
                            let rx0 = x.max(tile_x0);
                            let ry0 = y.max(tile_y0);
                            let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                            let ry1 = (y + height).min(tile_y0 + self.layout.tile_h);
                            let cols = rx1 - rx0;
                            for row in ry0..ry1 {
                                let src_off =
                                    ((row - tile_y0) * self.layout.tile_w + (rx0 - tile_x0)) * bw;
                                let dst_off = ((row - y) * width + (rx0 - x)) * bw;
                                dst[dst_off..dst_off + cols * bw]
                                    .copy_from_slice(&tile[src_off..src_off + cols * bw]);
                            }
                        }
                    }
                } else {
                    for (out_i, &bi) in indices.iter().enumerate() {
                        let pb = self.mapping[bi];
                        let dst = &mut out_bands[out_i].samples_le;
                        for ty in ty0..=ty1 {
                            for tx in tx0..=tx1 {
                                check_cancel(cancel)?;
                                let cidx = self.layout.tile_index(pb, ty, tx);
                                let (tile, _hit, did_io) =
                                    self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                                if did_io {
                                    io_calls += 1;
                                }
                                let tile_x0 = tx * self.layout.tile_w;
                                let tile_y0 = ty * self.layout.tile_h;
                                let rx0 = x.max(tile_x0);
                                let ry0 = y.max(tile_y0);
                                let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                                let ry1 = (y + height).min(tile_y0 + self.layout.tile_h);
                                let cols = rx1 - rx0;
                                for row in ry0..ry1 {
                                    let src_off = ((row - tile_y0) * self.layout.tile_w
                                        + (rx0 - tile_x0))
                                        * bw;
                                    let dst_off = ((row - y) * width + (rx0 - x)) * bw;
                                    dst[dst_off..dst_off + cols * bw]
                                        .copy_from_slice(&tile[src_off..src_off + cols * bw]);
                                }
                            }
                        }
                    }
                }
            }
            PlanarConfig::Pixel => {
                let stride = self.layout.samples_per_pixel * bw;
                if let Some(wave_cap) = remote_wave_cap {
                    let mut items = Vec::with_capacity((ty1 - ty0 + 1) * (tx1 - tx0 + 1));
                    for ty in ty0..=ty1 {
                        for tx in tx0..=tx1 {
                            items.push((ty, tx, self.layout.tile_index(0, ty, tx)));
                        }
                    }
                    let mut wave_cidxs = Vec::new();
                    let mut pos = 0usize;
                    while pos < items.len() {
                        check_cancel(cancel)?;
                        wave_cidxs.clear();
                        let mut end = pos;
                        let mut bytes = 0usize;
                        while end < items.len() && wave_cidxs.len() < 128 {
                            let cidx = items[end].2;
                            let enc =
                                (self.layout.tile_byte_counts[cidx] as usize).saturating_add(128);
                            if end > pos && bytes.saturating_add(enc) > wave_cap {
                                break;
                            }
                            bytes = bytes.saturating_add(enc);
                            wave_cidxs.push(cidx);
                            end += 1;
                        }
                        if is_masked {
                            for &(ty, tx, _) in &items[pos..end] {
                                wave_cidxs.extend(self.masks_at(indices, [tx, ty]));
                            }
                        }
                        let _held = self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                        for &(ty, tx, cidx) in &items[pos..end] {
                            check_cancel(cancel)?;
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                            if did_io {
                                io_calls += 1;
                            }
                            let tile_x0 = tx * self.layout.tile_w;
                            let tile_y0 = ty * self.layout.tile_h;
                            let rx0 = x.max(tile_x0);
                            let ry0 = y.max(tile_y0);
                            let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                            let ry1 = (y + height).min(tile_y0 + self.layout.tile_h);
                            for row in ry0..ry1 {
                                for col in rx0..rx1 {
                                    let src_px = ((row - tile_y0) * self.layout.tile_w
                                        + (col - tile_x0))
                                        * stride;
                                    let dst_px = ((row - y) * width + (col - x)) * bw;
                                    for (out_i, &bi) in indices.iter().enumerate() {
                                        let pb = self.mapping[bi];
                                        let s = src_px + pb * bw;
                                        out_bands[out_i].samples_le[dst_px..dst_px + bw]
                                            .copy_from_slice(&tile[s..s + bw]);
                                    }
                                }
                            }
                        }
                        pos = end;
                    }
                } else {
                    for ty in ty0..=ty1 {
                        for tx in tx0..=tx1 {
                            check_cancel(cancel)?;
                            let cidx = self.layout.tile_index(0, ty, tx);
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                            if did_io {
                                io_calls += 1;
                            }
                            let tile_x0 = tx * self.layout.tile_w;
                            let tile_y0 = ty * self.layout.tile_h;
                            let rx0 = x.max(tile_x0);
                            let ry0 = y.max(tile_y0);
                            let rx1 = (x + width).min(tile_x0 + self.layout.tile_w);
                            let ry1 = (y + height).min(tile_y0 + self.layout.tile_h);
                            for row in ry0..ry1 {
                                for col in rx0..rx1 {
                                    let src_px = ((row - tile_y0) * self.layout.tile_w
                                        + (col - tile_x0))
                                        * stride;
                                    let dst_px = ((row - y) * width + (col - x)) * bw;
                                    for (out_i, &bi) in indices.iter().enumerate() {
                                        let pb = self.mapping[bi];
                                        let s = src_px + pb * bw;
                                        out_bands[out_i].samples_le[dst_px..dst_px + bw]
                                            .copy_from_slice(&tile[s..s + bw]);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut masks = BTreeMap::new();
        for (out, &index) in out_bands.iter_mut().zip(indices) {
            let band = &self.bands[self.mapping[index]];
            if band.mask != Mask::Nothing {
                if !masks.contains_key(&band.mask) {
                    let mask = self.read_mask(band.mask, [x, y, width, height], cancel)?;
                    masks.insert(band.mask, mask);
                }
                out.mask.copy_from_slice(&masks[&band.mask]);
            } else if let Some(nodata) = band.nodata {
                apply_nodata_mask(
                    &mut out.mask,
                    &out.samples_le,
                    self.layout.scalar_type,
                    nodata,
                );
            }
        }
        self.verify_local_unchanged()?;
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
        let (raw, mut metrics) = self.read_raw_selected_window_cancellable(
            x, y, width, height, indices, max_bytes, cancel,
        )?;
        let norm_started = Instant::now();
        let raster = raw.normalize(
            &self.raw_metadata,
            &self.metadata,
            x,
            y,
            indices,
            max_bytes,
            cancel,
        )?;
        metrics.normalization_ms = norm_started.elapsed().as_secs_f64() * 1000.0;
        Ok((raster, metrics))
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.layout.tile_w, self.layout.tile_h))
    }

    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.layout.tile_w, self.layout.scan_rows()))
    }

    fn begin_scan(&self) {
        self.shared_chunks.begin_query();
    }

    fn end_scan(&self) {
        self.shared_chunks.end_query();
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
        self.verify_local_unchanged()?;
        if self.are_masked(bands.iter().chain(&weight_band)) {
            return Ok(None);
        }
        let waves = crate::streaming::TileWaves::new(tasks, bands.len(), options, max_bytes)?;
        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            return Ok(Some(NativeTileReduction::empty(&recipe, bands.len())));
        }

        let per_chunk_bytes = self.layout.expected_decoded_bytes(0);
        // Bound worker count so concurrent decode scratch always stays strictly within `max_bytes`.
        let worker_scratch = per_chunk_bytes.saturating_mul(2).max(1);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);
        let compact_cache_limit = if cache_budget_bytes > 0 {
            cache_budget_bytes.min(self.tile_cache_cap)
        } else {
            self.tile_cache_cap
        };

        let remote_wave_cap = self.remote_cache_wave_cap();
        // For BAND-planar multi-band rasters (e.g., 20-band WorldPop), parallelize across
        // `(task_idx, band_pos)` pairs when weight_band is None so even a 4-tile 20-band
        // query fans out across all 80 independent chunks across all CPU cores!
        if self.layout.planar == PlanarConfig::Band && weight_band.is_none() {
            let total_jobs = tasks.len() * bands.len();
            let use_cache = compact_cache_limit > 0;
            // Keep existing hits alive even if earlier waves evict them.
            // There are at most 1024 cached chunks, but potentially millions of jobs.
            let mut pre_cached = BTreeMap::new();
            if use_cache {
                let mut cache = self.tile_cache.lock().unwrap();
                if !cache.entries.is_empty() {
                    // For a small query, look up the few keys directly.
                    let keys = (total_jobs > 16).then(|| {
                        cache
                            .entries
                            .iter()
                            .map(|(key, _, _)| *key)
                            .collect::<BTreeSet<_>>()
                    });
                    for task in tasks {
                        check_cancel(cancel)?;
                        let rows = self.layout.chunk_rows(task.tile_y);
                        let (_, row_hi) = selection_row_bounds(&task.spans, &task.cells, rows);
                        let req_rows = row_hi.max(usize::from(rows > 0));
                        for &band in bands {
                            let key = self.layout.tile_index(
                                self.mapping[band],
                                task.tile_y,
                                task.tile_x,
                            );
                            if keys.as_ref().is_none_or(|keys| keys.contains(&key))
                                && let Some(hit) = cache.get_at_least(key, req_rows)
                            {
                                pre_cached.insert(key, hit);
                            }
                        }
                    }
                }
            }
            let max_cache_slots = if use_cache && per_chunk_bytes > 0 {
                (compact_cache_limit / per_chunk_bytes).min(CompactTileCache::MAX_ENTRIES)
            } else {
                0
            };
            let run_job = |job: usize| -> Result<(usize, Acc, f64, f64, bool, bool, usize)> {
                let task_idx = job / bands.len();
                let band_pos = job % bands.len();
                let task = &tasks[task_idx];
                let phys_band = self.mapping[bands[band_pos]];
                let cidx = self.layout.tile_index(phys_band, task.tile_y, task.tile_x);
                let rows = self.layout.chunk_rows(task.tile_y);
                let should_cache_job = use_cache
                    && (matches!(self.backend, NativeBackend::Remote { .. })
                        || (max_cache_slots > 0 && job + max_cache_slots >= total_jobs));

                let mut acc = Acc::new(&recipe);
                let read_ms;
                let agg_ms;
                let mut hit = false;
                let did_io;
                let decoded_len;

                if let Some(tile_arc) = pre_cached.get(&cidx) {
                    read_ms = 0.0;
                    hit = true;
                    did_io = false;
                    decoded_len = tile_arc.len();
                    let t1 = Instant::now();
                    let view = self.make_view(tile_arc, phys_band, rows);
                    reduce_typed_tile_into(
                        &mut acc,
                        &view,
                        &task.spans,
                        &task.cells,
                        None,
                        cancel,
                    )?;
                    agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                } else if !should_cache_job {
                    if matches!(self.backend, NativeBackend::Local { .. }) {
                        let (row_lo, row_hi) = selection_row_bounds(&task.spans, &task.cells, rows);
                        let (io, dlen, rms, ams) = TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                            let mut scratch = cell.borrow_mut();
                            let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                            let t0 = Instant::now();
                            let io = self.decode_physical_chunk_local_rows(
                                cidx,
                                task.tile_y,
                                row_lo,
                                row_hi,
                                tile_buf,
                                comp_buf,
                                pred_scratch,
                                cancel,
                            )?;
                            let rms = t0.elapsed().as_secs_f64() * 1000.0;
                            let dlen = tile_buf.len();
                            let t1 = Instant::now();
                            let view = self.make_view(tile_buf, phys_band, rows);
                            reduce_typed_tile_into(
                                &mut acc,
                                &view,
                                &task.spans,
                                &task.cells,
                                None,
                                cancel,
                            )?;
                            let ams = t1.elapsed().as_secs_f64() * 1000.0;
                            Ok((io, dlen, rms, ams))
                        })?;
                        did_io = io;
                        decoded_len = dlen;
                        read_ms = rms;
                        agg_ms = ams;
                    } else {
                        let t0 = Instant::now();
                        let (tile_arc, h, io) = self.read_or_cache_chunk_with_probe(
                            self.image(),
                            cidx,
                            0,
                            false,
                            cancel,
                        )?;
                        read_ms = t0.elapsed().as_secs_f64() * 1000.0;
                        hit = h;
                        did_io = io;
                        decoded_len = tile_arc.len();
                        let t1 = Instant::now();
                        let view = self.make_view(&tile_arc, phys_band, rows);
                        reduce_typed_tile_into(
                            &mut acc,
                            &view,
                            &task.spans,
                            &task.cells,
                            None,
                            cancel,
                        )?;
                        agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                    }
                } else {
                    let (_, row_hi) = selection_row_bounds(&task.spans, &task.cells, rows);
                    let req_rows = row_hi.max(usize::from(rows > 0));
                    let t0 = Instant::now();
                    let (tile_arc, h, io) = self.read_or_cache_chunk_rows_with_probe(
                        self.image(),
                        cidx,
                        req_rows,
                        compact_cache_limit,
                        false,
                        cancel,
                    )?;
                    read_ms = t0.elapsed().as_secs_f64() * 1000.0;
                    hit = h;
                    did_io = io;
                    decoded_len = tile_arc.len();
                    let t1 = Instant::now();
                    let row_bytes = self.layout.row_bytes().max(1);
                    let valid_rows = (tile_arc.len() / row_bytes).min(rows);
                    let view = self.make_view(&tile_arc, phys_band, valid_rows);
                    reduce_typed_tile_into(
                        &mut acc,
                        &view,
                        &task.spans,
                        &task.cells,
                        None,
                        cancel,
                    )?;
                    agg_ms = t1.elapsed().as_secs_f64() * 1000.0;
                }
                Ok((band_pos, acc, read_ms, agg_ms, hit, did_io, decoded_len))
            };

            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut cache_hits = 0usize;
            let mut cache_misses = 0usize;
            let mut io_calls = 0usize;
            let mut decoded_bytes = 0u64;
            let mut read_decode_ms = 0.0f64;
            let mut aggregation_ms = 0.0f64;
            let mut max_res = 0usize;
            for jobs in waves.ranges(bands.len()) {
                check_cancel(cancel)?;
                let partial: Vec<(usize, Acc, f64, f64, bool, bool, usize)> =
                    if let Some(wave_cap) = remote_wave_cap {
                        let mut slots: Vec<Option<(usize, Acc, f64, f64, bool, bool, usize)>> =
                            (0..jobs.len()).map(|_| None).collect();
                        let mut uncached: Vec<(u64, usize, usize)> = Vec::with_capacity(jobs.len());
                        for job in jobs.clone() {
                            let task = &tasks[job / bands.len()];
                            let phys_band = self.mapping[bands[job % bands.len()]];
                            let cidx = self.layout.tile_index(phys_band, task.tile_y, task.tile_x);
                            if pre_cached.contains_key(&cidx) {
                                slots[job - jobs.start] = Some(run_job(job)?);
                            } else {
                                uncached.push((self.layout.tile_offsets[cidx], cidx, job));
                            }
                        }
                        uncached.sort_unstable_by_key(|&(off, cidx, job)| (off, cidx, job));
                        let mut wave_cidxs = Vec::new();
                        let mut pos = 0usize;
                        while pos < uncached.len() {
                            check_cancel(cancel)?;
                            wave_cidxs.clear();
                            let mut end = pos;
                            let mut bytes = 0usize;
                            let mut last_cidx = usize::MAX;
                            // The range source splits long lists at the request limit,
                            // keeping adjacent demands together where possible.
                            while end < uncached.len() {
                                let cidx = uncached[end].1;
                                if cidx != last_cidx {
                                    let enc = (self.layout.tile_byte_counts[cidx] as usize)
                                        .saturating_add(128);
                                    if end > pos && bytes.saturating_add(enc) > wave_cap {
                                        break;
                                    }
                                    bytes = bytes.saturating_add(enc);
                                    wave_cidxs.push(cidx);
                                    last_cidx = cidx;
                                }
                                end += 1;
                            }
                            let _held =
                                self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                            let wave = &uncached[pos..end];
                            let wave_out = parallel::map_indexed(
                                effective_workers,
                                wave.len(),
                                cancel,
                                |wi| {
                                    let job = wave[wi].2;
                                    Ok((job, run_job(job)?))
                                },
                            )?;
                            for (job, item) in wave_out {
                                slots[job - jobs.start] = Some(item);
                            }
                            pos = end;
                        }
                        slots
                            .into_iter()
                            .map(|o| o.expect("all jobs completed"))
                            .collect()
                    } else {
                        parallel::map_indexed(effective_workers, jobs.len(), cancel, |i| {
                            run_job(jobs.start + i)
                        })?
                    };

                // Deterministic canonical merge in task order 0..tasks.len().
                for (band_pos, acc, rms, ams, hit, did_io, dlen) in partial {
                    accumulators[band_pos].merge_acc(acc)?;
                    if hit {
                        cache_hits += 1;
                    } else {
                        cache_misses += 1;
                        decoded_bytes += dlen as u64;
                    }
                    if did_io {
                        io_calls += 1;
                    }
                    read_decode_ms += rms;
                    aggregation_ms += ams;
                    max_res = max_res.max(dlen);
                }
            }
            self.verify_local_unchanged()?;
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

        // PIXEL-interleaved or weighted BAND-planar: parallelize across tile tasks.
        let reduce = |task_idx: usize| {
            let task = &tasks[task_idx];
            let rows = self.layout.chunk_rows(task.tile_y);
            let mut band_accs: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut read_ms = 0.0f64;
            let mut agg_ms = 0.0f64;
            let mut hits = 0usize;
            let mut misses = 0usize;
            let mut io_calls = 0usize;
            let mut dec_bytes = 0u64;
            let mut max_res = 0usize;

            match self.layout.planar {
                PlanarConfig::Pixel => {
                    let cidx = self.layout.tile_index(0, task.tile_y, task.tile_x);
                    let t0 = Instant::now();
                    let (tile_arc, hit, did_io) =
                        self.read_or_cache_chunk(cidx, compact_cache_limit, cancel)?;
                    read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                    if hit {
                        hits += 1;
                    } else {
                        misses += 1;
                        dec_bytes += tile_arc.len() as u64;
                    }
                    if did_io {
                        io_calls += 1;
                    }
                    max_res = max_res.max(tile_arc.len());
                    let weight_view =
                        weight_band.map(|wb| self.make_view(&tile_arc, self.mapping[wb], rows));
                    let t1 = Instant::now();
                    for (pos, &bi) in bands.iter().enumerate() {
                        let view = self.make_view(&tile_arc, self.mapping[bi], rows);
                        reduce_typed_tile_into(
                            &mut band_accs[pos],
                            &view,
                            &task.spans,
                            &task.cells,
                            weight_view.as_ref(),
                            cancel,
                        )?;
                    }
                    agg_ms += t1.elapsed().as_secs_f64() * 1000.0;
                }
                PlanarConfig::Band => {
                    let wb = weight_band.expect("unweighted Band handled above");
                    let wcidx = self
                        .layout
                        .tile_index(self.mapping[wb], task.tile_y, task.tile_x);
                    let t0 = Instant::now();
                    let (w_arc, whit, wio) =
                        self.read_or_cache_chunk(wcidx, compact_cache_limit, cancel)?;
                    read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                    if whit {
                        hits += 1;
                    } else {
                        misses += 1;
                        dec_bytes += w_arc.len() as u64;
                    }
                    if wio {
                        io_calls += 1;
                    }
                    max_res = max_res.max(w_arc.len());
                    let w_view = self.make_view(&w_arc, self.mapping[wb], rows);
                    for (pos, &bi) in bands.iter().enumerate() {
                        let tile_arc = if bi == wb {
                            Arc::clone(&w_arc)
                        } else {
                            let cidx =
                                self.layout
                                    .tile_index(self.mapping[bi], task.tile_y, task.tile_x);
                            let tb = Instant::now();
                            let (arc, hit, io) =
                                self.read_or_cache_chunk(cidx, compact_cache_limit, cancel)?;
                            read_ms += tb.elapsed().as_secs_f64() * 1000.0;
                            if hit {
                                hits += 1;
                            } else {
                                misses += 1;
                                dec_bytes += arc.len() as u64;
                            }
                            if io {
                                io_calls += 1;
                            }
                            max_res = max_res.max(arc.len());
                            arc
                        };
                        let t1 = Instant::now();
                        let view = self.make_view(&tile_arc, self.mapping[bi], rows);
                        reduce_typed_tile_into(
                            &mut band_accs[pos],
                            &view,
                            &task.spans,
                            &task.cells,
                            Some(&w_view),
                            cancel,
                        )?;
                        agg_ms += t1.elapsed().as_secs_f64() * 1000.0;
                    }
                }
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
        let mut read_bands = std::borrow::Cow::Borrowed(bands);
        if let Some(weight) = weight_band
            && !read_bands.contains(&weight)
        {
            read_bands.to_mut().push(weight);
        }
        waves.run_prepared(
            1,
            effective_workers,
            cancel,
            |jobs| {
                self.prepare_tile_group(
                    &tasks[jobs],
                    &read_bands,
                    remote_wave_cap,
                    max_bytes,
                    cancel,
                )
            },
            reduce,
            |(band_accs, rms, ams, h, m, io, db, mr)| {
                for (dst, src) in accumulators.iter_mut().zip(band_accs) {
                    dst.merge_acc(src)?;
                }
                read_decode_ms += rms;
                aggregation_ms += ams;
                cache_hits += h;
                cache_misses += m;
                io_calls += io;
                decoded_bytes += db;
                max_res = max_res.max(mr);
                Ok(())
            },
        )?;
        self.verify_local_unchanged()?;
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

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.verify_local_unchanged()?;
        let rows = 0..self.layout.chunk_rows(tile_y);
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
        let (layout, rows) = (&self.layout, self.layout.scan_rows());
        let (ty, first) = (tile_y * rows / layout.tile_h, tile_y * rows % layout.tile_h);
        let max_end = (first + rows).min(layout.chunk_rows(ty));
        let wanted_end = if wanted.window[3] > 0 {
            (wanted.window[1] + wanted.window[3])
                .saturating_sub(ty * layout.tile_h)
                .clamp((first + 1).min(max_end), max_end)
        } else {
            max_end
        };
        self.visit_rows(
            [tile_x, ty],
            first..wanted_end,
            wanted.bands,
            max_bytes,
            cancel,
            visitor,
        )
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
        self.verify_local_unchanged()?;
        if self.are_masked(bands) {
            return Ok(None);
        }
        if tiles.is_empty() || bands.is_empty() {
            return Ok(Some(NativeBatchReduction::default()));
        }

        // Group batch sub-windows by physical source tile `(phys_tile_y, phys_tile_x)`
        // in canonical order so a 1024x1024 physical tile serving four 512x512 windows
        // is decoded EXACTLY ONCE into L2/L3 cache!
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

        // Remote backend: prefetch all needed physical chunks upfront in coalesced parallel waves.
        if matches!(self.backend, NativeBackend::Remote { .. }) {
            let mut needed = Vec::with_capacity(groups.len() * bands.len().max(1));
            for &((pty, ptx), _) in &groups {
                match self.layout.planar {
                    PlanarConfig::Pixel => needed.push(self.layout.tile_index(0, pty, ptx)),
                    PlanarConfig::Band => {
                        for &bi in bands {
                            needed.push(self.layout.tile_index(self.mapping[bi], pty, ptx));
                        }
                    }
                }
            }
            needed.sort_unstable();
            needed.dedup();
            let _held = self.prefetch_remote_chunks(&needed, max_bytes, cancel)?;
        }

        let per_chunk_bytes = self.layout.expected_decoded_bytes(0);
        let worker_scratch = per_chunk_bytes.saturating_mul(2).max(1);
        let max_workers = (max_bytes / worker_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);
        let recipe = Recipe::new(options);
        let cache_limit = self.tile_cache_cap.min(max_bytes);

        let mut total_io_calls = 0usize;
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;

        let total_jobs = match self.layout.planar {
            PlanarConfig::Band => groups.len() * bands.len(),
            PlanarConfig::Pixel => groups.len(),
        };

        let group_row_bounds = |win_indices: &[usize], rows: usize| -> (usize, usize) {
            let mut lo = rows;
            let mut hi = 0usize;
            for &wi in win_indices {
                let w = &tiles[wi];
                for sel in &w.selections {
                    for s in sel.spans {
                        let r = w.local_y + s.row;
                        lo = lo.min(r);
                        hi = hi.max(r + 1);
                    }
                    for c in sel.cells {
                        let r = w.local_y + c.row;
                        lo = lo.min(r);
                        hi = hi.max(r + 1);
                    }
                }
            }
            if lo >= hi { (0, 0) } else { (lo, hi.min(rows)) }
        };

        // Fast single-threaded path: reduce directly into `accumulators` with zero partial Accs
        // and zero per-tile heap allocations on local sources.
        if effective_workers <= 1 || total_jobs < 2 {
            match self.layout.planar {
                PlanarConfig::Band => {
                    for &((pty, ptx), ref win_indices) in &groups {
                        let rows = self.layout.chunk_rows(pty);
                        let (row_lo, row_hi) = group_row_bounds(win_indices, rows);
                        for (bp, &bi) in bands.iter().enumerate() {
                            check_cancel(cancel)?;
                            let phys_band = self.mapping[bi];
                            let cidx = self.layout.tile_index(phys_band, pty, ptx);
                            if matches!(self.backend, NativeBackend::Local { .. }) {
                                let (io, rms, ams) =
                                    TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                        let mut scratch = cell.borrow_mut();
                                        let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                        let t0 = Instant::now();
                                        let io = self.decode_physical_chunk_local_rows(
                                            cidx,
                                            pty,
                                            row_lo,
                                            row_hi,
                                            tile_buf,
                                            comp_buf,
                                            pred_scratch,
                                            cancel,
                                        )?;
                                        let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                        let t1 = Instant::now();
                                        let view = self.make_view(tile_buf, phys_band, rows);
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
                                        Ok((io, rms, ams))
                                    })?;
                                if io {
                                    total_io_calls += 1;
                                }
                                total_read_ms += rms;
                                total_red_ms += ams;
                            } else {
                                let t0 = Instant::now();
                                let (arc, _hit, io) =
                                    self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                                total_read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                                if io {
                                    total_io_calls += 1;
                                }
                                let t1 = Instant::now();
                                let view = self.make_view(&arc, phys_band, rows);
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
                    }
                }
                PlanarConfig::Pixel => {
                    for &((pty, ptx), ref win_indices) in &groups {
                        check_cancel(cancel)?;
                        let rows = self.layout.chunk_rows(pty);
                        let (row_lo, row_hi) = group_row_bounds(win_indices, rows);
                        let cidx = self.layout.tile_index(0, pty, ptx);
                        if matches!(self.backend, NativeBackend::Local { .. }) {
                            let (io, rms, ams) = TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                let mut scratch = cell.borrow_mut();
                                let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                let t0 = Instant::now();
                                let io = self.decode_physical_chunk_local_rows(
                                    cidx,
                                    pty,
                                    row_lo,
                                    row_hi,
                                    tile_buf,
                                    comp_buf,
                                    pred_scratch,
                                    cancel,
                                )?;
                                let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                let t1 = Instant::now();
                                for (bp, &bi) in bands.iter().enumerate() {
                                    let view = self.make_view(tile_buf, self.mapping[bi], rows);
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
                                }
                                let ams = t1.elapsed().as_secs_f64() * 1000.0;
                                Ok((io, rms, ams))
                            })?;
                            if io {
                                total_io_calls += 1;
                            }
                            total_read_ms += rms;
                            total_red_ms += ams;
                        } else {
                            let t0 = Instant::now();
                            let (arc, _hit, io) =
                                self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                            total_read_ms += t0.elapsed().as_secs_f64() * 1000.0;
                            if io {
                                total_io_calls += 1;
                            }
                            let t1 = Instant::now();
                            for (bp, &bi) in bands.iter().enumerate() {
                                let view = self.make_view(&arc, self.mapping[bi], rows);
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
                            }
                            total_red_ms += t1.elapsed().as_secs_f64() * 1000.0;
                        }
                    }
                }
            }
            self.verify_local_unchanged()?;
            return Ok(Some(NativeBatchReduction {
                raster_io_calls: total_io_calls,
                read_decode_ms: total_read_ms,
                reduction_ms: total_red_ms,
                raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
            }));
        }

        // Multi-core parallel path in bounded waves with canonical deterministic merge!
        let wave_size = (effective_workers * 8).max(16);
        match self.layout.planar {
            PlanarConfig::Band => {
                let mut job_start = 0usize;
                while job_start < total_jobs {
                    let wave_len = (total_jobs - job_start).min(wave_size);
                    let partial =
                        parallel::map_indexed(effective_workers, wave_len, cancel, |offset| {
                            let job = job_start + offset;
                            let gi = job / bands.len();
                            let bp = job % bands.len();
                            let ((pty, ptx), ref win_indices) = groups[gi];
                            let rows = self.layout.chunk_rows(pty);
                            let (row_lo, row_hi) = group_row_bounds(win_indices, rows);
                            let phys_band = self.mapping[bands[bp]];
                            let cidx = self.layout.tile_index(phys_band, pty, ptx);
                            let sel_cap: usize = win_indices
                                .iter()
                                .map(|&wi| tiles[wi].selections.len())
                                .sum();
                            let mut zone_accs: Vec<(usize, Acc)> = Vec::with_capacity(sel_cap);
                            let (io, rms, ams) =
                                if matches!(self.backend, NativeBackend::Local { .. }) {
                                    TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                        let mut scratch = cell.borrow_mut();
                                        let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                        let t0 = Instant::now();
                                        let io = self.decode_physical_chunk_local_rows(
                                            cidx,
                                            pty,
                                            row_lo,
                                            row_hi,
                                            tile_buf,
                                            comp_buf,
                                            pred_scratch,
                                            cancel,
                                        )?;
                                        let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                        let t1 = Instant::now();
                                        let view = self.make_view(tile_buf, phys_band, rows);
                                        for &wi in win_indices {
                                            let w = &tiles[wi];
                                            for sel in &w.selections {
                                                let mut acc = Acc::new(&recipe);
                                                reduce_typed_tile_into_offset(
                                                    &mut acc, &view, sel.spans, sel.cells,
                                                    w.local_y, w.local_x, None, cancel,
                                                )?;
                                                zone_accs.push((sel.zone, acc));
                                            }
                                        }
                                        let ams = t1.elapsed().as_secs_f64() * 1000.0;
                                        Ok((io, rms, ams))
                                    })?
                                } else {
                                    let t0 = Instant::now();
                                    let (arc, _hit, io) =
                                        self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                                    let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                    let t1 = Instant::now();
                                    let view = self.make_view(&arc, phys_band, rows);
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
                                    (io, rms, ams)
                                };
                            Ok((bp, zone_accs, io, rms, ams))
                        })?;
                    for (bp, zone_accs, io, rms, ams) in partial {
                        for (zone, acc) in zone_accs {
                            accumulators[zone][band_offset + bp].merge_acc(acc)?;
                        }
                        if io {
                            total_io_calls += 1;
                        }
                        total_read_ms += rms;
                        total_red_ms += ams;
                    }
                    job_start += wave_len;
                }
            }
            PlanarConfig::Pixel => {
                let mut g_start = 0usize;
                while g_start < groups.len() {
                    let wave_len = (groups.len() - g_start).min(wave_size);
                    let partial =
                        parallel::map_indexed(effective_workers, wave_len, cancel, |offset| {
                            let gi = g_start + offset;
                            let ((pty, ptx), ref win_indices) = groups[gi];
                            let rows = self.layout.chunk_rows(pty);
                            let (row_lo, row_hi) = group_row_bounds(win_indices, rows);
                            let cidx = self.layout.tile_index(0, pty, ptx);
                            let sel_cap: usize = win_indices
                                .iter()
                                .map(|&wi| tiles[wi].selections.len())
                                .sum();
                            let mut out_entries: Vec<(usize, usize, Acc)> =
                                Vec::with_capacity(sel_cap * bands.len());
                            let (io, rms, ams) =
                                if matches!(self.backend, NativeBackend::Local { .. }) {
                                    TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                        let mut scratch = cell.borrow_mut();
                                        let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                        let t0 = Instant::now();
                                        let io = self.decode_physical_chunk_local_rows(
                                            cidx,
                                            pty,
                                            row_lo,
                                            row_hi,
                                            tile_buf,
                                            comp_buf,
                                            pred_scratch,
                                            cancel,
                                        )?;
                                        let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                        let t1 = Instant::now();
                                        for (bp, &bi) in bands.iter().enumerate() {
                                            let view =
                                                self.make_view(tile_buf, self.mapping[bi], rows);
                                            for &wi in win_indices {
                                                let w = &tiles[wi];
                                                for sel in &w.selections {
                                                    let mut acc = Acc::new(&recipe);
                                                    reduce_typed_tile_into_offset(
                                                        &mut acc, &view, sel.spans, sel.cells,
                                                        w.local_y, w.local_x, None, cancel,
                                                    )?;
                                                    out_entries.push((sel.zone, bp, acc));
                                                }
                                            }
                                        }
                                        let ams = t1.elapsed().as_secs_f64() * 1000.0;
                                        Ok((io, rms, ams))
                                    })?
                                } else {
                                    let t0 = Instant::now();
                                    let (arc, _hit, io) =
                                        self.read_or_cache_chunk(cidx, cache_limit, cancel)?;
                                    let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                    let t1 = Instant::now();
                                    for (bp, &bi) in bands.iter().enumerate() {
                                        let view = self.make_view(&arc, self.mapping[bi], rows);
                                        for &wi in win_indices {
                                            let w = &tiles[wi];
                                            for sel in &w.selections {
                                                let mut acc = Acc::new(&recipe);
                                                reduce_typed_tile_into_offset(
                                                    &mut acc, &view, sel.spans, sel.cells,
                                                    w.local_y, w.local_x, None, cancel,
                                                )?;
                                                out_entries.push((sel.zone, bp, acc));
                                            }
                                        }
                                    }
                                    let ams = t1.elapsed().as_secs_f64() * 1000.0;
                                    (io, rms, ams)
                                };
                            Ok((out_entries, io, rms, ams))
                        })?;
                    for (entries, io, rms, ams) in partial {
                        for (zone, bp, acc) in entries {
                            accumulators[zone][band_offset + bp].merge_acc(acc)?;
                        }
                        if io {
                            total_io_calls += 1;
                        }
                        total_read_ms += rms;
                        total_red_ms += ams;
                    }
                    g_start += wave_len;
                }
            }
        }
        self.verify_local_unchanged()?;
        Ok(Some(NativeBatchReduction {
            raster_io_calls: total_io_calls,
            read_decode_ms: total_read_ms,
            reduction_ms: total_red_ms,
            raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
        }))
    }
}

#[cfg(all(test, feature = "gdal"))]
mod tests {
    use super::*;
    use gdal::{
        DriverManager,
        raster::{Buffer, RasterCreationOptions},
        spatial_ref::SpatialRef,
    };

    fn assert_gdal_parity(
        opts: &[&str],
        width: usize,
        height: usize,
        bands: usize,
        nodata: Option<f64>,
        epsg: u32,
        is_f32: bool,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("parity.tif");
        let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
        let ropts = RasterCreationOptions::from_iter(opts.iter().copied());
        if is_f32 {
            let mut ds = driver
                .create_with_band_type_with_options::<f32, _>(&path, width, height, bands, &ropts)
                .unwrap();
            ds.set_geo_transform(&[500000.0, 10.0, 0.0, 5600000.0, 0.0, -10.0])
                .unwrap();
            ds.set_spatial_ref(&SpatialRef::from_epsg(epsg).unwrap())
                .unwrap();
            for b in 1..=bands {
                let mut rb = ds.rasterband(b).unwrap();
                if let Some(nd) = nodata {
                    rb.set_no_data_value(Some(nd)).unwrap();
                }
                let vals: Vec<f32> = (0..width * height)
                    .map(|i| {
                        if nodata.is_some() && (i + b) % 17 == 0 {
                            nodata.unwrap() as f32
                        } else {
                            ((i as f32) * 0.13 + (b as f32) * 7.5) - 100.0
                        }
                    })
                    .collect();
                rb.write(
                    (0, 0),
                    (width, height),
                    &mut Buffer::new((width, height), vals),
                )
                .unwrap();
            }
            ds.flush_cache().unwrap();
        } else {
            let mut ds = driver
                .create_with_band_type_with_options::<u8, _>(&path, width, height, bands, &ropts)
                .unwrap();
            ds.set_geo_transform(&[3.0, 0.001, 0.0, 54.0, 0.0, -0.001])
                .unwrap();
            ds.set_spatial_ref(&SpatialRef::from_epsg(epsg).unwrap())
                .unwrap();
            for b in 1..=bands {
                let mut rb = ds.rasterband(b).unwrap();
                if let Some(nd) = nodata {
                    rb.set_no_data_value(Some(nd)).unwrap();
                }
                let vals: Vec<u8> = (0..width * height)
                    .map(|i| ((i * 37 + b * 11) % 100) as u8)
                    .collect();
                rb.write(
                    (0, 0),
                    (width, height),
                    &mut Buffer::new((width, height), vals),
                )
                .unwrap();
            }
            ds.flush_cache().unwrap();
        }

        let cancel = AtomicBool::new(false);
        let spec: SourceSpec =
            serde_json::from_value(json!({"location": path.to_string_lossy()})).unwrap();
        let sig = fingerprint(&path).unwrap();
        let native = NativeGeoTiff::try_open_local(&spec, &path, &sig, "test", 0, 0.0, 0, &cancel)
            .unwrap()
            .expect("should hit pure-Rust NativeGeoTiff fast path");

        let gdal_ds = Dataset::open(&path).unwrap();
        let gdal_gt = gdal_ds.geo_transform().unwrap();
        assert_eq!(native.metadata().grid.transform, gdal_gt);
        assert_eq!(native.metadata().grid.crs, format!("EPSG:{epsg}"));
        let all_bands: Vec<usize> = (0..bands).collect();
        let (raster, _) = native
            .read_selected_window_cancellable(0, 0, width, height, &all_bands, 64 << 20, &cancel)
            .unwrap();
        for b in 0..bands {
            let gdal_band = gdal_ds.rasterband(b + 1).unwrap();
            let gvals = gdal_band
                .read_as::<f64>((0, 0), (width, height), (width, height), None)
                .unwrap();
            let gmask = gdal_band
                .open_mask_band()
                .unwrap()
                .read_as::<u8>((0, 0), (width, height), (width, height), None)
                .unwrap();
            assert_eq!(native.metadata().bands[b].nodata, gdal_band.no_data_value());
            for i in 0..width * height {
                let gv = gvals.data()[i];
                let expected_valid = gv.is_finite() && gmask.data()[i] != 0;
                assert_eq!(raster.bands[b].valid[i], expected_valid);
                if expected_valid {
                    assert_eq!(raster.bands[b].values[i], gv);
                }
            }
        }
    }

    #[test]
    fn native_geotiff_matches_gdal_across_codecs_predictors_and_layouts() {
        // 1) WorldCover-like u8 DEFLATE + PREDICTOR=2 tiled
        assert_gdal_parity(
            &[
                "TILED=YES",
                "BLOCKXSIZE=64",
                "BLOCKYSIZE=64",
                "COMPRESS=DEFLATE",
                "PREDICTOR=2",
            ],
            140,
            135,
            1,
            Some(0.0),
            4326,
            false,
        );
        // 2) WorldPop 20-band Float32 DEFLATE + PREDICTOR=3 BAND-interleaved tiled
        assert_gdal_parity(
            &[
                "TILED=YES",
                "BLOCKXSIZE=64",
                "BLOCKYSIZE=64",
                "COMPRESS=DEFLATE",
                "PREDICTOR=3",
                "INTERLEAVE=BAND",
            ],
            100,
            90,
            20,
            Some(-9999.0),
            32631,
            true,
        );
        // 3) LZW + PREDICTOR=3 Float32 PIXEL-interleaved tiled
        assert_gdal_parity(
            &[
                "TILED=YES",
                "BLOCKXSIZE=64",
                "BLOCKYSIZE=64",
                "COMPRESS=LZW",
                "PREDICTOR=3",
                "INTERLEAVE=PIXEL",
            ],
            96,
            80,
            3,
            Some(-9999.0),
            32631,
            true,
        );
        // NoData declared in decimal digits that Float32 samples can only approximate.
        for nodata in [-9999.9, -3.4028235e38, 0.001] {
            assert_gdal_parity(&["COMPRESS=NONE"], 40, 30, 1, Some(nodata), 32631, true);
        }
        // 4) Stripped Uncompressed u8
        assert_gdal_parity(
            &["TILED=NO", "COMPRESS=NONE"],
            111,
            77,
            1,
            None,
            4326,
            false,
        );
        // 5) BigTIFF DEFLATE Float32
        assert_gdal_parity(
            &[
                "BIGTIFF=YES",
                "TILED=YES",
                "BLOCKXSIZE=64",
                "BLOCKYSIZE=64",
                "COMPRESS=DEFLATE",
                "PREDICTOR=3",
            ],
            100,
            100,
            1,
            Some(-9999.0),
            32631,
            true,
        );
    }

    #[test]
    fn unshuffle_planes_simd_matches_scalar_across_lengths() {
        for n in [
            0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 255, 256, 515,
        ] {
            let b0: Vec<u8> = (0..n).map(|i| ((i * 37 + 11) & 0xFF) as u8).collect();
            let b1: Vec<u8> = (0..n).map(|i| ((i * 73 + 29) & 0xFF) as u8).collect();
            let b2: Vec<u8> = (0..n).map(|i| ((i * 109 + 53) & 0xFF) as u8).collect();
            let b3: Vec<u8> = (0..n).map(|i| ((i * 151 + 97) & 0xFF) as u8).collect();

            let mut actual4 = vec![0xAAu8; n * 4];
            unshuffle_4_planes(&b0, &b1, &b2, &b3, &mut actual4);
            let mut expected4 = Vec::with_capacity(n * 4);
            for i in 0..n {
                expected4.extend_from_slice(&[b0[i], b1[i], b2[i], b3[i]]);
            }
            assert_eq!(actual4, expected4, "unshuffle_4_planes mismatch at n={n}");

            let mut actual2 = vec![0x55u8; n * 2];
            unshuffle_2_planes(&b0, &b1, &mut actual2);
            let mut expected2 = Vec::with_capacity(n * 2);
            for i in 0..n {
                expected2.extend_from_slice(&[b0[i], b1[i]]);
            }
            assert_eq!(actual2, expected2, "unshuffle_2_planes mismatch at n={n}");
        }
    }

    #[test]
    fn tiff_lzw_table_decoder_matches_weezl_and_partial_stops() {
        let mut payloads: Vec<Vec<u8>> = vec![
            vec![0u8; 32_768],
            (0..32_768).map(|i| ((i / 7) & 0xFF) as u8).collect(),
            (0..40_000)
                .map(|i| (i * 17 + (i >> 3) * 31) as u8)
                .collect(),
        ];
        // High-entropy stream forcing multiple 4096-entry table fills and CLEAR resets.
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut noisy = Vec::with_capacity(96_000);
        for _ in 0..96_000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            noisy.push(state as u8);
        }
        payloads.push(noisy);

        for (idx, raw) in payloads.iter().enumerate() {
            let mut enc = weezl::encode::Encoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
            let encoded = enc.encode(raw).unwrap();

            let mut weezl_out = vec![0u8; raw.len()];
            let mut dec = weezl::decode::Decoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
            let (mut wi, mut wo) = (0usize, 0usize);
            loop {
                let res = dec.decode_bytes(&encoded[wi..], &mut weezl_out[wo..]);
                wi += res.consumed_in;
                wo += res.consumed_out;
                match res.status.expect("weezl status") {
                    weezl::LzwStatus::Done => break,
                    weezl::LzwStatus::Ok if wo == weezl_out.len() => break,
                    weezl::LzwStatus::Ok => {}
                    weezl::LzwStatus::NoProgress => panic!("weezl stalled on case {idx}"),
                }
            }
            assert_eq!(wo, raw.len());
            assert_eq!(weezl_out, *raw);

            let mut actual = vec![0xCDu8; raw.len()];
            let n = decompress_lzw_into(&encoded, &mut actual).unwrap();
            assert_eq!(n, raw.len(), "length mismatch on case {idx}");
            assert_eq!(actual, *raw, "byte mismatch on case {idx}");

            for prefix in [0usize, 1, 2, 7, 15, 16, 17, 257, 511, 1024, 4097, 12_345] {
                if prefix <= raw.len() {
                    let mut part = vec![0xEFu8; prefix];
                    let pn = decompress_lzw_into(&encoded, &mut part).unwrap();
                    assert_eq!(pn, prefix);
                    assert_eq!(
                        part,
                        &raw[..prefix],
                        "prefix {prefix} mismatch on case {idx}"
                    );
                }
            }

            if encoded.len() > 8 {
                let mut short = vec![0u8; raw.len()];
                assert!(decompress_lzw_into(&encoded[..encoded.len() / 2], &mut short).is_err());
            }
        }

        // Reject out-of-range initial code right after CLEAR (256 followed by 300 in 9-bit MSB:
        // 0x100 << 15 | 0x12C << 6 = 0x80_4B_00).
        let corrupt = [0x80u8, 0x4B, 0x00];
        let mut dst = [0u8; 16];
        assert!(decompress_lzw_into(&corrupt, &mut dst).is_err());
    }

    #[test]
    fn concurrent_readers_share_single_flight_lzw_chunk_decode() {
        use std::sync::{
            Barrier,
            atomic::{AtomicUsize, Ordering},
        };

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("single_flight.tif");
        let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
        let ropts = RasterCreationOptions::from_iter(["COMPRESS=LZW", "PREDICTOR=2"]);
        let (width, height) = (512usize, 512usize);
        let mut ds = driver
            .create_with_band_type_with_options::<f32, _>(&path, width, height, 1, &ropts)
            .unwrap();
        ds.set_geo_transform(&[0.0, 1.0, 0.0, 512.0, 0.0, -1.0])
            .unwrap();
        ds.set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
            .unwrap();
        let vals: Vec<f32> = (0..width * height).map(|i| (i as f32) * 0.25).collect();
        ds.rasterband(1)
            .unwrap()
            .write(
                (0, 0),
                (width, height),
                &mut Buffer::new((width, height), vals),
            )
            .unwrap();
        drop(ds);

        let never = AtomicBool::new(false);
        let spec: SourceSpec =
            serde_json::from_value(json!({"location": path.to_string_lossy()})).unwrap();
        let sig = fingerprint(&path).unwrap();
        let reader = NativeGeoTiff::try_open_local(&spec, &path, &sig, "test", 0, 0.0, 0, &never)
            .unwrap()
            .expect("expected NativeGeoTiff to open LZW strip GeoTIFF");

        let threads = 8usize;
        let barrier = Barrier::new(threads);
        let io_count = AtomicUsize::new(0);
        let hit_count = AtomicUsize::new(0);
        let total_rows = reader.layout.chunk_rows(0);
        std::thread::scope(|scope| {
            let mut handles = Vec::with_capacity(threads);
            for _ in 0..threads {
                handles.push(scope.spawn(|| {
                    barrier.wait();
                    let (buf, hit, did_io) = reader
                        .read_or_cache_chunk_rows(0, total_rows, 16 << 20, &never)
                        .unwrap();
                    if did_io {
                        io_count.fetch_add(1, Ordering::SeqCst);
                    }
                    if hit {
                        hit_count.fetch_add(1, Ordering::SeqCst);
                    }
                    buf
                }));
            }
            let first = handles.remove(0).join().unwrap();
            for h in handles {
                let got = h.join().unwrap();
                assert_eq!(got.as_slice(), first.as_slice());
            }
        });
        assert_eq!(io_count.load(Ordering::SeqCst), 1);
        assert_eq!(hit_count.load(Ordering::SeqCst), threads - 1);
    }

    #[test]
    fn simd_horizontal_prefix_sums_match_scalar() {
        for count in [0usize, 1, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 65, 513] {
            let mut u16_simd = vec![0u8; count * 2];
            for (i, b) in u16_simd.iter_mut().enumerate() {
                *b = ((i.wrapping_mul(131).wrapping_add(17)) & 0xFF) as u8;
            }
            let mut u16_scalar = u16_simd.clone();
            prefix_sum_u16_stride1(&mut u16_simd);
            let mut acc16 = 0u16;
            for c in u16_scalar.chunks_exact_mut(2) {
                acc16 = acc16.wrapping_add(u16::from_le_bytes([c[0], c[1]]));
                c.copy_from_slice(&acc16.to_le_bytes());
            }
            assert_eq!(u16_simd, u16_scalar, "u16 count={count}");

            let mut u32_simd = vec![0u8; count * 4];
            for (i, b) in u32_simd.iter_mut().enumerate() {
                *b = ((i.wrapping_mul(197).wrapping_add(41)) & 0xFF) as u8;
            }
            let mut u32_scalar = u32_simd.clone();
            prefix_sum_u32_stride1(&mut u32_simd);
            let mut acc32 = 0u32;
            for c in u32_scalar.chunks_exact_mut(4) {
                acc32 = acc32.wrapping_add(u32::from_le_bytes(c.try_into().unwrap()));
                c.copy_from_slice(&acc32.to_le_bytes());
            }
            assert_eq!(u32_simd, u32_scalar, "u32 count={count}");
        }
    }
}
