//! How the pixels of two rasters lie on each other.
//!
//! Rasters are never resampled. But the pixels of two rasters often consist of whole pixels of the
//! same finer grid, for example if those of one are five times as large, or if they are shifted by
//! half a pixel. On that grid, all pixels of both keep their values and their exact places.
use crate::{
    geotiff_crs,
    longitudes::{TURN, are_degrees},
    model::Grid,
};
use anyhow::{Result, ensure};

/// How far edges of pixels that belong together can be apart, in pixels of the finer grid. Some
/// files have the size of their pixels with few digits.
const TOLERANCE: f64 = 1e-2;
/// How far the corners of rasters can be apart that are measured as if they had the same grid, in
/// pixels. The results stay the same.
const NOISE: f64 = 1e-6;
/// Most parts along a side of a pixel, if the pixels of both rasters have to be divided. Those of
/// one raster can have more.
const MOST_PARTS: usize = 64;
/// A raster cannot begin farther away than this, in pixels.
const FARTHEST: f64 = 1e15;

/// Where the pixels of a raster lie on a grid with pixels of the same size or smaller ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fit {
    /// Column and row of the grid where the raster begins, which can be outside of the grid.
    pub first: [i64; 2],
    /// Columns and rows of the grid that each pixel has.
    pub factor: [usize; 2],
}

impl Fit {
    /// The pixels are those of the grid.
    pub const SAME: Self = Self {
        first: [0; 2],
        factor: [1; 2],
    };
}

/// A grid with the extent of a raster, on which its pixels and those of its weights consist of whole
/// pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Common {
    /// Columns and rows that each pixel of the raster has.
    pub factor: [usize; 2],
    /// Where the weights are. That is nowhere if they do not touch the raster, and can be in two
    /// places if one has longitudes from -180 to 180 and the other from 0 to 360 degrees.
    pub weights: Vec<Fit>,
}

fn have_same_crs(one: &Grid, other: &Grid) -> bool {
    one.crs == other.crs || geotiff_crs::is_same(&one.crs, &other.crs).unwrap_or(false)
}

/// Three corners of a raster: where its rows and columns begin, where the rows end, and where the
/// columns end.
fn corners(grid: &Grid) -> [(f64, f64); 3] {
    let (width, height) = (grid.width as f64, grid.height as f64);
    [(0., 0.), (width, 0.), (0., height)].map(|(x, y)| grid.pixel_to_world(x, y))
}

/// Whether two rasters have the same pixels.
pub(crate) fn have_same_pixels(one: &Grid, other: &Grid) -> bool {
    if (one.width, one.height) != (other.width, other.height) || !have_same_crs(one, other) {
        return false;
    }
    let are_close = |((x, y), corner): ((f64, f64), (f64, f64))| {
        let (column, row) = one.world_to_pixel(x, y);
        let (own_column, own_row) = one.world_to_pixel(corner.0, corner.1);
        (column - own_column).abs() <= NOISE && (row - own_row).abs() <= NOISE
    };
    one.transform == other.transform || corners(other).into_iter().zip(corners(one)).all(are_close)
}

