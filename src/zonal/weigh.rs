//! What pixels weigh: the sum of their weights and of their weighted values, and the weight of each
//! distinct value. Only pixels count that have data and a weight above 0.
use super::tally::Values;
use crate::{
    coverage::{Cell, Span},
    model::{Sum, check_cancel},
    source::{RawScalarType, normalize_raw_sample},
    typed_reduce::{TypedBandView, read_row},
    vectors::wide_vectors,
};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

/// So many pixels of a row are handled at a time.
const CHUNK: usize = 256;
/// A sum is taken in so many parts, which the processor can add to at once.
const LANES: usize = 8;

/// The sums over some pixels.
#[derive(Clone, Copy, Default)]
pub(super) struct Sums {
    /// Of the weights.
    pub weights: Sum,
    /// Of the values, each times its weight.
    pub values: Sum,
}

/// Add up the weights of some pixels, and also their weighted values if that is needed.
pub(super) fn weigh(
    view: &TypedBandView<'_>,
    weights: &TypedBandView<'_>,
    spans: &[Span],
    cells: &[Cell],
    needs_values: bool,
    cancel: &AtomicBool,
) -> Result<Sums> {
    let (mut of_weights, mut of_values) = (Lanes::default(), Lanes::default());
    let mut chunk = Chunk::new();
    chunk.each(view, weights, spans, cancel, |values, weights| {
        add_all(weights, &mut of_weights);
        if needs_values {
            add_products(values, weights, &mut of_values);
        }
    })?;
    let mut sums = Sums {
        weights: of_weights.sum(),
        values: of_values.sum(),
    };
    each_cell(view, weights, cells, cancel, |value, weight| {
        sums.weights.add(weight);
        if needs_values {
            sums.values.add(value * weight);
        }
    })?;
    Ok(sums)
}

/// Pass the value of each partly covered pixel, and the covered part of its weight.
fn each_cell(
    view: &TypedBandView<'_>,
    weights: &TypedBandView<'_>,
    cells: &[Cell],
    cancel: &AtomicBool,
    mut visit: impl FnMut(f64, f64),
) -> Result<()> {
    for cells in cells.chunks(4096) {
        check_cancel(cancel)?;
        for cell in cells {
            let (value, exists) = view.sample_normalized(cell.row, cell.col);
            let (weight, has_weight) = weights.sample_normalized(cell.row, cell.col);
            if exists && has_weight && weight > 0. {
                visit(value, weight * cell.fraction);
            }
        }
    }
    Ok(())
}

/// The values and weights of some pixels in a row.
struct Chunk {
    values: [f64; CHUNK],
    weights: [f64; CHUNK],
}

impl Chunk {
    fn new() -> Self {
        Self {
            values: [0.; CHUNK],
            weights: [0.; CHUNK],
        }
    }

    /// Pass the values and weights of all pixels in some rows, a part of a row at a time. Both are
    /// 0 for pixels that do not count.
    fn each(
        &mut self,
        view: &TypedBandView<'_>,
        weights: &TypedBandView<'_>,
        spans: &[Span],
        cancel: &AtomicBool,
        mut visit: impl FnMut(&[f64], &[f64]),
    ) -> Result<()> {
        for spans in spans.chunks(64) {
            check_cancel(cancel)?;
            for span in spans {
                for start in (span.start..span.end).step_by(CHUNK) {
                    let count = CHUNK.min(span.end - start);
                    let (of_values, of_weights) =
                        (&mut self.values[..count], &mut self.weights[..count]);
                    read_row(view, span.row, start, of_values);
                    read_row(weights, span.row, start, of_weights);
                    keep_what_counts(of_values, of_weights);
                    visit(of_values, of_weights);
                }
            }
        }
        Ok(())
    }
}

wide_vectors! {
    /// Set the value and the weight of all pixels to 0 that miss one of them, or weigh nothing.
    fn keep_what_counts(values: &mut [f64], weights: &mut [f64]) {
        for (value, weight) in values.iter_mut().zip(weights) {
            let counts = !value.is_nan() & (*weight > 0.);
            *value = if counts { *value } else { 0. };
            *weight = if counts { *weight } else { 0. };
        }
    }
}

