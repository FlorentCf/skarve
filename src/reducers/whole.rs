//! The values of whole pixels. A zone can have millions of them, and only very few of these can be
//! a quantile, so they are not sorted.
use super::{Probability, Sample};
use crate::rounding::{add_hi, add_lo, mul_hi, mul_lo};
use anyhow::Result;
use std::mem::{replace, take};

/// So few values are looked at one by one.
const FEW: usize = 64;
/// So many values stay where they are when others are added.
const MANY: usize = 4096;
/// Room that is reserved for later values, at most.
pub(super) const MOST_ROOM: usize = 1 << 20;

/// The values of whole pixels in any order.
#[derive(Default)]
pub(crate) struct Whole {
    parts: Vec<Vec<f64>>,
    /// The part that grows.
    last: Vec<f64>,
    count: usize,
}

impl Whole {
    pub fn len(&self) -> usize {
        self.count
    }

    #[cfg(test)]
    pub(super) fn capacity(&self) -> usize {
        self.parts
            .iter()
            .map(Vec::capacity)
            .sum::<usize>()
            .saturating_add(self.last.capacity())
    }

    fn parts(&self) -> impl Iterator<Item = &[f64]> {
        let parts = self.parts.iter().chain([&self.last]);
        parts.map(|part| &part[..])
    }

    pub fn iter(&self) -> impl Iterator<Item = f64> {
        self.parts().flatten().copied()
    }

    fn has_room(&self, more: usize) -> bool {
        self.last.capacity() - self.last.len() >= more
    }

    /// Prepare for so many more values.
    pub fn reserve(&mut self, more: usize) -> Result<()> {
        if self.has_room(more) {
            return Ok(());
        }
        if self.last.len() < MANY {
            self.last.try_reserve(more)?;
            return Ok(());
        }
        if self.last.len().saturating_mul(2) < self.last.capacity() {
            self.last.shrink_to_fit();
        }
        let mut next = Vec::new();
        next.try_reserve_exact(more.max(self.count.min(MOST_ROOM)))?;
        self.parts.push(replace(&mut self.last, next));
        Ok(())
    }

    pub fn push(&mut self, values: &[f64]) -> Result<()> {
        self.reserve(values.len())?;
        self.count += values.len();
        // Both zeros are the same value.
        self.last.extend(values.iter().map(|value| value + 0.));
        Ok(())
    }

    pub fn append(&mut self, other: Self) -> Result<()> {
        for part in other.parts.into_iter().chain([other.last]) {
            if self.has_room(part.len()) || self.last.len().max(part.len()) < MANY {
                self.push(&part)?;
            } else {
                self.count += part.len();
                self.parts.push(replace(&mut self.last, part));
            }
        }
        Ok(())
    }

    /// Take all values.
    fn take(&mut self) -> Result<Vec<f64>> {
        let Self { parts, last, count } = take(self);
        if parts.is_empty() {
            return Ok(last);
        }
        let mut all = Vec::new();
        all.try_reserve_exact(count)?;
        for part in parts {
            all.extend_from_slice(&part);
        }
        all.extend_from_slice(&last);
        Ok(all)
    }
}

/// Some whole pixels with the same value.
fn sample(value: f64, count: usize) -> Sample {
    Sample {
        value,
        coverage: count as f64,
        weight: -1.,
    }
}

/// Values of which only some are where they would be if all were sorted.
struct PartlySorted<'a> {
    values: &'a mut [f64],
    /// Their places, in ascending order. No value before one of them is larger, and no value after
    /// it is smaller.
    known: Vec<usize>,
}

impl PartlySorted<'_> {
    /// Put the values that belong to these places there.
    fn sort_to(&mut self, places: &[usize]) {
        let is_new = |place: &usize| self.known.binary_search(place).is_err();
        let mut places: Vec<_> = places.iter().copied().filter(is_new).collect();
        places.sort_unstable();
        places.dedup();
        let (mut rest, mut start) = (&places[..], 0);
        for &end in self.known.iter().chain([&self.values.len()]) {
            let here = rest.partition_point(|&place| place < end);
            put(&mut self.values[start..end], start, &rest[..here]);
            (rest, start) = (&rest[here..], end + 1);
        }
        self.known.append(&mut places);
        self.known.sort_unstable();
    }
}

/// Put the values that belong to these places there. `start` is the place of the first value.
fn put(values: &mut [f64], start: usize, places: &[usize]) {
    let middle = places.len() / 2;
    let Some(&place) = places.get(middle) else {
        return;
    };
    let (below, _, above) = values.select_nth_unstable_by(place - start, f64::total_cmp);
    put(below, start, &places[..middle]);
    put(above, place + 1, &places[middle + 1..]);
}