/// Find the coarsest grid on which the pixels of a raster and those of its weights consist of whole
/// pixels.
pub(crate) fn common_grid(raster: &Grid, weights: &Grid) -> Result<Common> {
    ensure!(
        have_same_crs(raster, weights),
        "the weights raster is in {}, but the raster is in {}, and rasters are not reprojected",
        crate::projection::title(&weights.crs),
        crate::projection::title(&raster.crs)
    );
    // In columns and rows of the raster.
    let [begin, row_end, column_end] = corners(weights).map(|(x, y)| raster.world_to_pixel(x, y));
    let size = [raster.width as f64, raster.height as f64];
    let count = [weights.width as f64, weights.height as f64];
    let ratio = [
        (row_end.0 - begin.0) / count[0],
        (column_end.1 - begin.1) / count[1],
    ];
    let is_upright = raster.transform[2] == 0. && raster.transform[4] == 0.;
    let turns: &[f64] = if is_upright && are_degrees(&raster.crs) {
        &[0., 1., -1., 2., -2.]
    } else {
        &[0.]
    };
    let turn = TURN / raster.transform[1];
    let touches = |axis: usize, begin: f64| {
        let end = begin + count[axis] * ratio[axis];
        let tolerance = TOLERANCE * ratio[axis].min(1.);
        begin.max(0.) + tolerance < end.min(size[axis])
    };
    // How far the rows end above or below where they begin, and the columns to the left or right.
    let skew = [column_end.0 - begin.0, row_end.1 - begin.1].map(f64::abs);
    let is_turned = skew.iter().any(|&skew| skew > TOLERANCE)
        || ratio.iter().any(|&ratio| ratio.is_nan() || ratio <= 0.);
    let columns = turns.iter().map(|&count| begin.0 + count * turn);
    let columns: Vec<f64> = columns.filter(|&begin| touches(0, begin)).collect();
    if !is_turned && (columns.is_empty() || !touches(1, begin.1)) {
        return Ok(Common {
            factor: [1; 2],
            weights: Vec::new(),
        });
    }
    let across = || divide(size[0], &columns, count[0], ratio[0]);
    let down = || divide(size[1], &[begin.1], count[1], ratio[1]);
    let found = (!is_turned).then(|| across().zip(down())).flatten();
    let found = found.filter(|(across, down)| {
        let parts = [across.parts, down.parts];
        (0..2).all(|axis| skew[axis] * parts[axis] as f64 <= TOLERANCE)
    });
    let Some((across, down)) = found else {
        let describe = |grid: &Grid| {
            let [x, across, a, y, b, down] = grid.transform;
            let turned = if (a, b) == (0., 0.) {
                ""
            } else {
                " and turned"
            };
            format!("{across} by {down}{turned}, from ({x}, {y}) on")
        };
        anyhow::bail!(
            "the pixels of the weights raster ({}) do not consist of whole pixels of the raster \
             ({}) or the other way round, and rasters are not resampled. Bring one of them to the \
             pixels of the other first",
            describe(weights),
            describe(raster)
        );
    };
    let place = |&first: &i64| Fit {
        first: [first, down.firsts[0]],
        factor: [across.factor, down.factor],
    };
    Ok(Common {
        factor: [across.parts, down.parts],
        weights: across.firsts.iter().map(place).collect(),
    })
}

/// How the pixels of two rasters lie on each other along one side.
struct Division {
    /// How many parts each pixel of the raster has, and each one of the other raster.
    parts: usize,
    factor: usize,
    /// The parts with which the other raster begins, for each of its places.
    firsts: Vec<i64>,
}

/// Divide the pixels of a raster into as few parts as possible, so that those of another raster
/// consist of whole parts. That has `count` pixels, which are `ratio` times as large, and begins at
/// some places.
fn divide(size: f64, begins: &[f64], count: f64, ratio: f64) -> Option<Division> {
    // Pixels of one of the rasters have so many parts.
    let several = (1..=MOST_PARTS).map(|n| n as f64);
    let of_other = several.clone().map(|n| (n / ratio).round());
    let mut candidates: Vec<f64> = several.chain(of_other).collect();
    candidates.retain(|&parts| parts >= 1. && parts * size <= 1e7);
    candidates.sort_by(f64::total_cmp);
    candidates.dedup();
    candidates.into_iter().find_map(|parts| {
        let factor = (parts * ratio).round();
        // By how much the pixels of the other raster are too large.
        let drift = parts * ratio - factor;
        let first = |&begin: &f64| {
            // The edges of its pixels that lie on the raster.
            let edges = [(-begin / ratio).floor(), ((size - begin) / ratio).ceil()];
            let edges = edges.map(|edge| edge.clamp(0., count));
            let first = (parts * begin + edges[0] * drift).round();
            let off = |edge: f64| (parts * begin + edge * drift - first).abs();
            let fits = first.abs() <= FARTHEST && edges.into_iter().all(|e| off(e) <= TOLERANCE);
            fits.then_some(first as i64)
        };
        let firsts = begins.iter().map(first).collect::<Option<_>>()?;
        (factor >= 1.).then_some(Division {
            parts: parts as usize,
            factor: factor as usize,
            firsts,
        })
    })
}

