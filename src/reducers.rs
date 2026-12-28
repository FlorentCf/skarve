//! Explicit central-moment and bounded exact-distribution reducers.
//! Geometry supplies unchanged positive native-cell fractions. These reducers
//! neither infer a mask nor reconstruct joint fields from marginal summaries.
use crate::{
    aggregate::{Options, Recipe},
    model::{Sum, check_cancel},
    rounding::{add_hi, add_lo, mul_hi, mul_lo, two_sum},
};
use anyhow::{Result, ensure};
use num_bigint::{BigInt, BigUint};
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use serde::Serialize;
use std::sync::{Arc, atomic::AtomicBool};

mod blocks;
#[cfg(test)]
mod tests;
mod whole;
pub(crate) use whole::Whole;

pub const DEFAULT_QUANTILE_SAMPLES: usize = 65_536;
pub const MAX_QUANTILE_SAMPLES: usize = 1_000_000;

#[derive(Clone, Copy, Default)]
struct Mean {
    hi: f64,
    lo: f64,
}
impl Mean {
    fn add(self, rhs: Self) -> Self {
        let (s, e) = two_sum(self.hi, rhs.hi);
        let (hi, lo) = two_sum(s, e + self.lo + rhs.lo);
        Self { hi, lo }
    }
    fn sub(self, rhs: Self) -> Self {
        self.add(Self {
            hi: -rhs.hi,
            lo: -rhs.lo,
        })
    }
    fn scale(self, factor: f64) -> Self {
        let hi = self.hi * factor;
        let lo = self.hi.mul_add(factor, -hi) + self.lo * factor;
        let (hi, lo) = two_sum(hi, lo);
        Self { hi, lo }
    }
    fn value(self) -> f64 {
        self.hi + self.lo
    }
    fn finite(self) -> bool {
        self.hi.is_finite() && self.lo.is_finite()
    }
}

/// Rare exact central states are capped independently of the number of cells.
/// State operands have <=8192-bit numerators/denominators; the fixed central
/// merge expression has bounded intermediate products. No raw-square subtraction.
const MOMENT_INTEGER_BITS: u64 = 8192;
const MOMENT_TRANSIENT_BYTES: usize = 512 * 1024;
const MOMENT_RETAINED_BYTES: usize = 16 * 1024;
#[derive(Clone, Default)]
struct ExactMoments {
    weight: BigRational,
    mean: BigRational,
    m2: BigRational,
}
/// A requested fraction from 0 to 1. It counts as the shortest decimal number that gives it: `0.1`
/// is a tenth, and not the slightly larger binary number.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Probability {
    pub value: f64,
    /// Binary numbers just below and above the decimal one, or `value` itself if that is exact.
    pub below: f64,
    pub above: f64,
}
impl Probability {
    pub const HALF: Self = Self {
        value: 0.5,
        below: 0.5,
        above: 0.5,
    };
    pub fn new(value: f64) -> Self {
        let mut p = Self {
            value,
            below: value,
            above: value,
        };
        if p.exact() != rational(value) {
            (p.below, p.above) = (value.next_down(), value.next_up());
        }
        p
    }
    fn exact(self) -> BigRational {
        let text = format!("{:e}", self.value);
        let (digits, exponent) = text.split_once('e').expect("the format has an exponent");
        let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
        let exponent: i32 = exponent.parse().expect("an exponent is a number");
        let digits: BigInt = (format!("{whole}{decimals}").parse()).expect("digits are a number");
        let shift = decimals.len() as i32 - exponent;
        let scale = BigInt::from(10u8).pow(shift.unsigned_abs());
        if shift > 0 {
            BigRational::new(digits, scale)
        } else {
            BigRational::from_integer(digits * scale)
        }
    }
}
fn rational(x: f64) -> BigRational {
    BigRational::from_float(x).expect("finite central state")
}
fn rational_sum(s: Sum) -> BigRational {
    let p = s.parts();
    rational(p[0]) + rational(p[1])
}
impl ExactMoments {
    fn compact(self) -> Self {
        // Rebuild from the bounded normalized digits. This prevents retained
        // BigInts inheriting spare capacity from larger intermediate products.
        fn value(q: &BigRational) -> BigRational {
            let (ns, nb) = q.numer().to_bytes_le();
            let (ds, db) = q.denom().to_bytes_le();
            BigRational::new_raw(
                BigInt::from_bytes_le(ns, &nb),
                BigInt::from_bytes_le(ds, &db),
            )
        }
        Self {
            weight: value(&self.weight),
            mean: value(&self.mean),
            m2: value(&self.m2),
        }
    }
    fn validate(&self) -> Result<()> {
        ensure!(
            self.weight >= BigRational::zero() && self.m2 >= BigRational::zero(),
            "invalid exact central state"
        );
        for state in [&self.weight, &self.mean, &self.m2] {
            ensure!(
                state.numer().bits() <= MOMENT_INTEGER_BITS
                    && state.denom().bits() <= MOMENT_INTEGER_BITS,
                "exact central moment integer budget exceeded"
            );
        }
        Ok(())
    }
    fn merge(&mut self, rhs: &Self) -> Result<()> {
        if rhs.weight.is_zero() {
            return Ok(());
        }
        if self.weight.is_zero() {
            rhs.validate()?;
            *self = rhs.clone().compact();
            return Ok(());
        }
        let total = &self.weight + &rhs.weight;
        let delta = &rhs.mean - &self.mean;
        let mean = &self.mean + &delta * &rhs.weight / &total;
        let m2 = &self.m2 + &rhs.m2 + &delta * &delta * &self.weight * &rhs.weight / &total;
        let candidate = Self {
            weight: total,
            mean,
            m2,
        };
        candidate.validate()?;
        *self = candidate.compact();
        Ok(())
    }
    fn stddev(&self) -> Result<Option<f64>> {
        if self.weight.is_zero() {
            return Ok(None);
        }
        if self.m2.is_zero() {
            return Ok(Some(0.));
        }
        let q = &self.m2 / &self.weight;
        // Normalize the exact squared quantity by an even power of two.
        // Only the bounded mantissa is rounded before sqrt; neither a huge
        // variance nor a subnormal variance must be materialized as f64.
        let numerator = q.numer();
        let denominator = q.denom();
        let mut exponent = numerator.bits() as i64 - denominator.bits() as i64;
        let below = if exponent >= 0 {
            numerator < &(denominator << exponent as usize)
        } else {
            &(numerator << (-exponent) as usize) < denominator
        };
        if below {
            exponent -= 1;
        }
        let scale_exponent = exponent.div_euclid(2).clamp(-1074, 1023) as i32;
        let shift = 2 * scale_exponent;
        let normalized = if shift >= 0 {
            q / BigRational::from_integer(BigInt::from(1u8) << shift as usize)
        } else {
            q * BigRational::from_integer(BigInt::from(1u8) << (-shift) as usize)
        };
        let mantissa = normalized
            .to_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| anyhow::anyhow!("nonfinite population standard deviation"))?;
        let scale = if scale_exponent >= -1022 {
            f64::from_bits(((scale_exponent + 1023) as u64) << 52)
        } else {
            f64::from_bits(1u64 << (scale_exponent + 1074))
        };
        let value = mantissa.sqrt() * scale;
        ensure!(value.is_finite(), "nonfinite population standard deviation");
        ensure!(
            value > 0.,
            "positive standard deviation is below binary64 range"
        );
        Ok(Some(value))
    }
    fn variance(&self) -> Result<Option<f64>> {
        if self.weight.is_zero() {
            return Ok(None);
        }
        let exact = &self.m2 / &self.weight;
        let value = exact
            .to_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| anyhow::anyhow!("nonfinite population variance"))?;
        ensure!(
            exact.is_zero() || value > 0.,
            "positive variance is below binary64 range"
        );
        Ok(Some(value))
    }
}

