//! Systems that mean different places by the same longitude and latitude.
//!
//! What is known about them without grids is right to within a few metres, as it is in PROJ.
use super::{
    Datum,
    tables::{Geographic, half_axes},
};
use std::f64::consts::PI;

static SHIFTS: &str = include_str!("shifts.txt");

/// The number of WGS 84, and both of its half axes in metres.
pub(super) const WGS_84: u32 = 4326;
pub(super) const WGS_84_AXES: (f64, f64) = (6_378_137., 6_356_752.314_245_179);

type Point = [f64; 3];

/// The same longitude in degrees, from -180 to 180.
pub(super) fn within_half_a_turn(longitude: f64) -> f64 {
    if (-180. ..=180.).contains(&longitude) {
        longitude
    } else {
        (longitude + 180.).rem_euclid(360.) - 180.
    }
}

/// One of the ways from a system to another. They have their middle somewhere else, and may be
/// turned a little.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shift {
    /// Where it is meant for: west, south, east and north in degrees.
    place: Option<[f64; 4]>,
    /// What is added to longitudes and latitudes before and after the rest, in degrees.
    before: [f64; 2],
    after: [f64; 2],
    /// The ellipsoid that they are on after `before` is added, and before `after` is, if it is
    /// not the one of the system.
    first: Option<(f64, f64)>,
    last: Option<(f64, f64)>,
    /// A point at p metres from the middle of the Earth gets to `turn * p + moved`.
    turn: [Point; 3],
    moved: Point,
    /// The factor in `turn` that makes everything larger or smaller.
    scale: f64,
}

/// How to get to WGS 84: x, y and z in metres, turns in arc-seconds and a scale in parts per
/// million, in this order. These are the numbers of a position vector transformation, and of
/// `TOWGS84`.
pub(super) type Numbers = [f64; 7];

/// A Helmert scale as a factor, as in a WKT2 abridged transformation.
pub(super) fn scale_factor(ppm: f64) -> f64 {
    1. + ppm * 1e-6
}

/// The first three of them, or all, if they are possible.
pub(super) fn numbers(given: &[f64]) -> Option<Numbers> {
    let mut all = [0.; 7];
    let is_right = matches!(given.len(), 3 | 7) && given.iter().all(|number| number.is_finite());
    all.get_mut(..given.len())?.copy_from_slice(given);
    (is_right && all[6] > -1e6).then_some(all)
}

impl Shift {
    fn new([x, y, z, rx, ry, rz, scale]: Numbers) -> Self {
        let [rx, ry, rz] = [rx, ry, rz].map(|turn| (turn / 3600.).to_radians());
        let scale = scale_factor(scale);
        let turn = [[1., -rz, ry], [rz, 1., -rx], [-ry, rx, 1.]];
        Self {
            place: None,
            before: [0.; 2],
            after: [0.; 2],
            first: None,
            last: None,
            turn: turn.map(|row| row.map(|value| scale * value)),
            moved: [x, y, z],
            scale,
        }
    }

    /// A line of the table.
    fn read(line: &str) -> Option<Self> {
        let read = |text: &str| -> Option<Vec<f64>> {
            text.split(' ').map(|word| word.parse().ok()).collect()
        };
        let (place, given) = match line.split_once(" | ") {
            Some((place, given)) => (Some(read(place)?.try_into().ok()?), read(given)?),
            None => (None, read(line)?),
        };
        if let [a, b, c, d, e, f, g, h, i, x, y, z] = given[..] {
            // A turn that is too large for simple formulas.
            return Some(Self {
                place,
                turn: [[a, b, c], [d, e, f], [g, h, i]],
                scale: a.hypot(b).hypot(c),
                ..Self::new(numbers(&[x, y, z])?)
            });
        }
        let (simple, others) = given.split_at(given.len().min(7));
        let (before, first) = match *others {
            [] => ([0.; 2], None),
            [east, north] => ([east, north], None),
            [east, north, a, second] => ([east, north], Some(half_axes(a, second))),
            _ => return None,
        };
        Some(Self {
            place,
            before,
            first,
            ..Self::new(numbers(simple)?)
        })
    }

