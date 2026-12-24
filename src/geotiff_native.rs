//! Pure-Rust parallel zero-copy GeoTIFF / COG reader and native-tile executor.
//!
//! Bypasses GDAL's single-threaded C++ block cache, `f64`/mask copies, and `/vsi`
//! probe overhead for standard north-up GeoTIFF and Cloud Optimized GeoTIFF sources
//! (Classic TIFF & BigTIFF, tiled & stripped, Band & Pixel interleave, Uncompressed,
//! Deflate via thread-local `libdeflate`/`zlib-rs`, LZW via `weezl`, ZSTD via `ruzstd`,
//! PackBits, and Predictors 1/2/3). Any unsupported format/feature (NetCDF, overviews,
//! internal/external masks, non-identity GDAL_METADATA scale/offset, exotic codecs)
//! returns `Ok(None)` so `open_source` falls back cleanly to GDAL.
use super::*;
use crate::{
    aggregate::{Acc, Options, Recipe},
    geotiff_crs::{GeoKeys, find_crs},
    large_chunks::{LARGE_CHUNK_BYTES, LargeChunks, MAX_CHUNK_BYTES, part_rows},
    model::{Grid, Raster, check_cancel},
    parallel,
    source::{
        BandMetadata, Chunks, MAX_BANDS, NativeBatchReduction, NativeBatchTile,
        NativeTileReduction, NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow,
        RawRasterMetadata, RawScalarType, RawWindow, ReadMetrics, SourceFormat, SourceSpec,
        WindowSource, nodata_as_stored,
    },
    typed_reduce::{TypedBandView, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    fs::File,
    io::Read,
    ops::Range,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::AtomicBool},
    time::Instant,
};

const TAG_NEW_SUBFILE_TYPE: u16 = 254;
const TAG_IMAGE_WIDTH: u16 = 256;
const TAG_IMAGE_LENGTH: u16 = 257;
const TAG_BITS_PER_SAMPLE: u16 = 258;
const TAG_COMPRESSION: u16 = 259;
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

const MAX_IFDS_TO_SCAN: usize = 64;
const MAX_TAG_ARRAY_BYTES: usize = 32 * 1024 * 1024;
/// Most entries that the tables of the chunks can have after large ones were divided.
const MAX_PARTS: usize = 1 << 22;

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
    scalar_type: RawScalarType,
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
    nodata: Option<f64>,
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
            let ty = i / self.tiles_x % self.tiles_y;
            bytes != 0 && bytes < self.expected_decoded_bytes(ty) as u64
        };
        if count.is_none_or(|n| n > MAX_PARTS)
            || self.tile_byte_counts.iter().enumerate().any(is_short)
        {
            return;
        }
        let part_bytes = (rows * self.row_bytes()) as u64;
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
// Thread-local fast codec decompressors (zero per-tile context allocation)
// ============================================================================

#[cfg(all(target_os = "linux", skarve_has_libdeflate))]
mod fast_libdeflate {
    use std::{cell::RefCell, ffi::c_void, ptr::NonNull};

    #[link(name = "libdeflate.so.0", kind = "dylib", modifiers = "+verbatim")]
    unsafe extern "C" {
        fn libdeflate_alloc_decompressor() -> *mut c_void;
        fn libdeflate_free_decompressor(decompressor: *mut c_void);
        fn libdeflate_zlib_decompress(
            decompressor: *mut c_void,
            input: *const c_void,
            input_bytes: usize,
            output: *mut c_void,
            output_bytes: usize,
            actual_out_nbytes_ret: *mut usize,
        ) -> std::ffi::c_int;
    }

    struct Ctx(NonNull<c_void>);
    impl Drop for Ctx {
        fn drop(&mut self) {
            unsafe { libdeflate_free_decompressor(self.0.as_ptr()) };
        }
    }

    thread_local! {
        static CTX: RefCell<Option<Ctx>> = const { RefCell::new(None) };
    }

    pub(super) fn decompress_zlib(src: &[u8], dst: &mut [u8]) -> Option<usize> {
        CTX.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let ptr = NonNull::new(unsafe { libdeflate_alloc_decompressor() })?;
                *slot = Some(Ctx(ptr));
            }
            let ctx = slot.as_ref().unwrap().0.as_ptr();
            let mut actual = 0usize;
            let status = unsafe {
                libdeflate_zlib_decompress(
                    ctx,
                    src.as_ptr().cast(),
                    src.len(),
                    dst.as_mut_ptr().cast(),
                    dst.len(),
                    &mut actual,
                )
            };
            (status == 0).then_some(actual)
        })
    }
}

thread_local! {
    static ZLIB_DECOMPRESS: RefCell<flate2::Decompress> = RefCell::new(flate2::Decompress::new(true));
}

fn decompress_deflate_into(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    #[cfg(all(target_os = "linux", skarve_has_libdeflate))]
    if let Some(n) = fast_libdeflate::decompress_zlib(src, dst) {
        return Ok(n);
    }
    // Portable SIMD zlib-rs path (Linux fallback, macOS, Windows).
    ZLIB_DECOMPRESS.with(|cell| {
        let mut dec = cell.borrow_mut();
        dec.reset(true);
        let status = dec
            .decompress(src, dst, flate2::FlushDecompress::Finish)
            .map_err(|e| anyhow!("GeoTIFF deflate decode failed: {e}"))?;
        let out = dec.total_out() as usize;
        if matches!(status, flate2::Status::StreamEnd) || out == dst.len() {
            Ok(out)
        } else {
            // Fallback for rare raw-deflate (headerless) streams.
            let mut raw = flate2::Decompress::new(false);
            let st = raw
                .decompress(src, dst, flate2::FlushDecompress::Finish)
                .map_err(|e| anyhow!("GeoTIFF raw deflate decode failed: {e}"))?;
            let raw_out = raw.total_out() as usize;
            ensure!(
                matches!(st, flate2::Status::StreamEnd) || raw_out == dst.len(),
                "GeoTIFF deflate stream truncated ({raw_out} < {})",
                dst.len()
            );
            Ok(raw_out)
        }
    })
}

fn decompress_lzw_into(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    let mut decoder = weezl::decode::Decoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
    let mut in_pos = 0usize;
    let mut out_pos = 0usize;
    loop {
        let res = decoder.decode_bytes(&src[in_pos..], &mut dst[out_pos..]);
        in_pos += res.consumed_in;
        out_pos += res.consumed_out;
        match res.status {
            Ok(weezl::LzwStatus::Done) => return Ok(out_pos),
            Ok(weezl::LzwStatus::Ok) => {
                if out_pos == dst.len() {
                    return Ok(out_pos);
                }
                if res.consumed_in == 0 && res.consumed_out == 0 {
                    bail!("GeoTIFF LZW decoder made no progress");
                }
            }
            Ok(weezl::LzwStatus::NoProgress) => {
                if out_pos == dst.len() {
                    return Ok(out_pos);
                }
                bail!("GeoTIFF LZW stream truncated");
            }
            Err(e) => bail!("GeoTIFF LZW decode failed: {e}"),
        }
    }
}