/// Weights and central M2 use a common power-of-two scale. Scaling does not
/// change M2/W and prevents uniformly tiny positive coverage losing variance.
#[derive(Clone, Default)]
struct Moments {
    scale: f64,
    weight: Sum,
    mean: Mean,
    m2: Sum,
    exact: Option<ExactMoments>,
}
fn power_scale(x: f64) -> f64 {
    let bits = x.to_bits();
    let exponent = bits & (0x7ffu64 << 52);
    if exponent != 0 {
        f64::from_bits(exponent)
    } else {
        f64::from_bits(1u64 << (63 - bits.leading_zeros()))
    }
}
fn scaled_sum(s: Sum, factor: f64) -> Result<Sum> {
    let p = s.parts();
    let scaled = Sum::from_parts([p[0] * factor, p[1] * factor])?;
    ensure!(
        s.value() == 0. || scaled.value() > 0.,
        "positive moment state is below binary64 range after rescaling"
    );
    if scaled.value().is_subnormal() && factor != 1. {
        ensure!(
            rational_sum(s) * rational(factor) == rational_sum(scaled),
            "moment rescaling loses precision below binary64 normal range"
        );
    }
    Ok(scaled)
}
impl Moments {
    #[cfg(test)]
    fn floats(&self) -> [f64; 3] {
        let exact = self.as_exact().unwrap();
        [exact.weight, exact.mean, exact.m2].map(|part| part.to_f64().unwrap())
    }
    fn as_exact(&self) -> Result<ExactMoments> {
        if let Some(state) = &self.exact {
            return Ok(state.clone());
        }
        if self.scale == 0. {
            return Ok(ExactMoments::default());
        }
        let scale = rational(self.scale);
        let state = ExactMoments {
            weight: rational_sum(self.weight) * &scale,
            mean: rational(self.mean.hi) + rational(self.mean.lo),
            m2: rational_sum(self.m2) * scale,
        };
        state.validate()?;
        Ok(state)
    }
    fn merge_exact(&mut self, rhs: &ExactMoments) -> Result<()> {
        let mut state = self.as_exact()?;
        state.merge(rhs)?;
        self.exact = Some(state);
        Ok(())
    }
    fn sample_product(&mut self, value: f64, fraction: f64, weight: f64) -> Result<()> {
        if weight == 0. {
            return Ok(());
        }
        let effective = fraction * weight;
        if self.exact.is_some()
            || effective == 0.
            || !effective.is_finite()
            || (effective.is_subnormal()
                && rational(fraction) * rational(weight) != rational(effective))
        {
            return self.merge_exact(&ExactMoments {
                weight: rational(fraction) * rational(weight),
                mean: rational(value),
                m2: BigRational::zero(),
            });
        }
        self.sample(value, effective)
    }
    pub(crate) fn add_constant_unit_run(&mut self, value: f64, count: u64) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        ensure!(value.is_finite(), "invalid moment input");
        if self.exact.is_some() || count > (1u64 << 53) {
            return self.merge_exact(&ExactMoments {
                weight: BigRational::from_integer(BigInt::from(count)),
                mean: rational(value),
                m2: BigRational::zero(),
            });
        }
        let w = count as f64;
        let scale = power_scale(w);
        let mut state = Self {
            scale,
            mean: Mean { hi: value, lo: 0. },
            ..Self::default()
        };
        state.weight.add(w / scale);
        self.merge(&state)
    }

    /// Add the values of whole pixels.
    fn add_whole(&mut self, values: &[f64]) -> Result<()> {
        const ONES: [f64; 1024] = [1.; 1024];
        let mut blocks = values.chunks(ONES.len());
        blocks.try_for_each(|values| self.add_block(values, &ONES[..values.len()]))
    }

    /// Add the values of pixels of which these fractions are covered.
    fn add_block(&mut self, values: &[f64], fractions: &[f64]) -> Result<()> {
        let are_usual = self.exact.is_none() && fractions.iter().all(|&part| part >= 1e-100);
        let block = are_usual.then(|| blocks::add_up(values, fractions));
        let Some(block) = block.flatten() else {
            let mut pixels = values.iter().zip(fractions);
            return pixels.try_for_each(|(&value, &fraction)| self.sample(value, fraction));
        };
        let scale = power_scale(block.area[0]);
        let [hi, lo] = block.mean;
        self.merge(&Self {
            scale,
            weight: Sum::from_parts(block.area.map(|part| part / scale))?,
            mean: Mean { hi, lo },
            m2: Sum::from_parts(block.squares.map(|part| part / scale))?,
            exact: None,
        })
    }

    fn sample(&mut self, value: f64, weight: f64) -> Result<()> {
        ensure!(
            value.is_finite() && weight.is_finite() && weight >= 0.,
            "invalid moment input"
        );
        if weight == 0. {
            return Ok(());
        }
        if self.exact.is_some() {
            return self.merge_exact(&ExactMoments {
                weight: rational(weight),
                mean: rational(value),
                m2: BigRational::zero(),
            });
        }
        let scale = power_scale(weight);
        let mut state = Self {
            scale,
            mean: Mean { hi: value, lo: 0. },
            ..Self::default()
        };
        state.weight.add(weight / scale);
        self.merge(&state)
    }
    fn merge(&mut self, rhs: &Self) -> Result<()> {
        if self.exact.is_some() || rhs.exact.is_some() {
            return self.merge_exact(&rhs.as_exact()?);
        }
        // The floating implementation commits only after all guards pass.
        // A failed intermediate therefore leaves a convertible prior state.
        if self.merge_float(rhs).is_err() {
            self.merge_exact(&rhs.as_exact()?)?;
        }
        Ok(())
    }
    fn merge_float(&mut self, rhs: &Self) -> Result<()> {
        if rhs.scale == 0. {
            return Ok(());
        }
        if self.scale == 0. {
            let m2 = rhs.m2.value();
            ensure!(m2.is_finite() && m2 >= 0., "invalid central moment state");
            *self = rhs.clone();
            return Ok(());
        }
        let scale = self.scale.max(rhs.scale);
        let mut wa = scaled_sum(self.weight, self.scale / scale)?;
        let wb = scaled_sum(rhs.weight, rhs.scale / scale)?;
        let a = wa.value();
        let b = wb.value();
        ensure!(
            a > 0. && b > 0.,
            "moment weight ratio is below binary64 range"
        );
        let mut m2 = scaled_sum(self.m2, self.scale / scale)?;
        m2.merge(scaled_sum(rhs.m2, rhs.scale / scale)?);
        wa.merge(wb);
        let total = wa.value();
        ensure!(total.is_finite() && total > 0., "nonfinite moment weight");
        let delta = rhs.mean.sub(self.mean);
        let d = delta.value();
        let ratio = b / total;
        ensure!(
            ratio > 0. && delta.finite(),
            "moment displacement or weight ratio exceeds binary64 range"
        );
        let mean = self.mean.add(delta.scale(ratio));
        let factor = if a < b {
            a * (b / total)
        } else {
            b * (a / total)
        };
        let cross_root = d * factor.sqrt();
        let cross = cross_root * cross_root;
        ensure!(
            mean.finite() && cross.is_finite(),
            "nonfinite central moment arithmetic"
        );
        ensure!(
            d == 0. || cross > 0.,
            "positive central moment is below binary64 range"
        );
        ensure!(
            !cross.is_subnormal(),
            "subnormal central term requires bounded rational arithmetic"
        );
        m2.add(cross);
        ensure!(
            m2.value().is_finite() && m2.value() >= 0.,
            "invalid central moment state"
        );
        *self = Self {
            scale,
            weight: wa,
            mean,
            m2,
            exact: None,
        };
        Ok(())
    }
    fn stddev(&self) -> Result<Option<f64>> {
        if let Some(state) = &self.exact {
            return state.stddev();
        }
        if self.scale == 0. {
            return Ok(None);
        }
        if self.m2.value() == 0. {
            return Ok(Some(0.));
        }
        let variance = self.m2.value() / self.weight.value();
        if variance > 0. && variance.is_normal() {
            return Ok(Some(variance.sqrt()));
        }
        self.as_exact()?.stddev()
    }
    fn variance(&self) -> Result<Option<f64>> {
        if let Some(state) = &self.exact {
            return state.variance();
        }
        if self.scale == 0. {
            return Ok(None);
        }
        let v = self.m2.value() / self.weight.value();
        ensure!(v.is_finite() && v >= 0., "nonfinite population variance");
        ensure!(
            self.m2.value() == 0. || v > 0.,
            "positive variance is below binary64 range"
        );
        Ok(Some(v))
    }
}

