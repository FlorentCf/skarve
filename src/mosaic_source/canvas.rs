//! A window of a mosaic that is put together from the pixels of several files.
use crate::{
    source::{RawBandMetadata, RawScalarType},
    typed_reduce::{TypedBandView, read_row},
};
use std::ops::Range;

/// How a band of the mosaic is stored on a canvas.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layer {
    pub scalar_type: RawScalarType,
    pub nodata: Option<f64>,
    pub scale: f64,
    pub offset: f64,
}

/// The values themselves, with a mask for the missing ones. This suits all files.
pub(super) const VALUES: Layer = Layer {
    scalar_type: RawScalarType::Float64,
    nodata: None,
    scale: 1.,
    offset: 0.,
};

impl Layer {
    pub fn of(band: &RawBandMetadata) -> Self {
        Self {
            scalar_type: band.scalar_type,
            nodata: band.nodata_f64_bits.map(f64::from_bits),
            scale: f64::from_bits(band.scale_f64_bits),
            offset: f64::from_bits(band.offset_f64_bits),
        }
    }

    /// Whether the same stored number has the same value.
    pub fn is_like(&self, other: &Self) -> bool {
        self.scalar_type == other.scalar_type
            && (self.scale, self.offset) == (other.scale, other.offset)
    }

    pub fn has_same_nodata(&self, other: &Self) -> bool {
        match (self.nodata, other.nodata) {
            (Some(a), Some(b)) => a == b || a.is_nan() && b.is_nan(),
            (a, b) => a.is_none() && b.is_none(),
        }
    }

    /// Whether all pixels are there, unless there is a mask.
    pub fn is_complete(&self) -> bool {
        let is_float = matches!(
            self.scalar_type,
            RawScalarType::Float32 | RawScalarType::Float64
        );
        self.nodata.is_none() && !is_float
    }
}

fn layer_of(view: &TypedBandView<'_>) -> Layer {
    Layer {
        scalar_type: view.scalar_type,
        nodata: view.nodata,
        scale: view.scale,
        offset: view.offset,
    }
}

/// Whether some of the numbers are missing, see [`read_row`].
fn has_gaps(row: &[f64]) -> bool {
    row.iter()
        .fold(false, |found, value| found | value.is_nan())
}

/// Whether pixels are missing in `[x, y, width, height]` of a band.
pub(super) fn is_missing_some(view: &TypedBandView<'_>, [x, y, width, height]: [usize; 4]) -> bool {
    if view.mask.is_none() && layer_of(view).is_complete() {
        return false;
    }
    let mut row = vec![0.; width];
    (y..y + height).any(|y| {
        read_row(view, y, x, &mut row);
        has_gaps(&row)
    })
}

/// Some bands of a window. Pixels that no file has are missing.
#[derive(Default)]
pub(super) struct Canvas {
    width: usize,
    height: usize,
    bands: Vec<Band>,
    /// Values of the pixels in a row that are there, and of the new ones.
    rows: [Vec<f64>; 2],
    /// Samples and mask of a row with repeated pixels, for each band.
    repeated: Vec<[Vec<u8>; 2]>,
}

struct Band {
    layer: Layer,
    samples: Vec<u8>,
    mask: Vec<u8>,
}

impl Band {
    fn view(&self, width: usize, height: usize) -> TypedBandView<'_> {
        TypedBandView {
            samples_le: &self.samples,
            mask: Some(&self.mask),
            width,
            height,
            scalar_type: self.layer.scalar_type,
            pixel_stride_bytes: self.layer.scalar_type.byte_width(),
            band_offset_bytes: 0,
            nodata: self.layer.nodata,
            scale: self.layer.scale,
            offset: self.layer.offset,
        }
    }
}

/// The pixels in each row of `[x, y, width, height]`, if there are so many `columns`.
fn rows_in(
    [x, y, width, height]: [usize; 4],
    columns: usize,
) -> impl Iterator<Item = Range<usize>> {
    (y..y + height).map(move |y| y * columns + x..y * columns + x + width)
}

