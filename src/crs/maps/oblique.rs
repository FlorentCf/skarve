//! Maps of single countries that are turned, and made in several steps.
use super::{FRAC_PI_2, Map, PI, Pair, Plan, SAME, Spheroid, search, wrap};
use anyhow::{Result, ensure};

/// The Earth as a sphere that shows small shapes as they are, and that is as curved as the
/// ellipsoid at a point.
struct Ball {
    shape: Spheroid,
    /// How much longer longitudes are on the sphere.
    stretch: f64,
    /// How far to the north the map of Mercator is moved.
    shift: f64,
    /// The latitude of the point on the sphere.
    first: f64,
    radius: f64,
}

impl Ball {
    fn new(shape: Spheroid, latitude: f64) -> Self {
        let rest = 1. - shape.e2;
        let stretch = (1. + shape.e2 * latitude.cos().powi(4) / rest).sqrt();
        let first = (latitude.sin() / stretch).asin();
        Self {
            shape,
            stretch,
            shift: first.tan().asinh() - stretch * shape.stretched(latitude),
            first,
            radius: (shape.along(latitude) * shape.across(latitude)).sqrt(),
        }
    }

    /// The sine and cosine of the latitude on the sphere.
    fn latitude(&self, latitude: f64) -> Pair {
        let north = self.stretch * self.shape.stretched(latitude) + self.shift;
        (north.tanh(), 1. / north.cosh())
    }

    /// The latitude for a sine and cosine on the sphere.
    fn back(&self, (sine, cosine): Pair) -> f64 {
        let north = (sine / cosine).asinh();
        self.shape
            .from_stretched((north - self.shift) / self.stretch)
    }
}

/// Turn a sphere, so that a point of its middle meridian comes to the equator or to a pole. The
/// place is a longitude, and the sine and cosine of a latitude.
fn turn(longitude: f64, (sine, cosine): Pair, (down, level): Pair) -> (f64, Pair) {
    let (east, near) = longitude.sin_cos();
    let (east, near) = (cosine * east, cosine * near);
    let (near, up) = (near * level + sine * down, sine * level - near * down);
    (east.atan2(near), (up, east.hypot(near)))
}

/// The map of M. Rosenmund for Switzerland: a cylinder around the sphere, that touches it from
/// west to east.
pub(super) struct Swiss {
    ball: Ball,
    size: f64,
}

impl Swiss {
    pub fn new(plan: &Plan) -> Self {
        let ball = Ball::new(plan.shape, plan.values.lat_0);
        let size = plan.values.k * ball.radius;
        Self { ball, size }
    }
}

impl Map for Swiss {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let place = self.ball.latitude(latitude);
        let turned = self.ball.first.sin_cos();
        let (east, (sine, cosine)) = turn(self.ball.stretch * longitude, place, turned);
        Some((self.size * east, self.size * (sine / cosine).asinh()))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (sine, cosine) = self.ball.first.sin_cos();
        let north = y / self.size;
        if !(north.abs() <= 700.) {
            return None;
        }
        let place = (north.tanh(), 1. / north.cosh());
        let (longitude, place) = turn(x / self.size, place, (-sine, cosine));
        let is_there = (x / self.size).abs() <= PI;
        is_there.then(|| (longitude / self.ball.stretch, self.ball.back(place)))
    }
}

/// The map of the Netherlands: the sphere as seen from its other end.
pub(super) struct Dutch {
    ball: Ball,
    size: f64,
}

impl Dutch {
    pub fn new(plan: &Plan) -> Self {
        let ball = Ball::new(plan.shape, plan.values.lat_0);
        let size = 2. * plan.values.k * ball.radius;
        Self { ball, size }
    }
}

impl Map for Dutch {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (sine, cosine) = self.ball.latitude(latitude);
        let (down, level) = self.ball.first.sin_cos();
        let (east, near) = (self.ball.stretch * longitude).sin_cos();
        let up = 1. + sine * down + cosine * level * near;
        let scale = self.size / up;
        let north = level * sine - down * cosine * near;
        (up > SAME).then_some((scale * cosine * east, scale * north))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let radius = x.hypot(y);
        let (down, level) = self.ball.first.sin_cos();
        let (sine, up) = (2. * (radius / self.size).atan()).sin_cos();
        let part = if radius > 0. { sine / radius } else { 0. };
        let (east, north) = (part * x, part * y);
        let near = up * level - north * down;
        let place = (up * down + north * level, east.hypot(near));
        let longitude = if radius > 0. { east.atan2(near) } else { 0. };
        Some((longitude / self.ball.stretch, self.ball.back(place)))
    }
}

