//! Mean and spread of many pixels at once.
use crate::{rounding::two_sum, vectors::wide_vectors};

/// The area of some pixels, the mean of their values, and the squares of the distances to it, each
/// times the area of its pixel, added up. Each has a second part, which is what the first one is
/// short of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Block {
    pub area: [f64; 2],
    pub mean: [f64; 2],
    pub squares: [f64; 2],
}

/// Sums that are computed side by side, and what these are short of.
struct Sums<const LANES: usize> {
    total: [f64; LANES],
    short: [f64; LANES],
}

impl<const LANES: usize> Sums<LANES> {
    const ZERO: Self = Self {
        total: [0.; LANES],
        short: [0.; LANES],
    };

    #[inline(always)]
    fn add(&mut self, lane: usize, value: f64) {
        let (total, short) = two_sum(self.total[lane], value);
        self.total[lane] = total;
        self.short[lane] += short;
    }

    #[inline(always)]
    fn all(&self) -> [f64; 2] {
        let (mut total, mut short) = (self.total[0], self.short[0]);
        for lane in 1..LANES {
            let (sum, error) = two_sum(total, self.total[lane]);
            total = sum;
            short += error + self.short[lane];
        }
        two_sum(total, short).into()
    }
}

/// What the first look at the pixels is for.
struct Extent<const LANES: usize> {
    min: [f64; LANES],
    max: [f64; LANES],
    area: Sums<LANES>,
    sum: Sums<LANES>,
}

impl<const LANES: usize> Extent<LANES> {
    #[inline(always)]
    fn add(&mut self, values: &[f64; LANES], areas: &[f64; LANES]) {
        for i in 0..LANES {
            let value = values[i];
            self.min[i] = if value < self.min[i] {
                value
            } else {
                self.min[i]
            };
            self.max[i] = if value > self.max[i] {
                value
            } else {
                self.max[i]
            };
            self.area.add(i, areas[i]);
            self.sum.add(i, value * areas[i]);
        }
    }
}

/// Distances to a number near the mean, each times the area of its pixel.
struct Distances<const LANES: usize> {
    near: f64,
    sum: Sums<LANES>,
    squares: Sums<LANES>,
}

impl<const LANES: usize> Distances<LANES> {
    #[inline(always)]
    fn add(&mut self, values: &[f64; LANES], areas: &[f64; LANES]) {
        for i in 0..LANES {
            let distance = values[i] - self.near;
            let part = distance * areas[i];
            self.sum.add(i, part);
            self.squares.add(i, part * distance);
        }
    }
}

/// Look at the pixels in groups of `LANES`. There must be at least one.
#[inline(always)]
fn add_groups<const LANES: usize>(values: &[f64], areas: &[f64]) -> Option<Block> {
    let (groups, rest) = values.as_chunks::<LANES>();
    let (group_areas, rest_areas) = areas.as_chunks::<LANES>();
    // The last group is filled up with pixels that have no area.
    let (mut last, mut last_areas) = ([values[0]; LANES], [0.; LANES]);
    last[..rest.len()].copy_from_slice(rest);
    last_areas[..rest.len()].copy_from_slice(rest_areas);

    let mut extent = Extent {
        min: [f64::INFINITY; LANES],
        max: [f64::NEG_INFINITY; LANES],
        area: Sums::ZERO,
        sum: Sums::ZERO,
    };
    for (values, areas) in groups.iter().zip(group_areas) {
        extent.add(values, areas);
    }
    if !rest.is_empty() {
        extent.add(&last, &last_areas);
    }
    let min = extent.min.into_iter().fold(f64::INFINITY, f64::min);
    let max = extent.max.into_iter().fold(f64::NEG_INFINITY, f64::max);
    let area = extent.area.all();
    let near = extent.sum.all()[0] / area[0];
    if !(near.is_finite() && min > -1e140 && max < 1e140) {
        return None;
    }
    if min == max {
        return Some(Block {
            area,
            mean: [min, 0.],
            squares: [0.; 2],
        });
    }
    if max - min < 1e-90 {
        return None;
    }

    let mut distances = Distances {
        near,
        sum: Sums::ZERO,
        squares: Sums::ZERO,
    };
    for (values, areas) in groups.iter().zip(group_areas) {
        distances.add(values, areas);
    }
    if !rest.is_empty() {
        distances.add(&last, &last_areas);
    }
    // `near` is not exactly the mean.
    let shift = distances.sum.all()[0] / area[0];
    let [squares, short] = distances.squares.all();
    let correction = shift * shift * area[0];
    // If the shift correction cancels a substantial fraction of `squares`, single-f64 rounding
    // in `shift`/`correction` can corrupt M2, erase true variance, or turn M2 negative (e.g. mixed
    // sliver boundary areas). Require `correction <= 0.25 * squares` so relative error stays O(u).
    if !(squares.is_finite()
        && correction.is_finite()
        && squares > 0.
        && !squares.is_subnormal()
        && correction <= squares * 0.25)
    {
        return None;
    }
    let (m2_hi, m2_lo) = two_sum(squares, -correction);
    let m2 = two_sum(m2_hi, m2_lo + short);
    if !(m2.0.is_finite() && m2.0 > 0. && !m2.0.is_subnormal()) {
        return None;
    }
    Some(Block {
        area,
        mean: two_sum(near, shift).into(),
        squares: m2.into(),
    })
}

wide_vectors! {
    fn add_many(values: &[f64], areas: &[f64], out: &mut Option<Block>) {
        *out = add_groups::<16>(values, areas);
    }
}

/// Look at some pixels, of which none has an area below 1e-100. The result is `None` if there are
/// none, or if their values are so large or so close to each other that it would not be exact.
pub(super) fn add_up(values: &[f64], areas: &[f64]) -> Option<Block> {
    if values.len() < 48 {
        return (!values.is_empty()).then(|| add_groups::<1>(values, areas))?;
    }
    let mut block = None;
    add_many(values, areas, &mut block);
    block
}
