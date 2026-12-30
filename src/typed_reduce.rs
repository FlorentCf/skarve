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
    aggregate::Acc,
    coverage::{Cell, Span},
    model::{Band, Raster, Sum, check_cancel},
    source::{RasterMetadata, RawScalarType, nodata_as_stored, normalize_raw_sample},
    vectors::wide_vectors,
};
use anyhow::{Result, ensure};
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

/// Bands that [`separate_bands`] copies at once. Their values are mostly in one cache line.
pub(crate) const SEPARATED: usize = 16;

/// Whether these bands of a tile are stored pixel by pixel, with so many bytes for each pixel that
/// reading one band after the other would load most of the tile for each of them.
pub(crate) fn are_far_apart(views: &[TypedBandView<'_>]) -> bool {
    let first = &views[0];
    views.len() >= 4
        && first.pixel_stride_bytes >= 64
        && views.iter().all(|view| {
            view.samples_le.as_ptr() == first.samples_le.as_ptr()
                && view.pixel_stride_bytes == first.pixel_stride_bytes
                && view.scalar_type == first.scalar_type
                && (view.width, view.height) == (first.width, first.height)
        })
}

/// Copy up to [`SEPARATED`] bands for which [`are_far_apart`] is true, so that the values of each
/// follow each other.
pub(crate) fn separate_bands<'a>(
    views: &[TypedBandView<'a>],
    buffer: &'a mut Vec<u8>,
) -> Vec<TypedBandView<'a>> {
    /// A few pixels at a time, because the places of one pixel in all bands often compete for the
    /// same lines of the processor's cache.
    fn copy<const N: usize>(views: &[TypedBandView<'_>], pixels: usize, buffer: &mut [u8]) {
        const PIXELS: usize = 16;
        let (samples, stride) = (views[0].samples_le, views[0].pixel_stride_bytes);
        let mut block = [[[0; N]; PIXELS]; SEPARATED];
        for first in (0..pixels).step_by(PIXELS) {
            let count = PIXELS.min(pixels - first);
            let samples = &samples[first * stride..];
            for i in 0..count {
                let pixel = &samples[i * stride..];
                for (view, values) in views.iter().zip(&mut block) {
                    values[i].copy_from_slice(&pixel[view.band_offset_bytes..][..N]);
                }
            }
            for (band, values) in block[..views.len()].iter().enumerate() {
                let to = &mut buffer[(band * pixels + first) * N..][..count * N];
                to.copy_from_slice(values[..count].as_flattened());
            }
        }
    }
    assert!(views.len() <= SEPARATED);
    let (first, bytes) = (views[0], views[0].scalar_type.byte_width());
    let pixels = first.width * first.height;
    buffer.resize(views.len() * pixels * bytes, 0);
    match bytes {
        1 => copy::<1>(views, pixels, buffer),
        2 => copy::<2>(views, pixels, buffer),
        4 => copy::<4>(views, pixels, buffer),
        _ => copy::<8>(views, pixels, buffer),
    }
    let bands = views.iter().zip(buffer.chunks_exact(pixels * bytes));
    bands
        .map(|(view, samples_le)| TypedBandView {
            samples_le,
            pixel_stride_bytes: bytes,
            band_offset_bytes: 0,
            ..*view
        })
        .collect()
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

    /// The same band, in which pixels with one of `values` are missing as well. `mask` is used if
    /// the band has more such values than one.
    pub(crate) fn without<'b>(&self, values: &[f64], mask: &'b mut Vec<u8>) -> TypedBandView<'b>
    where
        'a: 'b,
    {
        let mut view: TypedBandView<'b> = *self;
        let stored = |&value: &f64| nodata_as_stored(value, self.scalar_type);
        // Values that are not finite are always missing.
        let mut values = (values.iter().map(stored))
            .filter(|value| value.is_finite() && self.nodata != Some(*value));
        if view.nodata.is_none_or(|value| !value.is_finite()) {
            view.nodata = values.next().or(view.nodata);
        }
        let values: Vec<f64> = values.collect();
        if values.is_empty() {
            return view;
        }
        let missing = |pixel: usize| {
            let place = pixel * self.pixel_stride_bytes + self.band_offset_bytes;
            values.contains(&decode_scalar_le(self.samples_le, place, self.scalar_type))
        };
        // The last row ends with the last pixel, if this is a part of a wider raster in memory.
        let pixels =
            (self.samples_le.len() - self.band_offset_bytes).div_ceil(self.pixel_stride_bytes);
        mask.clear();
        mask.extend((0..pixels.min(self.width * self.height)).map(|pixel| {
            let kept = self.mask.map_or(255, |mask| mask[pixel]);
            if missing(pixel) { 0 } else { kept }
        }));
        view.mask = Some(mask);
        view
    }

    /// Look at numbers in the memory of a little-endian computer as if they were a stored tile.
    pub fn of(values: &'a [f64], mask: Option<&'a [bool]>, width: usize, height: usize) -> Self {
        // SAFETY: any initialized `f64` and `bool` can be read as bytes, and the slices cover
        // exactly the memory that is borrowed.
        let (samples_le, mask) = unsafe {
            let bytes = std::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values));
            let mask = mask.map(|m| std::slice::from_raw_parts(m.as_ptr().cast(), m.len()));
            (bytes, mask)
        };
        Self {
            samples_le,
            mask,
            width,
            height,
            scalar_type: RawScalarType::Float64,
            pixel_stride_bytes: 8,
            band_offset_bytes: 0,
            nodata: None,
            scale: 1.,
            offset: 0.,
        }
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

/// Pass bands on to a visitor in which pixels with one of some stored values are missing as well.
pub(crate) fn hiding<'a>(
    nodata: &'a [f64],
    visitor: &'a mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
) -> impl FnMut(&[TypedBandView<'_>]) -> Result<()> + 'a {
    move |views| {
        if nodata.is_empty() {
            return visitor(views);
        }
        let mut masks = vec![Vec::new(); views.len()];
        let views = views.iter().zip(&mut masks);
        let views: Vec<_> = views
            .map(|(view, mask)| view.without(nodata, mask))
            .collect();
        visitor(&views)
    }
}

/// Look at decoded bands of a source as if they were a stored tile. Pixels with one of the stored
/// values in `nodata` are missing as well.
pub(crate) fn raster_views<'a>(
    raster: &'a mut Raster,
    metadata: &RasterMetadata,
    bands: &[usize],
    nodata: &[f64],
) -> Result<Vec<TypedBandView<'a>>> {
    let (width, height) = (raster.grid.width, raster.grid.height);
    for (band, &index) in raster.bands.iter_mut().zip(bands) {
        ensure!(
            [band.values.len(), band.valid.len()] == [width * height; 2],
            "source returned a window of the wrong size"
        );
        let meta = &metadata.bands[index];
        let stored = RawScalarType::from_gdal_name(&meta.data_type).ok();
        for &value in nodata {
            let value = stored.map_or(value, |t| nodata_as_stored(value, t));
            let missing = value * meta.scale + meta.offset;
            let pixels = band.valid.iter_mut().zip(&band.values);
            pixels.for_each(|(valid, value)| *valid &= *value != missing);
        }
    }
    let view = |band: &'a Band| {
        let mask = band.valid.contains(&false).then_some(&band.valid[..]);
        TypedBandView::of(&band.values, mask, width, height)
    };
    Ok(raster.bands.iter().map(view).collect())
}

wide_vectors! {
    /// Write the values of some pixels in a row to `out`. A pixel without data becomes NaN.
    pub(crate) fn read_row(view: &TypedBandView<'_>, row: usize, start: usize, out: &mut [f64]) {
        let first = row * view.width + start;
        match view.scalar_type {
            RawScalarType::Byte => read_numbers(view, first, out, |[v]: [u8; 1]| v.into()),
            RawScalarType::Int8 => read_numbers(view, first, out, |v| i8::from_le_bytes(v).into()),
            RawScalarType::UInt16 => {
                read_numbers(view, first, out, |v| u16::from_le_bytes(v).into());
            }
            RawScalarType::Int16 => {
                read_numbers(view, first, out, |v| i16::from_le_bytes(v).into());
            }
            RawScalarType::UInt32 => {
                read_numbers(view, first, out, |v| u32::from_le_bytes(v).into());
            }
            RawScalarType::Int32 => {
                read_numbers(view, first, out, |v| i32::from_le_bytes(v).into());
            }
            RawScalarType::Float32 => {
                read_numbers(view, first, out, |v| f32::from_le_bytes(v).into());
            }
            RawScalarType::Float64 => read_numbers(view, first, out, f64::from_le_bytes),
        }
        if let Some(mask) = view.mask {
            for (value, &mask) in out.iter_mut().zip(&mask[first..]) {
                *value = if mask == 0 { f64::NAN } else { *value };
            }
        }
    }
}

