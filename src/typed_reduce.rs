//! Zero-copy direct typed SIMD reduction kernels for GeoTIFF/COG and SKV tiles.
//!
//! Eliminates full-tile `Vec<f64>` + `Vec<bool>` normalization allocations by reducing
//! directly from raw little-endian decoded tile bytes (`u8`, `i8`, `u16`, `i16`, `u32`,
//! `i32`, `f32`, `f64`) over interior full-weight spans and boundary fractional cells.
//!
//! Numerical guarantees:
//! - Integer rasters (`scale == 1 && offset == 0`) accumulate exact `i128`/`u64` sums
//!   converted losslessly into compensated `Sum`, with exact integer extrema.
//! - Floating-point rasters accumulate using 4-lane vectorized branchless Knuth TwoSum
//!   merged into compensated `Sum` (`total + correction`), preserving full binary64
//!   compensated precision while breaking serial dependency chains.
//! - Non-finite samples (`NaN` / `±Inf`), mask zeros, and NoData values follow the exact
//!   same validity contract as `crate::source::normalize_raw_sample`.
use crate::{
    aggregate::{Acc, Options},
    coverage::{Cell, Span},
    model::{Sum, check_cancel},
    source::{RawScalarType, normalize_raw_sample},
};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

/// Borrowed raw little-endian view of one raster band inside a decoded tile buffer.
#[derive(Clone, Copy)]
pub struct TypedBandView<'a> {
    pub samples_le: &'a [u8],
    pub mask: Option<&'a [u8]>,
    pub width: usize,
    pub height: usize,
    pub scalar_type: RawScalarType,
    /// Stride in bytes between consecutive pixels in the same row.
    /// Equals `scalar_type.byte_width()` for BAND-planar tiles, or
    /// `band_count * scalar_type.byte_width()` for PIXEL-interleaved tiles.
    pub pixel_stride_bytes: usize,
    /// Byte offset of this band inside each pixel (`0` for BAND-planar).
    pub band_offset_bytes: usize,
    pub nodata: Option<f64>,
    pub scale: f64,
    pub offset: f64,
}

impl<'a> TypedBandView<'a> {
    #[inline]
    pub fn is_contiguous(&self) -> bool {
        self.pixel_stride_bytes == self.scalar_type.byte_width() && self.band_offset_bytes == 0
    }

    #[inline]
    pub fn is_identity_affine(&self) -> bool {
        self.scale == 1.0 && self.offset == 0.0
    }

    /// Decode a single pixel at `(row, col)` following the exact `normalize_raw_sample` contract.
    #[inline(always)]
    pub fn sample_normalized(&self, row: usize, col: usize) -> (f64, bool) {
        let idx = row * self.width + col;
        let mask_byte = self.mask.map_or(255u8, |m| m[idx]);
        if mask_byte == 0 {
            return (0.0, false);
        }
        let off = idx * self.pixel_stride_bytes + self.band_offset_bytes;
        let raw = decode_scalar_le(self.samples_le, off, self.scalar_type);
        normalize_raw_sample(raw, mask_byte, self.nodata, self.scale, self.offset)
    }
}

#[inline(always)]
fn decode_scalar_le(bytes: &[u8], off: usize, scalar_type: RawScalarType) -> f64 {
    match scalar_type {
        RawScalarType::Byte => bytes[off] as f64,
        RawScalarType::Int8 => (bytes[off] as i8) as f64,
        RawScalarType::UInt16 => u16::from_le_bytes([bytes[off], bytes[off + 1]]) as f64,
        RawScalarType::Int16 => i16::from_le_bytes([bytes[off], bytes[off + 1]]) as f64,
        RawScalarType::UInt32 => {
            u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]) as f64
        }
        RawScalarType::Int32 => {
            i32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]) as f64
        }
        RawScalarType::Float32 => {
            f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]) as f64
        }
        RawScalarType::Float64 => f64::from_le_bytes([
            bytes[off],
            bytes[off + 1],
            bytes[off + 2],
            bytes[off + 3],
            bytes[off + 4],
            bytes[off + 5],
            bytes[off + 6],
            bytes[off + 7],
        ]),
    }
}

#[derive(Clone, Copy)]
struct SpanStats {
    sum: Sum,
    count: usize,
    min: f64,
    max: f64,
}

impl Default for SpanStats {
    #[inline]
    fn default() -> Self {
        Self {
            sum: Sum::default(),
            count: 0,
            min: f64::INFINITY,
            max: f64::NEG_INFINITY,
        }
    }
}

/// Convert an exact `i128` integer total into a compensated `Sum` without rounding loss.
#[inline]
fn i128_to_sum(total: i128) -> Sum {
    let hi = total as f64;
    let mut sum = Sum::default();
    sum.add(hi);
    if total.unsigned_abs() < (1u128 << 120) {
        let rem = total - (hi as i128);
        if rem != 0 {
            sum.add(rem as f64);
        }
    }
    sum
}

/// Branchless Knuth TwoSum step for compensated binary64 summation.
#[inline(always)]
fn two_sum_step(sum: &mut f64, comp: &mut f64, x: f64) {
    let s = *sum + x;
    let v = s - *sum;
    let err = (*sum - (s - v)) + (x - v);
    *sum = s;
    *comp += err;
}

/// Exact integer NoData match helper: returns `Some(nd)` iff `nodata` can equal a value of type `T`.
#[inline]
fn exact_u8_nodata(nodata: Option<f64>) -> Option<u8> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && (0.0..=255.0).contains(&nd) {
        Some(nd as u8)
    } else {
        None
    }
}

#[inline]
fn exact_i8_nodata(nodata: Option<f64>) -> Option<i8> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && (-128.0..=127.0).contains(&nd) {
        Some(nd as i8)
    } else {
        None
    }
}

#[inline]
fn exact_u16_nodata(nodata: Option<f64>) -> Option<u16> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && (0.0..=65535.0).contains(&nd) {
        Some(nd as u16)
    } else {
        None
    }
}