/// The map of J. Křovák for Czechoslovakia: a cone around a point that is not a pole.
pub(super) struct Krovak {
    ball: Ball,
    /// The sine and cosine of the angle between the axis of the cone and that of the Earth.
    tilt: Pair,
    /// Which part of a whole turn the map covers.
    share: f64,
    size: f64,
    /// The variant with small corrections, which are in metres.
    corrected: Option<f64>,
}

impl Krovak {
    /// 30° 17' 17.30311". The EPSG dataset has it with two digits less for the newer systems.
    const TILT: f64 = 30.288_139_752_777_78;

    pub fn new(plan: &Plan, is_corrected: bool) -> Result<Self> {
        let mut values = plan.values;
        let exact = Self::TILT.to_radians();
        if (values.alpha - exact).abs() < 1e-8 {
            values.alpha = exact;
        }
        ensure!(
            values.lat_1 > 0. && values.lat_1 < FRAC_PI_2 && values.lat_0.abs() < FRAC_PI_2,
            "the parameters of the projection of Krovak are impossible"
        );
        let ball = Ball::new(plan.shape, values.lat_0);
        let share = values.lat_1.sin();
        let radius = values.k * ball.radius / values.lat_1.tan();
        Ok(Self {
            tilt: values.alpha.sin_cos(),
            share,
            size: radius * (share * values.lat_1.tan().asinh()).exp(),
            corrected: is_corrected.then_some(plan.a),
            ball,
        })
    }

    /// How far a point is moved to the south and to the west, in metres.
    fn correction(south: f64, west: f64) -> Pair {
        const C: [f64; 10] = [
            2.946529277e-2,
            2.515965696e-2,
            1.193845912e-7,
            -4.668270147e-7,
            9.233980362e-12,
            1.523735715e-12,
            1.696780024e-18,
            4.408314235e-18,
            -8.331083518e-24,
            -3.689471323e-24,
        ];
        let (x, y) = (south - 1089000., west - 654000.);
        let (x2, y2) = (x * x, y * y);
        let fourth = x2 * x2 + y2 * y2 - 6. * x2 * y2;
        let mixed = 4. * x * y * (x2 - y2);
        (
            C[0] + C[2] * x - C[3] * y - 2. * C[5] * x * y
                + C[4] * (x2 - y2)
                + C[6] * x * (x2 - 3. * y2)
                - C[7] * y * (3. * x2 - y2)
                + C[8] * mixed
                + C[9] * fourth,
            C[1] + C[2] * y
                + C[3] * x
                + 2. * C[4] * x * y
                + C[5] * (x2 - y2)
                + C[7] * x * (x2 - 3. * y2)
                + C[6] * y * (3. * x2 - y2)
                - C[9] * mixed
                + C[8] * fourth,
        )
    }
}

impl Map for Krovak {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let place = self.ball.latitude(latitude);
        // The axis of the cone is a point of the middle meridian in the north.
        let (sine, cosine) = self.tilt;
        let (east, near) = (self.ball.stretch * longitude).sin_cos();
        let (east, near) = (place.1 * east, place.1 * near);
        let up = place.0 * cosine + near * sine;
        let south = near * cosine - place.0 * sine;
        let angle = (-east).atan2(south);
        let north = (up / east.hypot(south)).asinh();
        let radius = self.size * (-self.share * north).exp();
        let (west, south) = (self.share * angle).sin_cos();
        let (mut south, mut west) = (radius * south, radius * west);
        if let Some(a) = self.corrected {
            let (more, other) = Self::correction(south * a, west * a);
            south -= more / a;
            west -= other / a;
        }
        Some((-west, -south))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (mut south, mut west) = (-y, -x);
        if let Some(a) = self.corrected {
            // As EPSG says, from the coordinates that are corrected already.
            let (more, other) = Self::correction(south * a, west * a);
            south += more / a;
            west += other / a;
        }
        let radius = south.hypot(west);
        let angle = west.atan2(south) / self.share;
        if radius == 0. || angle.abs() > PI {
            return None;
        }
        let north = -(radius / self.size).ln() / self.share;
        let (up, level) = (north.tanh(), 1. / north.cosh());
        let (west, south) = (level * angle.sin(), level * angle.cos());
        let (sine, cosine) = self.tilt;
        let place = up * cosine - south * sine;
        let near = up * sine + south * cosine;
        let longitude = (-west).atan2(near) / self.ball.stretch;
        Some((longitude, self.ball.back((place, west.hypot(near)))))
    }
}

/// The map of J. Laborde for Madagascar.
pub(super) struct Laborde {
    ball: Ball,
    size: f64,
    /// By how much the map is turned: `(1 - cos(2 alpha)) / 12` and `sin(2 alpha) / 12`, for the
    /// size of the map.
    turned: Pair,
}

