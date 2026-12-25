use super::{
    whole::{Whole, add_candidates, add_counts, has_equal_values},
    *,
};
use crate::{
    aggregate::{Options, Recipe},
    coverage::tests::Random,
};
use std::collections::BTreeMap;

static NOT_CANCELLED: AtomicBool = AtomicBool::new(false);

/// Values of which many, some or none are equal.
fn value(r: &mut Random, family: i64) -> f64 {
    match family {
        0 => r.float(0., 1.),
        1 => r.float(-1e6, 1e6),
        2 => r.int(-3, 3) as f64,
        3 => r.int(-30_000, 30_000) as f64,
        4 => r.int(0, 500) as f64 / 10.,
        // Mostly the same value.
        5 if r.int(0, 9) < 8 => 7.,
        5 => r.float(6., 8.),
        // Neighbours, and both zeros.
        6 => 1. + r.int(0, 5) as f64 * f64::EPSILON,
        7 => r.pick(&[-0., 0., 1e-300, -1e-300, 5e-324]),
        _ => r.float(-1., 1.) * 10_f64.powi(r.int(-300, 300) as i32),
    }
}

fn probabilities(r: &mut Random) -> Vec<Probability> {
    let probability = |r: &mut Random| match r.int(0, 5) {
        0 => 0.,
        1 => 1.,
        2 => 0.5,
        3 => r.float(0., 1.),
        _ => r.int(0, 1000) as f64 / 1000.,
    };
    let count = r.pick(&[1., 1., 2., 9., 30.]) as usize;
    let some = (0..count).map(|_| probability(r));
    some.map(Probability::new).collect()
}

fn sample(value: f64, coverage: f64) -> Sample {
    Sample {
        value,
        coverage,
        weight: -1.,
    }
}

/// Quantiles of all these samples, with exact arithmetic.
fn exact_quantiles(mut samples: Vec<Sample>, asked: &[Probability]) -> Vec<Option<f64>> {
    samples.sort_by(|a, b| a.value.total_cmp(&b.value));
    let mut reducers = Reducers::new(&recipe(&["median"]));
    reducers.samples = samples;
    let values = reducers.quantiles_exact(asked, false, &NOT_CANCELLED);
    values.unwrap()
}

fn recipe(statistics: &[&str]) -> Arc<Recipe> {
    Recipe::new(&Options {
        statistics: Some(statistics.iter().map(|name| name.to_string()).collect()),
        quantiles: (statistics.contains(&"quantiles")).then(|| vec![0., 0.1, 0.25, 0.5, 0.9, 1.]),
        ..Options::default()
    })
}

/// Put these values into some pushes and merges.
fn in_parts(r: &mut Random, values: &[f64]) -> Whole {
    let mut whole = Whole::default();
    let mut rest = values;
    while !rest.is_empty() {
        let (next, later) = rest.split_at((r.int(0, 6000) as usize).min(rest.len()));
        rest = later;
        if r.int(0, 2) == 0 {
            let mut other = Whole::default();
            next.chunks(1024).for_each(|part| other.push(part).unwrap());
            whole.append(other).unwrap();
        } else {
            next.chunks(1024).for_each(|part| whole.push(part).unwrap());
        }
    }
    assert_eq!(whole.len(), values.len());
    whole
}

