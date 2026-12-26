//! Maps of the whole world whose parallels are curves, or that have several pieces. They all are
//! maps of a sphere.
use super::{FRAC_PI_2, Map, PI, Pair, Plan, SAME, root, search, wrap};
use anyhow::{Result, ensure};
use std::f64::consts::SQRT_2;

/// The map of D. Aitoff, or the mean of it and of an equidistant cylinder, by O. Winkel.
pub(super) struct Aitoff {
    /// The width of that cylinder.
    pub also: Option<f64>,
}

impl Map for Aitoff {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (sine, cosine) = latitude.sin_cos();
        let (east, near) = (longitude / 2.).sin_cos();
        // The angle from the middle of the map, for half of the longitude.
        let level = (cosine * east).hypot(sine);
        let angle = level.atan2(cosine * near);
        let scale = if level > 0. { angle / level } else { 1. };
        let (x, y) = (2. * scale * cosine * east, scale * sine);
        Some(match self.also {
            Some(width) => ((x + longitude * width) / 2., (y + latitude) / 2.),
            None => (x, y),
        })
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        if self.also.is_none() {
            let radius = (x / 2.).hypot(y);
            let (sine, near) = radius.sin_cos();
            let scale = if radius > 0. { sine / radius } else { 1. };
            let longitude = 2. * (scale * x / 2.).atan2(near);
            return (radius <= FRAC_PI_2 + 1e-9)
                .then(|| (longitude, (scale * y).clamp(-1., 1.).asin()));
        }
        let start = (x.clamp(-2.5, 2.5) * 1.2, y.clamp(-1.4, 1.4));
        search(|east, north| self.forward(east, north), (x, y), start)
    }
}

/// The map of E. Hammer: half of a map around a point of the equator, twice as wide.
pub(super) struct Hammer;

impl Map for Hammer {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (east, near) = (longitude / 2.).sin_cos();
        let scale = (2. / (1. + latitude.cos() * near)).sqrt();
        Some((2. * scale * latitude.cos() * east, scale * latitude.sin()))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let square = 1. - x * x / 16. - y * y / 4.;
        let scale = square.sqrt();
        let longitude = 2. * (x * scale).atan2(2. * (2. * square - 1.));
        (square >= 0.5 - 1e-9).then(|| (longitude, (y * scale).clamp(-1., 1.).asin()))
    }
}

/// The seventh map of K. Wagner.
pub(super) struct Wagner;

impl Map for Wagner {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let sine = 65_f64.to_radians().sin() * latitude.sin();
        let cosine = (1. - sine * sine).sqrt();
        let (east, near) = (longitude / 3.).sin_cos();
        let scale = 1. / ((1. + cosine * near) / 2.).sqrt();
        Some((2.66723 * cosine * east * scale, 1.24104 * sine * scale))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        // It is a stretched part of a map around a point of the equator.
        let (x, y) = (x / 2.66723, y / 1.24104);
        let square = 1. - (x * x + y * y) / 4.;
        let scale = square.sqrt();
        let sine = y * scale / 65_f64.to_radians().sin();
        let longitude = 3. * (x * scale).atan2(2. * square - 1.);
        (sine.abs() <= 1. + 1e-9).then(|| (longitude, sine.clamp(-1., 1.).asin()))
    }
}

/// The map of A. J. van der Grinten, a circle. The usual formulas are changed so that they never
/// subtract numbers that are almost the same.
pub(super) struct Grinten;

impl Map for Grinten {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let part = (latitude.abs() / FRAC_PI_2).min(1.);
        if part < SAME {
            return Some((longitude, 0.));
        }
        let straight = (part.asin() / 2.).tan();
        if longitude.abs() < SAME || part > 1. - SAME {
            return Some((0., (PI * straight).copysign(latitude)));
        }
        let a = (PI / longitude - longitude / PI).abs() / 2.;
        let t = straight.recip();
        let g = (1. + t) / 2.;
        let p = g * (t + straight - 1.);
        let (rest, above) = (p * p - g, p * p - g * g);
        let root = (a * a * rest * rest + (p * p + a * a) * above)
            .max(0.)
            .sqrt();
        let x = above / (root + a * rest);
        let root = (a * a * (p * p - t) + above).max(0.).sqrt();
        let y = (a * a * t + g * g) / (p * (a * a + g) + a * root);
        Some(((PI * x).copysign(longitude), (PI * y).copysign(latitude)))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (x, y) = (x / PI, y / PI);
        let square = x * x + y * y;
        if !(square <= 1. + 1e-9) {
            return None;
        }
        let turn = 1. + 2. * (x * x - y * y) + square * square;
        let below = turn.max(0.).sqrt() + (1. - square).max(0.);
        let longitude = if x == 0. {
            0.
        } else {
            (2. * PI * x / below).clamp(-PI, PI)
        };
        // Along a meridian, y is the farther to the north the higher the latitude is.
        let north = |latitude: f64| {
            let place = self.forward(longitude, latitude);
            place.map_or(0., |(_, north)| north / PI - y.abs())
        };
        let latitude = root(north, 0., FRAC_PI_2);
        Some((longitude, latitude.copysign(y)))
    }
}