    /// The way back. Like PROJ, this takes rows for columns, which is almost right for small
    /// turns, and exactly for a matrix.
    fn back(&self) -> Self {
        let square = self.scale * self.scale;
        let turn = [0, 1, 2].map(|i| [0, 1, 2].map(|k| self.turn[k][i] / square));
        Self {
            place: self.place,
            before: self.after.map(|offset| -offset),
            after: self.before.map(|offset| -offset),
            first: self.last,
            last: self.first,
            turn,
            moved: apply(&turn, self.moved).map(|value| -value),
            scale: self.scale.recip(),
        }
    }

    /// Whether every place stays where it is, if the ellipsoid is the same.
    fn is_nothing(&self) -> bool {
        self.moved == [0.; 3]
            && self.turn == [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]]
            && self.before == [0.; 2]
            && self.after == [0.; 2]
    }

    /// Whether it is meant for a place, in degrees.
    fn is_for(&self, longitude: f64, latitude: f64) -> bool {
        self.place.is_none_or(|[west, south, east, north]| {
            let longitude = within_half_a_turn(longitude);
            let is_between = if west <= east {
                west <= longitude && longitude <= east
            } else {
                longitude >= west || longitude <= east
            };
            is_between && south <= latitude && latitude <= north
        })
    }
}

fn apply(turn: &[Point; 3], [x, y, z]: Point) -> Point {
    turn.map(|[a, b, c]| a * x + b * y + c * z)
}

/// The way from the longitudes and latitudes of one system to those of another.
#[derive(Debug)]
pub(super) struct Shifts {
    /// Up to two shifts after each other. The first one that is meant for a place counts.
    steps: Vec<Vec<Shift>>,
    from: (f64, f64),
    to: (f64, f64),
}

/// Systems for which some numbers in the dataset of EPSG are wrong, so that programs with PROJ are
/// off by 190 m in Thailand (Indian 1975), and by 1.6 km in Kosovo (MGI 1901 and its own system).
/// The tables have better ones, see `scripts/crs_tables.py`.
const CORRECTED: [u32; 3] = [4240, 3906, 9140];

/// Whether two datums are the same, as far as anybody can know. Nothing is known about one that
/// only has an ellipsoid. If the other one has the same, both probably are the same.
fn are_the_same(from: &Datum, to: &Datum) -> bool {
    let is_unknown = |datum: &Datum| datum.known.is_none() && datum.shift.is_none();
    from.is_same(to) || (is_unknown(from) || is_unknown(to)) && from.has_same_shape(to)
}

/// Whether a system is from before satellites, and so some way off WGS 84.
fn is_old(datum: &Datum) -> bool {
    datum.known.is_some_and(|code| match table(code, WGS_84) {
        Some(shifts) => !shifts.iter().all(Shift::is_nothing),
        None => (datum.axes.0 - WGS_84_AXES.0).abs() > 1.,
    })
}

/// Whether somebody with grids may know more about the difference between two datums. Without them,
/// it is only right to a few metres.
pub(super) fn may_be_better(from: &Datum, to: &Datum) -> bool {
    let codes = [from, to].map(|datum| datum.known);
    let is_corrected = |code: &u32| CORRECTED.contains(code);
    if are_the_same(from, to) || codes.iter().flatten().any(is_corrected) {
        return false;
    }
    let is_listed = |one, other| table(one, other).is_some() || table(other, one).is_some();
    let [one, other] = codes;
    is_old(from) || is_old(to) || one.zip(other).is_some_and(|(a, b)| is_listed(a, b))
}