#[test]
fn quantiles_stay_the_same_when_other_values_are_put_together() {
    let r = &mut Random(35);
    for case in 0..600 {
        let family = r.int(0, 8);
        let most = r.pick(&[3., 70., 400., 3000.]) as i64;
        let count = r.int(0, most);
        let values: Vec<f64> = (0..count).map(|_| value(r, family)).collect();
        // Partly covered pixels, and values that stand for many pixels.
        let family = if r.int(0, 3) == 0 {
            r.int(0, 8)
        } else {
            family
        };
        let most = r.pick(&[0., 3., 200., 2000.]) as i64;
        let (count, heavy) = (r.int(0, most), r.int(0, 9));
        let samples: Vec<Sample> = (0..count)
            .map(|_| {
                let coverage = if r.int(0, 9) < heavy {
                    let most = r.pick(&[3., 1e3, 1e9]) as i64;
                    r.int(1, most) as f64
                } else {
                    r.float(0., 1.).max(1e-9)
                };
                sample(value(r, family) + 0., coverage)
            })
            .collect();
        let asked = probabilities(r);
        let all = values.iter().map(|value| sample(value + 0., 1.));
        let expected = exact_quantiles(all.chain(samples.iter().copied()).collect(), &asked);

        let mut whole = in_parts(r, &values);
        let mut few = samples.clone();
        add_candidates(&mut whole, &asked, &mut few).unwrap();
        assert_eq!(whole.len(), 0);
        let added = few.len() - samples.len();
        assert!(
            added <= 64.max(asked.len() * 80 + 1),
            "case {case}: {added}"
        );
        let pixels: f64 = few.iter().map(|sample| sample.coverage).sum::<f64>()
            - samples.iter().map(|sample| sample.coverage).sum::<f64>();
        assert!((pixels - values.len() as f64).abs() < 1., "case {case}");
        assert_eq!(exact_quantiles(few, &asked), expected, "case {case}");
    }
}

#[test]
fn few_of_many_values_are_looked_at_closely() {
    let r = &mut Random(36);
    let values: Vec<f64> = (0..300_000).map(|_| r.float(0., 1.)).collect();
    let mut sorted = values.clone();
    sorted.sort_by(f64::total_cmp);
    let asked: Vec<_> = (1..10)
        .map(|i| Probability::new(f64::from(i) / 10.))
        .collect();
    // Many pixels of which only is known that they are below, between or above.
    let heavy = [-1., 0.3, 0.6, 2.].map(|value| sample(value, 1e6));
    for samples in [vec![], heavy.to_vec()] {
        let all = values.iter().map(|&value| sample(value, 1.));
        let expected = exact_quantiles(all.chain(samples.iter().copied()).collect(), &asked);
        let mut few = samples;
        add_candidates(&mut in_parts(r, &values), &asked, &mut few).unwrap();
        assert!(few.len() < 700, "{}", few.len());
        assert_eq!(exact_quantiles(few, &asked), expected);
    }
}

#[test]
fn every_distinct_value_gets_its_number_of_pixels() {
    let r = &mut Random(37);
    for case in 0..300 {
        let family = r.int(0, 8);
        let most = r.pick(&[10., 100., 3000.]) as i64;
        let count = r.int(0, most);
        let values: Vec<f64> = (0..count).map(|_| value(r, family)).collect();
        let mut expected = BTreeMap::new();
        for value in &values {
            *expected
                .entry(crate::quantile_select::key_of(*value))
                .or_insert(0.) += 1.;
        }
        let mut samples = vec![];
        let mut whole = in_parts(r, &values);
        add_counts(&mut whole, &mut samples).unwrap();
        assert_eq!(whole.len(), 0);
        let mut counts = BTreeMap::new();
        for sample in &samples {
            assert!(sample.value != 0. || sample.value.is_sign_positive());
            *counts
                .entry(crate::quantile_select::key_of(sample.value))
                .or_insert(0.) += sample.coverage;
        }
        assert_eq!(counts, expected, "case {case}");
        assert!(samples.len() <= 64 || samples.is_sorted_by(|a, b| a.value < b.value));
    }
}

#[test]
fn equal_values_are_noticed() {
    let r = &mut Random(38);
    for (family, expected) in [(0, false), (1, false), (2, true), (4, true), (5, true)] {
        let values: Vec<f64> = (0..100_000).map(|_| value(r, family)).collect();
        assert_eq!(has_equal_values(&in_parts(r, &values)), expected);
    }
    assert!(!has_equal_values(&Whole::default()));
}