/// Decode pixels that follow each other, as [`normalize_raw_sample`] does.
#[inline(always)]
fn read_numbers<const BYTES: usize>(
    view: &TypedBandView<'_>,
    first: usize,
    out: &mut [f64],
    number: impl Fn([u8; BYTES]) -> f64,
) {
    let (scale, offset) = (view.scale, view.offset);
    // NaN is not equal to any number.
    let nodata = view.nodata.unwrap_or(f64::NAN);
    let decode = |stored: [u8; BYTES]| {
        let stored = number(stored);
        let value = stored * scale + offset;
        // A number that is not finite does not become finite by this.
        if (stored != nodata) & (value.abs() < f64::INFINITY) {
            value
        } else {
            f64::NAN
        }
    };
    if view.is_contiguous() {
        let bytes = &view.samples_le[first * BYTES..][..out.len() * BYTES];
        let stored = bytes.as_chunks::<BYTES>().0;
        for (out, stored) in out.iter_mut().zip(stored) {
            *out = decode(*stored);
        }
    } else {
        let step = view.pixel_stride_bytes;
        for (i, out) in out.iter_mut().enumerate() {
            let place = (first + i) * step + view.band_offset_bytes;
            let stored = view.samples_le[place..].first_chunk::<BYTES>();
            *out = stored.map_or(f64::NAN, |stored| decode(*stored));
        }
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
pub(crate) struct SpanStats {
    pub(crate) sum: Sum,
    pub(crate) count: usize,
    pub(crate) min: f64,
    pub(crate) max: f64,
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
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_f32_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<f32>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let mut sum0_v = _mm256_setzero_pd();
    let mut comp0_v = _mm256_setzero_pd();
    let mut sum1_v = _mm256_setzero_pd();
    let mut comp1_v = _mm256_setzero_pd();
    let mut min_f8 = _mm256_set1_ps(f32::INFINITY);
    let mut max_f8 = _mm256_set1_ps(f32::NEG_INFINITY);
    let mut min_f4 = _mm_set1_ps(f32::INFINITY);
    let mut max_f4 = _mm_set1_ps(f32::NEG_INFINITY);

    let abs_mask_f8 = _mm256_castsi256_ps(_mm256_set1_epi32(0x7fff_ffffu32 as i32));
    let pos_inf_f8 = _mm256_set1_ps(f32::INFINITY);
    let has_nd = nodata.is_some();
    let v_nd_f8 = _mm256_set1_ps(nodata.unwrap_or(0.0));
    let abs_mask_f4 = _mm256_castps256_ps128(abs_mask_f8);
    let pos_inf_f4 = _mm256_castps256_ps128(pos_inf_f8);
    let v_nd_f4 = _mm256_castps256_ps128(v_nd_f8);

    let mut count = 0usize;
    let mut tail_sum = Sum::default();
    let mut tail_min = f64::INFINITY;
    let mut tail_max = f64::NEG_INFINITY;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let idx0 = row * width + start;
        let idx1 = row * width + end;
        let bytes = &samples[idx0 * 4..idx1 * 4];
        let n = end - start;
        let base = bytes.as_ptr() as *const f32;
        let mut i = 0usize;

        while i + 8 <= n {
            let f8 = unsafe { _mm256_loadu_ps(base.add(i)) };
            let abs_f8 = _mm256_and_ps(f8, abs_mask_f8);
            let mut valid8 = _mm256_cmp_ps::<_CMP_LT_OQ>(abs_f8, pos_inf_f8);
            if has_nd {
                let neq_nd = _mm256_cmp_ps::<_CMP_NEQ_OQ>(f8, v_nd_f8);
                valid8 = _mm256_and_ps(valid8, neq_nd);
            }
            let bits = _mm256_movemask_ps(valid8) as u32;
            if bits == 0xFF {
                count += 8;
                if NEED_SUM {
                    let x0 = _mm256_cvtps_pd(_mm256_castps256_ps128(f8));
                    let x1 = _mm256_cvtps_pd(_mm256_extractf128_ps::<1>(f8));
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let s1 = _mm256_add_pd(sum1_v, x1);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let v1 = _mm256_sub_pd(s1, sum1_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    let e1 = _mm256_add_pd(
                        _mm256_sub_pd(sum1_v, _mm256_sub_pd(s1, v1)),
                        _mm256_sub_pd(x1, v1),
                    );
                    sum0_v = s0;
                    sum1_v = s1;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                    comp1_v = _mm256_add_pd(comp1_v, e1);
                }
                if NEED_MIN {
                    min_f8 = _mm256_min_ps(min_f8, f8);
                }
                if NEED_MAX {
                    max_f8 = _mm256_max_ps(max_f8, f8);
                }
            } else if bits != 0 {
                count += bits.count_ones() as usize;
                if NEED_SUM {
                    let vf8 = _mm256_and_ps(f8, valid8);
                    let x0 = _mm256_cvtps_pd(_mm256_castps256_ps128(vf8));
                    let x1 = _mm256_cvtps_pd(_mm256_extractf128_ps::<1>(vf8));
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let s1 = _mm256_add_pd(sum1_v, x1);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let v1 = _mm256_sub_pd(s1, sum1_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    let e1 = _mm256_add_pd(
                        _mm256_sub_pd(sum1_v, _mm256_sub_pd(s1, v1)),
                        _mm256_sub_pd(x1, v1),
                    );
                    sum0_v = s0;
                    sum1_v = s1;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                    comp1_v = _mm256_add_pd(comp1_v, e1);
                }
                if NEED_MIN {
                    let cand = _mm256_blendv_ps(min_f8, f8, valid8);
                    min_f8 = _mm256_min_ps(min_f8, cand);
                }
                if NEED_MAX {
                    let cand = _mm256_blendv_ps(max_f8, f8, valid8);
                    max_f8 = _mm256_max_ps(max_f8, cand);
                }
            }
            i += 8;
        }

        if i + 4 <= n {
            let f4 = unsafe { _mm_loadu_ps(base.add(i)) };
            let abs_f4 = _mm_and_ps(f4, abs_mask_f4);
            let mut valid4 = _mm_cmp_ps::<_CMP_LT_OQ>(abs_f4, pos_inf_f4);
            if has_nd {
                let neq_nd = _mm_cmp_ps::<_CMP_NEQ_OQ>(f4, v_nd_f4);
                valid4 = _mm_and_ps(valid4, neq_nd);
            }
            let bits = _mm_movemask_ps(valid4) as u32;
            if bits == 0xF {
                count += 4;
                if NEED_SUM {
                    let x0 = _mm256_cvtps_pd(f4);
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    sum0_v = s0;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                }
                if NEED_MIN {
                    min_f4 = _mm_min_ps(min_f4, f4);
                }
                if NEED_MAX {
                    max_f4 = _mm_max_ps(max_f4, f4);
                }
            } else if bits != 0 {
                count += bits.count_ones() as usize;
                if NEED_SUM {
                    let vf4 = _mm_and_ps(f4, valid4);
                    let x0 = _mm256_cvtps_pd(vf4);
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    sum0_v = s0;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                }
                if NEED_MIN {
                    let cand = _mm_blendv_ps(min_f4, f4, valid4);
                    min_f4 = _mm_min_ps(min_f4, cand);
                }
                if NEED_MAX {
                    let cand = _mm_blendv_ps(max_f4, f4, valid4);
                    max_f4 = _mm_max_ps(max_f4, cand);
                }
            }
            i += 4;
        }

        while i < n {
            let v = unsafe { base.add(i).read_unaligned() };
            if v.is_finite() && nodata != Some(v) {
                let vf = v as f64;
                if NEED_SUM {
                    tail_sum.add(vf);
                }
                count += 1;
                if NEED_MIN {
                    tail_min = tail_min.min(vf);
                }
                if NEED_MAX {
                    tail_max = tail_max.max(vf);
                }
            }
            i += 1;
        }
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
        let mut s0 = [0.0f64; 4];
        let mut c0 = [0.0f64; 4];
        let mut s1 = [0.0f64; 4];
        let mut c1 = [0.0f64; 4];
        unsafe {
            _mm256_storeu_pd(s0.as_mut_ptr(), sum0_v);
            _mm256_storeu_pd(c0.as_mut_ptr(), comp0_v);
            _mm256_storeu_pd(s1.as_mut_ptr(), sum1_v);
            _mm256_storeu_pd(c1.as_mut_ptr(), comp1_v);
        }
        for k in 0..4 {
            out.sum.add(s0[k]);
            out.sum.add(c0[k]);
            out.sum.add(s1[k]);
            out.sum.add(c1[k]);
        }
        out.sum.merge(tail_sum);
    }
    if NEED_MIN && count > 0 {
        let mut m8 = [f32::INFINITY; 8];
        let mut m4 = [f32::INFINITY; 4];
        unsafe {
            _mm256_storeu_ps(m8.as_mut_ptr(), min_f8);
            _mm_storeu_ps(m4.as_mut_ptr(), min_f4);
        }
        let mut mn = tail_min;
        for v in m8 {
            mn = mn.min(v as f64);
        }
        for v in m4 {
            mn = mn.min(v as f64);
        }
        out.min = mn;
    }
    if NEED_MAX && count > 0 {
        let mut m8 = [f32::NEG_INFINITY; 8];
        let mut m4 = [f32::NEG_INFINITY; 4];
        unsafe {
            _mm256_storeu_ps(m8.as_mut_ptr(), max_f8);
            _mm_storeu_ps(m4.as_mut_ptr(), max_f4);
        }
        let mut mx = tail_max;
        for v in m8 {
            mx = mx.max(v as f64);
        }
        for v in m4 {
            mx = mx.max(v as f64);
        }
        out.max = mx;
    }
    Ok(out)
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
    static NEVER_CANCEL: AtomicBool = AtomicBool::new(false);
    let n = bytes.len() / 4;
    let one = [Span {
        row: 0,
        start: 0,
        end: n,
    }];
    unsafe {
        reduce_f32_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
            bytes,
            n,
            &one,
            0,
            0,
            nodata,
            &NEVER_CANCEL,
        )
    }
    .unwrap_or_default()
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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_f64_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<f64>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let finite_nd = nodata.filter(|v| v.is_finite());
    let has_nd = finite_nd.is_some();
    let v_nd = _mm256_set1_pd(finite_nd.unwrap_or(0.0));
    let abs_mask = _mm256_castsi256_pd(_mm256_set1_epi64x(0x7fff_ffff_ffff_ffffu64 as i64));
    let v_pos_inf = _mm256_set1_pd(f64::INFINITY);
    let v_neg_inf = _mm256_set1_pd(f64::NEG_INFINITY);

    let mut sum0 = _mm256_setzero_pd();
    let mut comp0 = _mm256_setzero_pd();
    let mut sum1 = _mm256_setzero_pd();
    let mut comp1 = _mm256_setzero_pd();
    let mut min0 = v_pos_inf;
    let mut max0 = v_neg_inf;
    let mut min1 = v_pos_inf;
    let mut max1 = v_neg_inf;
    let mut count = 0usize;
    let mut tail_sum = Sum::default();
    let mut tail_min = f64::INFINITY;
    let mut tail_max = f64::NEG_INFINITY;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let idx0 = row * width + start;
        let idx1 = row * width + end;
        let bytes = &samples[idx0 * 8..idx1 * 8];
        let n = end - start;
        let ptr = bytes.as_ptr() as *const f64;
        let mut i = 0usize;

        while i + 8 <= n {
            let x0 = unsafe { _mm256_loadu_pd(ptr.add(i)) };
            let x1 = unsafe { _mm256_loadu_pd(ptr.add(i + 4)) };
            let mut m0 = _mm256_cmp_pd::<_CMP_LT_OQ>(_mm256_and_pd(x0, abs_mask), v_pos_inf);
            let mut m1 = _mm256_cmp_pd::<_CMP_LT_OQ>(_mm256_and_pd(x1, abs_mask), v_pos_inf);
            if has_nd {
                m0 = _mm256_and_pd(m0, _mm256_cmp_pd::<_CMP_NEQ_OQ>(x0, v_nd));
                m1 = _mm256_and_pd(m1, _mm256_cmp_pd::<_CMP_NEQ_OQ>(x1, v_nd));
            }
            let b0 = _mm256_movemask_pd(m0) as u32;
            let b1 = _mm256_movemask_pd(m1) as u32;
            if (b0 & b1) == 0xF {
                count += 8;
                if NEED_SUM {
                    let s0 = _mm256_add_pd(sum0, x0);
                    let s1 = _mm256_add_pd(sum1, x1);
                    let v0 = _mm256_sub_pd(s0, sum0);
                    let v1 = _mm256_sub_pd(s1, sum1);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    let e1 = _mm256_add_pd(
                        _mm256_sub_pd(sum1, _mm256_sub_pd(s1, v1)),
                        _mm256_sub_pd(x1, v1),
                    );
                    sum0 = s0;
                    sum1 = s1;
                    comp0 = _mm256_add_pd(comp0, e0);
                    comp1 = _mm256_add_pd(comp1, e1);
                }
                if NEED_MIN {
                    min0 = _mm256_min_pd(min0, x0);
                    min1 = _mm256_min_pd(min1, x1);
                }
                if NEED_MAX {
                    max0 = _mm256_max_pd(max0, x0);
                    max1 = _mm256_max_pd(max1, x1);
                }
            } else {
                if b0 != 0 {
                    count += b0.count_ones() as usize;
                    if NEED_SUM {
                        let vx = _mm256_and_pd(x0, m0);
                        let s0 = _mm256_add_pd(sum0, vx);
                        let v0 = _mm256_sub_pd(s0, sum0);
                        let e0 = _mm256_add_pd(
                            _mm256_sub_pd(sum0, _mm256_sub_pd(s0, v0)),
                            _mm256_sub_pd(vx, v0),
                        );
                        sum0 = s0;
                        comp0 = _mm256_add_pd(comp0, e0);
                    }
                    if NEED_MIN {
                        min0 = _mm256_min_pd(min0, _mm256_blendv_pd(v_pos_inf, x0, m0));
                    }
                    if NEED_MAX {
                        max0 = _mm256_max_pd(max0, _mm256_blendv_pd(v_neg_inf, x0, m0));
                    }
                }
                if b1 != 0 {
                    count += b1.count_ones() as usize;
                    if NEED_SUM {
                        let vx = _mm256_and_pd(x1, m1);
                        let s1 = _mm256_add_pd(sum1, vx);
                        let v1 = _mm256_sub_pd(s1, sum1);
                        let e1 = _mm256_add_pd(
                            _mm256_sub_pd(sum1, _mm256_sub_pd(s1, v1)),
                            _mm256_sub_pd(vx, v1),
                        );
                        sum1 = s1;
                        comp1 = _mm256_add_pd(comp1, e1);
                    }
                    if NEED_MIN {
                        min1 = _mm256_min_pd(min1, _mm256_blendv_pd(v_pos_inf, x1, m1));
                    }
                    if NEED_MAX {
                        max1 = _mm256_max_pd(max1, _mm256_blendv_pd(v_neg_inf, x1, m1));
                    }
                }
            }
            i += 8;
        }

        if i + 4 <= n {
            let x0 = unsafe { _mm256_loadu_pd(ptr.add(i)) };
            let mut m0 = _mm256_cmp_pd::<_CMP_LT_OQ>(_mm256_and_pd(x0, abs_mask), v_pos_inf);
            if has_nd {
                m0 = _mm256_and_pd(m0, _mm256_cmp_pd::<_CMP_NEQ_OQ>(x0, v_nd));
            }
            let b0 = _mm256_movemask_pd(m0) as u32;
            if b0 == 0xF {
                count += 4;
                if NEED_SUM {
                    let s0 = _mm256_add_pd(sum0, x0);
                    let v0 = _mm256_sub_pd(s0, sum0);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    sum0 = s0;
                    comp0 = _mm256_add_pd(comp0, e0);
                }
                if NEED_MIN {
                    min0 = _mm256_min_pd(min0, x0);
                }
                if NEED_MAX {
                    max0 = _mm256_max_pd(max0, x0);
                }
            } else if b0 != 0 {
                count += b0.count_ones() as usize;
                if NEED_SUM {
                    let vx = _mm256_and_pd(x0, m0);
                    let s0 = _mm256_add_pd(sum0, vx);
                    let v0 = _mm256_sub_pd(s0, sum0);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(vx, v0),
                    );
                    sum0 = s0;
                    comp0 = _mm256_add_pd(comp0, e0);
                }
                if NEED_MIN {
                    min0 = _mm256_min_pd(min0, _mm256_blendv_pd(v_pos_inf, x0, m0));
                }
                if NEED_MAX {
                    max0 = _mm256_max_pd(max0, _mm256_blendv_pd(v_neg_inf, x0, m0));
                }
            }
            i += 4;
        }

        while i < n {
            let v = unsafe { ptr.add(i).read_unaligned() };
            if v.is_finite() && finite_nd != Some(v) {
                if NEED_SUM {
                    tail_sum.add(v);
                }
                count += 1;
                if NEED_MIN {
                    tail_min = tail_min.min(v);
                }
                if NEED_MAX {
                    tail_max = tail_max.max(v);
                }
            }
            i += 1;
        }
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
        let mut s0 = [0.0f64; 4];
        let mut c0 = [0.0f64; 4];
        let mut s1 = [0.0f64; 4];
        let mut c1 = [0.0f64; 4];
        unsafe {
            _mm256_storeu_pd(s0.as_mut_ptr(), sum0);
            _mm256_storeu_pd(c0.as_mut_ptr(), comp0);
            _mm256_storeu_pd(s1.as_mut_ptr(), sum1);
            _mm256_storeu_pd(c1.as_mut_ptr(), comp1);
        }
        for k in 0..4 {
            out.sum.add(s0[k]);
            out.sum.add(c0[k]);
            out.sum.add(s1[k]);
            out.sum.add(c1[k]);
        }
        out.sum.merge(tail_sum);
    }
    if NEED_MIN && count > 0 {
        let mut mn_arr = [f64::INFINITY; 4];
        unsafe { _mm256_storeu_pd(mn_arr.as_mut_ptr(), _mm256_min_pd(min0, min1)) };
        out.min = tail_min
            .min(mn_arr[0])
            .min(mn_arr[1])
            .min(mn_arr[2])
            .min(mn_arr[3]);
    }
    if NEED_MAX && count > 0 {
        let mut mx_arr = [f64::NEG_INFINITY; 4];
        unsafe { _mm256_storeu_pd(mx_arr.as_mut_ptr(), _mm256_max_pd(max0, max1)) };
        out.max = tail_max
            .max(mx_arr[0])
            .max(mx_arr[1])
            .max(mx_arr[2])
            .max(mx_arr[3]);
    }
    Ok(out)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_f64_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    bytes: &[u8],
    nodata: Option<f64>,
) -> SpanStats {
    static NEVER_CANCEL: AtomicBool = AtomicBool::new(false);
    let n = bytes.len() / 8;
    let one = [Span {
        row: 0,
        start: 0,
        end: n,
    }];
    unsafe {
        reduce_f64_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
            bytes,
            n,
            &one,
            0,
            0,
            nodata,
            &NEVER_CANCEL,
        )
    }
    .unwrap_or_default()
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_u16_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    bytes: &[u8],
    nodata: Option<u16>,
) -> SpanStats {
    use std::arch::x86_64::*;
    let n = bytes.len() / 2;
    let ptr = bytes.as_ptr() as *const u16;
    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_epi32(nodata.unwrap_or(0) as i32);
    let v_one = _mm256_set1_epi32(1);
    let v_max_init = _mm256_setzero_si256();
    let v_min_init = _mm256_set1_epi32(u16::MAX as i32);

    let mut sum_lo = _mm256_setzero_si256();
    let mut sum_hi = _mm256_setzero_si256();
    let mut cnt_vec = _mm256_setzero_si256();
    let mut min_vec = v_min_init;
    let mut max_vec = v_max_init;
    let mut blocks_in_cnt = 0usize;
    let mut total_count = 0usize;

    let mut i = 0usize;
    while i + 8 <= n {
        let raw128 = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        let v32 = _mm256_cvtepu16_epi32(raw128);
        if has_nd {
            let eq = _mm256_cmpeq_epi32(v32, v_nd);
            let valid = _mm256_andnot_si256(eq, _mm256_set1_epi32(-1));
            cnt_vec = _mm256_add_epi32(cnt_vec, _mm256_and_si256(valid, v_one));
            if NEED_SUM {
                let masked = _mm256_and_si256(v32, valid);
                let lo = _mm256_cvtepu32_epi64(_mm256_castsi256_si128(masked));
                let hi = _mm256_cvtepu32_epi64(_mm256_extracti128_si256::<1>(masked));
                sum_lo = _mm256_add_epi64(sum_lo, lo);
                sum_hi = _mm256_add_epi64(sum_hi, hi);
            }
            if NEED_MIN {
                let cand = _mm256_blendv_epi8(v_min_init, v32, valid);
                min_vec = _mm256_min_epu32(min_vec, cand);
            }
            if NEED_MAX {
                let cand = _mm256_blendv_epi8(v_max_init, v32, valid);
                max_vec = _mm256_max_epu32(max_vec, cand);
            }
            blocks_in_cnt += 1;
            if blocks_in_cnt == (1 << 28) {
                let mut cbuf = [0i32; 8];
                unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
                total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
                cnt_vec = _mm256_setzero_si256();
                blocks_in_cnt = 0;
            }
        } else {
            total_count += 8;
            if NEED_SUM {
                let lo = _mm256_cvtepu32_epi64(_mm256_castsi256_si128(v32));
                let hi = _mm256_cvtepu32_epi64(_mm256_extracti128_si256::<1>(v32));
                sum_lo = _mm256_add_epi64(sum_lo, lo);
                sum_hi = _mm256_add_epi64(sum_hi, hi);
            }
            if NEED_MIN {
                min_vec = _mm256_min_epu32(min_vec, v32);
            }
            if NEED_MAX {
                max_vec = _mm256_max_epu32(max_vec, v32);
            }
        }
        i += 8;
    }

    if has_nd && blocks_in_cnt > 0 {
        let mut cbuf = [0i32; 8];
        unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
        total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
    }
    let mut s_lo = [0i64; 4];
    let mut s_hi = [0i64; 4];
    let mut mn_buf = [u16::MAX as u32; 8];
    let mut mx_buf = [0u32; 8];
    unsafe {
        if NEED_SUM {
            _mm256_storeu_si256(s_lo.as_mut_ptr() as *mut __m256i, sum_lo);
            _mm256_storeu_si256(s_hi.as_mut_ptr() as *mut __m256i, sum_hi);
        }
        if NEED_MIN {
            _mm256_storeu_si256(mn_buf.as_mut_ptr() as *mut __m256i, min_vec);
        }
        if NEED_MAX {
            _mm256_storeu_si256(mx_buf.as_mut_ptr() as *mut __m256i, max_vec);
        }
    }
    let mut sum_i128: i128 = s_lo.iter().map(|&x| x as i128).sum::<i128>()
        + s_hi.iter().map(|&x| x as i128).sum::<i128>();
    let mut min_v: u16 = if NEED_MIN {
        mn_buf.iter().copied().min().unwrap_or(u16::MAX as u32) as u16
    } else {
        u16::MAX
    };
    let mut max_v: u16 = if NEED_MAX {
        mx_buf.iter().copied().max().unwrap_or(0) as u16
    } else {
        0
    };

    while i < n {
        let v = u16::from_le(unsafe { ptr.add(i).read_unaligned() });
        if nodata != Some(v) {
            total_count += 1;
            if NEED_SUM {
                sum_i128 += v as i128;
            }
            if NEED_MIN && v < min_v {
                min_v = v;
            }
            if NEED_MAX && v > max_v {
                max_v = v;
            }
        }
        i += 1;
    }

    SpanStats {
        sum: if NEED_SUM && total_count > 0 {
            i128_to_sum(sum_i128)
        } else {
            Sum::default()
        },
        count: total_count,
        min: if NEED_MIN && total_count > 0 {
            min_v as f64
        } else {
            f64::INFINITY
        },
        max: if NEED_MAX && total_count > 0 {
            max_v as f64
        } else {
            f64::NEG_INFINITY
        },
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn reduce_i16_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    bytes: &[u8],
    nodata: Option<i16>,
) -> SpanStats {
    use std::arch::x86_64::*;
    let n = bytes.len() / 2;
    let ptr = bytes.as_ptr() as *const i16;
    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_epi32(nodata.unwrap_or(0) as i32);
    let v_one = _mm256_set1_epi32(1);
    let v_min_init = _mm256_set1_epi32(i16::MAX as i32);
    let v_max_init = _mm256_set1_epi32(i16::MIN as i32);

    let mut sum_lo = _mm256_setzero_si256();
    let mut sum_hi = _mm256_setzero_si256();
    let mut cnt_vec = _mm256_setzero_si256();
    let mut min_vec = v_min_init;
    let mut max_vec = v_max_init;
    let mut blocks_in_cnt = 0usize;
    let mut total_count = 0usize;

    let mut i = 0usize;
    while i + 8 <= n {
        let raw128 = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
        let v32 = _mm256_cvtepi16_epi32(raw128);
        if has_nd {
            let eq = _mm256_cmpeq_epi32(v32, v_nd);
            let valid = _mm256_andnot_si256(eq, _mm256_set1_epi32(-1));
            cnt_vec = _mm256_add_epi32(cnt_vec, _mm256_and_si256(valid, v_one));
            if NEED_SUM {
                let masked = _mm256_and_si256(v32, valid);
                let lo = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(masked));
                let hi = _mm256_cvtepi32_epi64(_mm256_extracti128_si256::<1>(masked));
                sum_lo = _mm256_add_epi64(sum_lo, lo);
                sum_hi = _mm256_add_epi64(sum_hi, hi);
            }
            if NEED_MIN {
                let cand = _mm256_blendv_epi8(v_min_init, v32, valid);
                min_vec = _mm256_min_epi32(min_vec, cand);
            }
            if NEED_MAX {
                let cand = _mm256_blendv_epi8(v_max_init, v32, valid);
                max_vec = _mm256_max_epi32(max_vec, cand);
            }
            blocks_in_cnt += 1;
            if blocks_in_cnt == (1 << 28) {
                let mut cbuf = [0i32; 8];
                unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
                total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
                cnt_vec = _mm256_setzero_si256();
                blocks_in_cnt = 0;
            }
        } else {
            total_count += 8;
            if NEED_SUM {
                let lo = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(v32));
                let hi = _mm256_cvtepi32_epi64(_mm256_extracti128_si256::<1>(v32));
                sum_lo = _mm256_add_epi64(sum_lo, lo);
                sum_hi = _mm256_add_epi64(sum_hi, hi);
            }
            if NEED_MIN {
                min_vec = _mm256_min_epi32(min_vec, v32);
            }
            if NEED_MAX {
                max_vec = _mm256_max_epi32(max_vec, v32);
            }
        }
        i += 8;
    }

    if has_nd && blocks_in_cnt > 0 {
        let mut cbuf = [0i32; 8];
        unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
        total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
    }
    let mut s_lo = [0i64; 4];
    let mut s_hi = [0i64; 4];
    let mut mn_buf = [i16::MAX as i32; 8];
    let mut mx_buf = [i16::MIN as i32; 8];
    unsafe {
        if NEED_SUM {
            _mm256_storeu_si256(s_lo.as_mut_ptr() as *mut __m256i, sum_lo);
            _mm256_storeu_si256(s_hi.as_mut_ptr() as *mut __m256i, sum_hi);
        }
        if NEED_MIN {
            _mm256_storeu_si256(mn_buf.as_mut_ptr() as *mut __m256i, min_vec);
        }
        if NEED_MAX {
            _mm256_storeu_si256(mx_buf.as_mut_ptr() as *mut __m256i, max_vec);
        }
    }
    let mut sum_i128: i128 = s_lo.iter().map(|&x| x as i128).sum::<i128>()
        + s_hi.iter().map(|&x| x as i128).sum::<i128>();
    let mut min_v: i16 = if NEED_MIN {
        mn_buf.iter().copied().min().unwrap_or(i16::MAX as i32) as i16
    } else {
        i16::MAX
    };
    let mut max_v: i16 = if NEED_MAX {
        mx_buf.iter().copied().max().unwrap_or(i16::MIN as i32) as i16
    } else {
        i16::MIN
    };

    while i < n {
        let v = i16::from_le(unsafe { ptr.add(i).read_unaligned() });
        if nodata != Some(v) {
            total_count += 1;
            if NEED_SUM {
                sum_i128 += v as i128;
            }
            if NEED_MIN && v < min_v {
                min_v = v;
            }
            if NEED_MAX && v > max_v {
                max_v = v;
            }
        }
        i += 1;
    }

    SpanStats {
        sum: if NEED_SUM && total_count > 0 {
            i128_to_sum(sum_i128)
        } else {
            Sum::default()
        },
        count: total_count,
        min: if NEED_MIN && total_count > 0 {
            min_v as f64
        } else {
            f64::INFINITY
        },
        max: if NEED_MAX && total_count > 0 {
            max_v as f64
        } else {
            f64::NEG_INFINITY
        },
    }
}