impl Canvas {
    /// Begin with a window whose `area`, `[x, y, width, height]`, is empty. Nobody looks at the
    /// other pixels.
    pub fn clear(
        &mut self,
        [width, height]: [usize; 2],
        area: [usize; 4],
        layers: impl Iterator<Item = Layer>,
    ) {
        (self.width, self.height) = (width, height);
        let mut old = std::mem::take(&mut self.bands).into_iter();
        for layer in layers {
            let (mut samples, mut mask) = old
                .next()
                .map_or_else(Default::default, |band| (band.samples, band.mask));
            samples.resize(width * height * layer.scalar_type.byte_width(), 0);
            mask.resize(width * height, 0);
            for row in rows_in(area, width) {
                mask[row].fill(0);
            }
            self.bands.push(Band {
                layer,
                samples,
                mask,
            });
        }
    }

    /// The bands. If no pixel of a band is missing in the `area`, it has no mask.
    pub fn views(&self, area: [usize; 4]) -> Vec<TypedBandView<'_>> {
        let is_missing_some = |mask: &[u8]| {
            let mut rows = rows_in(area, self.width);
            rows.any(|row| mask[row].contains(&0))
        };
        let view = |band| {
            let view = Band::view(band, self.width, self.height);
            TypedBandView {
                mask: view.mask.filter(|mask| is_missing_some(mask)),
                ..view
            }
        };
        self.bands.iter().map(view).collect()
    }

    /// Memory for all bands.
    pub fn bytes(&self) -> usize {
        let bytes = |band: &Band| band.samples.capacity() + band.mask.capacity();
        self.bands.iter().map(bytes).sum()
    }

    /// The samples and the mask of each band.
    pub fn into_bands(self) -> impl Iterator<Item = (Vec<u8>, Vec<u8>)> {
        self.bands.into_iter().map(|band| (band.samples, band.mask))
    }

    /// Whether pixels are missing in `[x, y, width, height]`.
    pub fn is_missing_some(&self, area: [usize; 4]) -> bool {
        let mut bands = self.bands.iter();
        bands.any(|band| is_missing_some(&band.view(self.width, self.height), area))
    }

    /// Add the pixels that are still missing in the area `to`. They begin at a column and row of
    /// `views`. The area `is_new` if no other file has pixels there.
    pub fn paint(
        &mut self,
        views: &[TypedBandView<'_>],
        [from_x, from_y]: [usize; 2],
        [to_x, to_y, width, height]: [usize; 4],
        is_new: bool,
    ) {
        assert_eq!(views.len(), self.bands.len());
        for row in &mut self.rows {
            row.resize(row.len().max(width), 0.);
        }
        let [there, new] = &mut self.rows;
        let (there, new) = (&mut there[..width], &mut new[..width]);
        for (band, view) in self.bands.iter_mut().zip(views) {
            let bytes = band.layer.scalar_type.byte_width();
            let is_like = band.layer.is_like(&layer_of(view));
            // Its missing pixels would look like others here.
            let is_marked = view.nodata.is_some() && !band.layer.has_same_nodata(&layer_of(view));
            for y in 0..height {
                if !is_new {
                    read_row(&band.view(self.width, self.height), to_y + y, to_x, there);
                    if !has_gaps(there) {
                        continue;
                    }
                }
                if !(is_new && is_like && !is_marked) {
                    read_row(view, from_y + y, from_x, new);
                }
                let first = (to_y + y) * self.width + to_x;
                let samples = &mut band.samples[first * bytes..][..width * bytes];
                let mask = &mut band.mask[first..][..width];
                let from = (from_y + y) * view.width + from_x;
                if is_new && is_like {
                    copy_row(view, from, samples);
                    match view.mask {
                        Some(from_mask) => mask.copy_from_slice(&from_mask[from..][..width]),
                        None => mask.fill(255),
                    }
                    if is_marked {
                        for (mask, value) in mask.iter_mut().zip(&*new) {
                            *mask = if value.is_nan() { 0 } else { *mask };
                        }
                    }
                    continue;
                }
                let sample = |i: usize| {
                    let place = (from + i) * view.pixel_stride_bytes + view.band_offset_bytes;
                    &view.samples_le[place..][..bytes]
                };
                for i in 0..width {
                    if new[i].is_nan() || !is_new && !there[i].is_nan() {
                        continue;
                    }
                    let to = &mut samples[i * bytes..][..bytes];
                    if is_like {
                        to.copy_from_slice(sample(i));
                    } else {
                        to.copy_from_slice(&new[i].to_le_bytes());
                    }
                    mask[i] = 255;
                }
            }
        }
    }
}

