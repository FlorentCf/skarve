//! Names of statistics, and how their values follow from the state of a zone.
use crate::{
    aggregate::{Acc, Options},
    reducers::ReducerResult,
};
use anyhow::{Context, Result, bail, ensure};
use std::sync::atomic::AtomicBool;

/// A statistic. The value of a pixel that lies partly in a zone counts with that part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Statistic {
    /// Area with data, in pixels.
    Count,
    /// Number of pixels with data that the zone touches.
    Pixels,
    /// Share of the zone that has data, from 0 to 1.
    Coverage,
    Sum,
    Mean,
    Min,
    Max,
    /// Largest value minus smallest value.
    Range,
    Variance,
    Stdev,
    /// Standard deviation divided by the mean.
    Variation,
    /// The value below which this part of the area lies, from 0 to 1.
    Quantile(f64),
    /// The value with the largest area, and the one with the smallest. If several share it, the
    /// lowest value.
    Majority,
    Minority,
    /// Number of distinct values.
    Variety,
    /// Share of the area with data that each distinct value has.
    Fractions,
    WeightedSum,
    /// Sum of the weights, each times the covered part of its pixel.
    Weights,
    WeightedMean,
    WeightedVariance,
    WeightedStdev,
    WeightedQuantile(f64),
}

/// All fixed names, with those of other tools for the same statistic.
const NAMES: &[(&str, Statistic)] = &[
    ("count", Statistic::Count),
    ("pixels", Statistic::Pixels),
    ("coverage", Statistic::Coverage),
    ("sum", Statistic::Sum),
    ("mean", Statistic::Mean),
    ("min", Statistic::Min),
    ("max", Statistic::Max),
    ("range", Statistic::Range),
    ("median", Statistic::Quantile(0.5)),
    ("std", Statistic::Stdev),
    ("stdev", Statistic::Stdev),
    ("stddev", Statistic::Stdev),
    ("var", Statistic::Variance),
    ("variance", Statistic::Variance),
    ("cv", Statistic::Variation),
    ("coefficient_of_variation", Statistic::Variation),
    ("majority", Statistic::Majority),
    ("mode", Statistic::Majority),
    ("minority", Statistic::Minority),
    ("variety", Statistic::Variety),
    ("frac", Statistic::Fractions),
    ("weights", Statistic::Weights),
    ("weight_sum", Statistic::Weights),
    ("weighted_sum", Statistic::WeightedSum),
    ("weighted_mean", Statistic::WeightedMean),
    ("weighted_median", Statistic::WeightedQuantile(0.5)),
    ("weighted_std", Statistic::WeightedStdev),
    ("weighted_stdev", Statistic::WeightedStdev),
    ("weighted_stddev", Statistic::WeightedStdev),
    ("weighted_var", Statistic::WeightedVariance),
    ("weighted_variance", Statistic::WeightedVariance),
];

impl Statistic {
    /// Find a statistic by its name, such as `mean`, `p90` or `quantile(0.9)`.
    pub fn parse(name: &str) -> Result<Self> {
        let known = |name: &str| NAMES.iter().find(|(n, _)| *n == name).map(|(_, s)| *s);
        if let Some(statistic) = known(name) {
            return Ok(statistic);
        }
        let (weighted, plain) = match name.strip_prefix("weighted_") {
            Some(rest) => (true, rest),
            None => (false, name),
        };
        let quantile = |p: f64| {
            ensure!((0. ..=1.).contains(&p), "{name} lies outside 0 to 1");
            Ok(if weighted {
                Self::WeightedQuantile(p)
            } else {
                Self::Quantile(p)
            })
        };
        let number = |text: &str| text.trim().parse::<f64>().ok().filter(|v| v.is_finite());
        // A division would round: 99.9% is 0.999.
        let hundredth = |percent: f64| format!("{percent}e-2").parse().unwrap_or(f64::NAN);
        // `p90` as in pandas, `percentile_90` as in rasterstats.
        let percent = (plain.strip_prefix("percentile_")).or_else(|| plain.strip_prefix('p'));
        if let Some(percent) = percent.and_then(number) {
            return quantile(hundredth(percent));
        }
        // `quantile(0.9)`, or `quantile(q=0.9)` as in exactextract.
        let inner = (plain.strip_prefix("quantile(")).and_then(|rest| rest.strip_suffix(')'));
        if let Some(p) = inner.and_then(|t| number(t.trim().strip_prefix("q=").unwrap_or(t))) {
            return quantile(p);
        }
        let lower = name.trim().to_ascii_lowercase();
        if lower != name && known(&lower).is_some() {
            bail!("unknown statistic {name:?}; did you mean {lower:?}?");
        }
        bail!(
            "unknown statistic {name:?}. Known are count, pixels, coverage, sum, mean, min, max, \
             range, median, std, var, cv, p0 to p100, majority, minority, variety, frac, weights, \
             and weighted_sum, weighted_mean, weighted_median, weighted_std, weighted_var and \
             weighted_p0 to weighted_p100"
        )
    }