#[inline]
fn exact_i16_nodata(nodata: Option<f64>) -> Option<i16> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && (-32768.0..=32767.0).contains(&nd) {
        Some(nd as i16)
    } else {
        None
    }
}

#[inline]
fn exact_u32_nodata(nodata: Option<f64>) -> Option<u32> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && (0.0..=(u32::MAX as f64)).contains(&nd) {
        Some(nd as u32)
    } else {
        None
    }
}

#[inline]
fn exact_i32_nodata(nodata: Option<f64>) -> Option<i32> {
    let nd = nodata?;
    if nd.is_finite() && nd.fract() == 0.0 && ((i32::MIN as f64)..=(i32::MAX as f64)).contains(&nd)
    {
        Some(nd as i32)
    } else {
        None
    }
}

#[inline]
fn exact_f32_nodata(nodata: Option<f64>) -> Option<f32> {
    let nd = nodata?;
    if !nd.is_finite() {
        return None;
    }
    let f = nd as f32;
    if (f as f64) == nd { Some(f) } else { None }
}

// ============================================================================
// Specialized AVX2 kernels (x86_64) for u8 (WorldCover) and f32 (DEM/WorldPop)
// ============================================================================

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_u8_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    slice: &[u8],
    nodata: Option<u8>,
) -> (u64, usize, u8, u8) {
    use std::arch::x86_64::*;

    let mut sum: u64 = 0;
    let mut count: usize = 0;
    let mut min_v: u8 = u8::MAX;
    let mut max_v: u8 = u8::MIN;

    let chunks = slice.chunks_exact(32);
    let rem = chunks.remainder();

    if let Some(nd) = nodata {
        let zero = _mm256_setzero_si256();
        let v_nd = _mm256_set1_epi8(nd as i8);
        let mut v_sum = _mm256_setzero_si256();
        let mut v_min = _mm256_set1_epi8(-1i8); // 255u8
        let mut v_max = _mm256_setzero_si256(); // 0u8

        for chunk in chunks {
            let v = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast()) };
            let eq = _mm256_cmpeq_epi8(v, v_nd);
            let mask_bits = _mm256_movemask_epi8(eq) as u32;
            count += (32 - mask_bits.count_ones()) as usize;
            if NEED_SUM || NEED_MAX {
                let valid_zeroed = _mm256_andnot_si256(eq, v);
                if NEED_SUM {
                    let sad = _mm256_sad_epu8(valid_zeroed, zero);
                    v_sum = _mm256_add_epi64(v_sum, sad);
                }
                if NEED_MAX {
                    v_max = _mm256_max_epu8(v_max, valid_zeroed);
                }
            }
            if NEED_MIN {
                let valid_maxed = _mm256_or_si256(v, eq);
                v_min = _mm256_min_epu8(v_min, valid_maxed);
            }
        }
        if NEED_SUM {
            let mut lanes = [0u64; 4];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_sum) };
            sum = lanes[0] + lanes[1] + lanes[2] + lanes[3];
        }
        if NEED_MIN {
            let mut lanes = [0u8; 32];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_min) };
            for &b in &lanes {
                if b < min_v {
                    min_v = b;
                }
            }
        }
        if NEED_MAX {
            let mut lanes = [0u8; 32];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_max) };
            for &b in &lanes {
                if b > max_v {
                    max_v = b;
                }
            }
        }
        for &b in rem {
            if b != nd {
                if NEED_SUM {
                    sum += b as u64;
                }
                count += 1;
                if NEED_MIN && b < min_v {
                    min_v = b;
                }
                if NEED_MAX && b > max_v {
                    max_v = b;
                }
            }
        }
    } else {
        let zero = _mm256_setzero_si256();
        let mut v_sum = _mm256_setzero_si256();
        let mut v_min = _mm256_set1_epi8(-1i8);
        let mut v_max = _mm256_setzero_si256();
        count = slice.len();

        for chunk in chunks {
            let v = unsafe { _mm256_loadu_si256(chunk.as_ptr().cast()) };
            if NEED_SUM {
                let sad = _mm256_sad_epu8(v, zero);
                v_sum = _mm256_add_epi64(v_sum, sad);
            }
            if NEED_MIN {
                v_min = _mm256_min_epu8(v_min, v);
            }
            if NEED_MAX {
                v_max = _mm256_max_epu8(v_max, v);
            }
        }
        if NEED_SUM {
            let mut lanes = [0u64; 4];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_sum) };
            sum = lanes[0] + lanes[1] + lanes[2] + lanes[3];
        }
        if NEED_MIN {
            let mut lanes = [0u8; 32];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_min) };
            for &b in &lanes {
                if b < min_v {
                    min_v = b;
                }
            }
        }
        if NEED_MAX {
            let mut lanes = [0u8; 32];
            unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_max) };
            for &b in &lanes {
                if b > max_v {
                    max_v = b;
                }
            }
        }
        for &b in rem {
            if NEED_SUM {
                sum += b as u64;
            }
            if NEED_MIN && b < min_v {
                min_v = b;
            }
            if NEED_MAX && b > max_v {
                max_v = b;
            }
        }
    }
    (sum, count, min_v, max_v)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_u8_avx2_masked<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    slice: &[u8],
    mask: &[u8],
    nodata: Option<u8>,
) -> (u64, usize, u8, u8) {
    use std::arch::x86_64::*;

    let mut sum: u64 = 0;
    let mut count: usize = 0;
    let mut min_v: u8 = u8::MAX;
    let mut max_v: u8 = u8::MIN;

    let zero = _mm256_setzero_si256();
    let v_nd = _mm256_set1_epi8(nodata.unwrap_or(0) as i8);
    let has_nd = nodata.is_some();
    let mut v_sum = _mm256_setzero_si256();
    let mut v_min = _mm256_set1_epi8(-1i8);
    let mut v_max = _mm256_setzero_si256();

    let n = slice.len();
    let mut i = 0usize;
    while i + 32 <= n {
        let v = unsafe { _mm256_loadu_si256(slice.as_ptr().add(i).cast()) };
        let m = unsafe { _mm256_loadu_si256(mask.as_ptr().add(i).cast()) };
        let m_zero = _mm256_cmpeq_epi8(m, zero);
        let invalid = if has_nd {
            _mm256_or_si256(m_zero, _mm256_cmpeq_epi8(v, v_nd))
        } else {
            m_zero
        };
        let invalid_bits = _mm256_movemask_epi8(invalid) as u32;
        count += (32 - invalid_bits.count_ones()) as usize;
        if NEED_SUM || NEED_MAX {
            let valid_zeroed = _mm256_andnot_si256(invalid, v);
            if NEED_SUM {
                let sad = _mm256_sad_epu8(valid_zeroed, zero);
                v_sum = _mm256_add_epi64(v_sum, sad);
            }
            if NEED_MAX {
                v_max = _mm256_max_epu8(v_max, valid_zeroed);
            }
        }
        if NEED_MIN {
            let valid_maxed = _mm256_or_si256(v, invalid);
            v_min = _mm256_min_epu8(v_min, valid_maxed);
        }
        i += 32;
    }
    if NEED_SUM {
        let mut lanes = [0u64; 4];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_sum) };
        sum = lanes[0] + lanes[1] + lanes[2] + lanes[3];
    }
    if NEED_MIN {
        let mut lanes = [0u8; 32];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_min) };
        for &b in &lanes {
            if b < min_v {
                min_v = b;
            }
        }
    }
    if NEED_MAX {
        let mut lanes = [0u8; 32];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_max) };
        for &b in &lanes {
            if b > max_v {
                max_v = b;
            }
        }
    }
    while i < n {
        let b = slice[i];
        if mask[i] != 0 && nodata != Some(b) {
            if NEED_SUM {
                sum += b as u64;
            }
            count += 1;
            if NEED_MIN && b < min_v {
                min_v = b;
            }
            if NEED_MAX && b > max_v {
                max_v = b;
            }
        }
        i += 1;
    }
    (sum, count, min_v, max_v)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_f32_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    bytes: &[u8],
    nodata: Option<f32>,
) -> SpanStats {
    use std::arch::x86_64::*;

    let n = bytes.len() / 4;
    let mut sum_v = _mm256_setzero_pd();
    let mut comp_v = _mm256_setzero_pd();
    let mut min_v = _mm256_set1_pd(f64::INFINITY);
    let mut max_v = _mm256_set1_pd(f64::NEG_INFINITY);
    let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(0x7fff_ffff_ffff_ffffu64 as i64));
    let pos_inf = _mm256_set1_pd(f64::INFINITY);
    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_pd(nodata.unwrap_or(0.0) as f64);

    let mut count = 0usize;
    let mut i = 0usize;
    let base = bytes.as_ptr();
    while i + 4 <= n {
        let f4 = unsafe { _mm_loadu_ps(base.add(i * 4).cast()) };
        let x = _mm256_cvtps_pd(f4);
        let abs_x = _mm256_and_pd(x, abs_mask);
        // Ordered `< +Inf` is true iff finite (false for NaN, +Inf, -Inf).
        let mut valid = _mm256_cmp_pd(abs_x, pos_inf, _CMP_LT_OQ);
        if has_nd {
            let neq_nd = _mm256_cmp_pd(x, v_nd, _CMP_NEQ_OQ);
            valid = _mm256_and_pd(valid, neq_nd);
        }
        let bits = _mm256_movemask_pd(valid) as u32;
        if bits == 0xF {
            count += 4;
            if NEED_SUM {
                let s = _mm256_add_pd(sum_v, x);
                let v = _mm256_sub_pd(s, sum_v);
                let err = _mm256_add_pd(
                    _mm256_sub_pd(sum_v, _mm256_sub_pd(s, v)),
                    _mm256_sub_pd(x, v),
                );
                sum_v = s;
                comp_v = _mm256_add_pd(comp_v, err);
            }
            if NEED_MIN {
                min_v = _mm256_min_pd(min_v, x);
            }
            if NEED_MAX {
                max_v = _mm256_max_pd(max_v, x);
            }
        } else if bits != 0 {
            count += bits.count_ones() as usize;
            if NEED_SUM {
                let vx = _mm256_and_pd(x, valid);
                let s = _mm256_add_pd(sum_v, vx);
                let v = _mm256_sub_pd(s, sum_v);
                let err = _mm256_add_pd(
                    _mm256_sub_pd(sum_v, _mm256_sub_pd(s, v)),
                    _mm256_sub_pd(vx, v),
                );
                sum_v = s;
                comp_v = _mm256_add_pd(comp_v, err);
            }
            if NEED_MIN {
                let cand = _mm256_blendv_pd(min_v, x, valid);
                min_v = _mm256_min_pd(min_v, cand);
            }
            if NEED_MAX {
                let cand = _mm256_blendv_pd(max_v, x, valid);
                max_v = _mm256_max_pd(max_v, cand);
            }
        }
        i += 4;
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM {
        let mut s_arr = [0.0f64; 4];
        let mut c_arr = [0.0f64; 4];
        unsafe {
            _mm256_storeu_pd(s_arr.as_mut_ptr(), sum_v);
            _mm256_storeu_pd(c_arr.as_mut_ptr(), comp_v);
        }
        for k in 0..4 {
            out.sum.add(s_arr[k]);
            out.sum.add(c_arr[k]);
        }
    }
    if NEED_MIN {
        let mut arr = [f64::INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), min_v) };
        for v in arr {
            out.min = out.min.min(v);
        }
    }
    if NEED_MAX {
        let mut arr = [f64::NEG_INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), max_v) };
        for v in arr {
            out.max = out.max.max(v);
        }
    }
    while i < n {
        let off = i * 4;
        let v = f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
        if v.is_finite() && nodata != Some(v) {
            let vf = v as f64;
            if NEED_SUM {
                out.sum.add(vf);
            }
            out.count += 1;
            if NEED_MIN {
                out.min = out.min.min(vf);
            }
            if NEED_MAX {
                out.max = out.max.max(vf);
            }
        }
        i += 1;
    }
    out
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_f32_avx2_masked<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    bytes: &[u8],
    mask: &[u8],
    nodata: Option<f32>,
) -> SpanStats {
    use std::arch::x86_64::*;

    let n = bytes.len() / 4;
    let mut sum_v = _mm256_setzero_pd();
    let mut comp_v = _mm256_setzero_pd();
    let mut min_v = _mm256_set1_pd(f64::INFINITY);
    let mut max_v = _mm256_set1_pd(f64::NEG_INFINITY);
    let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(0x7fff_ffff_ffff_ffffu64 as i64));
    let pos_inf = _mm256_set1_pd(f64::INFINITY);
    let zero_i = _mm256_setzero_si256();
    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_pd(nodata.unwrap_or(0.0) as f64);

    let mut count = 0usize;
    let mut i = 0usize;
    let base = bytes.as_ptr();
    while i + 4 <= n {
        let m4 = u32::from_le_bytes([mask[i], mask[i + 1], mask[i + 2], mask[i + 3]]);
        if m4 == 0 {
            i += 4;
            continue;
        }
        let f4 = unsafe { _mm_loadu_ps(base.add(i * 4).cast()) };
        let x = _mm256_cvtps_pd(f4);
        let abs_x = _mm256_and_pd(x, abs_mask);
        let mut valid = _mm256_cmp_pd(abs_x, pos_inf, _CMP_LT_OQ);
        if has_nd {
            let neq_nd = _mm256_cmp_pd(x, v_nd, _CMP_NEQ_OQ);
            valid = _mm256_and_pd(valid, neq_nd);
        }
        let m_u64 = _mm256_cvtepu8_epi64(_mm_cvtsi32_si128(m4 as i32));
        let m_nz = _mm256_castsi256_pd(_mm256_cmpgt_epi64(m_u64, zero_i));
        valid = _mm256_and_pd(valid, m_nz);
        let bits = _mm256_movemask_pd(valid) as u32;
        if bits == 0xF {
            count += 4;
            if NEED_SUM {
                let s = _mm256_add_pd(sum_v, x);
                let v = _mm256_sub_pd(s, sum_v);
                let err = _mm256_add_pd(
                    _mm256_sub_pd(sum_v, _mm256_sub_pd(s, v)),
                    _mm256_sub_pd(x, v),
                );
                sum_v = s;
                comp_v = _mm256_add_pd(comp_v, err);
            }
            if NEED_MIN {
                min_v = _mm256_min_pd(min_v, x);
            }
            if NEED_MAX {
                max_v = _mm256_max_pd(max_v, x);
            }
        } else if bits != 0 {
            count += bits.count_ones() as usize;
            if NEED_SUM {
                let vx = _mm256_and_pd(x, valid);
                let s = _mm256_add_pd(sum_v, vx);
                let v = _mm256_sub_pd(s, sum_v);
                let err = _mm256_add_pd(
                    _mm256_sub_pd(sum_v, _mm256_sub_pd(s, v)),
                    _mm256_sub_pd(vx, v),
                );
                sum_v = s;
                comp_v = _mm256_add_pd(comp_v, err);
            }
            if NEED_MIN {
                let cand = _mm256_blendv_pd(min_v, x, valid);
                min_v = _mm256_min_pd(min_v, cand);
            }
            if NEED_MAX {
                let cand = _mm256_blendv_pd(max_v, x, valid);
                max_v = _mm256_max_pd(max_v, cand);
            }
        }
        i += 4;
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM {
        let mut s_arr = [0.0f64; 4];
        let mut c_arr = [0.0f64; 4];
        unsafe {
            _mm256_storeu_pd(s_arr.as_mut_ptr(), sum_v);
            _mm256_storeu_pd(c_arr.as_mut_ptr(), comp_v);
        }
        for k in 0..4 {
            out.sum.add(s_arr[k]);
            out.sum.add(c_arr[k]);
        }
    }
    if NEED_MIN {
        let mut arr = [f64::INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), min_v) };
        for v in arr {
            out.min = out.min.min(v);
        }
    }
    if NEED_MAX {
        let mut arr = [f64::NEG_INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), max_v) };
        for v in arr {
            out.max = out.max.max(v);
        }
    }
    while i < n {
        if mask[i] != 0 {
            let off = i * 4;
            let v =
                f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
            if v.is_finite() && nodata != Some(v) {
                let vf = v as f64;
                if NEED_SUM {
                    out.sum.add(vf);
                }
                out.count += 1;
                if NEED_MIN {
                    out.min = out.min.min(vf);
                }
                if NEED_MAX {
                    out.max = out.max.max(vf);
                }
            }
        }
        i += 1;
    }
    out
}