fn reduce_f64_contiguous<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    bytes: &[u8],
    mask: Option<&[u8]>,
    nodata: Option<f64>,
) -> SpanStats {
    #[cfg(target_arch = "x86_64")]
    {
        if mask.is_none() && is_x86_feature_detected!("avx2") {
            return unsafe {
                reduce_f64_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(bytes, nodata)
            };
        }
    }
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
                let nd = exact_u16_nodata(view.nodata);
                #[cfg(target_arch = "x86_64")]
                {
                    if mask.is_none() && is_x86_feature_detected!("avx2") {
                        return unsafe {
                            reduce_u16_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, nd)
                        };
                    }
                }
                return reduce_u16_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, mask, nd);
            }
            RawScalarType::Int16 => {
                let nd = exact_i16_nodata(view.nodata);
                #[cfg(target_arch = "x86_64")]
                {
                    if mask.is_none() && is_x86_feature_detected!("avx2") {
                        return unsafe {
                            reduce_i16_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, nd)
                        };
                    }
                }
                return reduce_i16_contiguous::<NEED_SUM, NEED_MIN, NEED_MAX>(slice, mask, nd);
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

    // 4-lane ILP general strided (PIXEL-interleaved) or non-identity affine scale/offset path.
    let mut s = [0.0f64; 4];
    let mut c = [0.0f64; 4];
    let mut mn = [f64::INFINITY; 4];
    let mut mx = [f64::NEG_INFINITY; 4];
    let mut count = 0usize;
    for (k, col) in (start..end).enumerate() {
        let lane = k & 3;
        let (v, valid) = view.sample_normalized(row, col);
        if valid {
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
    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
        for k in 0..4 {
            out.sum.add(s[k]);
            out.sum.add(c[k]);
        }
    }
    if NEED_MIN && count > 0 {
        out.min = mn[0].min(mn[1]).min(mn[2]).min(mn[3]);
    }
    if NEED_MAX && count > 0 {
        out.max = mx[0].max(mx[1]).max(mx[2]).max(mx[3]);
    }
    out
}