fn decompress_zstd_into(src: &[u8], dst: &mut [u8]) -> Result<usize> {
    let mut dec = ruzstd::decoding::StreamingDecoder::new(src)
        .map_err(|e| anyhow!("GeoTIFF ZSTD header invalid: {e}"))?;
    let mut pos = 0usize;
    while pos < dst.len() {
        let n = dec
            .read(&mut dst[pos..])
            .map_err(|e| anyhow!("GeoTIFF ZSTD decode failed: {e}"))?;
        if n == 0 {
            break;
        }
        pos += n;
    }
    Ok(pos)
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

fn undo_predictor_and_endian_rows(
    buf: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
    layout: &TiffLayout,
    rows: usize,
    row_lo: usize,
    row_hi: usize,
) -> Result<()> {
    let width = layout.tile_w;
    let spp = layout.samples_in_chunk();
    let bps = layout.scalar_type.byte_width();
    let row_bytes = width * spp * bps;
    let total_bytes = rows * row_bytes;
    ensure!(
        buf.len() >= total_bytes,
        "decoded TIFF chunk shorter than expected"
    );
    let r_lo = row_lo.min(rows);
    let r_hi = row_hi.min(rows);
    if r_lo >= r_hi {
        return Ok(());
    }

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
            4 => {
                if layout.endian == Endian::Big {
                    swap_endian_inplace(&mut buf[r_lo * row_bytes..r_hi * row_bytes], 4);
                }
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
                        let cur = u32::from_le_bytes([row[i], row[i + 1], row[i + 2], row[i + 3]]);
                        let sum = cur.wrapping_add(prev).to_le_bytes();
                        row[i..i + 4].copy_from_slice(&sum);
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
            ensure!(
                bps == 4 || bps == 8,
                "floating-point predictor requires 32-bit or 64-bit floats"
            );
            if scratch.len() < buf.len() {
                scratch.resize(buf.len(), 0);
            }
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
                if bps == 4 {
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

fn read_exact_at_file(file: &File, offset: u64, dst: &mut [u8]) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.read_exact_at(dst, offset)
            .with_context(|| format!("GeoTIFF pread failed at offset {offset} len {}", dst.len()))
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut pos = 0usize;
        while pos < dst.len() {
            let n = file
                .seek_read(&mut dst[pos..], offset + pos as u64)
                .with_context(|| {
                    format!(
                        "GeoTIFF seek_read failed at offset {offset} len {}",
                        dst.len()
                    )
                })?;
            ensure!(n > 0, "unexpected EOF reading GeoTIFF");
            pos += n;
        }
        Ok(())
    }
}

enum HeaderReader<'a> {
    Local {
        file: &'a File,
        len: u64,
    },
    Remote {
        source: &'a mut RangeSource,
        page_bytes: usize,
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
                read_exact_at_file(file, offset, &mut buf)?;
                Ok(buf)
            }
            Self::Remote { source, page_bytes } => {
                if *page_bytes > 0 && len <= 4096 {
                    return source.read_small_page_range(offset, len as u64, *page_bytes);
                }
                let mut out = Vec::with_capacity(len);
                let mut cur = offset;
                let mut rem = len as u64;
                while rem > 0 {
                    let step = rem.min(source.limits.max_range_bytes);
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

fn gdal_metadata_needs_fallback(xml: &str) -> bool {
    let lower = xml.to_ascii_lowercase();
    lower.contains("role=\"scale\"")
        || lower.contains("role=\"offset\"")
        || lower.contains("role=\"nodata\"")
        || lower.contains("<scale")
        || lower.contains("<offset")
        || lower.contains("<unittype")
        || lower.contains("name=\"scale\"")
        || lower.contains("name=\"offset\"")
}

/// The text that GDAL's metadata tag stores for each band under `role` (`unittype` or
/// `description`).
fn gdal_band_texts(xml: &str, role: &str, bands: usize) -> Vec<Option<String>> {
    let unescape = |text: &str| {
        let entities = [
            ("&lt;", "<"),
            ("&gt;", ">"),
            ("&quot;", "\""),
            ("&apos;", "'"),
        ];
        let text = entities
            .iter()
            .fold(text.to_owned(), |text, (from, to)| text.replace(from, to));
        text.replace("&amp;", "&")
    };
    let mut texts = vec![None; bands];
    for item in xml.split("<Item ").skip(1) {
        let Some((attributes, rest)) = item.split_once('>') else {
            continue;
        };
        let attribute = |name: &str| {
            let (_, value) = attributes.split_once(&format!("{name}=\""))?;
            value.split('"').next()
        };
        let band = attribute("sample").and_then(|sample| sample.parse::<usize>().ok());
        if attribute("role") == Some(role)
            && let Some(text) = band.and_then(|band| texts.get_mut(band))
            && let Some((value, _)) = rest.split_once("</Item>")
            && !value.is_empty()
        {
            // GDAL escapes the text itself, and then once more with the rest of the XML.
            *text = Some(unescape(&unescape(value)));
        }
    }
    texts
}

struct ParsedHeader {
    layout: TiffLayout,
    /// Size of the chunks in the file.
    block_size: (usize, usize),
    units: Vec<Option<String>>,
    descriptions: Vec<Option<String>>,
    grid: Grid,
    pixel_convention: String,
    is_cog_ghost: bool,
    source_overview: Option<usize>,
}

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
        && total_span <= source.limits.max_range_bytes
        && (total_span as usize).saturating_add(384) <= cap
    {
        let scratch = (source.limits.max_range_bytes as usize + crate::io::HTTP_SCRATCH_BYTES)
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

fn parse_geotiff_header(
    reader: &mut HeaderReader<'_>,
    spec: &SourceSpec,
    cancel: &AtomicBool,
) -> Result<Option<ParsedHeader>> {
    if reader.len() < 16 {
        return Ok(None);
    }
    let probe_len = reader.len().min(1024) as usize;
    let head = reader.read_bytes(0, probe_len, cancel)?;
    let endian = match &head[0..2] {
        b"II" => Endian::Little,
        b"MM" => Endian::Big,
        _ => return Ok(None),
    };
    let magic = rd_u16(&head[2..4], endian);
    let (bigtiff, first_ifd) = match magic {
        42 => (false, rd_u32(&head[4..8], endian) as u64),
        43 => {
            if rd_u16(&head[4..6], endian) != 8 || rd_u16(&head[6..8], endian) != 0 {
                return Ok(None);
            }
            (true, rd_u64(&head[8..16], endian))
        }
        _ => return Ok(None),
    };
    let is_cog_ghost = head
        .windows(b"GDAL_STRUCTURAL_METADATA_SIZE".len())
        .any(|w| w == b"GDAL_STRUCTURAL_METADATA_SIZE");
    let has_cog_leader = head
        .windows(b"BLOCK_LEADER=SIZE_AS_UINT4".len())
        .any(|w| w == b"BLOCK_LEADER=SIZE_AS_UINT4");
    let has_cog_trailer = head
        .windows(b"BLOCK_TRAILER=LAST_4_BYTES_REPEATED".len())
        .any(|w| w == b"BLOCK_TRAILER=LAST_4_BYTES_REPEATED");

    let Some((base_entries, mut next_ifd)) =
        read_ifd_entries(reader, first_ifd, endian, bigtiff, cancel)?
    else {
        return Ok(None);
    };

    // Walk remaining IFDs (headers only) to ensure no internal transparency mask IFD exists
    // and collect reduced-resolution overview IFDs when needed.
    let mut overview_ifds: Vec<Vec<IfdEntry>> = Vec::new();
    let mut visited = 1usize;
    while next_ifd != 0 && visited < MAX_IFDS_TO_SCAN {
        let Some((sub_entries, next)) =
            read_ifd_entries(reader, next_ifd, endian, bigtiff, cancel)?
        else {
            return Ok(None);
        };
        let mut sub_type = 0u64;
        if let Some(e) = sub_entries.iter().find(|e| e.tag == TAG_NEW_SUBFILE_TYPE) {
            if let Some(vals) = e.read_u64_vec(reader, endian, cancel)? {
                sub_type = vals.first().copied().unwrap_or(0);
                if sub_type & 4 != 0 {
                    // Internal transparency/validity mask IFD present -> delegate to GDAL.
                    return Ok(None);
                }
            }
        }
        if sub_type & 1 != 0 {
            overview_ifds.push(sub_entries);
        }
        next_ifd = next;
        visited += 1;
    }
    if next_ifd != 0 {
        return Ok(None);
    }

    let base_find = |tag: u16| base_entries.iter().find(|e| e.tag == tag);
    let base_width = match base_find(TAG_IMAGE_WIDTH)
        .and_then(|e| e.read_u64_vec(reader, endian, cancel).ok().flatten())
    {
        Some(v) if v.len() == 1 && v[0] > 0 => v[0] as usize,
        _ => return Ok(None),
    };
    let base_height = match base_find(TAG_IMAGE_LENGTH)
        .and_then(|e| e.read_u64_vec(reader, endian, cancel).ok().flatten())
    {
        Some(v) if v.len() == 1 && v[0] > 0 => v[0] as usize,
        _ => return Ok(None),
    };

    let (entries, source_overview): (&[IfdEntry], Option<usize>) =
        if let Some(ov_idx) = spec.overview {
            let Some(ov_entries) = overview_ifds.get(ov_idx) else {
                anyhow::bail!("requested GeoTIFF overview {ov_idx} is unavailable");
            };
            (ov_entries.as_slice(), Some(ov_idx))
        } else {
            (base_entries.as_slice(), None)
        };

    let find = |tag: u16| entries.iter().find(|e| e.tag == tag);

    // Allow EXTRASAMPLE_UNSPECIFIED (0) used by multi-band scientific GeoTIFFs;
    // delegate associated/unassociated alpha masks (1/2) to GDAL.
    if let Some(e) = find(TAG_EXTRA_SAMPLES) {
        let Some(vals) = e.read_u64_vec(reader, endian, cancel)? else {
            return Ok(None);
        };
        if vals.iter().any(|&v| v != 0) {
            return Ok(None);
        }
    }
    if let Some(e) = find(TAG_NEW_SUBFILE_TYPE) {
        if let Some(vals) = e.read_u64_vec(reader, endian, cancel)? {
            if vals.first().copied().unwrap_or(0) & 4 != 0 {
                return Ok(None);
            }
        }
    }

    let width = match find(TAG_IMAGE_WIDTH)
        .and_then(|e| e.read_u64_vec(reader, endian, cancel).ok().flatten())
    {
        Some(v) if v.len() == 1 && v[0] > 0 => v[0] as usize,
        _ => return Ok(None),
    };
    let height = match find(TAG_IMAGE_LENGTH)
        .and_then(|e| e.read_u64_vec(reader, endian, cancel).ok().flatten())
    {
        Some(v) if v.len() == 1 && v[0] > 0 => v[0] as usize,
        _ => return Ok(None),
    };
    let spp = match find(TAG_SAMPLES_PER_PIXEL) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if v.len() == 1 => v[0] as usize,
            _ => return Ok(None),
        },
        None => 1,
    };
    if spp == 0 || spp > MAX_BANDS {
        return Ok(None);
    }

    let bps_vec = match find(TAG_BITS_PER_SAMPLE) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if !v.is_empty() => v,
            _ => return Ok(None),
        },
        None => vec![8],
    };
    let bps = bps_vec[0];
    if !bps_vec.iter().all(|&b| b == bps) {
        return Ok(None);
    }

    let sample_fmt_vec = match find(TAG_SAMPLE_FORMAT) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if !v.is_empty() => v,
            _ => return Ok(None),
        },
        None => vec![1],
    };
    let sample_fmt = sample_fmt_vec[0];
    if !sample_fmt_vec.iter().all(|&f| f == sample_fmt) {
        return Ok(None);
    }

    let scalar_type = match (sample_fmt, bps) {
        (1, 8) => RawScalarType::Byte,
        (2, 8) => RawScalarType::Int8,
        (1, 16) => RawScalarType::UInt16,
        (2, 16) => RawScalarType::Int16,
        (1, 32) => RawScalarType::UInt32,
        (2, 32) => RawScalarType::Int32,
        (3, 32) => RawScalarType::Float32,
        (3, 64) => RawScalarType::Float64,
        _ => return Ok(None),
    };

    let compression_code = match find(TAG_COMPRESSION) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if v.len() == 1 => v[0],
            _ => return Ok(None),
        },
        None => 1,
    };
    let compression = match compression_code {
        1 => Compression::None,
        5 => Compression::Lzw,
        8 | 32946 => Compression::Deflate,
        32773 => Compression::PackBits,
        50000 => Compression::Zstd,
        _ => return Ok(None),
    };

    let predictor_code = match find(TAG_PREDICTOR) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if v.len() == 1 => v[0],
            _ => return Ok(None),
        },
        None => 1,
    };
    let predictor = match predictor_code {
        1 => Predictor::None,
        2 => {
            if matches!(scalar_type, RawScalarType::Float32 | RawScalarType::Float64) {
                return Ok(None);
            }
            Predictor::Horizontal
        }
        3 => {
            if !matches!(scalar_type, RawScalarType::Float32 | RawScalarType::Float64) {
                return Ok(None);
            }
            Predictor::FloatingPoint
        }
        _ => return Ok(None),
    };

    let planar_code = match find(TAG_PLANAR_CONFIGURATION) {
        Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
            Some(v) if v.len() == 1 => v[0],
            _ => return Ok(None),
        },
        None => 1,
    };
    let planar = match planar_code {
        1 => {
            if spp == 1 {
                PlanarConfig::Band
            } else {
                PlanarConfig::Pixel
            }
        }
        2 => PlanarConfig::Band,
        _ => return Ok(None),
    };

    // GDAL_METADATA of the selected IFD and the base IFD: scale and offset are left to GDAL, units
    // and descriptions are read here.
    let mut units = vec![None; spp];
    let mut descriptions = vec![None; spp];
    for meta_e in [find(TAG_GDAL_METADATA), base_find(TAG_GDAL_METADATA)]
        .into_iter()
        .flatten()
    {
        if let Some(xml) = meta_e.read_ascii(reader, endian, cancel)? {
            if gdal_metadata_needs_fallback(&xml) {
                return Ok(None);
            }
            for (known, role) in [(&mut units, "unittype"), (&mut descriptions, "description")] {
                for (known, text) in known.iter_mut().zip(gdal_band_texts(&xml, role, spp)) {
                    if known.is_some() && text.is_some() && *known != text {
                        return Ok(None);
                    }
                    ensure!(
                        text.as_ref().is_none_or(|text| text.len() <= 1024),
                        "band {role} exceeds 1024 bytes"
                    );
                    *known = known.take().or(text);
                }
            }
        } else {
            return Ok(None);
        }
    }

    // CRS and pixel convention from the base IFD.
    let mut keys = None;
    if let Some(entry) = base_find(TAG_GEO_KEY_DIRECTORY) {
        let Some(directory) = entry.read_u64_vec(reader, endian, cancel)? else {
            return Ok(None);
        };
        let mut found = GeoKeys {
            directory: directory.into_iter().map(|v| v as u16).collect(),
            doubles: Vec::new(),
            text: String::new(),
        };
        if !found.is_whole() {
            return Ok(None);
        }
        if let Some(entry) = base_find(TAG_GEO_DOUBLE_PARAMS) {
            found.doubles = (entry.read_f64_vec(reader, endian, cancel)?).unwrap_or_default();
        }
        if let Some(entry) = base_find(TAG_GEO_ASCII_PARAMS) {
            found.text = (entry.read_ascii(reader, endian, cancel)?).unwrap_or_default();
        }
        keys = Some(found);
    }
    let Some(is_point) = keys.as_ref().map_or(Some(false), GeoKeys::is_point) else {
        return Ok(None);
    };
    let Some(crs) = find_crs(keys.as_ref(), spec.crs.as_deref())? else {
        return Ok(None);
    };
    let pixel_convention = if is_point { "Point" } else { "Area" }.to_owned();

    // Parse GeoTransform from base IFD (including general 2D affine ModelTransformation).
    let mut transform = if let (Some(scale_e), Some(tie_e)) = (
        base_find(TAG_MODEL_PIXEL_SCALE),
        base_find(TAG_MODEL_TIEPOINT),
    ) {
        let (Some(sc), Some(tp)) = (
            scale_e.read_f64_vec(reader, endian, cancel)?,
            tie_e.read_f64_vec(reader, endian, cancel)?,
        ) else {
            return Ok(None);
        };
        if sc.len() < 2 || tp.len() != 6 || sc[0] <= 0.0 || sc[1] <= 0.0 {
            return Ok(None);
        }
        [
            tp[3] - tp[0] * sc[0],
            sc[0],
            0.0,
            tp[4] + tp[1] * sc[1],
            0.0,
            -sc[1],
        ]
    } else if let Some(mat_e) = base_find(TAG_MODEL_TRANSFORMATION) {
        let Some(m) = mat_e.read_f64_vec(reader, endian, cancel)? else {
            return Ok(None);
        };
        if m.len() != 16 {
            return Ok(None);
        }
        [m[3], m[0], m[1], m[7], m[4], m[5]]
    } else {
        return Ok(None);
    };
    if is_point {
        // PixelIsPoint: GDAL shifts origin by half a pixel to upper-left corner of cell (0, 0).
        transform[0] -= 0.5 * transform[1] + 0.5 * transform[2];
        transform[3] -= 0.5 * transform[4] + 0.5 * transform[5];
    }
    if source_overview.is_some() {
        let sx = base_width as f64 / width as f64;
        let sy = base_height as f64 / height as f64;
        transform[1] *= sx;
        transform[2] *= sy;
        transform[4] *= sx;
        transform[5] *= sy;
    }

    let grid = Grid {
        width,
        height,
        transform,
        crs,
    };
    if let Err(err) = grid.validate_with_rotation(spec.allow_rotated) {
        #[cfg(feature = "gdal")]
        {
            let _ = err;
            return Ok(None);
        }
        #[cfg(not(feature = "gdal"))]
        {
            return Err(err);
        }
    }

    let nodata = match find(TAG_GDAL_NODATA).or_else(|| base_find(TAG_GDAL_NODATA)) {
        Some(e) => match e.read_ascii(reader, endian, cancel)? {
            Some(s) => match parse_gdal_nodata(&s) {
                Some(v) => Some(v),
                None => return Ok(None),
            },
            None => return Ok(None),
        },
        None => None,
    };

    // Parse tiled vs stripped layout and offset/byte-count tables (coalescing remote tag pair!).
    let (is_tiled, tile_w, tile_h, tiles_x, tiles_y, tile_offsets, tile_byte_counts) =
        if let (Some(tw_e), Some(th_e), Some(off_e), Some(cnt_e)) = (
            find(TAG_TILE_WIDTH),
            find(TAG_TILE_LENGTH),
            find(TAG_TILE_OFFSETS),
            find(TAG_TILE_BYTE_COUNTS),
        ) {
            let (Some(tw_v), Some(th_v)) = (
                tw_e.read_u64_vec(reader, endian, cancel)?,
                th_e.read_u64_vec(reader, endian, cancel)?,
            ) else {
                return Ok(None);
            };
            coalesce_remote_tag_pair(
                reader,
                off_e,
                cnt_e,
                endian,
                spec.http.coalesce_gap_bytes,
                cancel,
            )?;
            let (Some(offs), Some(cnts)) = (
                off_e.read_u64_vec(reader, endian, cancel)?,
                cnt_e.read_u64_vec(reader, endian, cancel)?,
            ) else {
                return Ok(None);
            };
            if tw_v.len() != 1 || th_v.len() != 1 || tw_v[0] == 0 || th_v[0] == 0 {
                return Ok(None);
            }
            let tw = tw_v[0] as usize;
            let th = th_v[0] as usize;
            let tx = width.div_ceil(tw);
            let ty = height.div_ceil(th);
            let expected = match planar {
                PlanarConfig::Pixel => tx.checked_mul(ty),
                PlanarConfig::Band => tx.checked_mul(ty).and_then(|n| n.checked_mul(spp)),
            };
            if expected != Some(offs.len()) || offs.len() != cnts.len() {
                return Ok(None);
            }
            (true, tw, th, tx, ty, offs, cnts)
        } else if let (Some(off_e), Some(cnt_e)) =
            (find(TAG_STRIP_OFFSETS), find(TAG_STRIP_BYTE_COUNTS))
        {
            let rps = match find(TAG_ROWS_PER_STRIP) {
                Some(e) => match e.read_u64_vec(reader, endian, cancel)? {
                    Some(v) if v.len() == 1 && v[0] > 0 => (v[0] as usize).min(height),
                    _ => return Ok(None),
                },
                None => height,
            };
            coalesce_remote_tag_pair(
                reader,
                off_e,
                cnt_e,
                endian,
                spec.http.coalesce_gap_bytes,
                cancel,
            )?;
            let (Some(offs), Some(cnts)) = (
                off_e.read_u64_vec(reader, endian, cancel)?,
                cnt_e.read_u64_vec(reader, endian, cancel)?,
            ) else {
                return Ok(None);
            };
            let ty = height.div_ceil(rps);
            let expected = match planar {
                PlanarConfig::Pixel => Some(ty),
                PlanarConfig::Band => ty.checked_mul(spp),
            };
            if expected != Some(offs.len()) || offs.len() != cnts.len() {
                return Ok(None);
            }
            (false, width, rps, 1, ty, offs, cnts)
        } else {
            return Ok(None);
        };

    // Guard single decoded tile size cleanly.
    let single_chunk_bytes = tile_w
        .checked_mul(tile_h)
        .and_then(|n| {
            n.checked_mul(match planar {
                PlanarConfig::Pixel => spp,
                PlanarConfig::Band => 1,
            })
        })
        .and_then(|n| n.checked_mul(scalar_type.byte_width()));
    if single_chunk_bytes.is_none_or(|b| b == 0 || b > MAX_CHUNK_BYTES) {
        return Ok(None);
    }

    // Validate all non-empty chunk offsets/lengths lie within file.
    let file_len = reader.len();
    for (&off, &cnt) in tile_offsets.iter().zip(&tile_byte_counts) {
        if cnt == 0 {
            continue;
        }
        if off.checked_add(cnt).is_none_or(|end| end > file_len) {
            return Ok(None);
        }
    }

    // Detect GDAL COG tile framing (4-byte leader + optional 4-byte trailer) so remote
    // prefetch expands each range to touch adjacent tiles with zero gap.
    let (cog_leader_bytes, cog_trailer_bytes) = if is_tiled
        && is_cog_ghost
        && tile_offsets
            .iter()
            .zip(&tile_byte_counts)
            .all(|(&o, &c)| c == 0 || o >= 4)
    {
        if has_cog_leader && has_cog_trailer {
            (4u64, 4u64)
        } else if has_cog_leader {
            (4u64, 0u64)
        } else {
            let mut gap8 = 0usize;
            let mut gap4 = 0usize;
            let mut prev_end = None;
            for (&off, &cnt) in tile_offsets.iter().zip(&tile_byte_counts) {
                if cnt == 0 {
                    continue;
                }
                if let Some(pe) = prev_end {
                    if off == pe + 8 {
                        gap8 += 1;
                    } else if off == pe + 4 {
                        gap4 += 1;
                    }
                }
                prev_end = Some(off + cnt);
            }
            if gap8 > 0 {
                (4, 4)
            } else if gap4 > 0 {
                (4, 0)
            } else {
                (0, 0)
            }
        }
    } else {
        (0, 0)
    };

    let mut layout = TiffLayout {
        endian,
        width,
        height,
        samples_per_pixel: spp,
        scalar_type,
        compression,
        predictor,
        planar,
        is_tiled,
        tile_w,
        tile_h,
        tiles_x,
        tiles_y,
        tile_offsets,
        tile_byte_counts,
        cog_leader_bytes,
        cog_trailer_bytes,
        file_len,
        nodata: nodata.map(|value| nodata_as_stored(value, scalar_type)),
    };
    layout.divide_plain_chunks();
    Ok(Some(ParsedHeader {
        units,
        descriptions,
        block_size: (tile_w, tile_h),
        layout,
        grid,
        pixel_convention,
        is_cog_ghost,
        source_overview,
    }))
}