impl Shifts {
    /// `None` if both mean the same places, or if nobody knows better.
    pub fn new(from: &Datum, to: &Datum) -> Option<Self> {
        if are_the_same(from, to) {
            return None;
        }
        let back = |shifts: Vec<Shift>| shifts.iter().map(Shift::back).collect::<Vec<_>>();
        if let (Some(one), Some(other)) = (from.known, to.known) {
            let direct = table(one, other).or_else(|| table(other, one).map(back));
            if let Some(shifts) = direct {
                let is_nothing = from.axes == to.axes && shifts.iter().all(Shift::is_nothing);
                return (!is_nothing).then(|| Self {
                    steps: vec![shifts],
                    from: from.axes,
                    to: to.axes,
                });
            }
        }
        let around = |datum: &Datum| match datum.known {
            Some(code) => table(code, WGS_84),
            None => datum.shift.map(|numbers| vec![Shift::new(numbers)]),
        };
        let (there, onward) = (around(from), around(to));
        // Such as systems that only differ in their prime meridian.
        if there == onward && (there.is_none() || from.axes == to.axes) {
            return None;
        }
        let onward = onward.map(back);
        // Otherwise it means the longitudes and latitudes of WGS 84. Those of satellite images and
        // weather models do, even where their maps are those of a sphere.
        let axes = |is_known: bool, datum: &Datum| if is_known { datum.axes } else { WGS_84_AXES };
        Some(Self {
            from: axes(there.is_some(), from),
            to: axes(onward.is_some(), to),
            steps: [there, onward].into_iter().flatten().collect(),
        })
    }

    /// Where a place is in the other system. Both are in degrees, east of Greenwich.
    pub fn apply(&self, longitude: f64, latitude: f64) -> (f64, f64) {
        let shifts = self.steps.iter().filter_map(|shifts| {
            let shift = shifts
                .iter()
                .find(|shift| shift.is_for(longitude, latitude));
            shift.or(shifts.last())
        });
        let (mut place, mut after, mut to) = ([longitude, latitude], [0.; 2], self.to);
        let mut point = None;
        for shift in shifts {
            let here = point.unwrap_or_else(|| {
                place = [0, 1].map(|i| place[i] + shift.before[i]);
                to_space(shift.first.unwrap_or(self.from), place)
            });
            let moved = apply(&shift.turn, here);
            point = Some([0, 1, 2].map(|i| moved[i] + shift.moved[i]));
            after = shift.after;
            to = shift.last.unwrap_or(self.to);
        }
        if let Some(point) = point {
            place = from_space(to, point);
        }
        (place[0] + after[0], place[1] + after[1])
    }
}

/// The lines with the way from one system to another.
fn table(from: u32, to: u32) -> Option<Vec<Shift>> {
    if from == to {
        return None;
    }
    let mut lines = SHIFTS.lines();
    let (from, end) = (from.to_string(), format!(" > {to}"));
    lines.find(|line| {
        let systems = line.strip_suffix(&end);
        systems.is_some_and(|systems| systems.split(' ').any(|system| system == from))
    })?;
    let shifts = lines.take_while(|line| !line.contains('>'));
    Some(shifts.filter_map(Shift::read).collect())
}

/// The place on an ellipsoid in metres from its middle.
fn to_space((a, b): (f64, f64), [longitude, latitude]: [f64; 2]) -> Point {
    let (sine, cosine) = latitude.to_radians().sin_cos();
    let (east, front) = longitude.to_radians().sin_cos();
    let ratio = (b / a) * (b / a);
    let radius = a / (1. - (1. - ratio) * sine * sine).sqrt();
    let level = radius * cosine;
    [level * front, level * east, radius * ratio * sine]
}

/// The longitude and latitude of a point close to an ellipsoid. By the method of B. R. Bowring.
fn from_space((a, b): (f64, f64), [x, y, z]: Point) -> [f64; 2] {
    let level = x.hypot(y);
    let (sine, cosine) = (z * a).atan2(level * b).sin_cos();
    let rest = a * a - b * b;
    let latitude = (z + rest / b * sine.powi(3)).atan2(level - rest / a * cosine.powi(3));
    let longitude = if level == 0. { 0. } else { y.atan2(x) };
    [longitude, latitude].map(|angle: f64| angle * (180. / PI))
}

impl From<Geographic> for Datum {
    fn from(system: Geographic) -> Self {
        Self {
            axes: system.axes,
            known: Some(system.code),
            other: system.other,
            shift: None,
            name: String::new(),
        }
    }
}

/// The half axes of WGS 84 are the ones of the table.
#[test]
fn the_shape_of_wgs_84_is_the_one_of_the_table() {
    let (a, b) = half_axes(6_378_137., 298.257_223_563);
    assert!((a, b) == WGS_84_AXES, "{a} {b}");
}