impl Laborde {
    pub fn new(plan: &Plan) -> Result<Self> {
        let values = plan.values;
        ensure!(
            values.lat_0.abs() > SAME && FRAC_PI_2 - values.lat_0.abs() > SAME,
            "the middle of the map must not be at the equator or at a pole"
        );
        let ball = Ball::new(plan.shape, values.lat_0);
        let size = values.k * ball.radius;
        let part = 1. / (12. * size * size);
        let (sine, cosine) = (2. * values.alpha).sin_cos();
        Ok(Self {
            ball,
            size,
            turned: ((1. - cosine) * part, sine * part),
        })
    }
}

impl Map for Laborde {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        if longitude.abs() > 1. {
            return None;
        }
        let a = self.ball.stretch;
        let (sine, cosine) = self.ball.latitude(latitude);
        let (s2, c2) = (sine * sine, cosine * cosine);
        let i4 = a * cosine;
        let i2 = 0.5 * a * i4 * sine;
        let i3 = i2 * a * a * (5. * c2 - s2) / 12.;
        let i5 = i4 * a * a * (c2 - s2) / 6.;
        let i6 = i4 * a.powi(4) * (5. * c2 * c2 + s2 * (s2 - 18. * c2)) / 120.;
        let t = longitude * longitude;
        let x = self.size * longitude * (i4 + t * (i5 + t * i6));
        let y = self.size * (sine.atan2(cosine) - self.ball.first + t * (i2 + t * i3));
        let (one, two) = (3. * x * y * y - x * x * x, y * y * y - 3. * x * x * y);
        let (p, q) = self.turned;
        Some((x + p * one + q * two, y + p * two - q * one))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let north = self.ball.first + y / self.size;
        let latitude = self.ball.back(north.sin_cos());
        let start = (
            x / (self.size * self.ball.stretch * north.cos()),
            latitude.clamp(-1.5, 1.5),
        );
        search(|east, north| self.forward(east, north), (x, y), start)
    }
}

/// The New Zealand Map Grid of W. I. Reilly, which minimizes the change of the scale. It only is
/// of use near New Zealand.
pub(super) struct NewZealand;

impl NewZealand {
    const MIDDLE: f64 = -41. * PI / 180.;
    /// This many hundred thousands of arc-seconds are a radian.
    const SECONDS: f64 = 2.062_648_062_470_963_6;
    const FACTORS: [Pair; 6] = [
        (0.7557853228, 0.),
        (0.249204646, 0.003371507),
        (-0.001541739, 0.041058560),
        (-0.10162907, 0.01727609),
        (-0.26623489, -0.36249218),
        (-0.6870983, -1.1651967),
    ];
    const NORTH: [f64; 10] = [
        0.6399175073,
        -0.1358797613,
        0.063294409,
        -0.02526853,
        0.0117879,
        -0.0055161,
        0.0026906,
        -0.001333,
        0.00067,
        -0.00034,
    ];
}

impl Map for NewZealand {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let north = (latitude - Self::MIDDLE) * Self::SECONDS;
        if longitude.abs() > 0.5 || north.abs() > 1. {
            return None;
        }
        let factors = Self::NORTH.iter().rev();
        let north = north * factors.fold(0., |sum, factor| sum * north + factor);
        let (mut real, mut imaginary) = (0., 0.);
        for (one, other) in Self::FACTORS.iter().rev() {
            // Times the point, and plus the factor.
            let (a, b) = (real + one, imaginary + other);
            real = a * north - b * longitude;
            imaginary = a * longitude + b * north;
        }
        Some((imaginary, real))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let start = (x / 0.756, Self::MIDDLE + y / 0.756 / 0.64 / Self::SECONDS);
        search(|east, north| self.forward(east, north), (x, y), start)
    }
}

/// The oblique map of Mercator, by M. Hotine.
pub(super) struct Hotine {
    shape: Spheroid,
    stretch: f64,
    /// The scale along the line in the middle of the map.
    size: f64,
    /// How far to the north the map of Mercator is moved.
    shift: f64,
    /// The sine and cosine of the angle between that line and the meridian where it crosses the
    /// equator of the sphere, and of the angle between it and the north of the map.
    slope: Pair,
    turn: Pair,
    /// How far the origin of the map is from the equator, along the line.
    along: f64,
}

impl Hotine {
    /// The line goes through the point in the middle of the map, which may have the offsets.
    pub fn new(plan: &Plan, is_centred: bool, middle: &mut f64) -> Result<Self> {
        let values = plan.values;
        let (mut map, d) = Self::ball(plan)?;
        let sine = values.alpha.sin() / d;
        ensure!(sine.abs() < 1., "the azimuth of the map is impossible");
        map.slope = (sine, (1. - sine * sine).sqrt());
        map.turn = values.gamma.sin_cos();
        let away = (d * d - 1.).max(0.).sqrt().copysign(values.lat_0);
        // Where the line crosses the equator.
        let ratio = away * sine / map.slope.1;
        ensure!(
            ratio.abs() <= 1. + 1e-12,
            "the azimuth of the map is impossible"
        );
        *middle = values.lon_0 - ratio.clamp(-1., 1.).asin() / map.stretch;
        ensure!(middle.is_finite(), "the azimuth of the map is impossible");
        if is_centred {
            map.along = map.size * away.atan2(values.alpha.cos().abs());
        }
        Ok(map)
    }