    /// Whether there is one value for each zone and band, and not one for each class of pixels.
    pub fn has_one_value(self) -> bool {
        self != Self::Fractions
    }

    fn needs_classes(self) -> bool {
        matches!(
            self,
            Self::Majority | Self::Minority | Self::Variety | Self::Fractions
        )
    }

    fn is_weighted(self) -> bool {
        matches!(
            self,
            Self::WeightedSum
                | Self::Weights
                | Self::WeightedMean
                | Self::WeightedVariance
                | Self::WeightedStdev
                | Self::WeightedQuantile(_)
        )
    }
}

/// What to accumulate for some statistics, and whether they need the area of every distinct value.
/// `weights` is the band that holds the weights.
pub(super) fn options(statistics: &[Statistic], weights: Option<usize>) -> Result<(Options, bool)> {
    let mut names: Vec<String> = vec!["count".into()];
    let mut quantiles = Vec::new();
    for statistic in statistics {
        let needed: &[&str] = match statistic {
            Statistic::Count | Statistic::Pixels | Statistic::Coverage => &[],
            Statistic::Majority
            | Statistic::Minority
            | Statistic::Variety
            | Statistic::Fractions => &[],
            Statistic::Sum | Statistic::Mean => &["sum"],
            Statistic::Min => &["min"],
            Statistic::Max => &["max"],
            Statistic::Range => &["min", "max"],
            Statistic::Variance => &["variance"],
            Statistic::Stdev => &["stddev"],
            Statistic::Variation => &["sum", "stddev"],
            Statistic::Quantile(p) => {
                quantiles.push(*p);
                &["quantiles"]
            }
            Statistic::WeightedSum => &["weighted_sum"],
            Statistic::Weights => &["weight_sum"],
            Statistic::WeightedMean => &["weighted_mean"],
            Statistic::WeightedVariance => &["weighted_variance"],
            Statistic::WeightedStdev => &["weighted_stddev"],
            Statistic::WeightedQuantile(p) => {
                quantiles.push(*p);
                &["weighted_quantiles"]
            }
        };
        for &name in needed {
            if !names.iter().any(|n| n == name) {
                names.push(name.into());
            }
        }
    }
    quantiles.sort_by(f64::total_cmp);
    quantiles.dedup();
    ensure!(quantiles.len() <= 32, "a query can have up to 32 quantiles");
    if let Some(weighted) = statistics.iter().find(|s| s.is_weighted()) {
        ensure!(weights.is_some(), "{weighted:?} needs weights");
    }
    let options = Options {
        statistics: Some(names),
        quantiles: (!quantiles.is_empty()).then_some(quantiles),
        weight_band: weights.filter(|_| statistics.iter().any(|s| s.is_weighted())),
        ..Options::default()
    };
    Ok((options, statistics.iter().any(|s| s.needs_classes())))
}