// ============================================================================
// Bounded compact decoded-tile LRU cache (stores raw typed bytes, 4x-9x denser)
// ============================================================================

#[derive(Default)]
struct CompactTileCache {
    entries: VecDeque<(usize, Arc<Vec<u8>>)>,
    resident_bytes: usize,
}

impl CompactTileCache {
    fn get(&mut self, key: usize) -> Option<Arc<Vec<u8>>> {
        let pos = self.entries.iter().position(|(k, _)| *k == key)?;
        let entry = self.entries.remove(pos).unwrap();
        let val = Arc::clone(&entry.1);
        self.entries.push_back(entry);
        Some(val)
    }

    fn insert(&mut self, key: usize, data: Arc<Vec<u8>>, limit: usize) -> Option<Vec<u8>> {
        let charge = data.len().saturating_add(64);
        if limit == 0 || charge > limit {
            return None;
        }
        let mut recycled = None;
        if let Some(pos) = self.entries.iter().position(|(k, _)| *k == key) {
            let old = self.entries.remove(pos).unwrap();
            self.resident_bytes = self.resident_bytes.saturating_sub(old.1.len() + 64);
            if let Ok(v) = Arc::try_unwrap(old.1) {
                recycled = Some(v);
            }
        }
        while self.resident_bytes + charge > limit || self.entries.len() >= 1024 {
            if let Some(old) = self.entries.pop_front() {
                self.resident_bytes = self.resident_bytes.saturating_sub(old.1.len() + 64);
                if recycled.is_none() {
                    if let Ok(v) = Arc::try_unwrap(old.1) {
                        recycled = Some(v);
                    }
                }
            } else {
                break;
            }
        }
        self.resident_bytes += charge;
        self.entries.push_back((key, data));
        recycled
    }
}