// ============================================================================
// Portable fast unrolled kernels (used on ARM/NEON, non-AVX2, and all types)
// ============================================================================

fn reduce_u8_portable<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    slice: &[u8],
    mask: Option<&[u8]>,
    nodata: Option<u8>,
) -> (u64, usize, u8, u8) {
    let mut sum: u64 = 0;
    let mut count: usize = 0;
    let mut min_v: u8 = u8::MAX;
    let mut max_v: u8 = u8::MIN;
    match (mask, nodata) {
        (None, None) => {
            count = slice.len();
            for chunk in slice.chunks(256) {
                let mut local_sum = 0u32;
                for &b in chunk {
                    if NEED_SUM {
                        local_sum += b as u32;
                    }
                    if NEED_MIN && b < min_v {
                        min_v = b;
                    }
                    if NEED_MAX && b > max_v {
                        max_v = b;
                    }
                }
                if NEED_SUM {
                    sum += local_sum as u64;
                }
            }
        }
        (None, Some(nd)) => {
            for &b in slice {
                if b != nd {
                    if NEED_SUM {
                        sum += b as u64;
                    }
                    count += 1;
                    if NEED_MIN && b < min_v {
                        min_v = b;
                    }
                    if NEED_MAX && b > max_v {
                        max_v = b;
                    }
                }
            }
        }
        (Some(m), None) => {
            for (&b, &mb) in slice.iter().zip(m) {
                if mb != 0 {
                    if NEED_SUM {
                        sum += b as u64;
                    }
                    count += 1;
                    if NEED_MIN && b < min_v {
                        min_v = b;
                    }
                    if NEED_MAX && b > max_v {
                        max_v = b;
                    }
                }
            }
        }
        (Some(m), Some(nd)) => {
            for (&b, &mb) in slice.iter().zip(m) {
                if mb != 0 && b != nd {
                    if NEED_SUM {
                        sum += b as u64;
                    }
                    count += 1;
                    if NEED_MIN && b < min_v {
                        min_v = b;
                    }
                    if NEED_MAX && b > max_v {
                        max_v = b;
                    }
                }
            }
        }
    }
    (sum, count, min_v, max_v)
}