/// The map in which the distances from two points are right.
pub(super) struct TwoPoints {
    /// Sine and cosine of the latitudes of both points, and half of the longitude between them.
    points: [Pair; 2],
    half: f64,
    /// The angle between the points.
    apart: f64,
}

impl TwoPoints {
    pub fn new(plan: &Plan, middle: &mut f64) -> Result<Self> {
        let values = plan.values;
        let points = [values.lat_1, values.lat_2].map(f64::sin_cos);
        let half = wrap(values.lon_2 - values.lon_1) / 2.;
        *middle = values.lon_1 + half;
        let [one, two] = points;
        let (east, near) = (2. * half).sin_cos();
        let north = one.1 * two.0 - one.0 * two.1 * near;
        let apart = (two.1 * east).hypot(north);
        let apart = apart.atan2(one.0 * two.0 + one.1 * two.1 * near);
        ensure!(
            apart > SAME && PI - apart > SAME,
            "the two points of the map are the same or antipodal"
        );
        Ok(Self {
            points,
            half,
            apart,
        })
    }
}

impl Map for TwoPoints {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (sine, cosine) = latitude.sin_cos();
        let [one, two] = self.points;
        let away = |point: Pair, longitude: f64| {
            let (east, near) = longitude.sin_cos();
            let north = point.1 * sine - point.0 * cosine * near;
            (cosine * east)
                .hypot(north)
                .atan2(point.0 * sine + point.1 * cosine * near)
        };
        let (east, west) = (longitude + self.half, longitude - self.half);
        let (first, second) = (away(one, east).powi(2), away(two, west).powi(2));
        let apart = self.apart * self.apart;
        let more = first - second;
        let rest = apart - more;
        let y = (4. * apart * second - rest * rest).max(0.).sqrt();
        // On which side of the line through both points it is.
        let side = one.1 * two.1 * (2. * self.half).sin() * sine
            - cosine * (one.1 * two.0 * east.sin() - one.0 * two.1 * west.sin());
        let scale = 0.5 / self.apart;
        Some((scale * more, scale * if side < 0. { -y } else { y }))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let half = self.apart / 2.;
        let (first, second) = ((x + half).hypot(y), (x - half).hypot(y));
        if first.max(second) > PI + 1e-9 || first + second + self.apart > 2. * PI + 1e-9 {
            return None;
        }
        // The angles from both points give two of the three coordinates in space, in which the
        // points are vectors.
        let (one, two) = (first.cos(), second.cos());
        let vector = |point: Pair, longitude: f64| {
            let (east, near) = longitude.sin_cos();
            [point.1 * near, point.1 * east, point.0]
        };
        let a = vector(self.points[0], -self.half);
        let b = vector(self.points[1], self.half);
        let c = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let (cosine, square) = (self.apart.cos(), self.apart.sin().powi(2));
        let (p, q) = ((one - two * cosine) / square, (two - one * cosine) / square);
        // This is only right within some centimetres near the line through both points, but the
        // map is one of the whole world.
        let rest = 1. - p * p - q * q - 2. * p * q * cosine;
        let side = if y == 0. {
            0.
        } else {
            (rest.max(0.) / square).sqrt().copysign(y)
        };
        let [u, v, w] = [0, 1, 2].map(|k| p * a[k] + q * b[k] + side * c[k]);
        Some((v.atan2(u), w.atan2(u.hypot(v))))
    }
}

/// The map of J. P. Goode in several pieces, so that either the land or the oceans are whole.
/// Near the equator it is a sinusoidal map, and elsewhere that of K. Mollweide.
pub(super) struct Goode {
    /// For the north and the south, the pieces from west to east. Each has the longitude to
    /// which it reaches, and that in its middle.
    pieces: [&'static [(f64, f64)]; 2],
    /// The latitude at which one map ends and the other one starts.
    change: f64,
    /// How far the outer parts are moved to the equator.
    shift: f64,
    is_land: bool,
}

/// The latitude at which both maps have the same scale, 40° 44' 11.8".
const CHANGE: f64 = (40. + 44. / 60. + 11.8 / 3600.) * PI / 180.;

impl Goode {
    pub fn whole() -> Self {
        let all: &[_] = &[(180., 0.)];
        Self {
            // PROJ has fewer digits for this one, and so do the rasters that were made with it.
            change: (40. + 44. / 60.) * PI / 180.,
            shift: 0.0528,
            ..Self::new([all, all], true)
        }
    }

    pub fn land() -> Self {
        let north: &[_] = &[(-40., -100.), (180., 30.)];
        let south: &[_] = &[(-100., -160.), (-20., -60.), (80., 20.), (180., 140.)];
        Self::new([north, south], true)
    }

