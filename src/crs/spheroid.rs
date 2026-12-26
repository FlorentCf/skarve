//! The shape that a map takes the Earth to have, and the latitudes that belong to it.
use std::f64::consts::{FRAC_PI_2, PI};

/// An ellipsoid whose longer half axis is 1, or a sphere. All angles are in radians.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spheroid {
    /// The eccentricity, and its square.
    pub e: f64,
    pub e2: f64,
    /// The third flattening: the difference of both half axes, divided by their sum.
    pub n: f64,
    /// How far it is from the equator to a pole, divided by a quarter turn.
    pub level: f64,
    to_level: [f64; 6],
    from_level: [f64; 6],
    /// The first terms of a series for the latitude that belongs to an area.
    from_area: [f64; 3],
}

impl Spheroid {
    /// The half axes may be in any unit.
    pub fn new(a: f64, b: f64) -> Self {
        let e2 = (a - b) * (a + b) / (a * a);
        let n = (a - b) / (a + b);
        let [n2, n3, n4, n5, n6] = [2, 3, 4, 5, 6].map(|power| n.powi(power));
        // The series of Helmert, up to the sixth power.
        Self {
            e: e2.sqrt(),
            e2,
            n,
            level: (1. + n2 / 4. + n4 / 64. + n6 / 256.) / (1. + n),
            to_level: [
                -3. / 2. * n + 9. / 16. * n3 - 3. / 32. * n5,
                15. / 16. * n2 - 15. / 32. * n4 + 135. / 2048. * n6,
                -35. / 48. * n3 + 105. / 256. * n5,
                315. / 512. * n4 - 189. / 512. * n6,
                -693. / 1280. * n5,
                1001. / 2048. * n6,
            ],
            from_level: [
                3. / 2. * n - 27. / 32. * n3 + 269. / 512. * n5,
                21. / 16. * n2 - 55. / 32. * n4 + 6759. / 4096. * n6,
                151. / 96. * n3 - 417. / 128. * n5,
                1097. / 512. * n4 - 15543. / 2560. * n6,
                8011. / 2560. * n5,
                293393. / 61440. * n6,
            ],
            from_area: [
                e2 * (1. / 3. + e2 * (31. / 180. + e2 * 517. / 5040.)),
                e2 * e2 * (23. / 360. + e2 * 251. / 3780.),
                e2 * e2 * e2 * 761. / 45360.,
            ],
        }
    }

    pub fn sphere() -> Self {
        Self::new(1., 1.)
    }

    pub fn is_sphere(&self) -> bool {
        self.e2 == 0.
    }

    /// The radius of the circle that a parallel is.
    pub fn parallel(&self, latitude: f64) -> f64 {
        latitude.cos() * self.across(latitude)
    }

    /// The radius of the curve from west to east. EPSG calls it nu.
    pub fn across(&self, latitude: f64) -> f64 {
        1. / (1. - self.e2 * latitude.sin().powi(2)).sqrt()
    }

    /// The radius of the curve from south to north. EPSG calls it rho.
    pub fn along(&self, latitude: f64) -> f64 {
        self.across(latitude).powi(3) * (1. - self.e2)
    }

    /// The tangent of the latitude on a sphere that shows small shapes as they are.
    pub fn conformal(&self, latitude: f64) -> f64 {
        self.conformal_of(latitude.tan())
    }

    fn conformal_of(&self, tangent: f64) -> f64 {
        let long = tangent.hypot(1.);
        let more = (self.e * (self.e * tangent / long).atanh()).sinh();
        tangent * more.hypot(1.) - more * long
    }

