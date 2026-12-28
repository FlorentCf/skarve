//! Names of statistics, and how their values follow from the state of a zone.
use super::{
    MAX_CLASSES, Weighting,
    tally::{Needs, State, Values},
};
use crate::{
    aggregate::{Options, Recipe},
    model::{Grid, Sum},
    reducers::ReducerResult,
};
use anyhow::{Context, Result, bail, ensure};
use std::sync::atomic::AtomicBool;

/// Most distinct values of a zone whose weights are added up one by one.
const MAX_VALUES: usize = 1 << 23;

/// A statistic. The value of a pixel that lies partly in a zone counts with that part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Statistic {
    /// Area with data, in pixels.
    Count,
    /// Area with data on the ground, in square meters.
    Area,
    /// Number of pixels with data that the zone touches.
    Pixels,
    /// Share of the zone that has data, from 0 to 1.
    Coverage,
    Sum,
    Mean,
    Min,
    Max,
    /// Center coordinates (in raster CRS) of the pixel attaining the minimum or maximum value.
    MinCenterX,
    MinCenterY,
    MaxCenterX,
    MaxCenterY,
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
    /// Share of the area with data that each distinct value has, and that area in pixels and in
    /// square meters on the ground.
    ClassShare,
    ClassCount,
    ClassArea,
    WeightedSum,
    /// Sum of the weights, each times the covered part of its pixel.
    Weights,
    WeightedMean,
    WeightedVariance,
    WeightedStdev,
    /// Weighted standard deviation divided by the weighted mean.
    WeightedVariation,
    WeightedQuantile(f64),
    /// The value whose pixels have the largest weight together, and the one with the smallest.
    WeightedMajority,
    WeightedMinority,
    /// Share of the weight, and total weight, that each distinct value has.
    WeightedClassShare,
    ClassWeight,
}

/// All fixed names, with those of other tools for the same statistic.
const NAMES: &[(&str, Statistic)] = &[
    ("count", Statistic::Count),
    ("area", Statistic::Area),
    ("pixels", Statistic::Pixels),
    ("coverage", Statistic::Coverage),
    ("sum", Statistic::Sum),
    ("mean", Statistic::Mean),
    ("min", Statistic::Min),
    ("max", Statistic::Max),
    ("min_center_x", Statistic::MinCenterX),
    ("min_center_y", Statistic::MinCenterY),
    ("max_center_x", Statistic::MaxCenterX),
    ("max_center_y", Statistic::MaxCenterY),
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
    ("frac", Statistic::ClassShare),
    ("class_count", Statistic::ClassCount),
    ("class_area", Statistic::ClassArea),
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
    ("weighted_cv", Statistic::WeightedVariation),
    (
        "weighted_coefficient_of_variation",
        Statistic::WeightedVariation,
    ),
    ("weighted_majority", Statistic::WeightedMajority),
    ("weighted_mode", Statistic::WeightedMajority),
    ("weighted_minority", Statistic::WeightedMinority),
    ("weighted_frac", Statistic::WeightedClassShare),
    ("class_weight", Statistic::ClassWeight),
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
            "unknown statistic {name:?}. Known are count, pixels, coverage, area, sum, mean, min, \
             max, min_center_x, min_center_y, max_center_x, max_center_y, range, median, std, \
             var, cv, p0 to p100, majority, minority, variety, frac, class_count, class_area, \
             weights, and weighted_sum, weighted_mean, weighted_median, weighted_std, \
             weighted_var, weighted_cv, weighted_p0 to weighted_p100, weighted_majority, \
             weighted_minority, weighted_frac and class_weight"
        )
    }

    /// Whether there is one value for each zone and band, and not one for each class of pixels.
    pub fn has_one_value(self) -> bool {
        !matches!(
            self,
            Self::ClassShare
                | Self::ClassCount
                | Self::ClassArea
                | Self::WeightedClassShare
                | Self::ClassWeight
        )
    }

    fn needs_classes(self) -> bool {
        matches!(
            self,
            Self::Majority | Self::Minority | Self::Variety | Self::ClassShare | Self::ClassCount
        )
    }

    fn needs_extrema_coords(self) -> bool {
        matches!(
            self,
            Self::MinCenterX | Self::MinCenterY | Self::MaxCenterX | Self::MaxCenterY
        )
    }

    /// The size of a class that this statistic is about.
    pub(super) fn of_class(self, class: &Class) -> f64 {
        match self {
            Self::ClassArea => class.area,
            Self::WeightedClassShare | Self::ClassWeight => class.weight,
            _ => class.count,
        }
    }

    /// Whether it needs the weight of each distinct value.
    fn weighs_values(self) -> bool {
        matches!(
            self,
            Self::WeightedMajority
                | Self::WeightedMinority
                | Self::WeightedClassShare
                | Self::ClassWeight
        )
    }

    pub fn is_weighted(self) -> bool {
        self.weighs_values()
            || matches!(
                self,
                Self::WeightedSum
                    | Self::Weights
                    | Self::WeightedMean
                    | Self::WeightedVariance
                    | Self::WeightedStdev
                    | Self::WeightedVariation
                    | Self::WeightedQuantile(_)
            )
    }
}