    pub fn oceans() -> Self {
        let north: &[_] = &[(-90., -140.), (60., -10.), (180., 130.)];
        let south: &[_] = &[(-60., -110.), (90., 20.), (180., 150.)];
        Self::new([north, south], false)
    }

    fn new(pieces: [&'static [(f64, f64)]; 2], is_land: bool) -> Self {
        Self {
            pieces,
            change: CHANGE,
            shift: mollweide(CHANGE).1 - CHANGE,
            is_land,
        }
    }

    /// Edges and middle of the piece with a longitude, or with an x on the map.
    fn piece(&self, along: f64, is_south: bool) -> (f64, f64, f64) {
        let pieces = self.pieces[usize::from(is_south)];
        let east = |piece: &(f64, f64)| piece.0.to_radians();
        // PROJ gives the edges of the oceans to the pieces in the west in one case, and in the
        // other one to the outer pieces.
        let at = pieces.iter().position(|piece| along <= east(piece));
        let at = at.unwrap_or(pieces.len() - 1);
        let west = if at == 0 { -PI } else { east(&pieces[at - 1]) };
        (west, east(&pieces[at]), pieces[at].1.to_radians())
    }

    /// Whether the map shows a place again on another piece, so that Greenland, for example, is
    /// whole.
    fn is_repeated(&self, middle: f64, longitude: f64, latitude: f64) -> bool {
        const LAND: &[[f64; 4]] = &[
            [-100., -40., -10., 60.],
            [30., 180., 200., 50.],
            [30., -50., -40., 60.],
        ];
        const OCEANS: &[[f64; 4]] = &[
            [-140., -200., -180., 50.],
            [130., 180., 200., 50.],
            [20., 90., 100., -40.],
        ];
        let lists = if self.is_land { LAND } else { OCEANS };
        let (middle, longitude) = (middle.to_degrees(), longitude.to_degrees());
        lists.iter().any(|&[of, west, east, from]| {
            (of - middle).abs() < 1e-6
                && (west - 1e-8..=east + 1e-8).contains(&longitude)
                && latitude.to_degrees() * from.signum() >= from.abs() - 1e-8
        })
    }
}

/// The width of a radian of longitude and the height, on the map of K. Mollweide.
fn mollweide(latitude: f64) -> Pair {
    let wanted = PI * latitude.sin();
    let sum = |at: f64| 2. * at + (2. * at).sin() - wanted;
    let (sine, cosine) = root(sum, -FRAC_PI_2, FRAC_PI_2).sin_cos();
    (SQRT_2 / FRAC_PI_2 * cosine, SQRT_2 * sine)
}

impl Map for Goode {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (_, _, middle) = self.piece(longitude, latitude < 0.);
        let (width, y) = if latitude.abs() <= self.change {
            (latitude.cos(), latitude)
        } else {
            let (width, y) = mollweide(latitude);
            (width, y - self.shift.copysign(latitude))
        };
        Some((middle + width * (longitude - middle), y))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (west, east, middle) = self.piece(x, y < 0.);
        let (width, latitude) = if y.abs() <= self.change {
            (y.cos(), y)
        } else {
            let sine = (y + self.shift.copysign(y)) / SQRT_2;
            if sine.abs() > 1. + 1e-9 {
                return None;
            }
            let at = sine.clamp(-1., 1.).asin();
            let latitude = ((2. * at + (2. * at).sin()) / PI).clamp(-1., 1.).asin();
            (SQRT_2 / FRAC_PI_2 * at.cos(), latitude)
        };
        let longitude = if x == middle {
            middle
        } else {
            middle + (x - middle) / width
        };
        let is_here = (west - 1e-9..=east + 1e-9).contains(&longitude);
        (is_here || self.is_repeated(middle, longitude, latitude))
            .then(|| (if is_here { longitude } else { wrap(longitude) }, latitude))
    }
}

/// Longitudes and latitudes around another pole.
pub(super) struct Turned {
    sine: f64,
    cosine: f64,
    /// What is added to the longitudes.
    turn: f64,
}

impl Turned {
    pub fn new(plan: &Plan) -> Self {
        let (sine, cosine) = plan.values.lat_0.sin_cos();
        Self {
            sine,
            cosine,
            turn: plan.values.lon_1,
        }
    }
}

impl Map for Turned {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (up, level) = latitude.sin_cos();
        let (east, front) = longitude.sin_cos();
        let new_longitude = (level * east).atan2(self.sine * level * front + self.cosine * up);
        let sine = self.sine * up - self.cosine * level * front;
        Some((wrap(new_longitude + self.turn), sine.clamp(-1., 1.).asin()))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        if !(y.abs() <= FRAC_PI_2 + 1e-9) {
            return None;
        }
        let (up, level) = y.sin_cos();
        let (east, front) = (x - self.turn).sin_cos();
        let longitude = (level * east).atan2(self.sine * level * front - self.cosine * up);
        let sine = self.sine * up + self.cosine * level * front;
        Some((longitude, sine.clamp(-1., 1.).asin()))
    }
}