/// The result does not depend on how the pixels are divided, also if there are so many that equal
/// values are put together on the way.
#[test]
fn many_values_give_the_same_quantiles_in_any_parts() {
    let r = &mut Random(39);
    let recipe = recipe(&["median", "quantiles", "variance", "majority", "variety"]);
    for family in [0, 2, 3, 5] {
        let values: Vec<f64> = (0..400_000).map(|_| value(r, family) + 0.).collect();
        let cells: Vec<(f64, f64)> = (0..1000)
            .map(|_| (value(r, family) + 0., r.int(1, 8) as f64 / 8.))
            .collect();
        let mut results = vec![];
        for parts in [1, 7] {
            let mut all = Reducers::new(&recipe);
            let (some, few) = (values.len().div_ceil(parts), cells.len().div_ceil(parts));
            for (values, cells) in values.chunks(some).zip(cells.chunks(few)) {
                let mut part = Reducers::new(&recipe);
                for values in values.chunks(1000) {
                    part.add_unweighted_unit_slice(values);
                }
                let (values, fractions): (Vec<_>, Vec<_>) = cells.iter().copied().unzip();
                part.add_cells(&values, &fractions);
                all.merge(part).unwrap();
            }
            results.push(all.finish(&NOT_CANCELLED).unwrap());
        }
        let mut sorted: Vec<_> = values.iter().map(|&value| (value, 1.)).collect();
        sorted.extend(&cells);
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = sorted.iter().map(|pixel| pixel.1).sum();
        let mut up_to = 0.;
        let median = sorted.iter().find(|pixel| {
            up_to += pixel.1;
            up_to >= total / 2.
        });
        let quantiles = |result: &ReducerResult| result.quantiles.as_ref().unwrap().values.clone();
        for result in &results {
            assert_eq!(result.median.unwrap(), median.map(|pixel| pixel.0));
            assert_eq!(quantiles(result)[3], result.median.unwrap());
            assert_eq!(quantiles(result), quantiles(&results[0]));
            assert_eq!(result.majority, results[0].majority);
            assert_eq!(result.variety, results[0].variety);
            let [a, b] = [result, &results[0]].map(|result| result.variance.unwrap().unwrap());
            assert!((a - b).abs() <= 1e-14 * b);
        }
    }
}

#[test]
fn a_limit_of_samples_still_counts_whole_pixels() {
    let recipe = Recipe::new(&Options {
        statistics: Some(vec!["median".into()]),
        quantile_max_samples: Some(10),
        ..Options::default()
    });
    let mut reducers = Reducers::new(&recipe);
    reducers.add_unweighted_unit_slice(&[1.; 10]);
    assert!(reducers.error.is_none());
    reducers.add_unweighted_unit_slice(&[1.]);
    let error = reducers.error.unwrap();
    assert!(error.contains("exact quantile sample budget exceeded (10)"));
}

/// Zones that may only have so many different values.
fn limited(statistics: &[&str], most: usize) -> Reducers {
    let mut reducers = Reducers::new(&recipe(statistics));
    reducers.most = most;
    reducers
}

/// The limit is one of different values, so neither the order of the pixels nor the number of
/// threads matters, and there can be any number of pixels.
#[test]
fn too_many_different_values_fail_in_any_order_and_any_parts() {
    const MOST: usize = 10_000;
    let r = &mut Random(42);
    for case in 0..60 {
        let is_too_many = case % 2 == 1;
        // Partly covered pixels are not put together, so each of them counts.
        let partial = r.pick(&[0., 1., 3000.]) as usize;
        let distinct = MOST - partial + usize::from(is_too_many);
        let count = distinct * r.int(1, 3) as usize + r.int(0, 2000) as usize;
        let mut whole: Vec<f64> = (0..count).map(|i| (i % distinct) as f64 / 8.).collect();
        if case % 4 < 2 {
            for i in (1..count).rev() {
                whole.swap(i, r.int(0, i as i64) as usize);
            }
        }
        let parts = r.pick(&[1., 2., 3., 8.]) as usize;
        let mut all: Vec<Reducers> = (0..parts).map(|_| limited(&["quantiles"], MOST)).collect();
        for (i, values) in whole.chunks(1024).enumerate() {
            all[i % parts].add_unweighted_unit_slice(values);
        }
        for i in 0..partial {
            all[i % parts].cell(i as f64 / 8., 0.5, None);
        }
        let mut merged = all.remove(0);
        let result = (all.into_iter().try_for_each(|part| merged.merge(part)))
            .and_then(|()| merged.finish(&NOT_CANCELLED));
        let what = format!("case {case}: {count} pixels, {distinct} different, {parts} parts");
        if is_too_many {
            let error = result.err().expect(&what).to_string();
            assert_eq!(
                error, "exact quantile sample budget exceeded (10000)",
                "{what}"
            );
            continue;
        }
        let mut samples: Vec<Sample> = whole.iter().map(|&value| sample(value, 1.)).collect();
        samples.extend((0..partial).map(|i| sample(i as f64 / 8., 0.5)));
        let found = result.expect(&what).quantiles.unwrap();
        let asked: Vec<_> = found
            .probabilities
            .iter()
            .copied()
            .map(Probability::new)
            .collect();
        assert_eq!(found.values, exact_quantiles(samples, &asked), "{what}");
    }
}