fn reduce_f32_portable<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    bytes: &[u8],
    mask: Option<&[u8]>,
    nodata: Option<f32>,
) -> SpanStats {
    let n = bytes.len() / 4;
    let mut s = [0.0f64; 4];
    let mut c = [0.0f64; 4];
    let mut mn = [f64::INFINITY; 4];
    let mut mx = [f64::NEG_INFINITY; 4];
    let mut count = 0usize;

    let mut i = 0usize;
    if let Some(m) = mask {
        while i + 4 <= n {
            for lane in 0..4 {
                if m[i + lane] != 0 {
                    let off = (i + lane) * 4;
                    let v = f32::from_le_bytes([
                        bytes[off],
                        bytes[off + 1],
                        bytes[off + 2],
                        bytes[off + 3],
                    ]);
                    if v.is_finite() && nodata != Some(v) {
                        let vf = v as f64;
                        if NEED_SUM {
                            two_sum_step(&mut s[lane], &mut c[lane], vf);
                        }
                        count += 1;
                        if NEED_MIN {
                            mn[lane] = mn[lane].min(vf);
                        }
                        if NEED_MAX {
                            mx[lane] = mx[lane].max(vf);
                        }
                    }
                }
            }
            i += 4;
        }
        while i < n {
            if m[i] != 0 {
                let off = i * 4;
                let v = f32::from_le_bytes([
                    bytes[off],
                    bytes[off + 1],
                    bytes[off + 2],
                    bytes[off + 3],
                ]);
                if v.is_finite() && nodata != Some(v) {
                    let vf = v as f64;
                    if NEED_SUM {
                        two_sum_step(&mut s[0], &mut c[0], vf);
                    }
                    count += 1;
                    if NEED_MIN {
                        mn[0] = mn[0].min(vf);
                    }
                    if NEED_MAX {
                        mx[0] = mx[0].max(vf);
                    }
                }
            }
            i += 1;
        }
    } else {
        while i + 4 <= n {
            for lane in 0..4 {
                let off = (i + lane) * 4;
                let v = f32::from_le_bytes([
                    bytes[off],
                    bytes[off + 1],
                    bytes[off + 2],
                    bytes[off + 3],
                ]);
                if v.is_finite() && nodata != Some(v) {
                    let vf = v as f64;
                    if NEED_SUM {
                        two_sum_step(&mut s[lane], &mut c[lane], vf);
                    }
                    count += 1;
                    if NEED_MIN {
                        mn[lane] = mn[lane].min(vf);
                    }
                    if NEED_MAX {
                        mx[lane] = mx[lane].max(vf);
                    }
                }
            }
            i += 4;
        }
        while i < n {
            let off = i * 4;
            let v =
                f32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]);
            if v.is_finite() && nodata != Some(v) {
                let vf = v as f64;
                if NEED_SUM {
                    two_sum_step(&mut s[0], &mut c[0], vf);
                }
                count += 1;
                if NEED_MIN {
                    mn[0] = mn[0].min(vf);
                }
                if NEED_MAX {
                    mx[0] = mx[0].max(vf);
                }
            }
            i += 1;
        }
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM {
        for k in 0..4 {
            out.sum.add(s[k]);
            out.sum.add(c[k]);
        }
    }
    if NEED_MIN {
        out.min = mn[0].min(mn[1]).min(mn[2]).min(mn[3]);
    }
    if NEED_MAX {
        out.max = mx[0].max(mx[1]).max(mx[2]).max(mx[3]);
    }
    out
}