/// Zero-allocation AVX2 summary reduction over a flat contiguous raw band buffer
/// (`width * height` samples + optional mask), used by SKV compilation and verification.
pub(crate) fn summarize_raw_contiguous(
    samples_le: &[u8],
    mask: Option<&[u8]>,
    count_cells: usize,
    scalar_type: RawScalarType,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
) -> SpanStats {
    if count_cells == 0 {
        return SpanStats::default();
    }
    let view = TypedBandView {
        samples_le,
        mask,
        width: count_cells,
        height: 1,
        scalar_type,
        pixel_stride_bytes: scalar_type.byte_width(),
        band_offset_bytes: 0,
        nodata,
        scale,
        offset,
    };
    reduce_span_fast_dispatch::<true, true, true>(&view, 0, 0, count_cells)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_f32_spans_avx2_masked<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    mask: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<f32>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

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
    let mut tail_sum = Sum::default();
    let mut tail_min = f64::INFINITY;
    let mut tail_max = f64::NEG_INFINITY;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let idx0 = row * width + start;
        let idx1 = row * width + end;
        let bytes = &samples[idx0 * 4..idx1 * 4];
        let m_slice = &mask[idx0..idx1];
        let n = end - start;
        let base = bytes.as_ptr();
        let mut i = 0usize;

        while i + 4 <= n {
            let m4 =
                u32::from_le_bytes([m_slice[i], m_slice[i + 1], m_slice[i + 2], m_slice[i + 3]]);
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

        while i < n {
            if m_slice[i] != 0 {
                let off = i * 4;
                let v = f32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
                if v.is_finite() && nodata != Some(v) {
                    let vf = v as f64;
                    if NEED_SUM {
                        tail_sum.add(vf);
                    }
                    count += 1;
                    if NEED_MIN {
                        tail_min = tail_min.min(vf);
                    }
                    if NEED_MAX {
                        tail_max = tail_max.max(vf);
                    }
                }
            }
            i += 1;
        }
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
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
        out.sum.merge(tail_sum);
    }
    if NEED_MIN && count > 0 {
        let mut arr = [f64::INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), min_v) };
        let mut mn = tail_min;
        for v in arr {
            mn = mn.min(v);
        }
        out.min = mn;
    }
    if NEED_MAX && count > 0 {
        let mut arr = [f64::NEG_INFINITY; 4];
        unsafe { _mm256_storeu_pd(arr.as_mut_ptr(), max_v) };
        let mut mx = tail_max;
        for v in arr {
            mx = mx.max(v);
        }
        out.max = mx;
    }
    Ok(out)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_u8_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<u8>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let zero = _mm256_setzero_si256();
    let mut v_sum = _mm256_setzero_si256();
    let mut v_min = _mm256_set1_epi8(-1i8);
    let mut v_max = _mm256_setzero_si256();
    let mut tail_sum: u64 = 0;
    let mut count: usize = 0;
    let mut min_v: u8 = u8::MAX;
    let mut max_v: u8 = u8::MIN;

    if let Some(nd) = nodata {
        let v_nd = _mm256_set1_epi8(nd as i8);
        for (si, s) in spans.iter().enumerate() {
            if si & 63 == 0 {
                check_cancel(cancel)?;
            }
            let start = s.start + col_offset;
            let end = s.end + col_offset;
            if start >= end {
                continue;
            }
            let row = s.row + row_offset;
            let slice = &samples[row * width + start..row * width + end];
            let chunks = slice.chunks_exact(32);
            let rem = chunks.remainder();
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
            for &b in rem {
                if b != nd {
                    if NEED_SUM {
                        tail_sum += b as u64;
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
    } else {
        for (si, s) in spans.iter().enumerate() {
            if si & 63 == 0 {
                check_cancel(cancel)?;
            }
            let start = s.start + col_offset;
            let end = s.end + col_offset;
            if start >= end {
                continue;
            }
            let row = s.row + row_offset;
            let slice = &samples[row * width + start..row * width + end];
            count += slice.len();
            let chunks = slice.chunks_exact(32);
            let rem = chunks.remainder();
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
            for &b in rem {
                if NEED_SUM {
                    tail_sum += b as u64;
                }
                if NEED_MIN && b < min_v {
                    min_v = b;
                }
                if NEED_MAX && b > max_v {
                    max_v = b;
                }
            }
        }
    }

    let mut sum = tail_sum as i128;
    if NEED_SUM && count > 0 {
        let mut lanes = [0u64; 4];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_sum) };
        sum += (lanes[0] + lanes[1] + lanes[2] + lanes[3]) as i128;
    }
    if NEED_MIN && count > 0 {
        let mut lanes = [0u8; 32];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_min) };
        for &b in &lanes {
            if b < min_v {
                min_v = b;
            }
        }
    }
    if NEED_MAX && count > 0 {
        let mut lanes = [0u8; 32];
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v_max) };
        for &b in &lanes {
            if b > max_v {
                max_v = b;
            }
        }
    }
    Ok(SpanStats {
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
    })
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_u16_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<u16>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_epi32(nodata.unwrap_or(0) as i32);
    let v_one = _mm256_set1_epi32(1);
    let v_max_init = _mm256_setzero_si256();
    let v_min_init = _mm256_set1_epi32(u16::MAX as i32);

    let mut sum_lo = _mm256_setzero_si256();
    let mut sum_hi = _mm256_setzero_si256();
    let mut cnt_vec = _mm256_setzero_si256();
    let mut min_vec = v_min_init;
    let mut max_vec = v_max_init;
    let mut blocks_in_cnt = 0usize;
    let mut total_count = 0usize;
    let mut tail_sum: i128 = 0;
    let mut tail_min: u16 = u16::MAX;
    let mut tail_max: u16 = 0;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let idx0 = row * width + start;
        let idx1 = row * width + end;
        let bytes = &samples[idx0 * 2..idx1 * 2];
        let n = end - start;
        let ptr = bytes.as_ptr() as *const u16;
        let mut i = 0usize;

        while i + 8 <= n {
            let raw128 = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
            let v32 = _mm256_cvtepu16_epi32(raw128);
            if has_nd {
                let eq = _mm256_cmpeq_epi32(v32, v_nd);
                let valid = _mm256_andnot_si256(eq, _mm256_set1_epi32(-1));
                cnt_vec = _mm256_add_epi32(cnt_vec, _mm256_and_si256(valid, v_one));
                if NEED_SUM {
                    let masked = _mm256_and_si256(v32, valid);
                    let lo = _mm256_cvtepu32_epi64(_mm256_castsi256_si128(masked));
                    let hi = _mm256_cvtepu32_epi64(_mm256_extracti128_si256::<1>(masked));
                    sum_lo = _mm256_add_epi64(sum_lo, lo);
                    sum_hi = _mm256_add_epi64(sum_hi, hi);
                }
                if NEED_MIN {
                    let cand = _mm256_blendv_epi8(v_min_init, v32, valid);
                    min_vec = _mm256_min_epu32(min_vec, cand);
                }
                if NEED_MAX {
                    let cand = _mm256_blendv_epi8(v_max_init, v32, valid);
                    max_vec = _mm256_max_epu32(max_vec, cand);
                }
                blocks_in_cnt += 1;
                if blocks_in_cnt == (1 << 28) {
                    let mut cbuf = [0i32; 8];
                    unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
                    total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
                    cnt_vec = _mm256_setzero_si256();
                    blocks_in_cnt = 0;
                }
            } else {
                total_count += 8;
                if NEED_SUM {
                    let lo = _mm256_cvtepu32_epi64(_mm256_castsi256_si128(v32));
                    let hi = _mm256_cvtepu32_epi64(_mm256_extracti128_si256::<1>(v32));
                    sum_lo = _mm256_add_epi64(sum_lo, lo);
                    sum_hi = _mm256_add_epi64(sum_hi, hi);
                }
                if NEED_MIN {
                    min_vec = _mm256_min_epu32(min_vec, v32);
                }
                if NEED_MAX {
                    max_vec = _mm256_max_epu32(max_vec, v32);
                }
            }
            i += 8;
        }

        while i < n {
            let v = u16::from_le(unsafe { ptr.add(i).read_unaligned() });
            if nodata != Some(v) {
                total_count += 1;
                if NEED_SUM {
                    tail_sum += v as i128;
                }
                if NEED_MIN && v < tail_min {
                    tail_min = v;
                }
                if NEED_MAX && v > tail_max {
                    tail_max = v;
                }
            }
            i += 1;
        }
    }

    if has_nd && blocks_in_cnt > 0 {
        let mut cbuf = [0i32; 8];
        unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
        total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
    }
    let mut sum_i128 = tail_sum;
    if NEED_SUM && total_count > 0 {
        let mut s_lo = [0i64; 4];
        let mut s_hi = [0i64; 4];
        unsafe {
            _mm256_storeu_si256(s_lo.as_mut_ptr() as *mut __m256i, sum_lo);
            _mm256_storeu_si256(s_hi.as_mut_ptr() as *mut __m256i, sum_hi);
        }
        sum_i128 += s_lo.iter().map(|&x| x as i128).sum::<i128>()
            + s_hi.iter().map(|&x| x as i128).sum::<i128>();
    }
    let mut min_v = tail_min;
    if NEED_MIN && total_count > 0 {
        let mut mn_buf = [u16::MAX as u32; 8];
        unsafe { _mm256_storeu_si256(mn_buf.as_mut_ptr() as *mut __m256i, min_vec) };
        min_v = min_v.min(mn_buf.iter().copied().min().unwrap_or(u16::MAX as u32) as u16);
    }
    let mut max_v = tail_max;
    if NEED_MAX && total_count > 0 {
        let mut mx_buf = [0u32; 8];
        unsafe { _mm256_storeu_si256(mx_buf.as_mut_ptr() as *mut __m256i, max_vec) };
        max_v = max_v.max(mx_buf.iter().copied().max().unwrap_or(0) as u16);
    }
    Ok(SpanStats {
        sum: if NEED_SUM && total_count > 0 {
            i128_to_sum(sum_i128)
        } else {
            Sum::default()
        },
        count: total_count,
        min: if NEED_MIN && total_count > 0 {
            min_v as f64
        } else {
            f64::INFINITY
        },
        max: if NEED_MAX && total_count > 0 {
            max_v as f64
        } else {
            f64::NEG_INFINITY
        },
    })
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_i16_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<i16>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let has_nd = nodata.is_some();
    let v_nd = _mm256_set1_epi32(nodata.unwrap_or(0) as i32);
    let v_one = _mm256_set1_epi32(1);
    let v_min_init = _mm256_set1_epi32(i16::MAX as i32);
    let v_max_init = _mm256_set1_epi32(i16::MIN as i32);

    let mut sum_lo = _mm256_setzero_si256();
    let mut sum_hi = _mm256_setzero_si256();
    let mut cnt_vec = _mm256_setzero_si256();
    let mut min_vec = v_min_init;
    let mut max_vec = v_max_init;
    let mut blocks_in_cnt = 0usize;
    let mut total_count = 0usize;
    let mut tail_sum: i128 = 0;
    let mut tail_min: i16 = i16::MAX;
    let mut tail_max: i16 = i16::MIN;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let idx0 = row * width + start;
        let idx1 = row * width + end;
        let bytes = &samples[idx0 * 2..idx1 * 2];
        let n = end - start;
        let ptr = bytes.as_ptr() as *const i16;
        let mut i = 0usize;

        while i + 8 <= n {
            let raw128 = unsafe { _mm_loadu_si128(ptr.add(i) as *const __m128i) };
            let v32 = _mm256_cvtepi16_epi32(raw128);
            if has_nd {
                let eq = _mm256_cmpeq_epi32(v32, v_nd);
                let valid = _mm256_andnot_si256(eq, _mm256_set1_epi32(-1));
                cnt_vec = _mm256_add_epi32(cnt_vec, _mm256_and_si256(valid, v_one));
                if NEED_SUM {
                    let masked = _mm256_and_si256(v32, valid);
                    let lo = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(masked));
                    let hi = _mm256_cvtepi32_epi64(_mm256_extracti128_si256::<1>(masked));
                    sum_lo = _mm256_add_epi64(sum_lo, lo);
                    sum_hi = _mm256_add_epi64(sum_hi, hi);
                }
                if NEED_MIN {
                    let cand = _mm256_blendv_epi8(v_min_init, v32, valid);
                    min_vec = _mm256_min_epi32(min_vec, cand);
                }
                if NEED_MAX {
                    let cand = _mm256_blendv_epi8(v_max_init, v32, valid);
                    max_vec = _mm256_max_epi32(max_vec, cand);
                }
                blocks_in_cnt += 1;
                if blocks_in_cnt == (1 << 28) {
                    let mut cbuf = [0i32; 8];
                    unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
                    total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
                    cnt_vec = _mm256_setzero_si256();
                    blocks_in_cnt = 0;
                }
            } else {
                total_count += 8;
                if NEED_SUM {
                    let lo = _mm256_cvtepi32_epi64(_mm256_castsi256_si128(v32));
                    let hi = _mm256_cvtepi32_epi64(_mm256_extracti128_si256::<1>(v32));
                    sum_lo = _mm256_add_epi64(sum_lo, lo);
                    sum_hi = _mm256_add_epi64(sum_hi, hi);
                }
                if NEED_MIN {
                    min_vec = _mm256_min_epi32(min_vec, v32);
                }
                if NEED_MAX {
                    max_vec = _mm256_max_epi32(max_vec, v32);
                }
            }
            i += 8;
        }

        while i < n {
            let v = i16::from_le(unsafe { ptr.add(i).read_unaligned() });
            if nodata != Some(v) {
                total_count += 1;
                if NEED_SUM {
                    tail_sum += v as i128;
                }
                if NEED_MIN && v < tail_min {
                    tail_min = v;
                }
                if NEED_MAX && v > tail_max {
                    tail_max = v;
                }
            }
            i += 1;
        }
    }

    if has_nd && blocks_in_cnt > 0 {
        let mut cbuf = [0i32; 8];
        unsafe { _mm256_storeu_si256(cbuf.as_mut_ptr() as *mut __m256i, cnt_vec) };
        total_count += cbuf.iter().map(|&x| x as usize).sum::<usize>();
    }
    let mut sum_i128 = tail_sum;
    if NEED_SUM && total_count > 0 {
        let mut s_lo = [0i64; 4];
        let mut s_hi = [0i64; 4];
        unsafe {
            _mm256_storeu_si256(s_lo.as_mut_ptr() as *mut __m256i, sum_lo);
            _mm256_storeu_si256(s_hi.as_mut_ptr() as *mut __m256i, sum_hi);
        }
        sum_i128 += s_lo.iter().map(|&x| x as i128).sum::<i128>()
            + s_hi.iter().map(|&x| x as i128).sum::<i128>();
    }
    let mut min_v = tail_min;
    if NEED_MIN && total_count > 0 {
        let mut mn_buf = [i16::MAX as i32; 8];
        unsafe { _mm256_storeu_si256(mn_buf.as_mut_ptr() as *mut __m256i, min_vec) };
        min_v = min_v.min(mn_buf.iter().copied().min().unwrap_or(i16::MAX as i32) as i16);
    }
    let mut max_v = tail_max;
    if NEED_MAX && total_count > 0 {
        let mut mx_buf = [i16::MIN as i32; 8];
        unsafe { _mm256_storeu_si256(mx_buf.as_mut_ptr() as *mut __m256i, max_vec) };
        max_v = max_v.max(mx_buf.iter().copied().max().unwrap_or(i16::MIN as i32) as i16);
    }
    Ok(SpanStats {
        sum: if NEED_SUM && total_count > 0 {
            i128_to_sum(sum_i128)
        } else {
            Sum::default()
        },
        count: total_count,
        min: if NEED_MIN && total_count > 0 {
            min_v as f64
        } else {
            f64::INFINITY
        },
        max: if NEED_MAX && total_count > 0 {
            max_v as f64
        } else {
            f64::NEG_INFINITY
        },
    })
}