/// Add whole pixels to `samples`. No quantile in `asked` changes when values that cannot be one
/// are put together, so this is done.
pub(super) fn add_candidates(
    whole: &mut Whole,
    asked: &[Probability],
    samples: &mut Vec<Sample>,
) -> Result<()> {
    let values = &mut whole.take()?[..];
    if values.len() <= FEW {
        samples.extend(values.iter().map(|&value| sample(value, 1)));
        return Ok(());
    }
    samples.sort_unstable_by(|a, b| a.value.total_cmp(&b.value));
    // What the first samples cover together, at least and at most.
    let mut covered = Vec::with_capacity(samples.len() + 1);
    let mut all = (0., 0.);
    covered.push(all);
    for sample in &*samples {
        all = (
            add_lo(all.0, sample.coverage),
            add_hi(all.1, sample.coverage),
        );
        covered.push(all);
    }
    let pixels = values.len() as f64;
    let total = (add_lo(pixels, all.0), add_hi(pixels, all.1));
    // More than what is lost when numbers of this size are rounded a few times.
    let margin = 2. + total.1 * 4. * f64::EPSILON;
    let end = values.len() - 1;
    // Between which places the quantile lies if the samples that are not larger cover this area,
    // at least and at most.
    let places = |p: &Probability, area: (f64, f64)| {
        let first = mul_lo(p.below, total.0) - area.1 - margin;
        let last = mul_hi(p.above, total.1) - area.0 + margin;
        ((first as usize).min(end), (last as usize).min(end))
    };
    let mut values = PartlySorted {
        values,
        known: vec![],
    };
    let mut ranges: Vec<_> = asked.iter().map(|p| places(p, (0., all.1))).collect();
    let mut widths = vec![usize::MAX; ranges.len()];
    // Each round needs half of the places or less, so there are never this many.
    for _ in 0..usize::BITS {
        let mut looks = vec![];
        for (&(first, last), width) in ranges.iter().zip(&mut widths) {
            let before = std::mem::replace(width, last - first);
            if *width > FEW {
                looks.extend([first, last]);
                // The ends tell the most, unless some samples stand for very many pixels.
                looks.extend((*width > before / 2).then_some(first + *width / 2));
            }
        }
        if looks.is_empty() {
            break;
        }
        values.sort_to(&looks);
        for place in looks {
            let value = values.values[place];
            let area = covered[samples.partition_point(|sample| sample.value <= value)];
            for (range, p) in ranges.iter_mut().zip(asked) {
                let (first, last) = places(p, area);
                range.0 = range.0.max(first.min(place));
                range.1 = range.1.min(last.max(place));
            }
        }
    }
    let ends: Vec<_> = (ranges.iter())
        .flat_map(|&(first, last)| [first, last])
        .collect();
    values.sort_to(&ends);

    let values = values.values;
    ranges.sort_unstable();
    let mut done = 0;
    for (first, last) in ranges {
        let first = first.max(done);
        if first > last {
            continue;
        }
        if first > done {
            samples.push(sample(values[first], first - done));
        }
        samples.extend(values[first..=last].iter().map(|&value| sample(value, 1)));
        done = last + 1;
    }
    if done < values.len() {
        let value = values[done.max(1) - 1];
        samples.push(sample(value, values.len() - done));
    }
    Ok(())
}

/// Add each distinct value once to `samples`, in ascending order, with the number of its pixels.
/// If there are only few pixels, they are added one by one.
pub(super) fn add_counts(whole: &mut Whole, samples: &mut Vec<Sample>) -> Result<()> {
    if whole.len() <= FEW {
        samples.extend(whole.take()?.into_iter().map(|value| sample(value, 1)));
        return Ok(());
    }
    if let Some((first, counts)) = count_integers(whole) {
        let counts = counts.iter().enumerate().filter(|(_, count)| **count > 0);
        samples.extend(counts.map(|(i, &count)| sample(first + i as f64, count as usize)));
        *whole = Whole::default();
        return Ok(());
    }
    let mut values = whole.take()?;
    values.sort_unstable_by(f64::total_cmp);
    let equal = values.chunk_by(|a, b| a == b);
    samples.extend(equal.map(|values| sample(values[0], values.len())));
    Ok(())
}

/// If all values are integers that are not far from each other, the smallest one, and how often it
/// and each of the next ones occur.
fn count_integers(whole: &Whole) -> Option<(f64, Vec<u32>)> {
    let most = (whole.len() * 2).max(256) as f64;
    let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
    for values in whole.parts().flat_map(|part| part.chunks(1024)) {
        let mut are_integers = true;
        for &value in values {
            are_integers &= f64::from(value as i32) == value;
            min = min.min(value);
            max = max.max(value);
        }
        if !are_integers || max - min >= most {
            return None;
        }
    }
    let len = (max - min) as usize + 1;
    let mut counts = Vec::new();
    if counts.try_reserve_exact(len).is_err() {
        return None;
    }
    counts.resize(len, 0);
    let first = min as i32;
    for &value in whole.parts().flatten() {
        counts[(value as i32 - first) as usize] += 1;
    }
    Some((min, counts))
}

/// Whether many values are equal, as far as a look at some of them can tell.
pub(super) fn has_equal_values(whole: &Whole) -> bool {
    const LOOKS: usize = 2048;
    if whole.len() < LOOKS {
        return false;
    }
    let mut random = 0x9E37_79B9_7F4A_7C15_u64;
    // Not at regular places, which can miss equal values that follow each other.
    let mut places: Vec<_> = (0..LOOKS)
        .map(|_| {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            (random % whole.len() as u64) as usize
        })
        .collect();
    places.sort_unstable();
    places.dedup();
    let mut some = Vec::with_capacity(places.len());
    let (mut places, mut start) = (places.into_iter().peekable(), 0);
    for part in whole.parts() {
        let end = start + part.len();
        while let Some(place) = places.next_if(|&place| place < end) {
            some.push(part[place - start]);
        }
        start = end;
    }
    some.sort_unstable_by(f64::total_cmp);
    // On average, 65,536 values that are equally frequent have 32 equal pairs.
    some.windows(2).filter(|pair| pair[0] == pair[1]).count() >= 8
}