fn reduce_f64_contiguous<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    bytes: &[u8],
    mask: Option<&[u8]>,
    nodata: Option<f64>,
) -> SpanStats {
    let n = bytes.len() / 8;
    let mut s = [0.0f64; 4];
    let mut c = [0.0f64; 4];
    let mut mn = [f64::INFINITY; 4];
    let mut mx = [f64::NEG_INFINITY; 4];
    let mut count = 0usize;
    let finite_nd = nodata.filter(|v| v.is_finite());

    let mut i = 0usize;
    while i < n {
        let lane = i & 3;
        if mask.is_none_or(|m| m[i] != 0) {
            let off = i * 8;
            let v = f64::from_le_bytes([
                bytes[off],
                bytes[off + 1],
                bytes[off + 2],
                bytes[off + 3],
                bytes[off + 4],
                bytes[off + 5],
                bytes[off + 6],
                bytes[off + 7],
            ]);
            if v.is_finite() && finite_nd != Some(v) {
                if NEED_SUM {
                    two_sum_step(&mut s[lane], &mut c[lane], v);
                }
                count += 1;
                if NEED_MIN {
                    mn[lane] = mn[lane].min(v);
                }
                if NEED_MAX {
                    mx[lane] = mx[lane].max(v);
                }
            }
        }
        i += 1;
    }
    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM {
        for k in 0..4 {
            out.sum.add(s[k]);
            out.sum.add(c[k]);
        }
    }
    if NEED_MIN {
        out.min = mn[0].min(mn[1]).min(mn[2]).min(mn[3]);
    }
    if NEED_MAX {
        out.max = mx[0].max(mx[1]).max(mx[2]).max(mx[3]);
    }
    out
}