/// Write the value of each statistic to `out`. A value that does not exist becomes NaN: a zone
/// without data has a count and a sum of 0, but no mean.
///
/// Returns every distinct value with its area, if that was asked for.
pub(super) fn finish(
    acc: Acc,
    area: f64,
    statistics: &[Statistic],
    out: &mut [f64],
    cancel: &AtomicBool,
) -> Result<Vec<(f64, f64)>> {
    let (sum, valid) = (acc.sum.value(), acc.valid.value());
    let (weighted, weights) = (acc.weighted.value(), acc.weights.value());
    ensure!(
        [sum, valid, weighted, weights]
            .iter()
            .all(|v| v.is_finite()),
        "the sum of the values is too large"
    );
    let any = |v: f64| if acc.count > 0 { v } else { f64::NAN };
    let (min, max, count) = (any(acc.min), any(acc.max), acc.count);
    let more = match acc.extensions {
        Some(reducers) => reducers.finish(cancel)?,
        None => ReducerResult::default(),
    };
    let or_nan = |v: Option<Option<f64>>| v.flatten().unwrap_or(f64::NAN);
    let quantile = |found: &Option<crate::reducers::QuantileResult>, p: f64| -> Result<f64> {
        let found = found.as_ref().context("quantiles were not computed")?;
        let index = found.probabilities.iter().position(|&q| q == p);
        let index = index.context("quantile was not computed")?;
        Ok(found.values[index].unwrap_or(f64::NAN))
    };
    // The first of several equal ones, and so the lowest value.
    let extreme = |larger: fn(f64, f64) -> bool| {
        let better = |best: (f64, f64), next: &(f64, f64)| {
            if larger(next.1, best.1) { *next } else { best }
        };
        let first = more.classes.first().copied();
        first.map_or(f64::NAN, |first| more.classes.iter().fold(first, better).0)
    };
    for (value, statistic) in out.iter_mut().zip(statistics) {
        *value = match *statistic {
            Statistic::Count => valid,
            Statistic::Pixels => count as f64,
            // Rounding can make it a little more. Without an area it stays NaN.
            Statistic::Coverage => (valid / area).clamp(0., 1.),
            Statistic::Sum => sum,
            Statistic::Mean => sum / valid,
            Statistic::Min => min,
            Statistic::Max => max,
            Statistic::Range => max - min,
            Statistic::Variance => or_nan(more.variance),
            Statistic::Stdev => or_nan(more.stddev),
            Statistic::Variation => or_nan(more.stddev) / (sum / valid),
            Statistic::Quantile(p) => quantile(&more.quantiles, p)?,
            Statistic::Majority => extreme(|next, best| next > best),
            Statistic::Minority => extreme(|next, best| next < best),
            Statistic::Variety => more.classes.len() as f64,
            Statistic::Fractions => f64::NAN,
            Statistic::WeightedSum => weighted,
            Statistic::Weights => weights,
            Statistic::WeightedMean => weighted / weights,
            Statistic::WeightedVariance => or_nan(more.weighted_variance),
            Statistic::WeightedStdev => or_nan(more.weighted_stddev),
            Statistic::WeightedQuantile(p) => quantile(&more.weighted_quantiles, p)?,
        };
    }
    Ok(more.classes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_other_tools_are_understood() {
        for (name, expected) in [
            ("mean", Statistic::Mean),
            ("std", Statistic::Stdev),
            ("p90", Statistic::Quantile(0.9)),
            ("p2.5", Statistic::Quantile(0.025)),
            ("percentile_10", Statistic::Quantile(0.1)),
            ("quantile(0.25)", Statistic::Quantile(0.25)),
            ("quantile(q=0.75)", Statistic::Quantile(0.75)),
            ("weighted_p50", Statistic::WeightedQuantile(0.5)),
        ] {
            assert_eq!(Statistic::parse(name).unwrap(), expected, "{name}");
        }
        for (name, message) in [
            ("p101", "outside 0 to 1"),
            ("Mean", "did you mean \"mean\"?"),
            ("average", "Known are count"),
            ("p", "unknown statistic"),
            ("quantile(x)", "unknown statistic"),
        ] {
            let error = Statistic::parse(name).unwrap_err().to_string();
            assert!(error.contains(message), "{name}: {error}");
        }
    }
}