/// A sum in parts, with the rounding errors of each.
#[derive(Clone, Copy, Default)]
struct Lanes {
    sums: [f64; LANES],
    errors: [f64; LANES],
}

impl Lanes {
    /// Add one number to each part.
    #[inline(always)]
    fn add(&mut self, numbers: [f64; LANES]) {
        for i in 0..LANES {
            add_exactly(&mut self.sums[i], &mut self.errors[i], numbers[i]);
        }
    }

    fn sum(self) -> Sum {
        let mut sum = Sum::default();
        self.sums.into_iter().for_each(|part| sum.add(part));
        self.errors.into_iter().for_each(|error| sum.add(error));
        sum
    }
}

/// Add a number, and what is lost by that to `error`.
#[inline(always)]
fn add_exactly(sum: &mut f64, error: &mut f64, number: f64) {
    let after = *sum + number;
    let added = after - *sum;
    *error += (*sum - (after - added)) + (number - added);
    *sum = after;
}

wide_vectors! {
    fn add_all(numbers: &[f64], lanes: &mut Lanes) {
        let mut all = *lanes;
        let (whole, rest) = numbers.as_chunks::<LANES>();
        whole.iter().for_each(|numbers| all.add(*numbers));
        all.add(padded(rest));
        *lanes = all;
    }
}

wide_vectors! {
    fn add_products(a: &[f64], b: &[f64], lanes: &mut Lanes) {
        let mut all = *lanes;
        let ((a, rest_of_a), (b, rest_of_b)) = (a.as_chunks::<LANES>(), b.as_chunks::<LANES>());
        for (a, b) in a.iter().zip(b) {
            all.add(std::array::from_fn(|i| a[i] * b[i]));
        }
        let (a, b): ([f64; LANES], [f64; LANES]) = (padded(rest_of_a), padded(rest_of_b));
        all.add(std::array::from_fn(|i| a[i] * b[i]));
        *lanes = all;
    }
}

/// The last few numbers, with zeros behind them.
#[inline(always)]
fn padded(rest: &[f64]) -> [f64; LANES] {
    std::array::from_fn(|i| rest.get(i).copied().unwrap_or(0.))
}

/// Pixels that lie so many places apart in a row are added to the same sum of their value. So the
/// processor does not have to wait for one addition to start the next, if all have the same value.
const TURNS: usize = 4;

/// Adds up the weight of each distinct value. Keeps its memory for the next pixels.
#[derive(Default)]
pub(super) struct ByValue {
    /// The sums and their errors for values that are stored in one byte. All are 0 between uses.
    bytes: Option<Box<[[[f64; 256]; TURNS]; 2]>>,
    /// All other values, in the order in which they were seen.
    seen: Vec<Seen>,
    /// Where to look for a value: its position in `seen`, counted from 1.
    places: Vec<u32>,
}

#[derive(Clone, Copy)]
struct Seen {
    value: f64,
    sum: f64,
    error: f64,
    place: u32,
}

impl ByValue {
    /// Add the weight of each value among some pixels to a list, in any order. A value that is
    /// already in it can be there twice then.
    pub fn weigh(
        &mut self,
        view: &TypedBandView<'_>,
        weights: &TypedBandView<'_>,
        spans: &[Span],
        cells: &[Cell],
        out: &mut Values,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let done = if view.scalar_type.byte_width() == 1 && view.is_contiguous() {
            self.weigh_bytes(view, weights, spans, cells, out, cancel)
        } else {
            let mut chunk = Chunk::new();
            chunk
                .each(view, weights, spans, cancel, |values, weights| {
                    let pixels = values.iter().zip(weights);
                    pixels.for_each(|(value, weight)| self.add(*value, *weight));
                })
                .and_then(|()| {
                    each_cell(view, weights, cells, cancel, |value, weight| {
                        self.add(value, weight);
                    })
                })
        };
        for seen in self.seen.drain(..) {
            self.places[seen.place as usize] = 0;
            let mut sum = Sum::default();
            sum.add(seen.sum);
            sum.add(seen.error);
            out.push((seen.value, sum));
        }
        done
    }

    #[inline]
    fn add(&mut self, value: f64, weight: f64) {
        if weight == 0. {
            return;
        }
        // The two zeros are the same value.
        let value = value + 0.;
        let position = match self.seen.last() {
            Some(last) if last.value == value => self.seen.len() - 1,
            _ => self.position(value),
        };
        let seen = &mut self.seen[position];
        add_exactly(&mut seen.sum, &mut seen.error, weight);
    }