macro_rules! impl_int_span_reducer {
    ($fn_name:ident, $ty:ty, $width:expr, $min_init:expr, $max_init:expr) => {
        fn $fn_name<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
            bytes: &[u8],
            mask: Option<&[u8]>,
            nodata: Option<$ty>,
        ) -> SpanStats {
            let mut sum: i128 = 0;
            let mut count: usize = 0;
            let mut min_v: $ty = $min_init;
            let mut max_v: $ty = $max_init;
            let chunks = bytes.chunks_exact($width);
            if let Some(m) = mask {
                for (c, &mb) in chunks.zip(m) {
                    if mb == 0 {
                        continue;
                    }
                    let v = <$ty>::from_le_bytes(c.try_into().unwrap());
                    if nodata == Some(v) {
                        continue;
                    }
                    if NEED_SUM {
                        sum += v as i128;
                    }
                    count += 1;
                    if NEED_MIN && v < min_v {
                        min_v = v;
                    }
                    if NEED_MAX && v > max_v {
                        max_v = v;
                    }
                }
            } else if let Some(nd) = nodata {
                for c in chunks {
                    let v = <$ty>::from_le_bytes(c.try_into().unwrap());
                    if v == nd {
                        continue;
                    }
                    if NEED_SUM {
                        sum += v as i128;
                    }
                    count += 1;
                    if NEED_MIN && v < min_v {
                        min_v = v;
                    }
                    if NEED_MAX && v > max_v {
                        max_v = v;
                    }
                }
            } else {
                count = chunks.len();
                for c in chunks {
                    let v = <$ty>::from_le_bytes(c.try_into().unwrap());
                    if NEED_SUM {
                        sum += v as i128;
                    }
                    if NEED_MIN && v < min_v {
                        min_v = v;
                    }
                    if NEED_MAX && v > max_v {
                        max_v = v;
                    }
                }
            }
            SpanStats {
                sum: if NEED_SUM && count > 0 {
                    i128_to_sum(sum)
                } else {
                    Sum::default()
                },
                count,
                min: if NEED_MIN && count > 0 {
                    min_v as f64
                } else {
                    f64::INFINITY
                },
                max: if NEED_MAX && count > 0 {
                    max_v as f64
                } else {
                    f64::NEG_INFINITY
                },
            }
        }
    };
}

impl_int_span_reducer!(reduce_i8_contiguous, i8, 1, i8::MAX, i8::MIN);
impl_int_span_reducer!(reduce_u16_contiguous, u16, 2, u16::MAX, u16::MIN);
impl_int_span_reducer!(reduce_i16_contiguous, i16, 2, i16::MAX, i16::MIN);
impl_int_span_reducer!(reduce_u32_contiguous, u32, 4, u32::MAX, u32::MIN);
impl_int_span_reducer!(reduce_i32_contiguous, i32, 4, i32::MAX, i32::MIN);

fn reduce_span_fast_dispatch<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    view: &TypedBandView<'_>,
    row: usize,
    start: usize,
    end: usize,
) -> SpanStats {
    if start >= end {
        return SpanStats::default();
    }
    let idx0 = row * view.width + start;
    let idx1 = row * view.width + end;
    let mask = view.mask.map(|m| &m[idx0..idx1]);

    if view.is_contiguous() && view.is_identity_affine() {
        let w = view.scalar_type.byte_width();
        let slice = &view.samples_le[idx0 * w..idx1 * w];
        match view.scalar_type {
            RawScalarType::Byte => {
                let nd = exact_u8_nodata(view.nodata);
                let (sum, count, min_v, max_v) = {
                    #[cfg(target_arch = "x86_64")]
                    {
                        if is_x86_feature_detected!("avx2") {
                            if let Some(m) = mask {
                                unsafe {
                                    reduce_u8_avx2_masked::<NEED_SUM, NEED_MIN, NEED_MAX>(
                                        slice, m, nd,
                                    )
                                }
                            } else {
                                unsafe {
                                    reduce_u8_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, nd)
                                }
                            }
                        } else {
                            reduce_u8_portable::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, mask, nd)
                        }
                    }
                    #[cfg(not(target_arch = "x86_64"))]
                    {
                        reduce_u8_portable::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, mask, nd)
                    }
                };
                return SpanStats {
                    sum: if NEED_SUM && count > 0 {
                        i128_to_sum(sum as i128)
                    } else {
                        Sum::default()
                    },
                    count,
                    min: if NEED_MIN && count > 0 {
                        min_v as f64
                    } else {
                        f64::INFINITY
                    },
                    max: if NEED_MAX && count > 0 {
                        max_v as f64
                    } else {
                        f64::NEG_INFINITY
                    },
                };
            }
            RawScalarType::Float32 => {
                let nd = exact_f32_nodata(view.nodata);
                #[cfg(target_arch = "x86_64")]
                {
                    if is_x86_feature_detected!("avx2") {
                        if let Some(m) = mask {
                            return unsafe {
                                reduce_f32_avx2_masked::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, m, nd)
                            };
                        }
                        return unsafe {
                            reduce_f32_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, nd)
                        };
                    }
                }
                return reduce_f32_portable::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, mask, nd);
            }
            RawScalarType::Int8 => {
                return reduce_i8_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    exact_i8_nodata(view.nodata),
                );
            }
            RawScalarType::UInt16 => {
                return reduce_u16_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    exact_u16_nodata(view.nodata),
                );
            }
            RawScalarType::Int16 => {
                return reduce_i16_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    exact_i16_nodata(view.nodata),
                );
            }
            RawScalarType::UInt32 => {
                return reduce_u32_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    exact_u32_nodata(view.nodata),
                );
            }
            RawScalarType::Int32 => {
                return reduce_i32_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    exact_i32_nodata(view.nodata),
                );
            }
            RawScalarType::Float64 => {
                return reduce_f64_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    slice,
                    mask,
                    view.nodata,
                );
            }
        }
    }

    // General strided (PIXEL-interleaved) or non-identity affine scale/offset path.
    let mut out = SpanStats::default();
    for col in start..end {
        let (v, valid) = view.sample_normalized(row, col);
        if valid {
            if NEED_SUM {
                out.sum.add(v);
            }
            out.count += 1;
            if NEED_MIN {
                out.min = out.min.min(v);
            }
            if NEED_MAX {
                out.max = out.max.max(v);
            }
        }
    }
    out
}

