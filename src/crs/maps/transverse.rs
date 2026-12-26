//! Maps on a cylinder that touches a meridian.
use super::{Map, PI, Pair, Plan, Spheroid};
use std::f64::consts::FRAC_PI_4;

/// The transverse map of Mercator, by the series of L. Krüger up to the sixth power of the third
/// flattening. They are right within a millionth of a millimetre on all of a UTM zone.
pub(super) struct Mercator {
    shape: Spheroid,
    /// The scale of the map along its meridian.
    size: f64,
    /// How far the origin is from the equator.
    origin: f64,
    there: [f64; 6],
    back: [f64; 6],
}

/// How far from the meridian the series still are of use, about 150 degrees. PROJ has the same
/// limit.
const MOST: f64 = 2.623_395_162_778;

impl Mercator {
    pub fn new(plan: &Plan) -> Self {
        let shape = plan.shape;
        let n = shape.n;
        let [n2, n3, n4, n5, n6] = [2, 3, 4, 5, 6].map(|power| n.powi(power));
        Self {
            shape,
            size: plan.values.k * shape.level,
            origin: plan.values.k * shape.distance(plan.values.lat_0),
            there: [
                n / 2. - 2. / 3. * n2 + 5. / 16. * n3 + 41. / 180. * n4 - 127. / 288. * n5
                    + 7891. / 37800. * n6,
                13. / 48. * n2 - 3. / 5. * n3 + 557. / 1440. * n4 + 281. / 630. * n5
                    - 1983433. / 1935360. * n6,
                61. / 240. * n3 - 103. / 140. * n4 + 15061. / 26880. * n5 + 167603. / 181440. * n6,
                49561. / 161280. * n4 - 179. / 168. * n5 + 6601661. / 7257600. * n6,
                34729. / 80640. * n5 - 3418889. / 1995840. * n6,
                212378941. / 319334400. * n6,
            ],
            back: [
                -n / 2. + 2. / 3. * n2 - 37. / 96. * n3 + n4 / 360. + 81. / 512. * n5
                    - 96199. / 604800. * n6,
                -n2 / 48. - n3 / 15. + 437. / 1440. * n4 - 46. / 105. * n5
                    + 1118711. / 3870720. * n6,
                -17. / 480. * n3 + 37. / 840. * n4 + 209. / 4480. * n5 - 5569. / 90720. * n6,
                -4397. / 161280. * n4 + 11. / 504. * n5 + 830251. / 7257600. * n6,
                -4583. / 161280. * n5 + 108847. / 3991680. * n6,
                -20648693. / 638668800. * n6,
            ],
        }
    }
}

/// The sum of `factors[k] * sin(2 (k + 1) (north + i east))` for a complex number, with that
/// number added.
fn series(factors: &[f64; 6], north: f64, east: f64) -> Pair {
    let (sine, cosine) = (2. * north).sin_cos();
    let (one, other) = ((2. * east).exp(), (-2. * east).exp());
    let (up, along) = ((one - other) / 2., (one + other) / 2.);
    // Twice the cosine of the angle.
    let (real, imaginary) = (2. * cosine * along, -2. * sine * up);
    let (mut last, mut before) = ((0., 0.), (0., 0.));
    for factor in factors.iter().rev() {
        let next = (
            real * last.0 - imaginary * last.1 - before.0 + factor,
            real * last.1 + imaginary * last.0 - before.1,
        );
        (last, before) = (next, last);
    }
    // The sine of the angle.
    let (real, imaginary) = (sine * along, cosine * up);
    (
        north + last.0 * real - last.1 * imaginary,
        east + last.0 * imaginary + last.1 * real,
    )
}

impl Map for Mercator {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let tangent = self.shape.conformal(latitude);
        let (sine, cosine) = longitude.sin_cos();
        let north = tangent.atan2(cosine);
        let east = (sine / tangent.hypot(cosine)).asinh();
        let (north, east) = series(&self.there, north, east);
        (east.abs() <= MOST).then(|| (self.size * east, self.size * north - self.origin))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (north, east) = ((y + self.origin) / self.size, x / self.size);
        // Beyond a pole there is the other side of the globe, but not a second time.
        if east.abs() > MOST || north.abs() > PI {
            return None;
        }
        let (north, east) = series(&self.back, north, east);
        let (sine, cosine) = north.sin_cos();
        let up = east.sinh();
        let latitude = self.shape.from_conformal(sine / up.hypot(cosine));
        Some((up.atan2(cosine), latitude))
    }
}

/// The map of C. F. Cassini, along whose meridian and across it distances are right. EPSG and
/// PROJ calculate it by a series that is only good near that meridian.
pub(super) struct Cassini {
    shape: Spheroid,
    origin: f64,
    /// The variant for Vanua Levu.
    is_hyperbolic: bool,
}

/// The same for a sphere, where it is exact.
struct Globe {
    origin: f64,
}

pub(super) fn cassini(plan: &Plan, is_hyperbolic: bool) -> Box<dyn Map> {
    if plan.shape.is_sphere() {
        let origin = plan.values.lat_0;
        return Box::new(Globe { origin });
    }
    Box::new(Cassini {
        shape: plan.shape,
        origin: plan.shape.distance(plan.values.lat_0),
        is_hyperbolic,
    })
}

impl Map for Cassini {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        if longitude.abs() > FRAC_PI_4 {
            return None;
        }
        let Spheroid { e2, .. } = self.shape;
        let (sine, cosine) = latitude.sin_cos();
        let across = self.shape.across(latitude);
        let a = longitude * cosine;
        // a² times the square of the tangent of the latitude.
        let turn = (longitude * sine).powi(2);
        let a2 = a * a;
        let c = e2 * cosine * cosine / (1. - e2);
        let x = across * a * (1. - turn / 6. - ((8. + 8. * c) * a2 - turn) * turn / 120.);
        let bend = across * longitude * longitude * sine * cosine;
        let more = 0.5 + ((5. + 6. * c) * a2 - turn) / 24.;
        let mut y = self.shape.distance(latitude) - self.origin + bend * more;
        if self.is_hyperbolic {
            y -= y.powi(3) / (6. * self.shape.along(latitude) * across);
        }
        Some((x, y))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let foot = self.shape.from_distance(self.origin + y);
        let start = if foot.abs() > std::f64::consts::FRAC_PI_2 - 1e-3 {
            (
                0.,
                foot.clamp(
                    -std::f64::consts::FRAC_PI_2 + 1e-4,
                    std::f64::consts::FRAC_PI_2 - 1e-4,
                ),
            )
        } else {
            let (tangent, across) = (foot.tan(), self.shape.across(foot));
            let d = x / across;
            let bend = across * tangent / self.shape.along(foot) * d * d;
            let square = 1. + 3. * tangent * tangent;
            let latitude = foot - bend * (0.5 - square * d * d / 24.);
            let more = 1. + (tangent * d).powi(2) * (-1. / 3. + square * d * d / 15.);
            (d * more / foot.cos(), latitude)
        };
        super::search(|east, north| self.forward(east, north), (x, y), start)
    }
}

impl Map for Globe {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let north = latitude.sin().atan2(latitude.cos() * longitude.cos());
        Some((
            (latitude.cos() * longitude.sin()).asin(),
            north - self.origin,
        ))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let north = y + self.origin;
        if x.abs() > std::f64::consts::FRAC_PI_2 + 1e-9 || north.abs() > PI {
            return None;
        }
        let latitude = (north.sin() * x.cos()).asin();
        Some((x.sin().atan2(x.cos() * north.cos()), latitude))
    }
}