    /// Where a value is in `seen`. It is put there if it is new.
    fn position(&mut self, value: f64) -> usize {
        if self.places.len() < 2 * (self.seen.len() + 1) {
            self.places.clear();
            self.places
                .resize((4 * self.seen.len()).next_power_of_two().max(64), 0);
            for i in 0..self.seen.len() {
                let place = self.place(self.seen[i].value);
                self.places[place] = i as u32 + 1;
                self.seen[i].place = place as u32;
            }
        }
        let place = self.place(value);
        if self.places[place] == 0 {
            self.seen.push(Seen {
                value,
                sum: 0.,
                error: 0.,
                place: place as u32,
            });
            self.places[place] = self.seen.len() as u32;
        }
        self.places[place] as usize - 1
    }

    /// The place of a value, or an empty one for it.
    fn place(&self, value: f64) -> usize {
        // The upper bits of the product depend on all bits of the value.
        let mixed = (value.to_bits() ^ value.to_bits() >> 32).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut place = (mixed >> (64 - self.places.len().trailing_zeros())) as usize;
        while let Some(position) = (self.places[place] as usize).checked_sub(1)
            && self.seen[position].value != value
        {
            place = (place + 1) % self.places.len();
        }
        place
    }

    /// The same for values that are stored in one byte, one after the other.
    fn weigh_bytes(
        &mut self,
        view: &TypedBandView<'_>,
        weights: &TypedBandView<'_>,
        spans: &[Span],
        cells: &[Cell],
        out: &mut Values,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let new = || Box::new([[[0.; 256]; TURNS]; 2]);
        let [sums, errors] = &mut **self.bytes.get_or_insert_with(new);
        let mut add = |turn: usize, code: u8, weight: f64| {
            let code = usize::from(code);
            add_exactly(&mut sums[turn][code], &mut errors[turn][code], weight);
        };
        let mut chunk = [0.; CHUNK];
        let mut done = Ok(());
        for (i, span) in spans.iter().enumerate() {
            if i % 64 == 0 {
                done = check_cancel(cancel);
                if done.is_err() {
                    break;
                }
            }
            for start in (span.start..span.end).step_by(CHUNK) {
                let first = span.row * view.width + start;
                let codes = &view.samples_le[first..][..CHUNK.min(span.end - start)];
                let weights_here = &mut chunk[..codes.len()];
                read_row(weights, span.row, start, weights_here);
                if let Some(mask) = view.mask {
                    let pixels = weights_here.iter_mut().zip(&mask[first..]);
                    pixels.for_each(|(weight, &mask)| {
                        *weight = if mask == 0 { 0. } else { *weight };
                    });
                }
                for (i, (&code, &weight)) in codes.iter().zip(&*weights_here).enumerate() {
                    // Also not if it is NaN.
                    add(i % TURNS, code, if weight > 0. { weight } else { 0. });
                }
            }
        }
        if done.is_ok() {
            done = check_cancel(cancel);
        }
        for cell in cells.iter().filter(|_| done.is_ok()) {
            let pixel = cell.row * view.width + cell.col;
            let (weight, has_weight) = weights.sample_normalized(cell.row, cell.col);
            let exists = view.mask.is_none_or(|mask| mask[pixel] != 0);
            if exists && has_weight && weight > 0. {
                add(0, view.samples_le[pixel], weight * cell.fraction);
            }
        }
        for code in 0..256 {
            let parts: [f64; TURNS] = std::array::from_fn(|turn| sums[turn][code]);
            if parts == [0.; TURNS] {
                continue;
            }
            let mut sum = Sum::default();
            for turn in 0..TURNS {
                sum.add(std::mem::take(&mut sums[turn][code]));
                sum.add(std::mem::take(&mut errors[turn][code]));
            }
            let stored = match view.scalar_type {
                RawScalarType::Int8 => f64::from(code as u8 as i8),
                _ => code as f64,
            };
            let (value, exists) =
                normalize_raw_sample(stored, 255, view.nodata, view.scale, view.offset);
            if exists {
                out.push((value + 0., sum));
            }
        }
        done
    }
}