/// Exact integer mass in units of 1 (`whole` interior cells) plus 2^-1074 (`frac`
/// boundary fractional cells). Separating `whole: u128` eliminates heap `BigUint`
/// allocation on every interior span pixel while remaining bit-exact.
#[derive(Clone, Default)]
pub(crate) struct CoverageMass {
    pub(crate) whole: u128,
    pub(crate) frac: BigUint,
}
impl CoverageMass {
    #[inline]
    fn add(&mut self, f: f64) -> Result<()> {
        ensure!(
            f.is_finite() && f > 0. && f <= 1.,
            "invalid categorical coverage"
        );
        if f == 1.0 {
            self.whole = self
                .whole
                .checked_add(1)
                .ok_or_else(|| anyhow::anyhow!("categorical support budget exceeded"))?;
            return Ok(());
        }
        let bits = f.to_bits();
        let exponent = (bits >> 52) as usize;
        let fraction = bits & ((1u64 << 52) - 1);
        let term = if exponent == 0 {
            BigUint::from(fraction)
        } else {
            BigUint::from(fraction | (1u64 << 52)) << (exponent - 1)
        };
        self.frac += term;
        ensure!(
            self.frac.bits() <= 1152,
            "categorical support budget exceeded"
        );
        Ok(())
    }
    #[inline]
    fn add_count(&mut self, count: u64) -> Result<()> {
        self.whole = self
            .whole
            .checked_add(count as u128)
            .ok_or_else(|| anyhow::anyhow!("categorical support budget exceeded"))?;
        Ok(())
    }
    pub(crate) fn total_units_2m1074(&self) -> Result<BigUint> {
        let mut total = if self.whole == 0 {
            self.frac.clone()
        } else {
            (BigUint::from(self.whole) << 1074) + &self.frac
        };
        ensure!(total.bits() <= 1152, "categorical support budget exceeded");
        let _ = &mut total;
        Ok(total)
    }
    fn value_from_units(units: &BigUint) -> Result<f64> {
        BigRational::new(BigInt::from(units.clone()), BigInt::from(1u8) << 1074)
            .to_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| anyhow::anyhow!("nonfinite categorical support"))
    }
}

#[derive(Clone)]
pub(crate) struct Categories {
    pub(crate) domain: Vec<f64>,
    pub(crate) support: Vec<CoverageMass>,
}
#[derive(Serialize)]
pub struct CategoryResult {
    pub values: Vec<f64>,
    pub covered_cell_equivalents: Vec<f64>,
    pub fractions: Vec<Option<f64>>,
    pub tie_rule: &'static str,
}
impl Categories {
    #[inline]
    fn add(&mut self, value: f64, f: f64) -> Result<()> {
        let value = if value == 0. { 0. } else { value };
        let index = self
            .domain
            .binary_search_by(|v| v.total_cmp(&value))
            .map_err(|_| anyhow::anyhow!("valid value {value} is outside category_values"))?;
        self.support[index].add(f)
    }
    #[inline]
    fn add_count(&mut self, value: f64, count: u64) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        let value = if value == 0. { 0. } else { value };
        let index = self
            .domain
            .binary_search_by(|v| v.total_cmp(&value))
            .map_err(|_| anyhow::anyhow!("valid value {value} is outside category_values"))?;
        self.support[index].add_count(count)
    }
    fn merge(&mut self, rhs: &Self) -> Result<()> {
        ensure!(self.domain == rhs.domain, "categorical domains differ");
        for (a, b) in self.support.iter_mut().zip(&rhs.support) {
            a.whole = a
                .whole
                .checked_add(b.whole)
                .ok_or_else(|| anyhow::anyhow!("categorical support budget exceeded"))?;
            if !b.frac.is_zero() {
                a.frac += &b.frac;
            }
            let check_bits = if a.whole == 0 {
                a.frac.bits()
            } else {
                1074 + (128 - a.whole.leading_zeros() as u64)
            };
            ensure!(check_bits <= 1153, "categorical support budget exceeded");
        }
        Ok(())
    }
    fn finish(self) -> Result<(CategoryResult, Option<f64>, usize)> {
        let mut units = Vec::with_capacity(self.support.len());
        let mut total = BigUint::zero();
        for s in &self.support {
            let u = s.total_units_2m1074()?;
            total += &u;
            units.push(u);
        }
        let mut majority = None;
        let mut best = BigUint::zero();
        let mut variety = 0;
        let mut counts = Vec::with_capacity(self.domain.len());
        let mut fractions = Vec::with_capacity(self.domain.len());
        for (&value, u) in self.domain.iter().zip(&units) {
            if !u.is_zero() {
                variety += 1;
                if *u > best {
                    best = u.clone();
                    majority = Some(value);
                }
            }
            counts.push(CoverageMass::value_from_units(u)?);
            fractions.push(if total.is_zero() {
                None
            } else {
                Some(
                    BigRational::new(BigInt::from(u.clone()), BigInt::from(total.clone()))
                        .to_f64()
                        .ok_or_else(|| anyhow::anyhow!("categorical fraction conversion failed"))?,
                )
            });
        }
        Ok((
            CategoryResult {
                values: self.domain,
                covered_cell_equivalents: counts,
                fractions,
                tie_rule: "smallest_numeric_value",
            },
            majority,
            variety,
        ))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub(crate) value: f64,
    pub(crate) coverage: f64,
    pub(crate) weight: f64,
}
impl Sample {
    /// By value, and those with the same value so that whole pixels come first.
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        let is_partial = |sample: &Self| sample.coverage.fract() != 0.;
        (self.value.total_cmp(&other.value)).then_with(|| is_partial(self).cmp(&is_partial(other)))
    }

    /// Add another one to this if both are whole pixels with the same value.
    fn join(&mut self, other: &Self) -> bool {
        let sum = self.coverage + other.coverage;
        let can_join = self.value.to_bits() == other.value.to_bits()
            && self.coverage.fract() == 0.
            && other.coverage.fract() == 0.
            && sum <= (1_u64 << 53) as f64;
        if can_join {
            self.coverage = sum;
        }
        can_join
    }
}
#[derive(Serialize)]
pub struct QuantileResult {
    pub probabilities: Vec<f64>,
    pub values: Vec<Option<f64>>,
    pub method: &'static str,
    pub weighting: &'static str,
    pub exact_rank: bool,
}

#[derive(Serialize)]
pub struct MomentDiagnostics {
    pub arithmetic: &'static str,
    pub unweighted_rational_fallback: bool,
    pub weighted_rational_fallback: bool,
    pub max_retained_integer_bits: u64,
}
#[derive(Default, Serialize)]
pub struct ReducerResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub moment_diagnostics: Option<MomentDiagnostics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variance: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stddev: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_variance: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_stddev: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub categories: Option<CategoryResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub majority: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variety: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub median: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantiles: Option<QuantileResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_median: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weighted_quantiles: Option<QuantileResult>,
    /// Every distinct value in ascending order, with its area.
    #[serde(skip)]
    pub(crate) classes: Vec<(f64, f64)>,
    #[serde(skip)]
    pub(crate) class_majority: Option<f64>,
    #[serde(skip)]
    pub(crate) class_minority: Option<f64>,
}