    /// The latitude for such a tangent.
    pub fn from_conformal(&self, wanted: f64) -> f64 {
        if wanted.is_nan() {
            return f64::NAN;
        }
        if self.is_sphere() {
            return wanted.atan();
        }
        let rest = 1. - self.e2;
        let mut tangent = if wanted.abs() > 70. {
            wanted * (self.e * self.e.atanh()).exp()
        } else {
            wanted / rest
        };
        // By the method of Newton. Two or three steps are enough.
        for _ in 0..6 {
            let found = self.conformal_of(tangent);
            let step = (wanted - found) * (1. + rest * tangent * tangent)
                / (rest * tangent.hypot(1.) * found.hypot(1.));
            if step.is_nan() {
                return FRAC_PI_2.copysign(wanted);
            }
            tangent += step;
            if step.abs() <= 1e-15 * tangent.abs().max(1.) {
                break;
            }
        }
        tangent.atan()
    }

    /// How far to the north a latitude is on the map of Mercator.
    pub fn stretched(&self, latitude: f64) -> f64 {
        self.conformal(latitude).asinh()
    }

    /// The latitude at a distance on the map of Mercator.
    pub fn from_stretched(&self, stretched: f64) -> f64 {
        self.from_conformal(stretched.sinh())
    }

    /// The distance from the equator along a meridian.
    pub fn distance(&self, latitude: f64) -> f64 {
        self.level * (latitude + waves(&self.to_level, 2. * latitude))
    }

    /// The latitude at a distance from the equator.
    pub fn from_distance(&self, distance: f64) -> f64 {
        let level = distance / self.level;
        level + waves(&self.from_level, 2. * level)
    }

    /// The area from the equator to a latitude, of a strip that is one radian wide, times two.
    pub fn area(&self, latitude: f64) -> f64 {
        self.whole_area() - self.area_to_pole(latitude)
    }

    /// The same from the equator to a pole.
    pub fn whole_area(&self) -> f64 {
        self.area_to_pole(0.)
    }

    /// The same from a latitude to the north pole. This is as exact close to the pole.
    fn area_to_pole(&self, latitude: f64) -> f64 {
        let sine = latitude.sin();
        // 1 - sine
        let rest = 2. * ((FRAC_PI_2 - latitude) / 2.).sin().powi(2);
        let share = rest / (1. - self.e2 * sine);
        let curve = if self.is_sphere() {
            share
        } else {
            (self.e * share).atanh() / self.e
        };
        rest * (1. + self.e2 * sine) / (1. - (self.e * sine).powi(2)) + (1. - self.e2) * curve
    }

    /// Sine and cosine of the latitude on a sphere that shows areas as large as they are.
    pub fn authalic(&self, latitude: f64) -> (f64, f64) {
        let share = self.area_to_pole(latitude.abs()) / self.whole_area();
        let sine = (1. - share).copysign(latitude);
        (sine, (share * (2. - share)).max(0.).sqrt())
    }

    /// The latitude for an area, if there is that much of it.
    pub fn from_area(&self, area: f64) -> Option<f64> {
        let part = area / self.whole_area();
        if !(part.abs() <= 1. + 1e-9) {
            return None;
        }
        let level = part.clamp(-1., 1.).asin();
        let mut latitude = level + waves(&self.from_area, 2. * level);
        // Very close to a pole this is good enough, and the steps would not be.
        for _ in 0..4 {
            let cosine = latitude.cos();
            if self.is_sphere() || cosine < 1e-3 {
                break;
            }
            let round = 1. - (self.e * latitude.sin()).powi(2);
            let slope = 2. * (1. - self.e2) * cosine / (round * round);
            let step = (area - self.area(latitude)) / slope;
            latitude += step;
            if step.abs() < 1e-14 {
                break;
            }
        }
        Some(latitude)
    }
}

/// The sum of `factors[k] * sin((k + 1) * angle)`.
pub(super) fn waves(factors: &[f64], angle: f64) -> f64 {
    let (sine, cosine) = angle.sin_cos();
    let (mut last, mut before) = (0., 0.);
    for factor in factors.iter().rev() {
        (last, before) = (factor + 2. * cosine * last - before, last);
    }
    last * sine
}

/// The same angle, from half a turn to the west to half a turn to the east.
pub(super) fn wrap(angle: f64) -> f64 {
    if angle.abs() <= PI + 1e-12 {
        angle
    } else {
        (angle + PI).rem_euclid(2. * PI) - PI
    }
}