#[allow(clippy::too_many_arguments)]
fn reduce_u8_strided_spans_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    stride: usize,
    band_off: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<u8>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    let mut sum: u64 = 0;
    let mut count: usize = 0;
    let mut min_v: u8 = u8::MAX;
    let mut max_v: u8 = u8::MIN;
    let base = samples.as_ptr();

    if let Some(nd) = nodata {
        for (si, s) in spans.iter().enumerate() {
            if si & 63 == 0 {
                check_cancel(cancel)?;
            }
            let start = s.start + col_offset;
            let end = s.end + col_offset;
            if start >= end {
                continue;
            }
            let row = s.row + row_offset;
            let first_off = (row * width + start) * stride + band_off;
            let last_off = (row * width + (end - 1)) * stride + band_off;
            assert!(last_off < samples.len() && first_off <= last_off);
            let n = end - start;
            // SAFETY: `first_off..=last_off` is bounds-checked within `samples`; pointers are only
            // formed from `base.add(...)` at verified in-bounds offsets for actual reads.
            let mut off = first_off;
            let mut i = 0usize;
            while i + 4 <= n {
                let (b0, b1, b2, b3) = unsafe {
                    (
                        *base.add(off),
                        *base.add(off + stride),
                        *base.add(off + stride * 2),
                        *base.add(off + stride * 3),
                    )
                };
                off = off.wrapping_add(stride * 4);
                for b in [b0, b1, b2, b3] {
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
                i += 4;
            }
            while i < n {
                let b = unsafe { *base.add(off) };
                off = off.wrapping_add(stride);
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
                i += 1;
            }
        }
    } else {
        for (si, s) in spans.iter().enumerate() {
            if si & 63 == 0 {
                check_cancel(cancel)?;
            }
            let start = s.start + col_offset;
            let end = s.end + col_offset;
            if start >= end {
                continue;
            }
            let row = s.row + row_offset;
            let first_off = (row * width + start) * stride + band_off;
            let last_off = (row * width + (end - 1)) * stride + band_off;
            assert!(last_off < samples.len() && first_off <= last_off);
            let n = end - start;
            count += n;
            // SAFETY: `first_off..=last_off` is bounds-checked within `samples`; pointers are only
            // formed from `base.add(...)` at verified in-bounds offsets for actual reads.
            let mut off = first_off;
            let mut i = 0usize;
            while i + 4 <= n {
                let (b0, b1, b2, b3) = unsafe {
                    (
                        *base.add(off),
                        *base.add(off + stride),
                        *base.add(off + stride * 2),
                        *base.add(off + stride * 3),
                    )
                };
                off = off.wrapping_add(stride * 4);
                if NEED_SUM {
                    sum += b0 as u64 + b1 as u64 + b2 as u64 + b3 as u64;
                }
                if NEED_MIN {
                    min_v = min_v.min(b0.min(b1).min(b2).min(b3));
                }
                if NEED_MAX {
                    max_v = max_v.max(b0.max(b1).max(b2).max(b3));
                }
                i += 4;
            }
            while i < n {
                let b = unsafe { *base.add(off) };
                off = off.wrapping_add(stride);
                if NEED_SUM {
                    sum += b as u64;
                }
                if NEED_MIN && b < min_v {
                    min_v = b;
                }
                if NEED_MAX && b > max_v {
                    max_v = b;
                }
                i += 1;
            }
        }
    }

    Ok(SpanStats {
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
    })
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn reduce_f32_strided_spans_avx2_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    stride: usize,
    band_off: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<f32>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    use std::arch::x86_64::*;

    let mut sum0_v = _mm256_setzero_pd();
    let mut comp0_v = _mm256_setzero_pd();
    let mut min_f4 = _mm_set1_ps(f32::INFINITY);
    let mut max_f4 = _mm_set1_ps(f32::NEG_INFINITY);

    let abs_mask_f4 = _mm_castsi128_ps(_mm_set1_epi32(0x7fff_ffffu32 as i32));
    let pos_inf_f4 = _mm_set1_ps(f32::INFINITY);
    let has_nd = nodata.is_some();
    let v_nd_f4 = _mm_set1_ps(nodata.unwrap_or(0.0));

    let mut count = 0usize;
    let mut tail_sum = Sum::default();
    let mut tail_min = f64::INFINITY;
    let mut tail_max = f64::NEG_INFINITY;
    let base = samples.as_ptr();

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let first_off = (row * width + start) * stride + band_off;
        let last_off = (row * width + (end - 1)) * stride + band_off;
        assert!(
            last_off.checked_add(4).is_some_and(|e| e <= samples.len()) && first_off <= last_off
        );
        let n = end - start;
        // SAFETY: `first_off..=last_off + 3` is bounds-checked within `samples`; pointers are only
        // formed from `base.add(...)` at verified in-bounds offsets for actual reads.
        let mut off = first_off;
        let mut i = 0usize;

        while i + 4 <= n {
            let (v0, v1, v2, v3) = unsafe {
                (
                    (base.add(off) as *const f32).read_unaligned(),
                    (base.add(off + stride) as *const f32).read_unaligned(),
                    (base.add(off + stride * 2) as *const f32).read_unaligned(),
                    (base.add(off + stride * 3) as *const f32).read_unaligned(),
                )
            };
            off = off.wrapping_add(stride * 4);
            let f4 = _mm_set_ps(v3, v2, v1, v0);
            let abs_f4 = _mm_and_ps(f4, abs_mask_f4);
            let mut valid4 = _mm_cmp_ps::<_CMP_LT_OQ>(abs_f4, pos_inf_f4);
            if has_nd {
                let neq_nd = _mm_cmp_ps::<_CMP_NEQ_OQ>(f4, v_nd_f4);
                valid4 = _mm_and_ps(valid4, neq_nd);
            }
            let bits = _mm_movemask_ps(valid4) as u32;
            if bits == 0xF {
                count += 4;
                if NEED_SUM {
                    let x0 = _mm256_cvtps_pd(f4);
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    sum0_v = s0;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                }
                if NEED_MIN {
                    min_f4 = _mm_min_ps(min_f4, f4);
                }
                if NEED_MAX {
                    max_f4 = _mm_max_ps(max_f4, f4);
                }
            } else if bits != 0 {
                count += bits.count_ones() as usize;
                if NEED_SUM {
                    let vf4 = _mm_and_ps(f4, valid4);
                    let x0 = _mm256_cvtps_pd(vf4);
                    let s0 = _mm256_add_pd(sum0_v, x0);
                    let v0 = _mm256_sub_pd(s0, sum0_v);
                    let e0 = _mm256_add_pd(
                        _mm256_sub_pd(sum0_v, _mm256_sub_pd(s0, v0)),
                        _mm256_sub_pd(x0, v0),
                    );
                    sum0_v = s0;
                    comp0_v = _mm256_add_pd(comp0_v, e0);
                }
                if NEED_MIN {
                    let cand = _mm_blendv_ps(min_f4, f4, valid4);
                    min_f4 = _mm_min_ps(min_f4, cand);
                }
                if NEED_MAX {
                    let cand = _mm_blendv_ps(max_f4, f4, valid4);
                    max_f4 = _mm_max_ps(max_f4, cand);
                }
            }
            i += 4;
        }

        while i < n {
            let v = unsafe { (base.add(off) as *const f32).read_unaligned() };
            off = off.wrapping_add(stride);
            if v.is_finite() && nodata != Some(v) {
                let vf = v as f64;
                if NEED_SUM {
                    tail_sum.add(vf);
                }
                count += 1;
                if NEED_MIN {
                    tail_min = tail_min.min(vf);
                }
                if NEED_MAX {
                    tail_max = tail_max.max(vf);
                }
            }
            i += 1;
        }
    }

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
        let mut s0 = [0.0f64; 4];
        let mut c0 = [0.0f64; 4];
        unsafe {
            _mm256_storeu_pd(s0.as_mut_ptr(), sum0_v);
            _mm256_storeu_pd(c0.as_mut_ptr(), comp0_v);
        }
        for k in 0..4 {
            out.sum.add(s0[k]);
            out.sum.add(c0[k]);
        }
        out.sum.merge(tail_sum);
    }
    if NEED_MIN && count > 0 {
        let mut m4 = [f32::INFINITY; 4];
        unsafe {
            _mm_storeu_ps(m4.as_mut_ptr(), min_f4);
        }
        let mut mn = tail_min;
        for v in m4 {
            mn = mn.min(v as f64);
        }
        out.min = mn;
    }
    if NEED_MAX && count > 0 {
        let mut m4 = [f32::NEG_INFINITY; 4];
        unsafe {
            _mm_storeu_ps(m4.as_mut_ptr(), max_f4);
        }
        let mut mx = tail_max;
        for v in m4 {
            mx = mx.max(v as f64);
        }
        out.max = mx;
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn reduce_f32_strided_spans_portable_nomask<
    const NEED_SUM: bool,
    const NEED_MIN: bool,
    const NEED_MAX: bool,
>(
    samples: &[u8],
    width: usize,
    stride: usize,
    band_off: usize,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    nodata: Option<f32>,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    let mut s_acc = [0.0f64; 4];
    let mut c_acc = [0.0f64; 4];
    let mut mn = [f64::INFINITY; 4];
    let mut mx = [f64::NEG_INFINITY; 4];
    let mut count = 0usize;

    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let start = s.start + col_offset;
        let end = s.end + col_offset;
        if start >= end {
            continue;
        }
        let row = s.row + row_offset;
        let mut off = (row * width + start) * stride + band_off;
        let last_off = (row * width + (end - 1)) * stride + band_off;
        assert!(last_off.checked_add(4).is_some_and(|e| e <= samples.len()) && off <= last_off);
        for k in 0..(end - start) {
            let v = f32::from_le_bytes([
                samples[off],
                samples[off + 1],
                samples[off + 2],
                samples[off + 3],
            ]);
            off = off.wrapping_add(stride);
            if v.is_finite() && nodata != Some(v) {
                let lane = k & 3;
                let vf = v as f64;
                if NEED_SUM {
                    two_sum_step(&mut s_acc[lane], &mut c_acc[lane], vf);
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

    let mut out = SpanStats {
        count,
        ..SpanStats::default()
    };
    if NEED_SUM && count > 0 {
        for k in 0..4 {
            out.sum.add(s_acc[k]);
            out.sum.add(c_acc[k]);
        }
    }
    if NEED_MIN && count > 0 {
        out.min = mn[0].min(mn[1]).min(mn[2]).min(mn[3]);
    }
    if NEED_MAX && count > 0 {
        out.max = mx[0].max(mx[1]).max(mx[2]).max(mx[3]);
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn reduce_spans_mode<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    view: &TypedBandView<'_>,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<SpanStats> {
    #[cfg(target_arch = "x86_64")]
    if view.is_contiguous() && view.is_identity_affine() && is_x86_feature_detected!("avx2") {
        match (view.scalar_type, view.mask) {
            (RawScalarType::Float32, None) => {
                return unsafe {
                    reduce_f32_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        exact_f32_nodata(view.nodata),
                        cancel,
                    )
                };
            }
            (RawScalarType::Float32, Some(mask)) => {
                return unsafe {
                    reduce_f32_spans_avx2_masked::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        mask,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        exact_f32_nodata(view.nodata),
                        cancel,
                    )
                };
            }
            (RawScalarType::Float64, None) => {
                return unsafe {
                    reduce_f64_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        view.nodata,
                        cancel,
                    )
                };
            }
            (RawScalarType::Byte, None) => {
                return unsafe {
                    reduce_u8_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        exact_u8_nodata(view.nodata),
                        cancel,
                    )
                };
            }
            (RawScalarType::UInt16, None) => {
                return unsafe {
                    reduce_u16_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        exact_u16_nodata(view.nodata),
                        cancel,
                    )
                };
            }
            (RawScalarType::Int16, None) => {
                return unsafe {
                    reduce_i16_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                        view.samples_le,
                        view.width,
                        spans,
                        row_offset,
                        col_offset,
                        exact_i16_nodata(view.nodata),
                        cancel,
                    )
                };
            }
            _ => {}
        }
    }

    // Specialized pixel-interleaved strided span reducers (no per-pixel scalar_type dispatch or
    // whole-tile copy overhead).
    if !view.is_contiguous()
        && view.is_identity_affine()
        && view.mask.is_none()
        && view.pixel_stride_bytes >= view.scalar_type.byte_width()
    {
        match view.scalar_type {
            RawScalarType::Byte => {
                return reduce_u8_strided_spans_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    view.samples_le,
                    view.width,
                    view.pixel_stride_bytes,
                    view.band_offset_bytes,
                    spans,
                    row_offset,
                    col_offset,
                    exact_u8_nodata(view.nodata),
                    cancel,
                );
            }
            RawScalarType::Float32 => {
                let nd = exact_f32_nodata(view.nodata);
                #[cfg(target_arch = "x86_64")]
                if is_x86_feature_detected!("avx2") {
                    return unsafe {
                        reduce_f32_strided_spans_avx2_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                            view.samples_le,
                            view.width,
                            view.pixel_stride_bytes,
                            view.band_offset_bytes,
                            spans,
                            row_offset,
                            col_offset,
                            nd,
                            cancel,
                        )
                    };
                }
                return reduce_f32_strided_spans_portable_nomask::<NEED_SUM, NEED_MIN, NEED_MAX>(
                    view.samples_le,
                    view.width,
                    view.pixel_stride_bytes,
                    view.band_offset_bytes,
                    spans,
                    row_offset,
                    col_offset,
                    nd,
                    cancel,
                );
            }
            _ => {}
        }
    }

    let mut total = SpanStats::default();
    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let st = reduce_span_fast_dispatch::<NEED_SUM, NEED_MIN, NEED_MAX>(
            view,
            s.row + row_offset,
            s.start + col_offset,
            s.end + col_offset,
        );
        if st.count > 0 {
            if NEED_SUM {
                total.sum.merge(st.sum);
            }
            total.count += st.count;
            if NEED_MIN {
                total.min = total.min.min(st.min);
            }
            if NEED_MAX {
                total.max = total.max.max(st.max);
            }
        }
    }
    Ok(total)
}