impl Common {
    /// The grid itself.
    pub fn grid(&self, raster: &Grid) -> Grid {
        let [across, down] = self.factor;
        let [x, a, b, y, c, d] = raster.transform;
        let (columns, rows) = (across as f64, down as f64);
        Grid {
            width: raster.width * across,
            height: raster.height * down,
            transform: [x, a / columns, b / rows, y, c / columns, d / rows],
            crs: raster.crs.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid([width, height]: [usize; 2], transform: [f64; 6], crs: &str) -> Grid {
        Grid {
            width,
            height,
            transform,
            crs: crs.into(),
        }
    }

    /// A raster in meters with square pixels.
    fn square(size: [usize; 2], x: f64, y: f64, pixel: f64) -> Grid {
        grid(size, [x, pixel, 0., y, 0., -pixel], "EPSG:32632")
    }

    fn fit(first: [i64; 2], factor: [usize; 2]) -> Fit {
        Fit { first, factor }
    }

    fn found(raster: &Grid, weights: &Grid) -> ([usize; 2], Vec<Fit>) {
        let common = common_grid(raster, weights).unwrap();
        (common.factor, common.weights)
    }

    #[test]
    fn pixels_of_other_sizes_and_places_have_a_common_grid() {
        let raster = square([100, 80], 1000., 9000., 10.);
        // The same ones, and others that begin before and after.
        assert_eq!(found(&raster, &raster), ([1, 1], vec![fit([0, 0], [1, 1])]));
        let other = square([300, 5], 700., 8700., 10.);
        assert_eq!(
            found(&raster, &other),
            ([1, 1], vec![fit([-30, 30], [1, 1])])
        );
        // Larger and smaller ones.
        let large = square([9, 9], 850., 9100., 50.);
        assert_eq!(
            found(&raster, &large),
            ([1, 1], vec![fit([-15, -10], [5, 5])])
        );
        let small = square([4000, 4000], 995., 9001., 0.5);
        assert_eq!(
            found(&raster, &small),
            ([20, 20], vec![fit([-10, -2], [1, 1])])
        );
        // Neither consists of the other: 10 and 15 are both multiples of 5.
        let other = square([50, 50], 1000., 9000., 15.);
        assert_eq!(found(&raster, &other), ([2, 2], vec![fit([0, 0], [3, 3])]));
        // Shifted by half a pixel, and by a third of a smaller one.
        let other = square([50, 50], 1005., 9000., 10.);
        assert_eq!(found(&raster, &other), ([2, 1], vec![fit([1, 0], [2, 1])]));
        let other = square([5000, 50], 1000. + 0.1 / 3., 9000., 0.1);
        assert_eq!(
            found(&raster, &other),
            ([300, 100], vec![fit([1, 0], [3, 1])])
        );
        // Three times 30 of them are nine of the other ones, and the other way round.
        let coarse = square([10, 10], 1000., 9000., 1000.);
        let fine = square([500, 500], 1000., 9000., 30.);
        assert_eq!(
            found(&coarse, &fine),
            ([100, 100], vec![fit([0, 0], [3, 3])])
        );
        assert_eq!(
            found(&fine, &coarse),
            ([3, 3], vec![fit([0, 0], [100, 100])])
        );
        // Larger in one direction and smaller in the other.
        let mut other = square([50, 5000], 1000., 9000., 20.);
        other.transform[5] = -2.5;
        assert_eq!(found(&raster, &other), ([1, 4], vec![fit([0, 0], [2, 1])]));

        let fine = common_grid(&raster, &small).unwrap().grid(&raster);
        assert_eq!((fine.width, fine.height), (2000, 1600));
        assert_eq!(fine.transform, [1000., 0.5, 0., 9000., 0., -0.5]);
    }

    #[test]
    fn rounded_numbers_do_not_matter() {
        // 30 arc seconds with few digits, and stored as a 32-bit float.
        let exact = grid(
            [43_200, 21_600],
            [-180., 1. / 120., 0., 90., 0., -1. / 120.],
            "EPSG:4326",
        );
        for pixel in [0.008333333, f64::from(1f32 / 120.)] {
            let other = grid(
                [43_200, 21_600],
                [-180., pixel, 0., 90., 0., -pixel],
                "OGC:CRS84",
            );
            assert_eq!(found(&exact, &other).0, [1, 1]);
            assert!(!have_same_pixels(&exact, &other));
            // Far from the corner, what counts is how they lie there.
            let part = grid(
                [120, 120],
                [100., 1. / 120., 0., -50., 0., -1. / 120.],
                "EPSG:4326",
            );
            let (factor, weights) = found(&part, &other);
            assert_eq!(factor, [1, 1]);
            assert_eq!(weights, [fit([-33_600, -16_800], [1, 1])]);
        }
        let mut other = exact.clone();
        other.transform[1] += 1e-16;
        other.transform[0] += 1e-13;
        assert!(have_same_pixels(&exact, &other));
        other.transform[0] += 1e-7;
        assert!(!have_same_pixels(&exact, &other));
    }

    #[test]
    fn weights_can_be_on_both_sides_of_a_meridian() {
        // Climate data from 0 to 360 degrees, whose first pixel has its center at 0.
        let raster = grid(
            [1440, 721],
            [-0.125, 0.25, 0., 90.125, 0., -0.25],
            "EPSG:4326",
        );
        let weights = grid(
            [8640, 4320],
            [-180., 1. / 24., 0., 90., 0., -1. / 24.],
            "EPSG:4326",
        );
        let (factor, places) = found(&raster, &weights);
        assert_eq!(factor, [6, 6]);
        assert_eq!(places, [fit([-4317, 3], [1, 1]), fit([4323, 3], [1, 1])]);
        // A map in meters has only one place.
        let mut raster = raster;
        let mut weights = weights;
        for grid in [&mut raster, &mut weights] {
            grid.crs = "EPSG:3857".into();
        }
        assert_eq!(found(&raster, &weights).1.len(), 1);
    }

    #[test]
    fn turned_rasters_fit_if_both_are_turned() {
        let turned = |x: f64, y: f64, pixel: f64| {
            let transform = [x, 0.8 * pixel, 0.6 * pixel, y, 0.6 * pixel, -0.8 * pixel];
            grid([40, 30], transform, "EPSG:3857")
        };
        let raster = turned(10., 20., 2.);
        assert!(have_same_pixels(&raster, &turned(10., 20., 2.)));
        // One column to the right and two rows down.
        let other = turned(10. + 1.6 + 2.4, 20. + 1.2 - 3.2, 2.);
        assert_eq!(found(&raster, &other), ([1, 1], vec![fit([1, 2], [1, 1])]));
        assert_eq!(found(&raster, &turned(10., 20., 1.)).0, [2, 2]);
        let upright = grid([40, 30], [10., 2., 0., 20., 0., -2.], "EPSG:3857");
        let fault = common_grid(&raster, &upright).unwrap_err().to_string();
        assert!(fault.contains("and turned"), "{fault}");
        assert!(fault.contains("rasters are not resampled"), "{fault}");
    }

    #[test]
    fn what_does_not_fit_is_refused() {
        let raster = square([100, 80], 1000., 9000., 10.);
        for other in [
            square([100, 80], 1000., 9000., std::f64::consts::PI),
            square([100, 80], 1001.2345, 9000., 10.),
        ] {
            let fault = common_grid(&raster, &other).unwrap_err().to_string();
            assert!(fault.contains("do not consist of whole pixels"), "{fault}");
        }
        // The rows run from south to north.
        let mut other = raster.clone();
        other.transform = [1000., 10., 0., 8200., 0., 10.];
        assert!(common_grid(&raster, &other).is_err());
        let mut other = raster.clone();
        other.crs = "EPSG:32633".into();
        let fault = common_grid(&raster, &other).unwrap_err().to_string();
        assert!(
            fault.contains("the weights raster is in EPSG:32633"),
            "{fault}"
        );
        // It lies somewhere else, or only touches the raster.
        for x in [5000., 2000.] {
            let other = square([100, 80], x, 9000., 10.);
            assert_eq!(found(&raster, &other), ([1, 1], Vec::new()));
        }
        // It is turned by half a degree, which moves its last corners by most of a pixel.
        let raster = square([100, 80], 0., 1e5, 1000.);
        let (sin, cos) = 0.5f64.to_radians().sin_cos();
        let transform = [5000., 10. * cos, 10. * sin, 9e4, 10. * sin, -10. * cos];
        for size in [[100, 100], [100, 1], [1, 100]] {
            let other = grid(size, transform, "EPSG:32632");
            assert!(common_grid(&raster, &other).is_err());
        }
    }

    #[test]
    fn a_few_small_pixels_are_enough_to_touch() {
        // A thousand of them are as wide as one pixel of the raster.
        let raster = square([100, 80], 0., 8e4, 1000.);
        for overlap in [1, 5, 12] {
            let x = 1e5 - f64::from(overlap);
            let weights = square([2000, 2000], x, 8e4, 1.);
            let first = 100_000 - i64::from(overlap);
            let expected = ([1000, 1000], vec![fit([first, 0], [1, 1])]);
            assert_eq!(found(&raster, &weights), expected);
            // The other way round.
            let expected = ([1, 1], vec![fit([-first, 0], [1000, 1000])]);
            assert_eq!(found(&weights, &raster), expected);
        }
        // It is smaller than a hundredth of a pixel.
        let weights = square([3, 2], 5000., 7e4, 1.);
        assert_eq!(found(&raster, &weights).1, [fit([5000, 10_000], [1, 1])]);
        let weights = square([2000, 2000], 1e5, 8e4, 1.);
        assert_eq!(found(&raster, &weights), ([1, 1], Vec::new()));
    }
}