/// Many pixels without data next to others do not take memory.
#[test]
fn values_take_little_more_memory_than_they_need() {
    let room = |whole: &Whole| whole.capacity();
    let mut whole = Whole::default();
    for _ in 0..200 {
        whole.reserve(1 << 20).unwrap();
        whole.push(&[1.; 5000]).unwrap();
    }
    assert_eq!(whole.len(), 1_000_000);
    assert!(room(&whole) <= 1_000_000 + (4 << 20), "{}", room(&whole));
    let mut all = Whole::default();
    for _ in 0..200 {
        let mut part = Whole::default();
        part.reserve(1 << 20).unwrap();
        part.push(&[1.; 5000]).unwrap();
        all.append(part).unwrap();
    }
    assert!(room(&all) <= 1_000_000 + (4 << 20), "{}", room(&all));
}

/// Mean and variance as fractions of integers.
fn exact_moments(values: &[f64], areas: &[f64]) -> [f64; 3] {
    let pixels = || values.iter().zip(areas);
    let zero = BigRational::zero;
    let area = pixels().fold(zero(), |sum, (_, &area)| sum + rational(area));
    let sum = pixels().fold(zero(), |sum, (&value, &area)| {
        sum + rational(value) * rational(area)
    });
    let mean = sum / &area;
    let squares = pixels().fold(zero(), |sum, (&value, &area)| {
        let distance = rational(value) - &mean;
        sum + &distance * &distance * rational(area)
    });
    [area, mean, squares].map(|exact| exact.to_f64().unwrap())
}

fn assert_near(found: f64, expected: f64, unit: f64, what: &str) {
    let difference = (found - expected).abs();
    assert!(difference <= unit, "{what}: {found:e} is not {expected:e}");
}

#[test]
fn blocks_have_the_mean_and_spread_of_their_pixels() {
    let r = &mut Random(40);
    for case in 0..400 {
        let count = r.pick(&[1., 2., 7., 47., 48., 49., 63., 64., 65., 300., 1024.]);
        let (near, spread) = (
            r.pick(&[0., 1., -300., 1e9, 1e100]),
            r.pick(&[0., 1e-9, 1., 1e4, 1e80]),
        );
        let is_whole = r.int(0, 1) == 0;
        let pixel = |_| {
            let area = if is_whole { 1. } else { r.float(0., 1.) };
            (near + r.float(-spread, spread), area.max(1e-12))
        };
        let (values, areas): (Vec<_>, Vec<_>) = (0..count as usize).map(pixel).unzip();
        let block = blocks::add_up(&values, &areas).unwrap();
        let [area, mean, squares] = exact_moments(&values, &areas);
        let extreme = values
            .iter()
            .fold(0_f64, |most, value| most.max(value.abs()));
        let what = format!("case {case}");
        assert_near(block.area[0], area, area * 1e-15, &what);
        assert_near(block.mean[0], mean, extreme * 1e-15, &what);
        // The distances themselves are rounded.
        let distance = (extreme * 1e-15).powi(2) * area;
        assert_near(block.squares[0], squares, squares * 4e-15 + distance, &what);

        // The same through the statistics, with one pixel after the other as the other way.
        let (mut blocks, mut pixels) = (Moments::default(), Moments::default());
        blocks.add_block(&values, &areas).unwrap();
        for (&value, &area) in values.iter().zip(&areas) {
            pixels.sample(value, area).unwrap();
        }
        for moments in [blocks, pixels] {
            let [weight, found_mean, m2] = moments.floats();
            assert_near(weight, area, area * 1e-15, &what);
            assert_near(found_mean, mean, extreme * 1e-15, &what);
            assert_near(m2, squares, squares * 1e-14 + distance * 100., &what);
        }
    }
}