/// Values in `(above, through]` that pruning reduced to a count.
///
/// Ranks outside the span stay exact. A quantile inside it would not be, so
/// [`Reducers::finish`] rejects it instead of returning it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UncertainSpan {
    above: f64,
    through: f64,
}

/// So many samples or values of whole pixels are held before equal ones are put together. Whole
/// pixels and other samples are counted on their own.
const AUTO_COMPACT_SAMPLES: usize = 131_072;
/// Most samples of a zone after equal ones were put together, if the caller sets no other limit.
/// Up to an eighth more are held until that is done again.
const AUTO_MAX_DISTINCT_SAMPLES: usize = 8_388_608;

pub(crate) struct Reducers {
    pub(crate) recipe: Arc<Recipe>,
    moments: Option<Moments>,
    weighted_moments: Option<Moments>,
    pub(crate) categories: Option<Categories>,
    /// The values of whole pixels without weights.
    whole: Whole,
    /// Look for equal values once there are so many of these.
    combine_at: usize,
    /// All other pixels, and values that several whole pixels have.
    pub(crate) samples: Vec<Sample>,
    /// Compact again once this many samples are held, so that sorting stays amortized.
    compact_at: usize,
    /// How many different values there may be if the caller sets no limit.
    most: usize,
    pub(crate) uncertain_spans: Vec<UncertainSpan>,
    pub(crate) explicit_sample_count: usize,
    pub(crate) error: Option<String>,
}
impl Reducers {
    pub(crate) fn retained_bytes(options: &Options, samples: usize) -> Result<usize> {
        let categories = options.category_values.as_ref().map_or(0, Vec::len);
        let samples = if options.needs_quantiles() {
            samples
        } else {
            0
        };
        let moment_count =
            usize::from(options.wants_new("variance") || options.wants_new("stddev"))
                + usize::from(
                    options.wants_new("weighted_variance") || options.wants_new("weighted_stddev"),
                );
        categories
            .checked_mul(512)
            .and_then(|n| n.checked_add(moment_count * MOMENT_RETAINED_BYTES))
            .and_then(|n| {
                samples
                    .checked_mul(std::mem::size_of::<Sample>())
                    .and_then(|q| n.checked_add(q))
            })
            .and_then(|n| n.checked_add(4096))
            .ok_or_else(|| anyhow::anyhow!("reducer memory estimate overflow"))
    }
    pub(crate) fn transient_bytes(options: &Options) -> usize {
        let moments = options.wants_new("variance")
            || options.wants_new("stddev")
            || options.wants_new("weighted_variance")
            || options.wants_new("weighted_stddev");
        4096 + if moments { MOMENT_TRANSIENT_BYTES } else { 0 }
            + if options.needs_quantiles() {
                128 * 1024
            } else {
                0
            }
    }
    pub(crate) fn new(recipe: &Arc<Recipe>) -> Self {
        let options = &recipe.options;
        Self {
            recipe: Arc::clone(recipe),
            moments: recipe.moments.then(Moments::default),
            weighted_moments: recipe.weighted_moments.then(Moments::default),
            categories: options.category_values.as_ref().map(|values| Categories {
                domain: values
                    .iter()
                    .map(|&x| if x == 0. { 0. } else { x })
                    .collect(),
                support: vec![CoverageMass::default(); values.len()],
            }),
            whole: Whole::default(),
            combine_at: AUTO_COMPACT_SAMPLES,
            samples: vec![],
            compact_at: AUTO_COMPACT_SAMPLES,
            most: AUTO_MAX_DISTINCT_SAMPLES,
            uncertain_spans: vec![],
            explicit_sample_count: 0,
            error: None,
        }
    }
    pub(crate) fn export_moments_exact(
        &self,
    ) -> Result<(
        Option<(Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>,
        Option<(Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>,
    )> {
        fn pack(m: &Moments) -> Result<(Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)> {
            let ex = m.as_exact()?;
            let (_, wn) = ex.weight.numer().to_bytes_le();
            let (_, wd) = ex.weight.denom().to_bytes_le();
            let (ms, mn) = ex.mean.numer().to_bytes_le();
            let (_, md) = ex.mean.denom().to_bytes_le();
            let (_, qn) = ex.m2.numer().to_bytes_le();
            let (_, qd) = ex.m2.denom().to_bytes_le();
            let sign = match ms {
                num_bigint::Sign::Minus => -1i8,
                num_bigint::Sign::NoSign => 0i8,
                num_bigint::Sign::Plus => 1i8,
            };
            Ok((wn, wd, sign, mn, md, qn, qd))
        }
        let u = match &self.moments {
            Some(m) => Some(pack(m)?),
            None => None,
        };
        let w = match &self.weighted_moments {
            Some(m) => Some(pack(m)?),
            None => None,
        };
        Ok((u, w))
    }
    pub(crate) fn import_moments_exact(
        &mut self,
        unweighted: Option<(Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>,
        weighted: Option<(Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>)>,
    ) -> Result<()> {
        fn unpack(
            t: (Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>),
        ) -> Result<ExactMoments> {
            let (wn, wd, sign, mn, md, qn, qd) = t;
            let s = match sign {
                -1 => num_bigint::Sign::Minus,
                0 => num_bigint::Sign::NoSign,
                1 => num_bigint::Sign::Plus,
                _ => anyhow::bail!("invalid exact moment sign"),
            };
            let wd_bi = BigInt::from_bytes_le(num_bigint::Sign::Plus, &wd);
            let md_bi = BigInt::from_bytes_le(num_bigint::Sign::Plus, &md);
            let qd_bi = BigInt::from_bytes_le(num_bigint::Sign::Plus, &qd);
            ensure!(
                !wd_bi.is_zero() && !md_bi.is_zero() && !qd_bi.is_zero(),
                "zero denominator in partial moments"
            );
            let weight =
                BigRational::new(BigInt::from_bytes_le(num_bigint::Sign::Plus, &wn), wd_bi);
            let mean = if s == num_bigint::Sign::NoSign {
                BigRational::zero()
            } else {
                BigRational::new(BigInt::from_bytes_le(s, &mn), md_bi)
            };
            let m2 = BigRational::new(BigInt::from_bytes_le(num_bigint::Sign::Plus, &qn), qd_bi);
            let ex = ExactMoments { weight, mean, m2 };
            ex.validate()?;
            Ok(ex)
        }
        if let (Some(dst), Some(src)) = (&mut self.moments, unweighted) {
            let ex = unpack(src)?;
            dst.merge_exact(&ex)?;
        }
        if let (Some(dst), Some(src)) = (&mut self.weighted_moments, weighted) {
            let ex = unpack(src)?;
            dst.merge_exact(&ex)?;
        }
        Ok(())
    }
    pub(crate) fn check_error(&self) -> Result<()> {
        if let Some(error) = &self.error {
            anyhow::bail!("{error}");
        }
        Ok(())
    }
    /// Exact lossless collapse of duplicate-value integer-coverage unweighted samples
    /// (`c1 + c2 <= 2^53` is bit-exact in binary64 and BigRational). Keeps discrete
    /// `u8`/`i8`/`u16`/`i16` and plateau rasters in O(|distinct|) memory regardless
    /// of total pixel count!
    pub(crate) fn compact_unweighted_samples(&mut self) {
        if self.recipe.weighted_quantiles {
            // Weighted samples are never combined, so don't try again on every push.
            self.compact_at = usize::MAX;
            return;
        }
        if self.samples.len() < 2 {
            return;
        }
        // This is fast if most samples are sorted already.
        self.samples.sort_by(Sample::order);
        let mut write = 0usize;
        for read in 1..self.samples.len() {
            let cur = self.samples[read];
            if !self.samples[write].join(&cur) {
                write += 1;
                if write != read {
                    self.samples[write] = cur;
                }
            }
        }
        self.samples.truncate(write + 1);
        self.compact_at = (2 * self.samples.len()).max(AUTO_COMPACT_SAMPLES);
    }

    #[inline]
    pub(crate) fn push_quantile_sample(
        &mut self,
        value: f64,
        coverage: f64,
        weight: Option<f64>,
    ) -> Result<()> {
        if let Some(limit) = self.recipe.options.quantile_max_samples {
            // Explicit caller sample budget: enforce per-sample count strictly.
            let add_n = if coverage > 1.0 && coverage.fract() == 0.0 {
                coverage as usize
            } else {
                1
            };
            ensure!(
                self.explicit_sample_count
                    .checked_add(add_n)
                    .is_some_and(|n| n <= limit),
                "exact quantile sample budget exceeded ({limit})"
            );
            self.explicit_sample_count += add_n;
            if self.samples.len() == self.samples.capacity() {
                // A large limit can also apply to a zone with just one pixel.
                let chunk = self.samples.len().clamp(64, 4096);
                self.samples.try_reserve_exact(
                    (limit.saturating_sub(self.samples.len())).clamp(1, chunk),
                )?;
            }
        } else {
            // Default automatic mode: compact exact integer-mass duplicates before growing.
            if self.samples.len() >= self.compact_at {
                self.compact_unweighted_samples();
            }
            if !self.has_room(1) {
                self.settle()?;
            }
            if self.samples.len() == self.samples.capacity() {
                let grow = self.samples.len().clamp(64, 65_536);
                self.samples.try_reserve(grow)?;
            }
        }
        self.samples.push(Sample {
            value: if value == 0. { 0. } else { value },
            coverage,
            weight: weight.unwrap_or(-1.),
        });
        Ok(())
    }

    /// How many samples and whole pixels are held.
    fn held(&self) -> usize {
        self.samples.len() + self.whole.len()
    }

    fn has_room(&self, more: usize) -> bool {
        self.held().saturating_add(more) <= self.most.saturating_add(self.most / 8)
    }

    /// Fails if a zone has too many different values, given how many it has.
    fn check_count(&self, count: usize) -> Result<()> {
        let most = self.most;
        ensure!(
            count <= most || !self.recipe.classes,
            "a zone has more than {most} different values, which is too many for a statistic like \
             the majority or the variety"
        );
        ensure!(
            count <= most,
            "exact quantile sample budget exceeded ({most})"
        );
        Ok(())
    }

    /// Put all equal values together. Fails if there are too many different ones, which does not
    /// depend on the order in which they were added.
    fn settle(&mut self) -> Result<()> {
        self.count_whole()?;
        self.compact_unweighted_samples();
        self.check_count(self.samples.len())
    }

    /// Prepare for so many more values of whole pixels.
    fn make_room(&mut self, more: usize) -> Result<()> {
        if self.recipe.options.quantile_max_samples.is_some() {
            return Ok(());
        }
        if !self.has_room(more) {
            self.settle()?;
        } else if self.whole.len() + more > self.combine_at {
            if whole::has_equal_values(&self.whole) {
                self.count_whole()?;
                self.compact_unweighted_samples();
            }
            self.combine_at = AUTO_COMPACT_SAMPLES
                .max(2 * self.whole.len())
                .max(2 * self.samples.len());
        }
        Ok(())
    }

    /// Turn the values of whole pixels into samples.
    pub(crate) fn count_whole(&mut self) -> Result<()> {
        whole::add_counts(&mut self.whole, &mut self.samples)
    }

    /// The value and the area of each pixel, or of several pixels together.
    pub(crate) fn areas(&self) -> impl Iterator<Item = (f64, f64)> {
        let samples = self.samples.iter().map(|s| (s.value, s.coverage));
        samples.chain(self.whole.iter().map(|value| (value, 1.)))
    }

    /// Fast bulk accumulation for `count` unweighted interior (`fraction == 1.0`) pixels
    /// carrying the exact same decoded finite `value` (e.g. `u8`/`i8`/`u16` span histograms
    /// or constant SKV summary nodes).
    pub(crate) fn add_unweighted_count(&mut self, value: f64, count: u64) {
        if count == 0 || self.error.is_some() {
            return;
        }
        if let Err(err) = self.try_add_unweighted_count(value, count) {
            self.error = Some(err.to_string());
        }
    }

    fn try_add_unweighted_count(&mut self, value: f64, count: u64) -> Result<()> {
        ensure!(
            value.is_finite() && count <= (1u64 << 53),
            "invalid reducer contribution"
        );
        if let Some(m) = &mut self.moments {
            m.add_constant_unit_run(value, count)?;
        }
        if let Some(c) = &mut self.categories {
            c.add_count(value, count)?;
        }
        if self.recipe.quantiles {
            self.push_quantile_sample(value, count as f64, None)?;
        }
        Ok(())
    }

    /// Prepare for up to so many whole pixels without weights.
    pub(crate) fn reserve_whole(&mut self, count: usize) -> Result<()> {
        if self.recipe.quantiles {
            let limit = self.recipe.options.quantile_max_samples;
            let most = limit.unwrap_or(usize::MAX).min(whole::MOST_ROOM);
            self.whole.reserve(count.min(most))?;
        }
        Ok(())
    }

    /// Fast bulk accumulation for a contiguous slice of finite unit-weight (`fraction == 1.0`)
    /// unweighted samples (used by `typed_reduce.rs` for interior spans).
    pub(crate) fn add_unweighted_unit_slice(&mut self, values: &[f64]) {
        if values.is_empty() || self.error.is_some() {
            return;
        }
        if let Err(err) = self.try_add_unweighted_unit_slice(values) {
            self.error = Some(err.to_string());
        }
    }

    fn try_add_unweighted_unit_slice(&mut self, values: &[f64]) -> Result<()> {
        if let Some(m) = &mut self.moments {
            m.add_whole(values)?;
        }
        if let Some(c) = &mut self.categories {
            for &v in values {
                c.add_count(v, 1)?;
            }
        }
        if self.recipe.quantiles {
            self.push_whole(values)?;
        }
        Ok(())
    }

    /// Keep the values of whole pixels for the quantiles.
    pub(crate) fn push_whole(&mut self, values: &[f64]) -> Result<()> {
        if let Some(limit) = self.recipe.options.quantile_max_samples {
            self.explicit_sample_count += values.len();
            ensure!(
                self.explicit_sample_count <= limit,
                "exact quantile sample budget exceeded ({limit})"
            );
        }
        self.make_room(values.len())?;
        self.whole.push(values)
    }

    /// Record an exact integer count of pruned interior pixels known strictly to lie
    /// at or below `representative_value <= x_lo` (or at or above `representative_value >= x_hi`)
    /// during spatial order-statistic summary/radix pruning.
    pub(crate) fn push_pruned_quantile_mass(
        &mut self,
        representative_value: f64,
        count: u64,
    ) -> Result<()> {
        if count == 0 {
            return Ok(());
        }
        ensure!(
            representative_value.is_finite() && count <= (1u64 << 53),
            "invalid pruned quantile mass"
        );
        self.push_quantile_sample(representative_value, count as f64, None)
    }

    /// Add whole pixels that only count for the quantiles, without a limit of their number. They
    /// have to be the last ones.
    pub(crate) fn push_quantile_values(&mut self, values: Whole) -> Result<()> {
        self.most = usize::MAX;
        self.whole.append(values)
    }

    /// Fail if a quantile is above `above` and not above `through`, where some pixels were only
    /// counted.
    pub(crate) fn mark_uncertain(&mut self, above: f64, through: f64) {
        self.uncertain_spans.push(UncertainSpan { above, through });
    }

    /// Record `count` pruned pixels known only by their exact minimum and maximum.
    pub(crate) fn push_pruned_quantile_block(
        &mut self,
        min: f64,
        max: f64,
        count: u64,
    ) -> Result<()> {
        if count < 2 || min == max {
            return self.push_pruned_quantile_mass(min, count);
        }
        self.push_pruned_quantile_mass(min, 1)?;
        self.push_pruned_quantile_mass(max, count - 1)?;
        self.mark_uncertain(min, max);
        Ok(())
    }

    /// Fail closed if a quantile lies where pruning kept only a count. This does not rely on the
    /// code that decided what to prune.
    fn certify_unweighted(
        &self,
        probabilities: &[Probability],
        values: &[Option<f64>],
    ) -> Result<()> {
        for (p, value) in probabilities.iter().map(|p| p.value).zip(values) {
            // Pruned blocks keep their extrema, so the overall minimum and maximum are exact.
            let Some(v) = value.filter(|_| p > 0. && p < 1.) else {
                continue;
            };
            ensure!(
                !self
                    .uncertain_spans
                    .iter()
                    .any(|s| s.above < v && v <= s.through),
                "exact quantile certification failed: probability {p} selected a pruned value"
            );
        }
        Ok(())
    }

    /// Add partly covered pixels without weights.
    pub(crate) fn add_cells(&mut self, values: &[f64], fractions: &[f64]) {
        if self.error.is_none() {
            if let Err(error) = self.try_add_cells(values, fractions) {
                self.error = Some(error.to_string());
            }
        }
    }

    fn try_add_cells(&mut self, values: &[f64], fractions: &[f64]) -> Result<()> {
        ensure!(
            values.iter().all(|value| value.is_finite())
                && fractions.iter().all(|&part| part > 0. && part <= 1.),
            "invalid reducer contribution"
        );
        if let Some(moments) = &mut self.moments {
            moments.add_block(values, fractions)?;
        }
        for (&value, &fraction) in values.iter().zip(fractions) {
            if let Some(categories) = &mut self.categories {
                categories.add(value, fraction)?;
            }
            if self.recipe.quantiles {
                self.push_quantile_sample(value, fraction, None)?;
            }
        }
        Ok(())
    }

    pub(crate) fn cell(&mut self, value: f64, fraction: f64, weight: Option<f64>) {
        if self.error.is_none() {
            if let Err(error) = self.try_cell(value, fraction, weight) {
                self.error = Some(error.to_string());
            }
        }
    }
    fn try_cell(&mut self, value: f64, fraction: f64, weight: Option<f64>) -> Result<()> {
        ensure!(
            value.is_finite() && fraction.is_finite() && fraction > 0. && fraction <= 1.,
            "invalid reducer contribution"
        );
        if let Some(m) = &mut self.moments {
            m.sample(value, fraction)?;
        }
        if let Some(c) = &mut self.categories {
            c.add(value, fraction)?;
        }
        let weight = weight.filter(|w| w.is_finite() && *w >= 0.);
        if let (Some(m), Some(w)) = (&mut self.weighted_moments, weight) {
            m.sample_product(value, fraction, w)?;
        }
        if self.recipe.quantiles || self.recipe.weighted_quantiles && weight.is_some_and(|w| w > 0.)
        {
            self.push_quantile_sample(value, fraction, weight)?;
        }
        Ok(())
    }
    pub(crate) fn merge(&mut self, mut rhs: Self) -> Result<()> {
        if let Some(error) = self.error.as_ref().or(rhs.error.as_ref()) {
            anyhow::bail!("{error}");
        }
        ensure!(
            self.recipe.same_as(&rhs.recipe),
            "reducer configurations differ"
        );
        if let (Some(a), Some(b)) = (&mut self.moments, rhs.moments.take()) {
            a.merge(&b)?;
        }
        if let (Some(a), Some(b)) = (&mut self.weighted_moments, rhs.weighted_moments.take()) {
            a.merge(&b)?;
        }
        if let (Some(a), Some(b)) = (&mut self.categories, rhs.categories.take()) {
            a.merge(&b)?;
        }
        self.uncertain_spans.append(&mut rhs.uncertain_spans);
        if !rhs.samples.is_empty() || rhs.whole.len() > 0 {
            if let Some(limit) = self.recipe.options.quantile_max_samples {
                let total = self
                    .explicit_sample_count
                    .checked_add(rhs.explicit_sample_count)
                    .ok_or_else(|| anyhow::anyhow!("quantile sample count overflow"))?;
                ensure!(
                    total <= limit,
                    "exact quantile sample budget exceeded on merge"
                );
                self.explicit_sample_count = total;
            } else if !self.has_room(rhs.held()) {
                self.settle()?;
                rhs.settle()?;
                self.join_equal(&mut rhs.samples);
                self.check_count(self.samples.len() + rhs.samples.len())?;
            } else if self.samples.len() + rhs.samples.len() >= self.compact_at {
                self.compact_unweighted_samples();
                rhs.compact_unweighted_samples();
            }
            self.samples.try_reserve(rhs.samples.len())?;
            self.samples.append(&mut rhs.samples);
            self.make_room(rhs.whole.len())?;
            self.whole.append(rhs.whole)?;
        }
        Ok(())
    }

    /// Add samples to those that are held with the same values, and leave the others. Both have to
    /// be in order.
    fn join_equal(&mut self, others: &mut Vec<Sample>) {
        if self.recipe.weighted_quantiles {
            return;
        }
        let mut own = self.samples.iter_mut().peekable();
        others.retain(|other| {
            while own.next_if(|own| own.order(other).is_lt()).is_some() {}
            !own.peek_mut().is_some_and(|own| own.join(other))
        });
    }

    fn quantiles_exact(
        &self,
        probabilities: &[Probability],
        weighted: bool,
        cancel: &AtomicBool,
    ) -> Result<Vec<Option<f64>>> {
        let mass = |s: &Sample| -> Option<BigRational> {
            if weighted && s.weight <= 0. {
                return None;
            }
            let f = BigRational::from_float(s.coverage)?;
            Some(if weighted {
                f * BigRational::from_float(s.weight)?
            } else {
                f
            })
        };
        let mut total = BigRational::zero();
        for (i, sample) in self.samples.iter().enumerate() {
            if i % 1024 == 0 {
                check_cancel(cancel)?;
            }
            if let Some(weight) = mass(sample) {
                total += weight;
            }
        }
        if total.is_zero() {
            return Ok(vec![None; probabilities.len()]);
        }
        let thresholds: Vec<_> = probabilities.iter().map(|p| p.exact() * &total).collect();
        let mut results = vec![None; probabilities.len()];
        let mut cumulative = BigRational::zero();
        for (n, sample) in self.samples.iter().enumerate() {
            if n % 1024 == 0 {
                check_cancel(cancel)?;
            }
            let Some(weight) = mass(sample) else {
                continue;
            };
            cumulative += weight;
            for (i, threshold) in thresholds.iter().enumerate() {
                if results[i].is_none() && cumulative >= *threshold {
                    results[i] = Some(sample.value);
                }
            }
        }
        ensure!(
            results.iter().all(Option::is_some),
            "exact quantile rank not found"
        );
        Ok(results)
    }
    fn quantiles(
        &self,
        probabilities: &[Probability],
        weighted: bool,
        cancel: &AtomicBool,
    ) -> Result<Vec<Option<f64>>> {
        #[inline]
        fn sample_bounds(s: &Sample, weighted: bool) -> Option<(f64, f64)> {
            if weighted {
                if s.weight <= 0. {
                    return None;
                }
                Some((mul_lo(s.coverage, s.weight), mul_hi(s.coverage, s.weight)))
            } else {
                Some((s.coverage, s.coverage))
            }
        }

        // Pass 1: rigorous IEEE-754 interval enclosure [total_lo, total_hi] of exact sum.
        let mut total_lo = 0.0_f64;
        let mut total_hi = 0.0_f64;
        let mut first_active: Option<f64> = None;
        let mut last_active: Option<f64> = None;
        for (i, sample) in self.samples.iter().enumerate() {
            if i % 4096 == 0 {
                check_cancel(cancel)?;
            }
            let Some((w_lo, w_hi)) = sample_bounds(sample, weighted) else {
                continue;
            };
            if first_active.is_none() {
                first_active = Some(sample.value);
            }
            last_active = Some(sample.value);
            total_lo = add_lo(total_lo, w_lo);
            total_hi = add_hi(total_hi, w_hi);
        }
        let (Some(first_val), Some(last_val)) = (first_active, last_active) else {
            return Ok(vec![None; probabilities.len()]);
        };
        if !total_hi.is_finite() || !total_lo.is_finite() {
            return self.quantiles_exact(probabilities, weighted, cancel);
        }

        let mut results: Vec<Option<f64>> = vec![None; probabilities.len()];
        let mut thresh_lo = vec![0.0_f64; probabilities.len()];
        let mut thresh_hi = vec![0.0_f64; probabilities.len()];
        let mut need_scan = false;
        for (i, p) in probabilities.iter().enumerate() {
            if p.value == 0. {
                results[i] = Some(first_val);
            } else if p.value == 1. {
                results[i] = Some(last_val);
            } else {
                let lo = mul_lo(p.below, total_lo);
                let hi = mul_hi(p.above, total_hi);
                if !lo.is_finite() || !hi.is_finite() {
                    return self.quantiles_exact(probabilities, weighted, cancel);
                }
                thresh_lo[i] = lo;
                thresh_hi[i] = hi;
                need_scan = true;
            }
        }
        if !need_scan {
            return Ok(results);
        }

        // Pass 2: interval-certified scan. Because samples are sorted ascending by
        // value, the exact crossing index k* is guaranteed to lie in
        // [first_possible, first_certain]. Whenever both endpoints carry the exact
        // same sample value, that value is mathematically identical to BigRational.
        let mut first_possible: Vec<Option<f64>> = vec![None; probabilities.len()];
        let mut first_certain: Vec<Option<f64>> = vec![None; probabilities.len()];
        let mut cum_lo = 0.0_f64;
        let mut cum_hi = 0.0_f64;
        for (n, sample) in self.samples.iter().enumerate() {
            if n % 4096 == 0 {
                check_cancel(cancel)?;
            }
            let Some((w_lo, w_hi)) = sample_bounds(sample, weighted) else {
                continue;
            };
            cum_lo = add_lo(cum_lo, w_lo);
            cum_hi = add_hi(cum_hi, w_hi);
            if !cum_hi.is_finite() {
                return self.quantiles_exact(probabilities, weighted, cancel);
            }
            for i in 0..probabilities.len() {
                if results[i].is_some() || cum_hi < thresh_lo[i] {
                    continue;
                }
                // Whole pixels often add up to a threshold exactly. As long as nothing was
                // rounded, one comparison settles that.
                if total_lo == total_hi && cum_hi < thresh_hi[i] {
                    if rational(cum_hi) >= probabilities[i].exact() * rational(total_hi) {
                        results[i] = Some(sample.value);
                    }
                    continue;
                }
                if first_possible[i].is_none() {
                    first_possible[i] = Some(sample.value);
                }
                if first_certain[i].is_none() && cum_lo >= thresh_hi[i] {
                    first_certain[i] = Some(sample.value);
                }
            }
        }

        let mut ambiguous_indices = Vec::new();
        let mut ambiguous_probs = Vec::new();
        for i in 0..probabilities.len() {
            if results[i].is_some() {
                continue;
            }
            match (first_possible[i], first_certain[i]) {
                (Some(a), Some(b)) if a.to_bits() == b.to_bits() => {
                    results[i] = Some(a);
                }
                _ => {
                    ambiguous_indices.push(i);
                    ambiguous_probs.push(probabilities[i]);
                }
            }
        }
        if !ambiguous_probs.is_empty() {
            let exact = self.quantiles_exact(&ambiguous_probs, weighted, cancel)?;
            for (idx, val) in ambiguous_indices.into_iter().zip(exact) {
                results[idx] = val;
            }
        }
        ensure!(
            results.iter().all(Option::is_some),
            "exact quantile rank not found"
        );
        Ok(results)
    }
    pub(crate) fn finish(mut self, cancel: &AtomicBool) -> Result<ReducerResult> {
        check_cancel(cancel)?;
        if let Some(error) = &self.error {
            anyhow::bail!("{error}");
        }
        let mut out = ReducerResult::default();
        if self.moments.is_some() || self.weighted_moments.is_some() {
            out.moment_diagnostics = Some(MomentDiagnostics {
                arithmetic: "compensated_f64_with_bounded_rational_fallback",
                unweighted_rational_fallback: self
                    .moments
                    .as_ref()
                    .is_some_and(|m| m.exact.is_some()),
                weighted_rational_fallback: self
                    .weighted_moments
                    .as_ref()
                    .is_some_and(|m| m.exact.is_some()),
                max_retained_integer_bits: MOMENT_INTEGER_BITS,
            });
        }
        if let Some(m) = &self.moments {
            if self.recipe.options.wants_new("variance") {
                out.variance = Some(m.variance()?);
            }
            if self.recipe.options.wants_new("stddev") {
                out.stddev = Some(m.stddev()?);
            }
        }
        if let Some(m) = &self.weighted_moments {
            if self.recipe.options.wants_new("weighted_variance") {
                out.weighted_variance = Some(m.variance()?);
            }
            if self.recipe.options.wants_new("weighted_stddev") {
                out.weighted_stddev = Some(m.stddev()?);
            }
        }
        if let Some(c) = self.categories.take() {
            let (categories, majority, variety) = c.finish()?;
            if self.recipe.options.wants_new("categories") {
                out.categories = Some(categories);
            }
            if self.recipe.options.wants_new("majority") {
                out.majority = Some(majority);
            }
            if self.recipe.options.wants_new("variety") {
                out.variety = Some(variety);
            }
        }
        if self.recipe.quantiles || self.recipe.weighted_quantiles {
            let has_limit = self.recipe.options.quantile_max_samples.is_some();
            if !has_limit && self.held() > self.most {
                self.settle()?;
            }
            if self.recipe.classes {
                self.count_whole()?;
            } else {
                let mut asked = Vec::new();
                if self.recipe.options.wants_new("median") {
                    asked.push(Probability::HALF);
                }
                if self.recipe.options.wants_new("quantiles") {
                    asked.extend_from_slice(&self.recipe.probabilities);
                }
                whole::add_candidates(&mut self.whole, &asked, &mut self.samples)?;
            }
            // Most of them can be in order already, which this kind of sorting makes use of.
            self.samples.sort_by(Sample::order);
            check_cancel(cancel)?;
            if self.recipe.classes {
                let same = |a: &Sample, b: &Sample| a.value == b.value;
                let mut best_maj: Option<BigUint> = None;
                let mut best_min: Option<BigUint> = None;
                for samples in self.samples.chunk_by(same) {
                    let value = samples[0].value + 0.;
                    let mut mass = CoverageMass::default();
                    for s in samples {
                        if s.coverage >= 1.0
                            && s.coverage.fract() == 0.0
                            && s.coverage <= (u64::MAX as f64)
                        {
                            mass.add_count(s.coverage as u64)?;
                        } else {
                            mass.add(s.coverage)?;
                        }
                    }
                    let units = mass.total_units_2m1074()?;
                    let area = CoverageMass::value_from_units(&units)?;
                    out.classes.push((value, area));
                    if !units.is_zero() {
                        if best_maj.as_ref().is_none_or(|b| units > *b) {
                            best_maj = Some(units.clone());
                            out.class_majority = Some(value);
                        }
                        if best_min.as_ref().is_none_or(|b| units < *b) {
                            best_min = Some(units);
                            out.class_minority = Some(value);
                        }
                    }
                }
            }
            for weighted in [false, true] {
                let (median_name, quantile_name) = if weighted {
                    ("weighted_median", "weighted_quantiles")
                } else {
                    ("median", "quantiles")
                };
                // Reuse only an existing public target, independently per mode.
                // Missing 0.5 retains the original separate-call path below.
                let shared_median_index = if self.recipe.options.wants_new(median_name)
                    && self.recipe.options.wants_new(quantile_name)
                {
                    self.recipe
                        .options
                        .quantiles
                        .as_ref()
                        .expect("validated quantiles")
                        .iter()
                        .position(|&p| p == 0.5)
                } else {
                    None
                };
                if self.recipe.options.wants_new(median_name) && shared_median_index.is_none() {
                    let half = [Probability::HALF];
                    let v = self.quantiles(&half, weighted, cancel)?[0];
                    if !weighted {
                        self.certify_unweighted(&half, &[v])?;
                    }
                    if weighted {
                        out.weighted_median = Some(v);
                    } else {
                        out.median = Some(v);
                    }
                }
                if self.recipe.options.wants_new(quantile_name) {
                    let probabilities = &self.recipe.probabilities;
                    let values = self.quantiles(probabilities, weighted, cancel)?;
                    if !weighted {
                        self.certify_unweighted(probabilities, &values)?;
                    }
                    let result = QuantileResult {
                        probabilities: probabilities.iter().map(|p| p.value).collect(),
                        values,
                        method: "inverted_cdf",
                        weighting: if weighted {
                            "coverage_times_weight"
                        } else {
                            "coverage"
                        },
                        exact_rank: true,
                    };
                    if let Some(index) = shared_median_index {
                        check_cancel(cancel)?;
                        let median = result.values[index];
                        if weighted {
                            out.weighted_median = Some(median);
                        } else {
                            out.median = Some(median);
                        }
                    }
                    if weighted {
                        out.weighted_quantiles = Some(result);
                    } else {
                        out.quantiles = Some(result);
                    }
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod quantile_interval_tests {
    use super::*;

    fn make_reducers(samples: Vec<Sample>, weighted: bool) -> Reducers {
        let mut opts = Options {
            statistics: Some(if weighted {
                vec!["weighted_quantiles".into()]
            } else {
                vec!["quantiles".into()]
            }),
            quantiles: Some(vec![0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0]),
            quantile_max_samples: Some(MAX_QUANTILE_SAMPLES),
            ..Options::default()
        };
        if weighted {
            opts.weight_band = Some(0);
        }
        let mut r = Reducers::new(&Recipe::new(&opts));
        r.samples = samples;
        r.samples
            .sort_unstable_by(|a, b| a.value.total_cmp(&b.value));
        r
    }

    #[test]
    fn a_probability_is_the_decimal_number_that_was_written() {
        let text = |p: f64| Probability::new(p).exact().to_string();
        let numbers = [0., 1., 0.5, 0.1, 0.999, 2.5e-7, 5e-324];
        let small = format!("1/2{}", "0".repeat(323));
        assert_eq!(
            numbers.map(text),
            ["0", "1", "1/2", "1/10", "999/1000", "1/4000000", &small]
        );
        let half = Probability::new(0.5);
        assert_eq!((half.below, half.above), (0.5, 0.5));

        // A tenth of some equal pixels, and so on.
        let cancel = AtomicBool::new(false);
        let probabilities: Vec<_> = (1..=9)
            .map(|tenths| Probability::new(f64::from(tenths) / 10.))
            .collect();
        for repeat in [1_u32, 2, 1000, 30_000] {
            let sample = |i: u32| Sample {
                value: f64::from(i),
                coverage: 1.,
                weight: 0.25,
            };
            for weighted in [false, true] {
                let r = make_reducers((1..=10 * repeat).map(sample).collect(), weighted);
                let found = r.quantiles(&probabilities, weighted, &cancel).unwrap();
                let first = |tenths: u32| Some(f64::from(tenths * repeat));
                assert_eq!(found, (1..=9).map(first).collect::<Vec<_>>());
                if repeat < 1000 {
                    let exact = r.quantiles_exact(&probabilities, weighted, &cancel);
                    assert_eq!(found, exact.unwrap());
                }
            }
        }
    }

    #[test]
    fn interval_quantiles_match_exact_rational_on_ties_subnormals_and_overflow() {
        let probs = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0].map(Probability::new);
        let cancel = AtomicBool::new(false);

        // 1. Exact tie and 1-ULP perturbation around 0.5
        for delta in [0.0_f64, f64::EPSILON, -f64::EPSILON, 1e-15] {
            let samples = vec![
                Sample {
                    value: 10.0,
                    coverage: 0.5 + delta,
                    weight: 1.0,
                },
                Sample {
                    value: 20.0,
                    coverage: 0.5,
                    weight: 1.0,
                },
            ];
            for weighted in [false, true] {
                let r = make_reducers(samples.clone(), weighted);
                let fast = r.quantiles(&probs, weighted, &cancel).unwrap();
                let exact = r.quantiles_exact(&probs, weighted, &cancel).unwrap();
                assert_eq!(
                    fast, exact,
                    "mismatch for delta={delta}, weighted={weighted}"
                );
            }
        }

        // 2. Subnormal weighted products (must enclose safely / fall back to exact)
        let sub_samples = vec![
            Sample {
                value: -5.0,
                coverage: 1e-200,
                weight: 1e-120,
            },
            Sample {
                value: 3.0,
                coverage: 1e-200,
                weight: 1e-120,
            },
            Sample {
                value: 9.0,
                coverage: 1e-200,
                weight: 2e-120,
            },
        ];
        let r = make_reducers(sub_samples, true);
        assert_eq!(
            r.quantiles(&probs, true, &cancel).unwrap(),
            r.quantiles_exact(&probs, true, &cancel).unwrap()
        );

        // 3. Overflowing weighted sum (must fall back to exact)
        let big_samples = vec![
            Sample {
                value: 1.0,
                coverage: 1.0,
                weight: 1e308,
            },
            Sample {
                value: 2.0,
                coverage: 1.0,
                weight: 1e308,
            },
            Sample {
                value: 3.0,
                coverage: 1.0,
                weight: 1e308,
            },
        ];
        let r = make_reducers(big_samples, true);
        assert_eq!(
            r.quantiles(&probs, true, &cancel).unwrap(),
            r.quantiles_exact(&probs, true, &cancel).unwrap()
        );

        // 4. Deterministic 25,000-sample mixed interior + fractional distribution
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next_u64 = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut large = Vec::with_capacity(25_000);
        for i in 0..25_000 {
            let v = ((next_u64() % 100_000) as f64) * 0.01 - 250.0;
            let cov = if i % 10 == 0 {
                ((next_u64() % 999_999) as f64 + 1.0) / 1_000_000.0
            } else {
                1.0
            };
            let w = ((next_u64() % 10_000) as f64 + 1.0) * 0.125;
            large.push(Sample {
                value: v,
                coverage: cov,
                weight: w,
            });
        }
        for weighted in [false, true] {
            let r = make_reducers(large.clone(), weighted);
            let fast = r.quantiles(&probs, weighted, &cancel).unwrap();
            let exact = r.quantiles_exact(&probs, weighted, &cancel).unwrap();
            assert_eq!(fast, exact, "25k mismatch weighted={weighted}");
        }
    }
}