/// What to add up for some statistics.
pub(super) fn needs(statistics: &[Statistic], weighting: Weighting) -> Result<Needs> {
    let mut names: Vec<String> = vec!["count".into()];
    let mut quantiles = Vec::new();
    for statistic in statistics {
        let needed: &[&str] = match statistic {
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
            Statistic::WeightedVariance => &["weighted_variance"],
            Statistic::WeightedStdev | Statistic::WeightedVariation => &["weighted_stddev"],
            Statistic::WeightedQuantile(p) => {
                quantiles.push(*p);
                &["weighted_quantiles"]
            }
            // The others do not need a recipe.
            _ => &[],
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
    let any = |is: fn(Statistic) -> bool| statistics.iter().any(|&s| is(s));
    let weighs_in_recipe = names.iter().any(|name| name.starts_with("weighted"));
    let options = Options {
        statistics: Some(names),
        quantiles: (!quantiles.is_empty()).then_some(quantiles),
        // Only whether there is one makes a difference.
        weight_band: weighs_in_recipe.then_some(0),
        ..Options::default()
    };
    ensure!(
        !matches!(weighting, Weighting::None) || !any(Statistic::is_weighted),
        "weighted statistics need weights"
    );
    let has_mean = any(|s| matches!(s, Statistic::WeightedMean | Statistic::WeightedVariation));
    // Each value of a class becomes a column.
    let for_columns = !any(|s| s.weighs_values() && s.has_one_value());
    Ok(Needs {
        recipe: Recipe::with_classes(&options, any(Statistic::needs_classes)),
        weighs_in_recipe,
        area: any(|s| s == Statistic::Area),
        weights: has_mean || any(|s| matches!(s, Statistic::Weights | Statistic::WeightedSum)),
        weighted: has_mean || any(|s| s == Statistic::WeightedSum),
        areas_by_value: any(|s| s == Statistic::ClassArea),
        weights_by_value: any(Statistic::weighs_values),
        extrema_coords: any(Statistic::needs_extrema_coords),
        most_values: if for_columns { MAX_CLASSES } else { MAX_VALUES },
    })
}

/// What the pixels of one value have together.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Class {
    pub value: f64,
    /// Covered area in pixels.
    pub count: f64,
    /// Square meters on the ground.
    pub area: f64,
    pub weight: f64,
}

/// How the value of a class follows from its size: it is the same, or the share of the size of all
/// classes in the zone.
pub(super) fn share(
    statistic: Statistic,
    classes: impl Iterator<Item = Class>,
) -> impl Fn(f64) -> f64 {
    let is_share = matches!(
        statistic,
        Statistic::ClassShare | Statistic::WeightedClassShare
    );
    let total = if is_share {
        classes.map(|class| statistic.of_class(&class)).sum()
    } else {
        1.
    };
    move |size| size / total
}

/// All values of a zone, from up to three lists that are sorted by value.
fn classes(counts: Vec<(f64, f64)>, areas: Values, weights: Values) -> Vec<Class> {
    let mut all: Vec<Class> = Vec::with_capacity(counts.len().max(areas.len()).max(weights.len()));
    let class = |value| Class {
        value,
        ..Class::default()
    };
    all.extend(counts.into_iter().map(|(value, count)| Class {
        count,
        ..class(value)
    }));
    all.extend(areas.into_iter().map(|(value, area)| Class {
        area: area.value(),
        ..class(value)
    }));
    all.extend(weights.into_iter().map(|(value, weight)| Class {
        weight: weight.value(),
        ..class(value)
    }));
    all.sort_by(|a, b| a.value.total_cmp(&b.value));
    all.dedup_by(|next, kept| {
        let same = next.value == kept.value;
        if same {
            kept.count += next.count;
            kept.area += next.area;
            kept.weight += next.weight;
        }
        same
    });
    all
}

/// Write the value of each statistic to `out`. A value that does not exist becomes NaN: a zone
/// without data has a count and a sum of 0, but no mean. Each weight was added for so many pixels.
///
/// Returns what the pixels of each distinct value have together, if that was asked for.
pub(super) fn finish(
    mut state: State,
    area: f64,
    weight_pixels: f64,
    grid: &Grid,
    statistics: &[Statistic],
    out: &mut [f64],
    cancel: &AtomicBool,
) -> Result<Vec<Class>> {
    let lists = state.take_lists();
    let extrema = state.extrema.take();
    let (on_the_ground, acc) = (state.area.value(), state.acc);
    let (sum, valid) = (acc.sum.value(), acc.valid.value());
    let of_pixel = |sum: Sum| sum.value() / weight_pixels;
    let (weighted, weights) = (of_pixel(state.weighted), of_pixel(state.weights));
    let of_classes = lists.weights.iter().map(|(_, weight)| weight.value());
    ensure!(
        [sum, valid, weighted, weights]
            .into_iter()
            .chain(of_classes)
            .all(f64::is_finite),
        "the sum of the values is too large"
    );
    let any = |v: f64| if acc.count > 0 { v } else { f64::NAN };
    let (min, max, count) = (any(acc.min), any(acc.max), acc.count);
    let center = |pos: (usize, usize)| -> (f64, f64) {
        if pos.0 == usize::MAX {
            (f64::NAN, f64::NAN)
        } else {
            grid.pixel_to_world(pos.1 as f64 + 0.5, pos.0 as f64 + 0.5)
        }
    };
    let (min_cx, min_cy) = extrema
        .as_deref()
        .map_or((f64::NAN, f64::NAN), |e| center(e.min_pos));
    let (max_cx, max_cy) = extrema
        .as_deref()
        .map_or((f64::NAN, f64::NAN), |e| center(e.max_pos));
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
    let variety = more.classes.len() as f64;
    let class_majority = more.class_majority.unwrap_or(f64::NAN);
    let class_minority = more.class_minority.unwrap_or(f64::NAN);
    // Normalized 106-bit `(hi, lo)` comparison before dividing by `weight_pixels` preserves exact
    // lowest-value tie breaking when multi-cell class weights round to the same 53-bit binary64.
    let weighted_extreme = |larger: fn((f64, f64), (f64, f64)) -> bool| {
        let mut best: Option<(f64, (f64, f64))> = None;
        for &(value, sum) in &lists.weights {
            let [a, b] = sum.parts();
            let norm = crate::rounding::two_sum(a, b);
            if norm.0 > 0. || (norm.0 == 0. && norm.1 > 0.) {
                if best.is_none_or(|(_, prev)| larger(norm, prev)) {
                    best = Some((value + 0., norm));
                }
            }
        }
        best.map_or(f64::NAN, |(v, _)| v)
    };
    fn cmp_dd(a: (f64, f64), b: (f64, f64)) -> std::cmp::Ordering {
        (a.0.total_cmp(&b.0)).then_with(|| a.1.total_cmp(&b.1))
    }
    let weighted_majority = weighted_extreme(|next, best| cmp_dd(next, best).is_gt());
    let weighted_minority = weighted_extreme(|next, best| cmp_dd(next, best).is_lt());
    let mut classes = classes(more.classes, lists.areas, lists.weights);
    let weights_of_classes = classes.iter_mut().map(|class| &mut class.weight);
    weights_of_classes.for_each(|weight| *weight /= weight_pixels);
    for (value, statistic) in out.iter_mut().zip(statistics) {
        *value = match *statistic {
            Statistic::Count => valid,
            Statistic::Area => on_the_ground,
            Statistic::Pixels => count as f64,
            // Rounding can make it a little more. Without an area it stays NaN.
            Statistic::Coverage => (valid / area).clamp(0., 1.),
            Statistic::Sum => sum,
            Statistic::Mean => sum / valid,
            Statistic::Min => min,
            Statistic::Max => max,
            Statistic::MinCenterX => min_cx,
            Statistic::MinCenterY => min_cy,
            Statistic::MaxCenterX => max_cx,
            Statistic::MaxCenterY => max_cy,
            Statistic::Range => max - min,
            Statistic::Variance => or_nan(more.variance),
            Statistic::Stdev => or_nan(more.stddev),
            Statistic::Variation => or_nan(more.stddev) / (sum / valid),
            Statistic::Quantile(p) => quantile(&more.quantiles, p)?,
            Statistic::Majority => class_majority,
            Statistic::Minority => class_minority,
            Statistic::Variety => variety,
            Statistic::ClassShare
            | Statistic::ClassCount
            | Statistic::ClassArea
            | Statistic::WeightedClassShare
            | Statistic::ClassWeight => f64::NAN,
            Statistic::WeightedSum => weighted,
            Statistic::Weights => weights,
            Statistic::WeightedMean => weighted / weights,
            Statistic::WeightedVariance => or_nan(more.weighted_variance),
            Statistic::WeightedStdev => or_nan(more.weighted_stddev),
            Statistic::WeightedVariation => or_nan(more.weighted_stddev) / (weighted / weights),
            Statistic::WeightedQuantile(p) => quantile(&more.weighted_quantiles, p)?,
            Statistic::WeightedMajority => weighted_majority,
            Statistic::WeightedMinority => weighted_minority,
        };
    }
    Ok(classes)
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