impl Canvas {
    /// Like [`paint`](Self::paint), but each pixel of `views` has so many columns and rows on the
    /// canvas. Some of those of the first pixel come before the area.
    pub fn paint_enlarged(
        &mut self,
        views: &[TypedBandView<'_>],
        [from_x, from_y]: [usize; 2],
        [factor, before]: [[usize; 2]; 2],
        [to_x, to_y, width, height]: [usize; 4],
        is_new: bool,
    ) {
        if factor == [1; 2] {
            return self.paint(views, [from_x, from_y], [to_x, to_y, width, height], is_new);
        }
        let mut memory = std::mem::take(&mut self.repeated);
        memory.resize_with(views.len(), Default::default);
        let mut done = 0;
        while done < height {
            let row = (before[1] + done) / factor[1];
            let next = ((row + 1) * factor[1] - before[1]).min(height);
            let views: Vec<_> = (views.iter().zip(&mut memory))
                .map(|(view, memory)| {
                    let first = (from_y + row) * view.width + from_x;
                    repeat_pixels(view, first, [factor[0], before[0]], width, memory)
                })
                .collect();
            for y in done..next {
                self.paint(&views, [0, 0], [to_x, to_y + y, width, 1], is_new);
            }
            done = next;
        }
        self.repeated = memory;
    }
}

/// A row of `width` columns in which each pixel has so many of them, from the pixel `first` on. It
/// begins after some of those of the first pixel.
fn repeat_pixels<'a>(
    view: &TypedBandView<'_>,
    first: usize,
    [factor, before]: [usize; 2],
    width: usize,
    [samples, mask]: &'a mut [Vec<u8>; 2],
) -> TypedBandView<'a> {
    let bytes = view.scalar_type.byte_width();
    samples.resize(width * bytes, 0);
    mask.resize(width, 0);
    let (mut pixel, mut begin) = (first, 0);
    while begin < width {
        let end = ((pixel - first + 1) * factor - before).min(width);
        let place = pixel * view.pixel_stride_bytes + view.band_offset_bytes;
        let sample = &view.samples_le[place..][..bytes];
        for to in samples[begin * bytes..end * bytes].chunks_exact_mut(bytes) {
            to.copy_from_slice(sample);
        }
        if let Some(from) = view.mask {
            mask[begin..end].fill(from[pixel]);
        }
        (pixel, begin) = (pixel + 1, end);
    }
    TypedBandView {
        samples_le: samples,
        mask: view.mask.map(|_| &mask[..]),
        width,
        height: 1,
        scalar_type: view.scalar_type,
        pixel_stride_bytes: bytes,
        band_offset_bytes: 0,
        nodata: view.nodata,
        scale: view.scale,
        offset: view.offset,
    }
}

/// Copy samples that follow each other from the pixel `first` on.
fn copy_row(view: &TypedBandView<'_>, first: usize, to: &mut [u8]) {
    fn copy<const N: usize>(from: &[u8], step: usize, to: &mut [u8]) {
        let pixels = from.chunks(step);
        for (to, from) in to.as_chunks_mut::<N>().0.iter_mut().zip(pixels) {
            to.copy_from_slice(&from[..N]);
        }
    }
    let step = view.pixel_stride_bytes;
    let from = &view.samples_le[first * step + view.band_offset_bytes..];
    match view.scalar_type.byte_width() {
        bytes if bytes == step => to.copy_from_slice(&from[..to.len()]),
        1 => copy::<1>(from, step, to),
        2 => copy::<2>(from, step, to),
        4 => copy::<4>(from, step, to),
        _ => copy::<8>(from, step, to),
    }
}