/// Add the count, and the sum, minimum and maximum if they are wanted, of whole pixels.
fn reduce_spans(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    if spans.is_empty() {
        return Ok(());
    }
    // Dispatch once per tile-piece on the exact requested stat mask so inner loops have zero
    // branches and enter AVX2 once across all spans instead of once per row.
    let total = match (acc.recipe.sum, acc.recipe.min, acc.recipe.max) {
        (true, true, true) => {
            reduce_spans_mode::<true, true, true>(view, spans, row_offset, col_offset, cancel)?
        }
        (true, false, false) => {
            reduce_spans_mode::<true, false, false>(view, spans, row_offset, col_offset, cancel)?
        }
        (false, false, false) => {
            reduce_spans_mode::<false, false, false>(view, spans, row_offset, col_offset, cancel)?
        }
        (true, true, false) => {
            reduce_spans_mode::<true, true, false>(view, spans, row_offset, col_offset, cancel)?
        }
        (true, false, true) => {
            reduce_spans_mode::<true, false, true>(view, spans, row_offset, col_offset, cancel)?
        }
        (false, true, true) => {
            reduce_spans_mode::<false, true, true>(view, spans, row_offset, col_offset, cancel)?
        }
        (false, true, false) => {
            reduce_spans_mode::<false, true, false>(view, spans, row_offset, col_offset, cancel)?
        }
        (false, false, true) => {
            reduce_spans_mode::<false, false, true>(view, spans, row_offset, col_offset, cancel)?
        }
    };
    if total.count > 0 {
        acc.merge_summary(total.sum, total.count, total.min, total.max);
    }
    Ok(())
}

/// Add whole pixels of a band with only 256 different values, without weights.
fn reduce_bytes(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    // 4-way interleaved 256-bin histogram collapses arbitrary-length u8/i8 spans
    // into <= 256 exact counts in O(N) without store-to-load stalls or per-pixel branches!
    let mut h0 = [0u64; 256];
    let mut h1 = [0u64; 256];
    let mut h2 = [0u64; 256];
    let mut h3 = [0u64; 256];
    for (si, s) in spans.iter().enumerate() {
        if si & 63 == 0 {
            check_cancel(cancel)?;
        }
        let idx0 = (s.row + row_offset) * view.width + (s.start + col_offset);
        let idx1 = (s.row + row_offset) * view.width + (s.end + col_offset);
        let slice = &view.samples_le[idx0..idx1];
        if let Some(m) = view.mask.map(|m| &m[idx0..idx1]) {
            for (&b, &mb) in slice.iter().zip(m) {
                if mb != 0 {
                    h0[b as usize] += 1;
                }
            }
        } else {
            let mut i = 0usize;
            while i + 4 <= slice.len() {
                h0[slice[i] as usize] += 1;
                h1[slice[i + 1] as usize] += 1;
                h2[slice[i + 2] as usize] += 1;
                h3[slice[i + 3] as usize] += 1;
                i += 4;
            }
            while i < slice.len() {
                h0[slice[i] as usize] += 1;
                i += 1;
            }
        }
    }
    let mut sum = Sum::default();
    let mut total_count = 0usize;
    let mut vmin = f64::INFINITY;
    let mut vmax = f64::NEG_INFINITY;
    for code in 0..256usize {
        let cnt = h0[code] + h1[code] + h2[code] + h3[code];
        if cnt == 0 {
            continue;
        }
        let raw = if view.scalar_type == RawScalarType::Byte {
            code as f64
        } else {
            (code as u8 as i8) as f64
        };
        let (v, valid) = normalize_raw_sample(raw, 255, view.nodata, view.scale, view.offset);
        if !valid {
            continue;
        }
        total_count += cnt as usize;
        if acc.recipe.sum {
            sum.add(v * (cnt as f64));
        }
        if acc.recipe.min {
            vmin = vmin.min(v);
        }
        if acc.recipe.max {
            vmax = vmax.max(v);
        }
        if let Some(reducers) = &mut acc.extensions {
            reducers.add_unweighted_count(v, cnt);
        }
    }
    if total_count > 0 {
        acc.merge_summary(sum, total_count, vmin, vmax);
    }
    Ok(())
}

/// Give the values of whole pixels without weights to the statistics that need each of them.
fn pass_on_spans(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let Some(reducers) = &mut acc.extensions else {
        return Ok(());
    };
    reducers.reserve_whole(spans.iter().map(|s| s.end - s.start).sum())?;
    let mut last_row = usize::MAX;
    let read = |row: usize, start: usize, out: &mut [f64]| {
        if row != last_row {
            check_cancel(cancel)?;
            last_row = row;
        }
        read_row(view, row + row_offset, start + col_offset, out);
        Ok(())
    };
    each_block(spans, read, |values| {
        reducers.add_unweighted_unit_slice(values);
        Ok(())
    })
}

/// Pixels that are looked at together.
pub(crate) const BLOCK: usize = 1024;

/// Visit the values of whole pixels, up to [`BLOCK`] at a time. `read` gets a row, the first column,
/// and where to write the values. It writes NaN for pixels without data, which are left out.
pub(crate) fn each_block(
    spans: &[Span],
    mut read: impl FnMut(usize, usize, &mut [f64]) -> Result<()>,
    mut each: impl FnMut(&[f64]) -> Result<()>,
) -> Result<()> {
    let (mut values, mut held) = ([0.; BLOCK], 0);
    for span in spans {
        let mut start = span.start;
        while start < span.end {
            let count = (span.end - start).min(BLOCK - held);
            let next = &mut values[held..][..count];
            read(span.row, start, next)?;
            held += keep_numbers(next);
            start += count;
            if held == BLOCK {
                each(&values)?;
                held = 0;
            }
        }
    }
    if held > 0 {
        each(&values[..held])?;
    }
    Ok(())
}

/// Move everything that is not NaN to the front, and count it.
fn keep_numbers(values: &mut [f64]) -> usize {
    let missing: usize = values.iter().map(|value| usize::from(value.is_nan())).sum();
    if missing == 0 {
        return values.len();
    }
    let mut kept = 0;
    for i in 0..values.len() {
        let value = values[i];
        values[kept] = value;
        kept += usize::from(!value.is_nan());
    }
    kept
}