enum NativeBackend {
    Local {
        file: Arc<File>,
        path: PathBuf,
        sig: String,
    },
    Remote {
        source: Mutex<RangeSource>,
    },
}

pub(crate) struct NativeGeoTiff {
    backend: NativeBackend,
    layout: TiffLayout,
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
    large_chunks: LargeChunks,
    fused_open: bool,
    fresh_remote_open: AtomicBool,
    coalesce_gap_bytes: usize,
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

fn fill_sparse_chunk(buf: &mut [u8], layout: &TiffLayout) {
    let Some(nd) = layout.nodata else {
        buf.fill(0);
        return;
    };
    match layout.scalar_type {
        RawScalarType::Byte => buf.fill(nd as u8),
        RawScalarType::Int8 => buf.fill((nd as i8) as u8),
        RawScalarType::UInt16 => {
            let b = (nd as u16).to_le_bytes();
            for c in buf.chunks_exact_mut(2) {
                c.copy_from_slice(&b);
            }
        }
        RawScalarType::Int16 => {
            let b = (nd as i16).to_le_bytes();
            for c in buf.chunks_exact_mut(2) {
                c.copy_from_slice(&b);
            }
        }
        RawScalarType::UInt32 => {
            let b = (nd as u32).to_le_bytes();
            for c in buf.chunks_exact_mut(4) {
                c.copy_from_slice(&b);
            }
        }
        RawScalarType::Int32 => {
            let b = (nd as i32).to_le_bytes();
            for c in buf.chunks_exact_mut(4) {
                c.copy_from_slice(&b);
            }
        }
        RawScalarType::Float32 => {
            let b = (nd as f32).to_le_bytes();
            for c in buf.chunks_exact_mut(4) {
                c.copy_from_slice(&b);
            }
        }
        RawScalarType::Float64 => {
            let b = nd.to_le_bytes();
            for c in buf.chunks_exact_mut(8) {
                c.copy_from_slice(&b);
            }
        }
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

fn decode_compressed_chunk(
    compressed: &[u8],
    out: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
    layout: &TiffLayout,
    rows: usize,
) -> Result<()> {
    decode_compressed_chunk_rows(compressed, out, scratch, layout, rows, 0, rows)
}

fn decode_compressed_chunk_rows(
    compressed: &[u8],
    out: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
    layout: &TiffLayout,
    rows: usize,
    row_lo: usize,
    row_hi: usize,
) -> Result<()> {
    match layout.compression {
        Compression::None => {
            let out_len = out.len();
            ensure!(
                compressed.len() >= out_len,
                "uncompressed GeoTIFF chunk shorter than expected"
            );
            out.copy_from_slice(&compressed[..out_len]);
        }
        Compression::Deflate => {
            let n = decompress_deflate_into(compressed, out)?;
            ensure!(
                n >= out.len(),
                "deflate GeoTIFF chunk decoded {n} bytes, expected {}",
                out.len()
            );
        }
        Compression::Lzw => {
            let n = decompress_lzw_into(compressed, out)?;
            ensure!(
                n >= out.len(),
                "LZW GeoTIFF chunk decoded {n} bytes, expected {}",
                out.len()
            );
        }
        Compression::Zstd => {
            let n = decompress_zstd_into(compressed, out)?;
            ensure!(
                n >= out.len(),
                "ZSTD GeoTIFF chunk decoded {n} bytes, expected {}",
                out.len()
            );
        }
        Compression::PackBits => {
            let n = decompress_packbits_into(compressed, out)?;
            ensure!(
                n >= out.len(),
                "PackBits GeoTIFF chunk decoded {n} bytes, expected {}",
                out.len()
            );
        }
    }
    undo_predictor_and_endian_rows(out, scratch, layout, rows, row_lo, row_hi)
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

impl NativeGeoTiff {
    #[cfg(not(feature = "gdal"))]
    pub(crate) fn remote_metrics(&self) -> Result<RemoteMetrics> {
        match &self.backend {
            NativeBackend::Remote { source } => Ok(source
                .lock()
                .map_err(|_| anyhow!("remote source lock poisoned"))?
                .metrics
                .clone()),
            NativeBackend::Local { .. } => bail!("not a remote NativeGeoTiff"),
        }
    }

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
        if spec.format != SourceFormat::Geotiff
            || spec.longitude_shift != 0
            || (cfg!(feature = "gdal") && spec.overview.is_some())
        {
            return Ok(None);
        }
        // Delegate to GDAL if external mask/aux sidecars exist on disk (or fail closed on .ovr).
        if spec.overview.is_some()
            && PathBuf::from(format!("{}.ovr", path.to_string_lossy())).exists()
        {
            anyhow::bail!("external .ovr GeoTIFF overviews are not supported");
        }
        for suffix in [".msk", ".aux.xml"] {
            if PathBuf::from(format!("{}{suffix}", path.to_string_lossy())).exists() {
                return Ok(None);
            }
        }
        let file = File::open(path).context("cannot open GeoTIFF source")?;
        let file_len = file.metadata()?.len();
        let mut reader = HeaderReader::Local {
            file: &file,
            len: file_len,
        };
        let Some(parsed) = parse_geotiff_header(&mut reader, spec, cancel)? else {
            return Ok(None);
        };
        Self::finish_open(
            spec,
            parsed,
            NativeBackend::Local {
                file: Arc::new(file),
                path: path.to_path_buf(),
                sig: sig.to_owned(),
            },
            base_id,
            verified_bytes,
            verification_ms,
            format_probe_bytes,
            0,
        )
    }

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
        if spec.format != SourceFormat::Geotiff
            || spec.longitude_shift != 0
            || (cfg!(feature = "gdal") && spec.overview.is_some())
        {
            return Ok(Err(source));
        }
        let page_bytes = spec.http.small_read_page_bytes;
        let parsed = {
            let mut reader = HeaderReader::Remote {
                source: &mut source,
                page_bytes,
            };
            match parse_geotiff_header(&mut reader, spec, cancel) {
                Ok(p) => p,
                Err(_) if cfg!(feature = "gdal") && !source.is_invalidated() => None,
                Err(e) => return Err(e),
            }
        };
        let Some(parsed) = parsed else {
            return Ok(Err(source));
        };
        match Self::finish_open(
            spec,
            parsed,
            NativeBackend::Remote {
                source: Mutex::new(source),
            },
            base_id,
            verified_bytes,
            verification_ms,
            format_probe_bytes,
            metadata_prefix_seed_bytes,
        )? {
            Some(native) => Ok(Ok(native)),
            None => unreachable!("finish_open validates band count before constructing backend"),
        }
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
    ) -> Result<Option<Self>> {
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
                nodata: parsed.layout.nodata,
                scale: 1.0,
                offset: 0.0,
                unit: parsed.units[orig].clone(),
                block_size,
            })
            .collect();
        let raw_bands: Vec<RawBandMetadata> = mapping
            .iter()
            .map(|&orig| RawBandMetadata {
                scalar_type: parsed.layout.scalar_type,
                nodata_f64_bits: parsed.layout.nodata.map(f64::to_bits),
                scale_f64_bits: 1.0f64.to_bits(),
                offset_f64_bits: 0.0f64.to_bits(),
                unit: parsed.units[orig].clone(),
                mask_flags: if parsed.layout.nodata.is_some() { 8 } else { 1 },
                original_band_index: orig,
                description: parsed.descriptions[orig].clone().unwrap_or_default(),
            })
            .collect();
        let is_nodata = parsed.layout.nodata.is_some();
        let mask_flags: Vec<Value> = mapping
            .iter()
            .map(|_| json!([!is_nodata, false, false, is_nodata]))
            .collect();
        let coordinates: Option<Value> = None;
        let interpretation = json!({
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
        let table_bytes = (parsed.layout.tile_offsets.len() + parsed.layout.tile_byte_counts.len())
            .saturating_mul(8)
            .saturating_add(64 * 1024);
        let remote_cache = match &backend {
            NativeBackend::Remote { source } => source.lock().unwrap().cache_byte_capacity(),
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
        Ok(Some(Self {
            backend,
            layout: parsed.layout,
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
            large_chunks: LargeChunks::default(),
            fused_open: is_remote && spec.http.fused_open,
            fresh_remote_open: AtomicBool::new(is_remote && spec.http.fused_open),
            coalesce_gap_bytes: spec.http.coalesce_gap_bytes,
        }))
    }

    fn verify_local_unchanged(&self) -> Result<()> {
        if let NativeBackend::Local { path, sig, .. } = &self.backend {
            ensure!(
                fingerprint(path)? == *sig,
                "source changed since registration"
            );
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn decode_physical_chunk_local_rows(
        &self,
        file: &File,
        chunk_idx: usize,
        ty: usize,
        row_lo: usize,
        row_hi: usize,
        out: &mut Vec<u8>,
        comp_buf: &mut Vec<u8>,
        pred_scratch: &mut Vec<u8>,
        cancel: &AtomicBool,
    ) -> Result<bool> {
        check_cancel(cancel)?;
        let expected = self.layout.expected_decoded_bytes(ty);
        out.resize(expected, 0);
        let cnt = self.layout.tile_byte_counts[chunk_idx] as usize;
        if cnt == 0 {
            fill_sparse_chunk(out, &self.layout);
            return Ok(false);
        }
        let off = self.layout.tile_offsets[chunk_idx];
        comp_buf.resize(cnt, 0);
        read_exact_at_file(file, off, comp_buf)?;
        let rows = self.layout.chunk_rows(ty);
        decode_compressed_chunk_rows(
            comp_buf,
            out,
            pred_scratch,
            &self.layout,
            rows,
            row_lo,
            row_hi,
        )?;
        Ok(true)
    }

    fn read_or_cache_chunk(
        &self,
        chunk_idx: usize,
        ty: usize,
        cache_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        self.read_or_cache_chunk_with_probe(chunk_idx, ty, cache_limit, true, cancel)
    }

    fn read_or_cache_chunk_with_probe(
        &self,
        chunk_idx: usize,
        ty: usize,
        cache_limit: usize,
        probe_cache: bool,
        cancel: &AtomicBool,
    ) -> Result<(Arc<Vec<u8>>, bool, bool)> {
        let effective_cache = cache_limit.min(self.tile_cache_cap);
        if probe_cache && effective_cache > 0 {
            if let Some(hit) = self.tile_cache.lock().unwrap().get(chunk_idx) {
                return Ok((hit, true, false));
            }
        }
        let expected = self.layout.expected_decoded_bytes(ty);
        if self.large_chunks.are_shared(expected) {
            let key = [chunk_idx, 0, 0];
            let (chunk, read) = self.large_chunks.get(key, expected, cancel, || {
                let mut out = vec![0; expected];
                let (mut compressed, mut scratch) = (Vec::new(), Vec::new());
                self.decode_chunk(
                    chunk_idx,
                    ty,
                    &mut out,
                    &mut compressed,
                    &mut scratch,
                    cancel,
                )?;
                Ok(Arc::new(out))
            })?;
            return Ok((chunk, !read, read));
        }
        let mut out = TL_DECODE_SCRATCH.with(|cell| {
            let mut scratch = cell.borrow_mut();
            let mut buf = std::mem::take(&mut scratch.0);
            if buf.capacity() >= expected && buf.capacity() <= expected.saturating_mul(2) {
                buf.resize(expected, 0);
                buf
            } else {
                vec![0u8; expected]
            }
        });
        let did_io = TL_DECODE_SCRATCH.with(|cell| {
            let (_, compressed, scratch) = &mut *cell.borrow_mut();
            self.decode_chunk(chunk_idx, ty, &mut out, compressed, scratch, cancel)
        })?;
        let arc = Arc::new(out);
        if effective_cache > 0 {
            if let Some(evicted) =
                self.tile_cache
                    .lock()
                    .unwrap()
                    .insert(chunk_idx, Arc::clone(&arc), effective_cache)
            {
                TL_DECODE_SCRATCH.with(|cell| {
                    cell.borrow_mut().0 = evicted;
                });
            }
        }
        Ok((arc, false, did_io))
    }

    /// Read and decode a chunk into `out`, which has the right size. Returns `false` if the file
    /// does not have this chunk, so that it is empty.
    fn decode_chunk(
        &self,
        chunk: usize,
        ty: usize,
        out: &mut Vec<u8>,
        compressed: &mut Vec<u8>,
        scratch: &mut Vec<u8>,
        cancel: &AtomicBool,
    ) -> Result<bool> {
        let bytes = self.layout.tile_byte_counts[chunk] as usize;
        if bytes == 0 {
            fill_sparse_chunk(out, &self.layout);
            return Ok(false);
        }
        let start = self.layout.tile_offsets[chunk];
        let rows = self.layout.chunk_rows(ty);
        if self.layout.compression == Compression::None {
            ensure!(
                bytes >= out.len(),
                "uncompressed GeoTIFF chunk shorter than expected"
            );
            self.read_stored(start, out, cancel)?;
            undo_predictor_and_endian_rows(out, scratch, &self.layout, rows, 0, rows)?;
        } else {
            compressed.resize(bytes, 0);
            self.read_stored(start, compressed, cancel)?;
            decode_compressed_chunk(compressed, out, scratch, &self.layout, rows)?;
        }
        Ok(true)
    }

    fn read_stored(&self, start: u64, buffer: &mut [u8], cancel: &AtomicBool) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { file, .. } => read_exact_at_file(file, start, buffer)?,
            NativeBackend::Remote { source } => {
                let mut source = source.lock().unwrap();
                let step = source.limits.max_range_bytes as usize;
                for (i, part) in buffer.chunks_mut(step).enumerate() {
                    let start = start + (i * step) as u64;
                    let bytes = source.read_range_cancellable(start, part.len() as u64, cancel)?;
                    part.copy_from_slice(&bytes);
                }
            }
        }
        Ok(())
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
        let read = |band: usize| {
            let chunk = layout.tile_index(band, ty, tx);
            let limit = (16 << 20).min(max_bytes);
            let (data, _, read) = self.read_or_cache_chunk(chunk, ty, limit, cancel)?;
            Ok((data, read))
        };
        let chunks: Vec<(Arc<Vec<u8>>, bool)> = match layout.planar {
            PlanarConfig::Pixel => vec![read(0)?],
            PlanarConfig::Band => {
                let chunks = bands.iter().map(|&band| read(self.mapping[band]));
                chunks.collect::<Result<_>>()?
            }
        };
        let bytes = rows.start * layout.row_bytes()..rows.end * layout.row_bytes();
        let views: Vec<TypedBandView<'_>> = (bands.iter().zip(chunks.iter().cycle()))
            .map(|(&b, (data, _))| {
                self.make_view(&data[bytes.clone()], self.mapping[b], rows.len())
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

    fn remote_transport_bound(&self) -> usize {
        match &self.backend {
            NativeBackend::Remote { source } => {
                (source.lock().unwrap().limits.max_range_bytes as usize).saturating_add(65536)
            }
            NativeBackend::Local { .. } => 0,
        }
    }

    fn remote_cache_wave_cap(&self) -> Option<usize> {
        match &self.backend {
            NativeBackend::Remote { source } => {
                let cap = source.lock().unwrap().cache_byte_capacity();
                (cap > 0).then(|| (cap * 3 / 4).max(1))
            }
            NativeBackend::Local { .. } => None,
        }
    }

    fn prefetch_remote_chunks(
        &self,
        chunk_indices: &[usize],
        _scratch_limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let NativeBackend::Remote { source } = &self.backend else {
            return Ok(());
        };
        if chunk_indices.is_empty() {
            return Ok(());
        }
        let (cap, max_range) = {
            let guard = source.lock().unwrap();
            (guard.cache_byte_capacity(), guard.limits.max_range_bytes)
        };
        if cap == 0 {
            return Ok(());
        }
        let leader = self.layout.cog_leader_bytes;
        let trailer = self.layout.cog_trailer_bytes;
        let file_len = self.layout.file_len;
        let mut ranges: Vec<(u64, u64)> = Vec::with_capacity(chunk_indices.len());
        for &idx in chunk_indices {
            let cnt = self.layout.tile_byte_counts[idx];
            if cnt == 0 {
                continue;
            }
            let off = self.layout.tile_offsets[idx];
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
            return Ok(());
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
            return Ok(());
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
            return Ok(());
        }
        let mut guard = source.lock().unwrap();
        let scratch = (guard.limits.max_range_bytes as usize + crate::io::HTTP_SCRATCH_BYTES)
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
        Ok(())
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
            nodata: self.layout.nodata,
            scale: 1.0,
            offset: 0.0,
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
            NativeBackend::Local { path, sig, .. } => {
                ensure!(
                    fingerprint(path)? == *sig,
                    "source changed since registration"
                );
                Ok(())
            }
            NativeBackend::Remote { source } => source.lock().unwrap().verify_remote(),
        }
    }

    fn verify_before_query(&self) -> Result<()> {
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
            NativeBackend::Remote { source } => source.lock().unwrap().begin_query_budget(),
        }
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source } => source.lock().unwrap().begin_verified_query(renew),
        }
    }

    fn end_verified_query(&self) -> Result<()> {
        match &self.backend {
            NativeBackend::Local { .. } => self.verify_local_unchanged(),
            NativeBackend::Remote { source } => source.lock().unwrap().end_verified_query(),
        }
    }

    fn identity_descriptor(&self) -> Option<Value> {
        self.descriptor.clone()
    }

    fn registered_http_identity(&self) -> Option<crate::io::RemoteIdentity> {
        match &self.backend {
            NativeBackend::Remote { source } => Some(source.lock().unwrap().registered_identity()),
            NativeBackend::Local { .. } => None,
        }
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
            NativeBackend::Remote { source } => Some(source.lock().unwrap().metrics.clone()),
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
        let extra_remote_cache = match &self.backend {
            NativeBackend::Remote { source } => source
                .lock()
                .unwrap()
                .cache_byte_capacity()
                .saturating_sub(8 * 1024 * 1024),
            NativeBackend::Local { .. } => 0,
        };
        let table = (self.layout.tile_offsets.len() + self.layout.tile_byte_counts.len())
            .saturating_mul(8)
            .saturating_add(64 * 1024);
        crate::source::NATIVE_SOURCE_RETAINED_BYTES
            .max(table)
            .saturating_add(extra_remote_cache)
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
        let mut chunks = Vec::new();
        for &[x, y, w, h] in windows {
            if w == 0 || h == 0 {
                continue;
            }
            let tx0 = x / self.layout.tile_w;
            let tx1 = (x + w - 1) / self.layout.tile_w;
            let ty0 = y / self.layout.tile_h;
            let ty1 = (y + h - 1) / self.layout.tile_h;
            match self.layout.planar {
                PlanarConfig::Pixel => {
                    for ty in ty0..=ty1 {
                        for tx in tx0..=tx1 {
                            chunks.push(self.layout.tile_index(0, ty, tx));
                        }
                    }
                }
                PlanarConfig::Band => {
                    for &bi in bands {
                        let pb = self.mapping[bi];
                        for ty in ty0..=ty1 {
                            for tx in tx0..=tx1 {
                                chunks.push(self.layout.tile_index(pb, ty, tx));
                            }
                        }
                    }
                }
            }
        }
        chunks.sort_unstable();
        chunks.dedup();
        self.prefetch_remote_chunks(&chunks, max_bytes, cancel)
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
                        self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                        for &(out_i, ty, tx, cidx) in &items[pos..end] {
                            check_cancel(cancel)?;
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, ty, cache_limit, cancel)?;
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
                } else if let NativeBackend::Local { file, .. } = &self.backend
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
                                        file,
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
                                self.read_or_cache_chunk(cidx, ty, cache_limit, cancel)?;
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
                                    self.read_or_cache_chunk(cidx, ty, cache_limit, cancel)?;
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
                        self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                        for &(ty, tx, cidx) in &items[pos..end] {
                            check_cancel(cancel)?;
                            let (tile, _hit, did_io) =
                                self.read_or_cache_chunk(cidx, ty, cache_limit, cancel)?;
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
                                self.read_or_cache_chunk(cidx, ty, cache_limit, cancel)?;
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
        if let Some(nd) = self.layout.nodata {
            for band in &mut out_bands {
                apply_nodata_mask(
                    &mut band.mask,
                    &band.samples_le,
                    self.layout.scalar_type,
                    nd,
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
        self.large_chunks.begin_query();
    }

    fn end_scan(&self) {
        self.large_chunks.end_query();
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

        // Remote backend: for Pixel-interleaved or weighted Band queries, prefetch upfront.
        // Unweighted Band-planar remote queries execute in physical-offset-sorted cache-bounded
        // prefetch-then-decode waves below so every wave fits inside RangeSource's cache without
        // evictions and never falls back to sequential un-prefetched single-tile GETs.
        let use_remote_band_waves = self.layout.planar == PlanarConfig::Band
            && weight_band.is_none()
            && self.remote_cache_wave_cap().is_some();
        if matches!(self.backend, NativeBackend::Remote { .. }) && !use_remote_band_waves {
            let mut needed_chunks = Vec::with_capacity(tasks.len() * bands.len().max(1));
            for task in tasks {
                match self.layout.planar {
                    PlanarConfig::Pixel => {
                        needed_chunks.push(self.layout.tile_index(0, task.tile_y, task.tile_x));
                    }
                    PlanarConfig::Band => {
                        for &bi in bands {
                            needed_chunks.push(self.layout.tile_index(
                                self.mapping[bi],
                                task.tile_y,
                                task.tile_x,
                            ));
                        }
                        if let Some(wb) = weight_band {
                            if !bands.contains(&wb) {
                                needed_chunks.push(self.layout.tile_index(
                                    self.mapping[wb],
                                    task.tile_y,
                                    task.tile_x,
                                ));
                            }
                        }
                    }
                }
            }
            needed_chunks.sort_unstable();
            needed_chunks.dedup();
            self.prefetch_remote_chunks(&needed_chunks, max_bytes, cancel)?;
        }

        // Fast parallel execution path!
        // For BAND-planar multi-band rasters (e.g., 20-band WorldPop), parallelize across
        // `(task_idx, band_pos)` pairs when weight_band is None so even a 4-tile 20-band
        // query fans out across all 80 independent chunks across all CPU cores!
        if self.layout.planar == PlanarConfig::Band && weight_band.is_none() {
            let total_jobs = tasks.len() * bands.len();
            let use_cache = compact_cache_limit > 0;
            // Single-lock upfront cache probe: prevents LRU self-eviction when a repeated
            // query's working set exceeds 16 MiB and eliminates per-chunk mutex lock traffic!
            let pre_cached: Vec<Option<Arc<Vec<u8>>>> = if use_cache {
                let mut cache = self.tile_cache.lock().unwrap();
                (0..total_jobs)
                    .map(|job| {
                        let task = &tasks[job / bands.len()];
                        let phys_band = self.mapping[bands[job % bands.len()]];
                        let cidx = self.layout.tile_index(phys_band, task.tile_y, task.tile_x);
                        cache.get(cidx)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let max_cache_slots = if use_cache && per_chunk_bytes > 0 {
                compact_cache_limit / per_chunk_bytes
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

                if let Some(tile_arc) = pre_cached.get(job).and_then(|o| o.as_ref()) {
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
                    if let NativeBackend::Local { file, .. } = &self.backend {
                        let (row_lo, row_hi) = selection_row_bounds(&task.spans, &task.cells, rows);
                        let (io, dlen, rms, ams) = TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                            let mut scratch = cell.borrow_mut();
                            let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                            let t0 = Instant::now();
                            let io = self.decode_physical_chunk_local_rows(
                                file,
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
                            cidx,
                            task.tile_y,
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
                    let t0 = Instant::now();
                    let (tile_arc, h, io) = self.read_or_cache_chunk_with_probe(
                        cidx,
                        task.tile_y,
                        compact_cache_limit,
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
                Ok((band_pos, acc, read_ms, agg_ms, hit, did_io, decoded_len))
            };

            let partial: Vec<(usize, Acc, f64, f64, bool, bool, usize)> =
                if let Some(wave_cap) = self.remote_cache_wave_cap() {
                    let mut slots: Vec<Option<(usize, Acc, f64, f64, bool, bool, usize)>> =
                        (0..total_jobs).map(|_| None).collect();
                    let mut uncached: Vec<(u64, usize, usize)> = Vec::with_capacity(total_jobs);
                    for job in 0..total_jobs {
                        if pre_cached.get(job).and_then(|o| o.as_ref()).is_some() {
                            slots[job] = Some(run_job(job)?);
                        } else {
                            let task = &tasks[job / bands.len()];
                            let phys_band = self.mapping[bands[job % bands.len()]];
                            let cidx = self.layout.tile_index(phys_band, task.tile_y, task.tile_x);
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
                        while end < uncached.len() && wave_cidxs.len() < 128 {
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
                        self.prefetch_remote_chunks(&wave_cidxs, max_bytes, cancel)?;
                        let wave = &uncached[pos..end];
                        let wave_out =
                            parallel::map_indexed(effective_workers, wave.len(), cancel, |wi| {
                                let job = wave[wi].2;
                                Ok((job, run_job(job)?))
                            })?;
                        for (job, item) in wave_out {
                            slots[job] = Some(item);
                        }
                        pos = end;
                    }
                    slots
                        .into_iter()
                        .map(|o| o.expect("all jobs completed"))
                        .collect()
                } else {
                    parallel::map_indexed(effective_workers, total_jobs, cancel, run_job)?
                };

            let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let mut cache_hits = 0usize;
            let mut cache_misses = 0usize;
            let mut io_calls = 0usize;
            let mut decoded_bytes = 0u64;
            let mut read_decode_ms = 0.0f64;
            let mut aggregation_ms = 0.0f64;
            let mut max_res = 0usize;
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
        let partial = parallel::map_indexed(effective_workers, tasks.len(), cancel, |task_idx| {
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
                        self.read_or_cache_chunk(cidx, task.tile_y, compact_cache_limit, cancel)?;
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
                        self.read_or_cache_chunk(wcidx, task.tile_y, compact_cache_limit, cancel)?;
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
                            let (arc, hit, io) = self.read_or_cache_chunk(
                                cidx,
                                task.tile_y,
                                compact_cache_limit,
                                cancel,
                            )?;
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
        })?;

        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut cache_hits = 0usize;
        let mut cache_misses = 0usize;
        let mut io_calls = 0usize;
        let mut decoded_bytes = 0u64;
        let mut read_decode_ms = 0.0f64;
        let mut aggregation_ms = 0.0f64;
        let mut max_res = 0usize;
        for (band_accs, rms, ams, h, m, io, db, mr) in partial {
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
        }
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
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let (layout, rows) = (&self.layout, self.layout.scan_rows());
        let (ty, first) = (tile_y * rows / layout.tile_h, tile_y * rows % layout.tile_h);
        let rows = first..(first + rows).min(layout.chunk_rows(ty));
        self.visit_rows([tile_x, ty], rows, bands, max_bytes, cancel, visitor)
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
            self.prefetch_remote_chunks(&needed, max_bytes, cancel)?;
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
                            if let NativeBackend::Local { file, .. } = &self.backend {
                                let (io, rms, ams) =
                                    TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                        let mut scratch = cell.borrow_mut();
                                        let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                        let t0 = Instant::now();
                                        let io = self.decode_physical_chunk_local_rows(
                                            file,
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
                                    self.read_or_cache_chunk(cidx, pty, cache_limit, cancel)?;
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
                        if let NativeBackend::Local { file, .. } = &self.backend {
                            let (io, rms, ams) = TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                let mut scratch = cell.borrow_mut();
                                let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                let t0 = Instant::now();
                                let io = self.decode_physical_chunk_local_rows(
                                    file,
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
                                self.read_or_cache_chunk(cidx, pty, cache_limit, cancel)?;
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
                                if let NativeBackend::Local { file, .. } = &self.backend {
                                    TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                        let mut scratch = cell.borrow_mut();
                                        let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                        let t0 = Instant::now();
                                        let io = self.decode_physical_chunk_local_rows(
                                            file,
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
                                        self.read_or_cache_chunk(cidx, pty, cache_limit, cancel)?;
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
                            let (io, rms, ams) = if let NativeBackend::Local { file, .. } =
                                &self.backend
                            {
                                TL_DECODE_SCRATCH.with(|cell| -> Result<_> {
                                    let mut scratch = cell.borrow_mut();
                                    let (tile_buf, comp_buf, pred_scratch) = &mut *scratch;
                                    let t0 = Instant::now();
                                    let io = self.decode_physical_chunk_local_rows(
                                        file,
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
                                    self.read_or_cache_chunk(cidx, pty, cache_limit, cancel)?;
                                let rms = t0.elapsed().as_secs_f64() * 1000.0;
                                let t1 = Instant::now();
                                for (bp, &bi) in bands.iter().enumerate() {
                                    let view = self.make_view(&arc, self.mapping[bi], rows);
                                    for &wi in win_indices {
                                        let w = &tiles[wi];
                                        for sel in &w.selections {
                                            let mut acc = Acc::new(&recipe);
                                            reduce_typed_tile_into_offset(
                                                &mut acc, &view, sel.spans, sel.cells, w.local_y,
                                                w.local_x, None, cancel,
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
}