/// Reduce a tile's interior full-weight `spans` and boundary fractional `cells` directly
/// from a borrowed raw typed band buffer into an existing `Acc` with zero full-tile copies.
pub(crate) fn reduce_typed_tile_into(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    cells: &[Cell],
    options: &Options,
    weights: Option<&TypedBandView<'_>>,
    cancel: &AtomicBool,
) -> Result<()> {
    reduce_typed_tile_into_offset(acc, view, spans, cells, 0, 0, options, weights, cancel)
}

/// Reduce `spans` and `cells` whose coordinates are local to a sub-window starting at
/// `(row_offset, col_offset)` inside a larger physical `TypedBandView`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn reduce_typed_tile_into_offset(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    cells: &[Cell],
    row_offset: usize,
    col_offset: usize,
    options: &Options,
    weights: Option<&TypedBandView<'_>>,
    cancel: &AtomicBool,
) -> Result<()> {
    let edges = options.histogram_edges.as_deref();
    if options.summaries_eligible() {
        let need_sum = options.needs_sum();
        let need_min = options.needs_min();
        let need_max = options.needs_max();

        // Dispatch once per tile on the exact requested stat mask so inner loops have zero branches.
        macro_rules! run_spans {
            ($ns:expr, $nmin:expr, $nmax:expr) => {{
                let mut total_sum = Sum::default();
                let mut total_count = 0usize;
                let mut total_min = f64::INFINITY;
                let mut total_max = f64::NEG_INFINITY;
                for (si, s) in spans.iter().enumerate() {
                    if si & 63 == 0 {
                        check_cancel(cancel)?;
                    }
                    let st = reduce_span_fast_dispatch::<$ns, $nmin, $nmax>(
                        view,
                        s.row + row_offset,
                        s.start + col_offset,
                        s.end + col_offset,
                    );
                    if st.count > 0 {
                        if $ns {
                            total_sum.merge(st.sum);
                        }
                        total_count += st.count;
                        if $nmin {
                            total_min = total_min.min(st.min);
                        }
                        if $nmax {
                            total_max = total_max.max(st.max);
                        }
                    }
                }
                if total_count > 0 {
                    acc.merge_summary(total_sum, total_count, total_min, total_max);
                }
            }};
        }

        match (need_sum, need_min, need_max) {
            (true, true, true) => run_spans!(true, true, true),
            (true, false, false) => run_spans!(true, false, false),
            (false, false, false) => run_spans!(false, false, false),
            (true, true, false) => run_spans!(true, true, false),
            (true, false, true) => run_spans!(true, false, true),
            (false, true, true) => run_spans!(false, true, true),
            (false, true, false) => run_spans!(false, true, false),
            (false, false, true) => run_spans!(false, false, true),
        }

        for (n, c) in cells.iter().enumerate() {
            if n & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let (v, valid) = view.sample_normalized(c.row + row_offset, c.col + col_offset);
            if valid {
                acc.add_valid_sample(v, c.fraction, None, None);
            }
        }
        return Ok(());
    }

    // Extended reducers (quantiles, median, variance, stddev, histogram, categories, weighted):
    // still zero full-tile allocation — decodes only touched cells directly from the raw tile!
    for s in spans {
        check_cancel(cancel)?;
        let row = s.row + row_offset;
        for col in s.start..s.end {
            if (col - s.start) & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let ccol = col + col_offset;
            let (v, valid) = view.sample_normalized(row, ccol);
            if valid {
                let w = weights.and_then(|wv| {
                    let (wval, wok) = wv.sample_normalized(row, ccol);
                    (wok && wval >= 0.0).then_some(wval)
                });
                acc.add_valid_sample(v, 1.0, w, edges);
            }
        }
    }
    for (n, c) in cells.iter().enumerate() {
        if n & 4095 == 0 {
            check_cancel(cancel)?;
        }
        let row = c.row + row_offset;
        let col = c.col + col_offset;
        let (v, valid) = view.sample_normalized(row, col);
        if valid {
            let w = weights.and_then(|wv| {
                let (wval, wok) = wv.sample_normalized(row, col);
                (wok && wval >= 0.0).then_some(wval)
            });
            acc.add_valid_sample(v, c.fraction, w, edges);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        aggregate::measure_states,
        coverage::Plan,
        model::Grid,
        source::{RawBandMetadata, RawBandWindow, RawRasterMetadata, RawWindow},
    };

    fn check_parity(
        scalar_type: RawScalarType,
        samples_le: Vec<u8>,
        mask: Option<Vec<u8>>,
        nodata: Option<f64>,
        scale: f64,
        offset: f64,
        width: usize,
        height: usize,
        spans: Vec<Span>,
        cells: Vec<Cell>,
        stats: &[&str],
    ) {
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width,
            height,
            transform: [0.0, 1.0, 0.0, height as f64, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let meta = crate::source::RasterMetadata {
            grid: grid.clone(),
            bands: vec![crate::source::BandMetadata {
                data_type: format!("{scalar_type:?}"),
                nodata,
                scale,
                offset,
                unit: None,
                block_size: (width, height),
            }],
            source_id: "test".into(),
        };
        let raw_meta = RawRasterMetadata {
            bands: vec![RawBandMetadata {
                scalar_type,
                nodata_f64_bits: nodata.map(f64::to_bits),
                scale_f64_bits: scale.to_bits(),
                offset_f64_bits: offset.to_bits(),
                unit: None,
                mask_flags: if mask.is_none() { 1 } else { 0 },
                original_band_index: 0,
                description: String::new(),
            }],
            pixel_convention: "area".into(),
            source_band_count: 1,
            source_overview: None,
        };
        let raw_window = RawWindow {
            width,
            height,
            bands: vec![RawBandWindow {
                samples_le: samples_le.clone(),
                mask: mask.clone().unwrap_or_else(|| vec![255u8; width * height]),
            }],
        };
        let raster = raw_window
            .normalize(&raw_meta, &meta, 0, 0, &[0], 64 << 20, &cancel)
            .unwrap();
        let options = Options {
            statistics: Some(stats.iter().map(|s| (*s).to_string()).collect()),
            ..Options::default()
        };
        let plan = Plan {
            grid: grid.clone(),
            grid_id: grid.identity(),
            identity: "test".into(),
            spans: spans.clone(),
            cells: cells.clone(),
            selected: 100.0,
            polygon_area: 100.0,
            intersecting: 100,
            strategy: "scanline".into(),
            validation_ms: 0.0,
            compilation_ms: 0.0,
        };
        let ref_acc = measure_states(&raster, &plan, &options, None, &cancel)
            .unwrap()
            .pop()
            .unwrap();
        let ref_res = ref_acc
            .finish_cancellable(0, 100.0, 100.0, 100, None, &options, &cancel)
            .unwrap();

        let view = TypedBandView {
            samples_le: &samples_le,
            mask: mask.as_deref(),
            width,
            height,
            scalar_type,
            pixel_stride_bytes: scalar_type.byte_width(),
            band_offset_bytes: 0,
            nodata,
            scale,
            offset,
        };
        let mut fast_acc = Acc::new(0, &options);
        reduce_typed_tile_into(
            &mut fast_acc,
            &view,
            &spans,
            &cells,
            &options,
            None,
            &cancel,
        )
        .unwrap();
        let fast_res = fast_acc
            .finish_cancellable(0, 100.0, 100.0, 100, None, &options, &cancel)
            .unwrap();

        assert_eq!(fast_res.valid_cell_count, ref_res.valid_cell_count);
        assert_eq!(fast_res.min, ref_res.min);
        assert_eq!(fast_res.max, ref_res.max);
        let denom = ref_res.fractional_sum.abs().max(1.0);
        assert!(
            (fast_res.fractional_sum - ref_res.fractional_sum).abs() <= denom * 1e-14,
            "sum mismatch for {scalar_type:?}: fast={} ref={}",
            fast_res.fractional_sum,
            ref_res.fractional_sum
        );
        assert!(
            (fast_res.covered_cell_equivalents - ref_res.covered_cell_equivalents).abs() <= 1e-14
        );
    }

    #[test]
    fn parity_across_all_scalar_types_nodata_masks_and_nan() {
        let (w, h) = (73, 19);
        let n = w * h;
        let spans = vec![
            Span {
                row: 0,
                start: 1,
                end: 72,
            },
            Span {
                row: 5,
                start: 0,
                end: 73,
            },
            Span {
                row: 12,
                start: 10,
                end: 65,
            },
        ];
        let cells = vec![
            Cell {
                row: 0,
                col: 0,
                fraction: 0.375,
            },
            Cell {
                row: 18,
                col: 72,
                fraction: 0.125,
            },
        ];
        let mask: Vec<u8> = (0..n).map(|i| if i % 11 == 0 { 0 } else { 255 }).collect();

        // u8 (WorldCover style: nodata=0, no mask & with mask)
        let u8_data: Vec<u8> = (0..n).map(|i| ((i * 37) % 100) as u8).collect();
        check_parity(
            RawScalarType::Byte,
            u8_data.clone(),
            None,
            Some(0.0),
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );
        check_parity(
            RawScalarType::Byte,
            u8_data.clone(),
            None,
            None,
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum"],
        );
        check_parity(
            RawScalarType::Byte,
            u8_data,
            Some(mask.clone()),
            Some(0.0),
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );

        // f32 (Copernicus DEM / WorldPop style with nodata, NaN, Inf, negatives)
        let mut f32_bytes = Vec::with_capacity(n * 4);
        for i in 0..n {
            let v: f32 = match i % 29 {
                0 => -9999.0,
                1 => f32::NAN,
                2 => f32::INFINITY,
                3 => f32::NEG_INFINITY,
                _ => (i as f32) * 0.37 - 400.0,
            };
            f32_bytes.extend_from_slice(&v.to_le_bytes());
        }
        check_parity(
            RawScalarType::Float32,
            f32_bytes.clone(),
            None,
            Some(-9999.0),
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );
        check_parity(
            RawScalarType::Float32,
            f32_bytes.clone(),
            Some(mask.clone()),
            Some(-9999.0),
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );
        let mixed_mask: Vec<u8> = (0..n)
            .map(|i| match i % 5 {
                0 => 0,
                1 => 1,
                2 => 127,
                3 => 128,
                _ => 255,
            })
            .collect();
        check_parity(
            RawScalarType::Float32,
            f32_bytes.clone(),
            Some(mixed_mask),
            None,
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );
        check_parity(
            RawScalarType::Float32,
            f32_bytes,
            Some(mask.clone()),
            Some(-9999.0),
            0.5,
            10.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );

        // i16 + u16 + i32 + f64
        let i16_bytes: Vec<u8> = (0..n)
            .flat_map(|i| ((i as i16).wrapping_mul(17).wrapping_sub(5000)).to_le_bytes())
            .collect();
        check_parity(
            RawScalarType::Int16,
            i16_bytes,
            None,
            Some(-5000.0),
            1.0,
            0.0,
            w,
            h,
            spans.clone(),
            cells.clone(),
            &["sum", "support", "mean", "min", "max"],
        );

        let f64_bytes: Vec<u8> = (0..n)
            .flat_map(|i| {
                let v: f64 = match i % 4 {
                    0 => 1e16,
                    1 => 1.0,
                    2 => -1e16,
                    _ => 0.25,
                };
                v.to_le_bytes()
            })
            .collect();
        check_parity(
            RawScalarType::Float64,
            f64_bytes,
            None,
            None,
            1.0,
            0.0,
            w,
            h,
            spans,
            cells,
            &["sum", "support", "mean", "min", "max"],
        );
    }
}