/// Reduce a tile's boundary fractional `cells` directly from a borrowed raw typed band buffer
/// into an existing `Acc` with zero full-tile copies, monomorphized on the requested stat mask.
#[allow(clippy::too_many_arguments)]
fn reduce_cells_simple(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    cells: &[Cell],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    match (acc.recipe.sum, acc.recipe.min, acc.recipe.max) {
        (true, true, true) => reduce_cells_simple_mode::<true, true, true>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (true, false, false) => reduce_cells_simple_mode::<true, false, false>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (false, false, false) => reduce_cells_simple_mode::<false, false, false>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (true, true, false) => reduce_cells_simple_mode::<true, true, false>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (true, false, true) => reduce_cells_simple_mode::<true, false, true>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (false, true, true) => reduce_cells_simple_mode::<false, true, true>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (false, true, false) => reduce_cells_simple_mode::<false, true, false>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
        (false, false, true) => reduce_cells_simple_mode::<false, false, true>(
            acc, view, cells, row_offset, col_offset, cancel,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn reduce_cells_simple_mode<const NEED_SUM: bool, const NEED_MIN: bool, const NEED_MAX: bool>(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    cells: &[Cell],
    row_offset: usize,
    col_offset: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let mut sum = acc.sum;
    let mut valid = acc.valid;
    let mut count = acc.count;
    let mut min_v = acc.min;
    let mut max_v = acc.max;

    macro_rules! feed {
        ($v:expr, $frac:expr) => {{
            let v: f64 = $v;
            let f: f64 = $frac;
            if NEED_SUM {
                sum.add(v * f);
            }
            valid.add(f);
            count += 1;
            if NEED_MIN && v < min_v {
                min_v = v;
            }
            if NEED_MAX && v > max_v {
                max_v = v;
            }
        }};
    }

    if view.is_contiguous() && view.is_identity_affine() {
        let width = view.width;
        let samples = view.samples_le;
        let mask = view.mask;
        let nodata = view.nodata;
        match view.scalar_type {
            RawScalarType::Float32 => {
                let nd = exact_f32_nodata(nodata);
                if let Some(m) = mask {
                    for (n, c) in cells.iter().enumerate() {
                        if n & 4095 == 0 {
                            check_cancel(cancel)?;
                        }
                        let idx = (c.row + row_offset) * width + (c.col + col_offset);
                        if m[idx] == 0 {
                            continue;
                        }
                        let off = idx * 4;
                        let vf = f32::from_le_bytes(samples[off..off + 4].try_into().unwrap());
                        if vf.is_finite() && nd != Some(vf) {
                            feed!(f64::from(vf), c.fraction);
                        }
                    }
                } else {
                    for (n, c) in cells.iter().enumerate() {
                        if n & 4095 == 0 {
                            check_cancel(cancel)?;
                        }
                        let off = ((c.row + row_offset) * width + (c.col + col_offset)) * 4;
                        let vf = f32::from_le_bytes(samples[off..off + 4].try_into().unwrap());
                        if vf.is_finite() && nd != Some(vf) {
                            feed!(f64::from(vf), c.fraction);
                        }
                    }
                }
            }
            RawScalarType::Float64 => {
                let has_nd = nodata.is_some_and(f64::is_finite);
                let nd = nodata.unwrap_or(f64::NAN);
                if let Some(m) = mask {
                    for (n, c) in cells.iter().enumerate() {
                        if n & 4095 == 0 {
                            check_cancel(cancel)?;
                        }
                        let idx = (c.row + row_offset) * width + (c.col + col_offset);
                        if m[idx] == 0 {
                            continue;
                        }
                        let off = idx * 8;
                        let v = f64::from_le_bytes(samples[off..off + 8].try_into().unwrap());
                        if v.is_finite() && (!has_nd || v != nd) {
                            feed!(v, c.fraction);
                        }
                    }
                } else {
                    for (n, c) in cells.iter().enumerate() {
                        if n & 4095 == 0 {
                            check_cancel(cancel)?;
                        }
                        let off = ((c.row + row_offset) * width + (c.col + col_offset)) * 8;
                        let v = f64::from_le_bytes(samples[off..off + 8].try_into().unwrap());
                        if v.is_finite() && (!has_nd || v != nd) {
                            feed!(v, c.fraction);
                        }
                    }
                }
            }
            RawScalarType::Byte => {
                let nd = exact_u8_nodata(nodata);
                for (n, c) in cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let idx = (c.row + row_offset) * width + (c.col + col_offset);
                    if mask.is_some_and(|m| m[idx] == 0) {
                        continue;
                    }
                    let b = samples[idx];
                    if nd != Some(b) {
                        feed!(f64::from(b), c.fraction);
                    }
                }
            }
            RawScalarType::Int16 => {
                let nd = exact_i16_nodata(nodata);
                for (n, c) in cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let idx = (c.row + row_offset) * width + (c.col + col_offset);
                    if mask.is_some_and(|m| m[idx] == 0) {
                        continue;
                    }
                    let off = idx * 2;
                    let raw = i16::from_le_bytes(samples[off..off + 2].try_into().unwrap());
                    if nd != Some(raw) {
                        feed!(f64::from(raw), c.fraction);
                    }
                }
            }
            RawScalarType::UInt16 => {
                let nd = exact_u16_nodata(nodata);
                for (n, c) in cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let idx = (c.row + row_offset) * width + (c.col + col_offset);
                    if mask.is_some_and(|m| m[idx] == 0) {
                        continue;
                    }
                    let off = idx * 2;
                    let raw = u16::from_le_bytes(samples[off..off + 2].try_into().unwrap());
                    if nd != Some(raw) {
                        feed!(f64::from(raw), c.fraction);
                    }
                }
            }
            RawScalarType::Int32 => {
                let nd = exact_i32_nodata(nodata);
                for (n, c) in cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let idx = (c.row + row_offset) * width + (c.col + col_offset);
                    if mask.is_some_and(|m| m[idx] == 0) {
                        continue;
                    }
                    let off = idx * 4;
                    let raw = i32::from_le_bytes(samples[off..off + 4].try_into().unwrap());
                    if nd != Some(raw) {
                        feed!(f64::from(raw), c.fraction);
                    }
                }
            }
            _ => {
                for (n, c) in cells.iter().enumerate() {
                    if n & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let (v, ok) = view.sample_normalized(c.row + row_offset, c.col + col_offset);
                    if ok {
                        feed!(v, c.fraction);
                    }
                }
            }
        }
    } else {
        for (n, c) in cells.iter().enumerate() {
            if n & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let (v, ok) = view.sample_normalized(c.row + row_offset, c.col + col_offset);
            if ok {
                feed!(v, c.fraction);
            }
        }
    }

    acc.sum = sum;
    acc.valid = valid;
    acc.count = count;
    acc.min = min_v;
    acc.max = max_v;
    Ok(())
}