    /// The line goes through two points.
    pub fn through_points(plan: &Plan, middle: &mut f64) -> Result<Self> {
        let values = plan.values;
        let (mut map, d) = Self::ball(plan)?;
        let north = |latitude: f64| map.stretch * map.shape.stretched(latitude) + map.shift;
        let (one, two) = (north(values.lat_1), north(values.lat_2));
        let apart = map.stretch * wrap(values.lon_2 - values.lon_1);
        ensure!(
            (values.lat_1 - values.lat_2).abs() > SAME
                && ((one - two).abs() > SAME || apart.abs() > SAME),
            "the two points of the map are the same or share a latitude"
        );
        // On the sphere, the line is a great circle: tan(latitude) = steep * sin(longitude).
        let (up, down) = (one.sinh(), two.sinh());
        let mut first = (up * apart.sin()).atan2(down - up * apart.cos());
        // It crosses the equator twice. The nearer place counts.
        if (first + apart / 2.).cos() < 0. {
            first = wrap(first + PI);
        }
        *middle = values.lon_1 - first / map.stretch;
        let (rise, run) = if first.sin().abs() > (first + apart).sin().abs() {
            (up, first.sin())
        } else {
            (down, (first + apart).sin())
        };
        // The line goes to the north.
        let sine = run.copysign(run * rise) / run.hypot(rise);
        map.slope = (sine, (1. - sine * sine).sqrt());
        let sin_azimuth = d * sine;
        ensure!(
            sin_azimuth.abs() < 1.,
            "the two points of the map do not reach its middle"
        );
        let azimuth = sin_azimuth.asin();
        map.turn = azimuth.sin_cos();
        let away = (d * d - 1.).max(0.).sqrt().copysign(values.lat_0);
        map.along = map.size * away.atan2(azimuth.cos());
        Ok(map)
    }

    /// The sphere for the latitude in the middle, and the ratio of the radius of its parallel to
    /// that on the ellipsoid.
    fn ball(plan: &Plan) -> Result<(Self, f64)> {
        let (shape, values) = (plan.shape, plan.values);
        let first = values.lat_0;
        ensure!(
            FRAC_PI_2 - first.abs() > 1e-7,
            "the middle of the map is a pole"
        );
        let rest = 1. - shape.e2;
        let stretch = (1. + shape.e2 * first.cos().powi(4) / rest).sqrt();
        let d = (stretch * rest.sqrt() * shape.across(first) / first.cos()).max(1.);
        // The same latitude, on the sphere that has a parallel of this size there.
        let north = (d * d - 1.).sqrt().copysign(first).asinh();
        let radius = (shape.along(first) * shape.across(first)).sqrt();
        let map = Self {
            shape,
            stretch,
            size: values.k * radius,
            shift: north - stretch * shape.stretched(first),
            slope: (0., 1.),
            turn: (0., 1.),
            along: 0.,
        };
        Ok((map, d))
    }
}

impl Map for Hotine {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let north = self.stretch * self.shape.stretched(latitude) + self.shift;
        let (sine, cosine) = (self.stretch * longitude).sin_cos();
        // The place on a cylinder around the sphere.
        let up = north.sinh();
        let (s, c) = self.slope;
        let along = up * c + sine * s;
        let across = up * s - sine * c;
        let long = along.hypot(cosine);
        if long == 0. {
            return None;
        }
        let u = self.size * along.atan2(cosine) - self.along;
        let v = -self.size * (across / long).asinh();
        let (sine, cosine) = self.turn;
        Some((v * cosine + u * sine, u * cosine - v * sine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (sine, cosine) = self.turn;
        let v = (x * cosine - y * sine) / self.size;
        let u = (y * cosine + x * sine + self.along) / self.size;
        if u.abs() > PI + 1e-9 || v.abs() > 700. {
            return None;
        }
        let up = -v.sinh();
        let (along, level) = u.sin_cos();
        let (s, c) = self.slope;
        let height = along * c + up * s;
        let east = along * s - up * c;
        let north = (height / east.hypot(level)).asinh();
        let latitude = self
            .shape
            .from_stretched((north - self.shift) / self.stretch);
        Some((east.atan2(level) / self.stretch, latitude))
    }
}