/// The spread comes only from pixels of which almost nothing is covered, or it is much smaller than
/// what rounding does to the mean.
#[test]
fn tiny_spreads_are_right_or_left_to_others() {
    let r = &mut Random(41);
    let (mut in_blocks, mut one_by_one) = (0, 0);
    for case in 0..400 {
        let count = r.pick(&[3., 4., 10., 47., 48., 100.]) as usize;
        let near = r.pick(&[0.1, 0.3, -7.7, 1e9]);
        let part = r.pick(&[0.3, 0.7, 1.]);
        let odd = [near + 1., near.next_up(), near * (1. + 1e-12)][r.int(0, 2) as usize];
        let odd_area = 10_f64.powi(-r.int(1, 99) as i32);
        let (mut values, mut areas) = (vec![near; count], vec![part; count]);
        for _ in 0..r.int(1, 2) {
            let at = r.int(0, count as i64 - 1) as usize;
            (values[at], areas[at]) = (odd, odd_area);
        }
        let [area, _, squares] = exact_moments(&values, &areas);
        let what = format!("case {case}: {count} of {near} and {odd:e} with {odd_area:e}");
        match blocks::add_up(&values, &areas) {
            Some(block) => {
                assert_near(block.squares[0], squares, squares * 4e-15, &what);
                in_blocks += 1;
            }
            None => one_by_one += 1,
        }
        // Whatever comes first and last, this never fails.
        let mut moments = Moments::default();
        for _ in 0..2 {
            moments.add_block(&values, &areas).unwrap();
        }
        let expected = (squares / area).sqrt();
        let found = moments.stddev().unwrap().unwrap();
        assert_near(found, expected, expected * 1e-14, &what);
    }
    assert!(
        in_blocks > 50 && one_by_one > 50,
        "{in_blocks} {one_by_one}"
    );
}

#[test]
fn equal_values_have_no_spread() {
    for value in [0., -7.3, 0.1, 1e139, 5e-324] {
        for count in [1, 10, 100, 1000] {
            let block = blocks::add_up(&vec![value; count], &vec![0.1; count]).unwrap();
            assert_eq!((block.mean, block.squares), ([value, 0.], [0., 0.]));
        }
    }
}

/// Such values are added up one by one, which switches to fractions of integers if necessary.
#[test]
fn values_that_floats_cannot_square_are_not_added_up_in_blocks() {
    for count in [3, 100] {
        let ones = vec![1.; count];
        let mut values = vec![0.; count];
        assert!(blocks::add_up(&values, &ones).is_some());
        for odd in [1e200, -1e200, f64::NAN, f64::INFINITY] {
            values[count / 2] = odd;
            assert!(blocks::add_up(&values, &ones).is_none(), "{odd}");
        }
        values[count / 2] = 1e-200;
        assert!(blocks::add_up(&values, &ones).is_none());
        assert!(blocks::add_up(&[], &[]).is_none());

        for (odd, area) in [(1e200, 1.), (1e-200, 1.), (1., 1e-200)] {
            let mut areas = ones.clone();
            (values[0], areas[0]) = (odd, area);
            values[1..].fill(0.);
            let mut moments = Moments::default();
            moments.add_block(&values, &areas).unwrap();
            let exact = moments.as_exact().unwrap();
            let expected = {
                let mut exact = ExactMoments::default();
                for (&value, &area) in values.iter().zip(&areas) {
                    let pixel = ExactMoments {
                        weight: rational(area),
                        mean: rational(value),
                        m2: BigRational::zero(),
                    };
                    exact.merge(&pixel).unwrap();
                }
                exact
            };
            let ratio = (exact.m2 / expected.m2).to_f64().unwrap();
            assert!((ratio - 1.).abs() < 1e-14, "{odd} {area}: {ratio}");
        }
    }
}