pub(crate) fn reduce_typed_tile_into(
    acc: &mut Acc,
    view: &TypedBandView<'_>,
    spans: &[Span],
    cells: &[Cell],
    weights: Option<&TypedBandView<'_>>,
    cancel: &AtomicBool,
) -> Result<()> {
    reduce_typed_tile_into_offset(acc, view, spans, cells, 0, 0, weights, cancel)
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
    weights: Option<&TypedBandView<'_>>,
    cancel: &AtomicBool,
) -> Result<()> {
    let cell_value = |cell: &Cell| {
        let (value, valid) = view.sample_normalized(cell.row + row_offset, cell.col + col_offset);
        valid.then_some(value)
    };
    if acc.recipe.simple {
        reduce_spans(acc, view, spans, row_offset, col_offset, cancel)?;
        if !cells.is_empty() {
            reduce_cells_simple(acc, view, cells, row_offset, col_offset, cancel)?;
        }
        return Ok(());
    }

    if weights.is_none() && acc.hist.is_empty() {
        let is_byte = matches!(view.scalar_type, RawScalarType::Byte | RawScalarType::Int8);
        let counts =
            is_byte && view.is_contiguous() && acc.recipe.options.quantile_max_samples.is_none();
        if spans.is_empty() {
            // Most small zones have no whole pixels.
        } else if counts {
            reduce_bytes(acc, view, spans, row_offset, col_offset, cancel)?;
        } else {
            // These statistics do not depend on whether others are wanted as well.
            reduce_spans(acc, view, spans, row_offset, col_offset, cancel)?;
            pass_on_spans(acc, view, spans, row_offset, col_offset, cancel)?;
        }
        let (mut values, mut fractions, mut held) = ([0.; 64], [0.; 64], 0);
        for (n, c) in cells.iter().enumerate() {
            if n & 4095 == 0 {
                check_cancel(cancel)?;
            }
            if let Some(v) = cell_value(c) {
                (values[held], fractions[held]) = (v, c.fraction);
                held += 1;
                if held == values.len() {
                    acc.add_cells(&values, &fractions);
                    held = 0;
                }
            }
        }
        acc.add_cells(&values[..held], &fractions[..held]);
        return Ok(());
    }

    // Weighted or fixed-bin histogram extended reducers:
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
                acc.add_valid_sample(v, 1.0, w);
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
            acc.add_valid_sample(v, c.fraction, w);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_values_can_be_missing() {
        // Three pixels of two bands, stored pixel by pixel.
        let stored = [7f32, 0., 0.1, 1., -9999., 2.].map(f32::to_le_bytes);
        let mut view = TypedBandView {
            samples_le: stored.as_flattened(),
            mask: None,
            width: 3,
            height: 1,
            scalar_type: RawScalarType::Float32,
            pixel_stride_bytes: 8,
            band_offset_bytes: 0,
            nodata: None,
            scale: 2.,
            offset: 1.,
        };
        let valid = |view: &TypedBandView<'_>, values: &[f64]| {
            let mut mask = Vec::new();
            let view = view.without(values, &mut mask);
            [0, 1, 2].map(|pixel| view.sample_normalized(0, pixel).1)
        };
        for nodata in [None, Some(f64::NAN), Some(-9999.), Some(5.)] {
            view.nodata = nodata;
            let last = nodata != Some(-9999.);
            assert_eq!(valid(&view, &[]), [true, true, last]);
            assert_eq!(valid(&view, &[f64::NAN, 0.]), [true, true, last]);
            // The nearest Float32 counts, as for a value that the raster names.
            assert_eq!(valid(&view, &[0.1]), [true, false, last]);
            assert_eq!(valid(&view, &[0.1, 7., 3.]), [false, false, last]);
            assert_eq!(valid(&view, &[-9999., 7.]), [false, true, false]);
        }
        view.mask = Some(&[255, 0, 255]);
        assert_eq!(valid(&view, &[7.]), [false, false, true]);
        assert_eq!(valid(&view, &[7., 8.]), [false, false, true]);
        view.band_offset_bytes = 4;
        assert_eq!(valid(&view, &[-0., 5.]), [false, false, true]);
    }
    use crate::{
        aggregate::{Options, Recipe, measure_states},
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
        let mut fast_acc = Acc::new(&Recipe::new(&options));
        reduce_typed_tile_into(&mut fast_acc, &view, &spans, &cells, None, &cancel).unwrap();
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

    #[test]
    fn batch_spans_all_widths_offsets_and_stat_masks_match_scalar_reference() {
        let cancel = AtomicBool::new(false);
        let (w, h) = (97usize, 32usize);
        let n = w * h;
        // Cover every AVX2/tail boundary: 0, 1, 2, 3, 4, 5, 7, 8, 9, 12, 15, 16, 17, 22, 31, 32, 33, 64, 65
        let widths = [
            0usize, 1, 2, 3, 4, 5, 7, 8, 9, 12, 15, 16, 17, 22, 31, 32, 33, 64, 65,
        ];
        let row_offset = 5usize;
        let col_offset = 7usize;
        let spans: Vec<Span> = widths
            .iter()
            .enumerate()
            .map(|(k, &len)| Span {
                row: k,
                start: (k * 3) % 11,
                end: (k * 3) % 11 + len,
            })
            .collect();
        let cells: Vec<Cell> = (0..25)
            .map(|k| Cell {
                row: k % 19,
                col: (k * 7) % 60,
                fraction: ((k % 7) as f64 + 0.5) / 8.0,
            })
            .collect();

        let stat_sets: &[&[&str]] = &[
            &["count"],
            &["sum"],
            &["min"],
            &["max"],
            &["sum", "min"],
            &["sum", "max"],
            &["min", "max"],
            &["sum", "mean", "min", "max", "support"],
        ];

        let mask: Vec<u8> = (0..n).map(|i| if i % 9 == 0 { 0 } else { 255 }).collect();

        let f32_bytes: Vec<u8> = (0..n)
            .flat_map(|i| {
                let v: f32 = match i % 23 {
                    0 => -9999.0,
                    1 => f32::NAN,
                    2 => f32::INFINITY,
                    3 => f32::NEG_INFINITY,
                    4 => -0.0,
                    _ => ((i as f32) * 0.625) - 500.0,
                };
                v.to_le_bytes()
            })
            .collect();
        let f64_bytes: Vec<u8> = (0..n)
            .flat_map(|i| {
                let v: f64 = match i % 19 {
                    0 => -9999.0,
                    1 => f64::NAN,
                    2 => f64::INFINITY,
                    3 => f64::NEG_INFINITY,
                    4 => 1e15,
                    5 => -1e15,
                    _ => ((i as f64) * 0.375) - 250.0,
                };
                v.to_le_bytes()
            })
            .collect();
        let u8_bytes: Vec<u8> = (0..n).map(|i| ((i * 53) % 256) as u8).collect();
        let u16_bytes: Vec<u8> = (0..n)
            .flat_map(|i| (((i * 197) % 65535) as u16).to_le_bytes())
            .collect();
        let i16_bytes: Vec<u8> = (0..n)
            .flat_map(|i| ((i as i16).wrapping_mul(131).wrapping_sub(12000)).to_le_bytes())
            .collect();

        let cases: Vec<(RawScalarType, &[u8], Option<&[u8]>, Option<f64>)> = vec![
            (RawScalarType::Float32, &f32_bytes, None, Some(-9999.0)),
            (RawScalarType::Float32, &f32_bytes, None, None),
            (
                RawScalarType::Float32,
                &f32_bytes,
                Some(&mask),
                Some(-9999.0),
            ),
            (RawScalarType::Float64, &f64_bytes, None, Some(-9999.0)),
            (RawScalarType::Float64, &f64_bytes, None, None),
            (RawScalarType::Byte, &u8_bytes, None, Some(0.0)),
            (RawScalarType::Byte, &u8_bytes, None, None),
            (RawScalarType::UInt16, &u16_bytes, None, Some(0.0)),
            (RawScalarType::UInt16, &u16_bytes, None, None),
            (RawScalarType::Int16, &i16_bytes, None, Some(-12000.0)),
            (RawScalarType::Int16, &i16_bytes, None, None),
        ];

        for (scalar_type, samples_le, m, nodata) in cases {
            let view = TypedBandView {
                samples_le,
                mask: m,
                width: w,
                height: h,
                scalar_type,
                pixel_stride_bytes: scalar_type.byte_width(),
                band_offset_bytes: 0,
                nodata,
                scale: 1.0,
                offset: 0.0,
            };
            // Reference via exact scalar sample_normalized over the shifted spans & cells.
            let mut ref_sum = Sum::default();
            let mut ref_valid = Sum::default();
            let mut ref_count = 0usize;
            let mut ref_min = f64::INFINITY;
            let mut ref_max = f64::NEG_INFINITY;
            for s in &spans {
                for col in s.start..s.end {
                    let (v, ok) = view.sample_normalized(s.row + row_offset, col + col_offset);
                    if ok {
                        ref_sum.add(v);
                        ref_valid.add(1.0);
                        ref_count += 1;
                        ref_min = ref_min.min(v);
                        ref_max = ref_max.max(v);
                    }
                }
            }
            for c in &cells {
                let (v, ok) = view.sample_normalized(c.row + row_offset, c.col + col_offset);
                if ok {
                    ref_sum.add(v * c.fraction);
                    ref_valid.add(c.fraction);
                    ref_count += 1;
                    ref_min = ref_min.min(v);
                    ref_max = ref_max.max(v);
                }
            }
            for &stats in stat_sets {
                let options = Options {
                    statistics: Some(stats.iter().map(|s| (*s).to_string()).collect()),
                    ..Options::default()
                };
                let recipe = Recipe::new(&options);
                let mut acc = Acc::new(&recipe);
                reduce_typed_tile_into_offset(
                    &mut acc, &view, &spans, &cells, row_offset, col_offset, None, &cancel,
                )
                .unwrap();
                assert_eq!(acc.count, ref_count, "{scalar_type:?} {stats:?}");
                if recipe.sum {
                    let denom = ref_sum.value().abs().max(1.0);
                    assert!(
                        (acc.sum.value() - ref_sum.value()).abs() <= denom * 1e-13,
                        "sum mismatch {scalar_type:?} {stats:?}: got {} ref {}",
                        acc.sum.value(),
                        ref_sum.value()
                    );
                }
                if recipe.min && ref_count > 0 {
                    assert_eq!(acc.min, ref_min, "min {scalar_type:?} {stats:?}");
                }
                if recipe.max && ref_count > 0 {
                    assert_eq!(acc.max, ref_max, "max {scalar_type:?} {stats:?}");
                }
                assert!(
                    (acc.valid.value() - ref_valid.value()).abs() <= 1e-12,
                    "valid {scalar_type:?} {stats:?}: got {} ref {}",
                    acc.valid.value(),
                    ref_valid.value()
                );
            }
        }
    }

    #[test]
    fn strided_u8_and_f32_span_reducers_match_reference_exactly() {
        let cancel = AtomicBool::new(false);
        let (width, height) = (37, 19);
        let span_cases: &[(&str, usize, usize, Vec<Span>)] = &[
            (
                "interior_offset",
                1,
                1,
                vec![
                    Span {
                        row: 0,
                        start: 1,
                        end: 1,
                    }, // empty
                    Span {
                        row: 0,
                        start: 0,
                        end: 3,
                    }, // < 4 tail only
                    Span {
                        row: 2,
                        start: 1,
                        end: 35,
                    }, // multi-chunk + tail
                    Span {
                        row: 7,
                        start: 4,
                        end: 20,
                    }, // exact multiple of 4
                    Span {
                        row: 11,
                        start: 0,
                        end: 36,
                    },
                ],
            ),
            (
                "last_row_four_sample_group_to_end",
                0,
                0,
                vec![
                    Span {
                        row: height - 1,
                        start: width - 4,
                        end: width,
                    },
                    Span {
                        row: height - 1,
                        start: width - 8,
                        end: width,
                    },
                ],
            ),
            (
                "last_row_scalar_tail_to_end",
                0,
                0,
                vec![
                    Span {
                        row: height - 1,
                        start: width - 1,
                        end: width,
                    },
                    Span {
                        row: height - 1,
                        start: width - 3,
                        end: width,
                    },
                    Span {
                        row: height - 1,
                        start: width - 7,
                        end: width,
                    },
                ],
            ),
        ];
        let stat_sets: &[&[&str]] = &[
            &["count"],
            &["sum"],
            &["min"],
            &["max"],
            &["sum", "min"],
            &["sum", "max"],
            &["min", "max"],
            &["sum", "count", "mean", "min", "max"],
        ];

        // 5-band tightly allocated pixel-interleaved u8 (like byte.tif), with and without nodata.
        let mut u8_buf = vec![0u8; width * height * 5];
        for r in 0..height {
            for c in 0..width {
                let px = (r * width + c) * 5;
                for b in 0..5 {
                    let v = ((b * 37 + c * 3 + r * 7) % 253 + 1) as u8;
                    u8_buf[px + b] = if (c + 3 * r + b * 11) % 19 == 0 { 0 } else { v };
                }
            }
        }
        for &(case_name, row_off, col_off, ref spans) in span_cases {
            for band in 0..5 {
                for nodata in [None, Some(0.0)] {
                    let view = TypedBandView {
                        samples_le: &u8_buf,
                        mask: None,
                        width,
                        height,
                        scalar_type: RawScalarType::Byte,
                        pixel_stride_bytes: 5,
                        band_offset_bytes: band,
                        nodata,
                        scale: 1.0,
                        offset: 0.0,
                    };
                    let (mut ref_sum, mut ref_count, mut ref_min, mut ref_max) =
                        (0u64, 0usize, f64::INFINITY, f64::NEG_INFINITY);
                    for s in spans {
                        for col in s.start..s.end {
                            let (v, ok) = view.sample_normalized(s.row + row_off, col + col_off);
                            if ok {
                                ref_sum += v as u64;
                                ref_count += 1;
                                ref_min = ref_min.min(v);
                                ref_max = ref_max.max(v);
                            }
                        }
                    }
                    for &stats in stat_sets {
                        let recipe = Recipe::new(&Options {
                            statistics: Some(stats.iter().map(|s| (*s).to_string()).collect()),
                            ..Options::default()
                        });
                        let mut acc = Acc::new(&recipe);
                        reduce_typed_tile_into_offset(
                            &mut acc,
                            &view,
                            spans,
                            &[],
                            row_off,
                            col_off,
                            None,
                            &cancel,
                        )
                        .unwrap();
                        assert_eq!(
                            acc.count, ref_count,
                            "u8 {case_name} b={band} nd={nodata:?} {stats:?}"
                        );
                        if recipe.sum {
                            assert_eq!(acc.sum.value(), ref_sum as f64);
                        }
                        if recipe.min && ref_count > 0 {
                            assert_eq!(acc.min, ref_min);
                        }
                        if recipe.max && ref_count > 0 {
                            assert_eq!(acc.max, ref_max);
                        }
                    }
                }
            }
        }

        // 7-band tightly allocated pixel-interleaved f32 (like noise.tif), including NaN, +/-Inf,
        // and nodata across every band including the last band on the final pixel.
        let mut f32_buf = vec![0u8; width * height * 7 * 4];
        for r in 0..height {
            for c in 0..width {
                for b in 0..7 {
                    let idx = (r * width + c) * 7 + b;
                    let val: f32 = match (c + 3 * r + b * 11) % 29 {
                        0 => -65536.0,
                        1 => f32::NAN,
                        2 => f32::INFINITY,
                        3 => f32::NEG_INFINITY,
                        _ => (((idx as i32 * 131 - 5000) % 4096) as f32) / 16.0,
                    };
                    f32_buf[idx * 4..idx * 4 + 4].copy_from_slice(&val.to_le_bytes());
                }
            }
        }
        for &(case_name, row_off, col_off, ref spans) in span_cases {
            for band in 0..7 {
                for nodata in [None, Some(-65536.0)] {
                    let view = TypedBandView {
                        samples_le: &f32_buf,
                        mask: None,
                        width,
                        height,
                        scalar_type: RawScalarType::Float32,
                        pixel_stride_bytes: 7 * 4,
                        band_offset_bytes: band * 4,
                        nodata,
                        scale: 1.0,
                        offset: 0.0,
                    };
                    let (mut ref_sum, mut ref_count, mut ref_min, mut ref_max) =
                        (Sum::default(), 0usize, f64::INFINITY, f64::NEG_INFINITY);
                    for s in spans {
                        for col in s.start..s.end {
                            let (v, ok) = view.sample_normalized(s.row + row_off, col + col_off);
                            if ok {
                                ref_sum.add(v);
                                ref_count += 1;
                                ref_min = ref_min.min(v);
                                ref_max = ref_max.max(v);
                            }
                        }
                    }
                    for &stats in stat_sets {
                        let recipe = Recipe::new(&Options {
                            statistics: Some(stats.iter().map(|s| (*s).to_string()).collect()),
                            ..Options::default()
                        });
                        let mut acc = Acc::new(&recipe);
                        reduce_typed_tile_into_offset(
                            &mut acc,
                            &view,
                            spans,
                            &[],
                            row_off,
                            col_off,
                            None,
                            &cancel,
                        )
                        .unwrap();
                        assert_eq!(
                            acc.count, ref_count,
                            "f32 {case_name} b={band} nd={nodata:?} {stats:?}"
                        );
                        if recipe.sum {
                            let denom = ref_sum.value().abs().max(1.0);
                            assert!(
                                (acc.sum.value() - ref_sum.value()).abs() <= denom * 1e-13,
                                "f32 {case_name} sum mismatch: got {} ref {}",
                                acc.sum.value(),
                                ref_sum.value()
                            );
                        }
                        if recipe.min && ref_count > 0 {
                            assert_eq!(acc.min, ref_min);
                        }
                        if recipe.max && ref_count > 0 {
                            assert_eq!(acc.max, ref_max);
                        }
                    }
                    // Also test portable strided f32 directly on x86_64 so both implementations stay verified.
                    let port = reduce_f32_strided_spans_portable_nomask::<true, true, true>(
                        view.samples_le,
                        view.width,
                        view.pixel_stride_bytes,
                        view.band_offset_bytes,
                        spans,
                        row_off,
                        col_off,
                        exact_f32_nodata(nodata),
                        &cancel,
                    )
                    .unwrap();
                    assert_eq!(port.count, ref_count);
                    assert!(
                        (port.sum.value() - ref_sum.value()).abs()
                            <= ref_sum.value().abs().max(1.0) * 1e-13
                    );
                    if ref_count > 0 {
                        assert_eq!(port.min, ref_min);
                        assert_eq!(port.max, ref_max);
                    }
                }
            }
        }
    }
}
