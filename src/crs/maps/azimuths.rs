//! Maps around a point, in which the directions from there are right.
use super::{FRAC_PI_2, Map, PI, Pair, Plan, SAME, Spheroid, search};
use anyhow::{Result, ensure};
use geographiclib_rs::{DirectGeodesic, Geodesic, InverseGeodesic};

/// The point in the middle of a map, on a sphere.
#[derive(Clone, Copy)]
struct Centre {
    sine: f64,
    cosine: f64,
}

/// A place as seen from the point in the middle: how far it is to the east and to the north, and
/// how high, all in proportion to the radius of the sphere.
#[derive(Clone, Copy)]
struct Seen {
    east: f64,
    north: f64,
    up: f64,
}

impl Centre {
    fn at(latitude: f64) -> Self {
        let is_pole = FRAC_PI_2 - latitude.abs() < SAME;
        let (sine, cosine) = latitude.sin_cos();
        Self {
            sine: if is_pole { sine.signum() } else { sine },
            cosine: if is_pole { 0. } else { cosine },
        }
    }

    /// Sine and cosine are those of the latitude.
    fn look(self, longitude: f64, (sine, cosine): Pair) -> Seen {
        let (east, level) = longitude.sin_cos();
        Seen {
            east: cosine * east,
            north: self.cosine * sine - self.sine * cosine * level,
            up: self.sine * sine + self.cosine * cosine * level,
        }
    }

    /// The longitude, and the sine and cosine of the latitude.
    fn place(self, seen: Seen) -> (f64, Pair) {
        let level = seen.up * self.cosine - seen.north * self.sine;
        let sine = seen.up * self.sine + seen.north * self.cosine;
        let longitude = if seen.east == 0. && level == 0. {
            0.
        } else {
            seen.east.atan2(level)
        };
        (longitude, (sine, seen.east.hypot(level)))
    }

    /// The place at some angle from the middle, in the direction of a point on the map.
    fn toward(self, x: f64, y: f64, angle: f64) -> (f64, Pair) {
        let radius = x.hypot(y);
        if radius == 0. {
            return self.place(Seen {
                east: 0.,
                north: 0.,
                up: 1.,
            });
        }
        let (sine, up) = angle.sin_cos();
        self.place(Seen {
            east: sine * x / radius,
            north: sine * y / radius,
            up,
        })
    }
}

/// A map of a sphere.
pub(super) struct View {
    centre: Centre,
    /// How many times farther a place is from the middle of the map than it was seen.
    scale: Box<dyn Fn(Seen) -> Option<f64> + Send + Sync>,
    /// The angle from the middle for a distance on the map. Not finite if there is none.
    angle: Box<dyn Fn(f64) -> f64 + Send + Sync>,
}

impl View {
    /// As seen from far away.
    pub fn from_infinity(plan: &Plan) -> Self {
        Self {
            centre: Centre::at(plan.values.lat_0),
            scale: Box::new(|seen| (seen.up > -SAME).then_some(1.)),
            angle: Box::new(|radius| {
                if radius > 1. && radius < 1. + SAME {
                    FRAC_PI_2
                } else {
                    radius.asin()
                }
            }),
        }
    }

    /// As seen from some height.
    pub fn from_above(plan: &Plan) -> Result<Self> {
        let height = plan.values.h / plan.a;
        ensure!(
            height > 0. && height < 1e10,
            "a view from {} metres is not possible",
            plan.values.h
        );
        let far = 1. + height;
        Ok(Self {
            centre: Centre::at(plan.values.lat_0),
            scale: Box::new(move |seen| (seen.up >= 1. / far).then(|| height / (far - seen.up))),
            angle: Box::new(move |radius| {
                let rest = 1. - radius * radius * (far + 1.) / height;
                ((far - rest.sqrt()) / (height / radius + radius / height)).asin()
            }),
        })
    }

    /// As seen from the middle of the Earth.
    fn from_inside(plan: &Plan) -> Self {
        Self {
            centre: Centre::at(plan.values.lat_0),
            scale: Box::new(|seen| (seen.up > SAME).then(|| 1. / seen.up)),
            angle: Box::new(f64::atan),
        }
    }
}

impl Map for View {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let seen = self.centre.look(longitude, latitude.sin_cos());
        let scale = (self.scale)(seen)?;
        Some((scale * seen.east, scale * seen.north))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let angle = (self.angle)(x.hypot(y));
        let (longitude, (sine, cosine)) = self.centre.toward(x, y, angle);
        Some((longitude, sine.atan2(cosine)))
    }
}

/// The map of J. H. Lambert that shows areas as large as they are.
pub(super) struct EqualArea {
    shape: Spheroid,
    centre: Centre,
    /// The radius of a sphere with the same area.
    radius: f64,
    /// How much the map is longer from west to east, so that shapes in the middle are right.
    stretch: f64,
}

impl EqualArea {
    pub fn new(plan: &Plan) -> Self {
        let (shape, first) = (plan.shape, plan.values.lat_0);
        let is_pole = FRAC_PI_2 - first.abs() < SAME;
        let radius = (shape.whole_area() / 2.).sqrt();
        let (sine, cosine) = shape.authalic(first);
        let centre = if is_pole {
            Centre::at(first)
        } else {
            Centre { sine, cosine }
        };
        Self {
            shape,
            centre,
            radius,
            stretch: if is_pole {
                1.
            } else {
                shape.parallel(first) / (radius * cosine)
            },
        }
    }
}

impl Map for EqualArea {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let seen = self.centre.look(longitude, self.shape.authalic(latitude));
        let up = 1. + seen.up;
        let scale = self.radius * (2. / up).sqrt();
        // The other end of the Earth is all around the map.
        let place = (
            scale * seen.east * self.stretch,
            scale * seen.north / self.stretch,
        );
        (up > SAME).then_some(place)
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (x, y) = (x / self.stretch, y * self.stretch);
        let angle = 2. * (x.hypot(y) / (2. * self.radius)).asin();
        let (longitude, (sine, _)) = self.centre.toward(x, y, angle);
        let latitude = self.shape.from_area(sine * self.shape.whole_area())?;
        angle.is_finite().then_some((longitude, latitude))
    }
}

/// The map that shows small shapes as they are, as if they were seen from the other end of the
/// Earth.
pub(super) struct Stereographic {
    shape: Spheroid,
    centre: Centre,
    size: f64,
}

impl Stereographic {
    pub fn new(plan: &Plan) -> Self {
        let (shape, values) = (plan.shape, plan.values);
        let Spheroid { e, .. } = shape;
        let sides = |latitude: f64| {
            let tangent = shape.conformal(latitude);
            let long = tangent.hypot(1.);
            (tangent / long, 1. / long)
        };
        let is_pole = FRAC_PI_2 - values.lat_0.abs() < SAME;
        let true_at = values.lat_ts.abs();
        let (sine, cosine) = sides(values.lat_0);
        let size = if !is_pole {
            2. * values.k * shape.parallel(values.lat_0) / cosine
        } else if FRAC_PI_2 - true_at < SAME {
            2. * values.k / ((1. + e).powf(1. + e) * (1. - e).powf(1. - e)).sqrt()
        } else {
            // The scale is right at this parallel.
            let (sine, cosine) = sides(true_at);
            shape.parallel(true_at) * (1. + sine) / cosine
        };
        Self {
            shape,
            centre: if is_pole {
                Centre::at(values.lat_0)
            } else {
                Centre { sine, cosine }
            },
            size,
        }
    }
}

impl Map for Stereographic {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let tangent = self.shape.conformal(latitude);
        let long = tangent.hypot(1.);
        let seen = self.centre.look(longitude, (tangent / long, 1. / long));
        let scale = self.size / (1. + seen.up);
        (seen.up > SAME - 1.).then_some((scale * seen.east, scale * seen.north))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let angle = 2. * (x.hypot(y) / self.size).atan();
        let (longitude, (sine, cosine)) = self.centre.toward(x, y, angle);
        Some((longitude, self.shape.from_conformal(sine / cosine)))
    }
}

/// The map in which the distances from the middle are right.
pub(super) fn equidistant(plan: &Plan) -> Box<dyn Map> {
    let first = plan.values.lat_0;
    if FRAC_PI_2 - first.abs() < SAME {
        return Box::new(FromPole {
            shape: plan.shape,
            sign: first.signum(),
        });
    }
    if plan.shape.is_sphere() {
        return Box::new(View {
            centre: Centre::at(first),
            scale: Box::new(|seen| {
                let level = seen.east.hypot(seen.north);
                let angle = level.atan2(seen.up);
                if level > SAME {
                    Some(angle / level)
                } else {
                    (seen.up > 0.).then_some(1.)
                }
            }),
            angle: Box::new(|radius| {
                if radius <= PI + SAME {
                    radius.min(PI)
                } else {
                    f64::NAN
                }
            }),
        });
    }
    Box::new(Lines::new(plan))
}

/// The same around a pole.
struct FromPole {
    shape: Spheroid,
    sign: f64,
}

impl Map for FromPole {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let radius = self.shape.distance(FRAC_PI_2) - self.sign * self.shape.distance(latitude);
        let (sine, cosine) = longitude.sin_cos();
        Some((radius * sine, -self.sign * radius * cosine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let distance = self.shape.distance(FRAC_PI_2) - x.hypot(y);
        let latitude = self.sign * self.shape.from_distance(distance);
        let is_pole = x == 0. && y == 0.;
        let longitude = if is_pole { 0. } else { x.atan2(-self.sign * y) };
        Some((longitude, latitude))
    }
}

/// The same around any point of an ellipsoid, along the shortest lines from there.
struct Lines {
    earth: Geodesic,
    /// In degrees.
    first: f64,
}

impl Lines {
    fn new(plan: &Plan) -> Self {
        let Spheroid { n, .. } = plan.shape;
        Self {
            earth: Geodesic::new(1., 2. * n / (1. + n)),
            first: plan.values.lat_0.to_degrees(),
        }
    }
}

impl Map for Lines {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (longitude, latitude) = (longitude.to_degrees(), latitude.to_degrees());
        let (length, azimuth, _, _): (f64, f64, f64, f64) =
            self.earth.inverse(self.first, 0., latitude, longitude);
        let (sine, cosine) = azimuth.to_radians().sin_cos();
        Some((length * sine, length * cosine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let azimuth = x.atan2(y).to_degrees();
        let length = x.hypot(y);
        let (latitude, longitude, _, reduced, _, _, _, arc): (
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
        ) = self.earth.direct(self.first, 0., azimuth, length);
        // Longer lines pass the antipode and come back.
        (arc < 180. && reduced >= -1e-12).then(|| (longitude.to_radians(), latitude.to_radians()))
    }
}

/// The map in which the shortest lines are straight. All ellipsoids but a sphere only allow that
/// for lines through the middle.
pub(super) fn gnomonic(plan: &Plan) -> Box<dyn Map> {
    if plan.shape.is_sphere() {
        return Box::new(View::from_inside(plan));
    }
    Box::new(Straight(Lines::new(plan)))
}

struct Straight(Lines);

impl Map for Straight {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (longitude, latitude) = (longitude.to_degrees(), latitude.to_degrees());
        let Lines { earth, first } = &self.0;
        let (_, azimuth, _, reduced, scale, _, _): (f64, f64, f64, f64, f64, f64, f64) =
            earth.inverse(*first, 0., latitude, longitude);
        let (sine, cosine) = azimuth.to_radians().sin_cos();
        let radius = reduced / scale;
        (scale > SAME).then_some((radius * sine, radius * cosine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let rho = x.hypot(y);
        if rho == 0. {
            return Some((0., self.0.first.to_radians()));
        }
        let azimuth = x.atan2(y).to_degrees();
        let mut length = rho.atan();
        // Karney's 1D geodesic Newton inverse: d(m12 / M12)/ds = 1 / M12^2.
        for _ in 0..20 {
            let (_, _, _, reduced, scale, _): (f64, f64, f64, f64, f64, f64) =
                self.0.earth.direct(self.0.first, 0., azimuth, length);
            if !(scale > SAME) {
                length *= 0.9;
                continue;
            }
            let step = (rho - reduced / scale) * scale * scale;
            if step.abs() <= 1e-12 * length.abs().max(1.) {
                let (latitude, longitude, _, _, scale, _): (f64, f64, f64, f64, f64, f64) = self
                    .0
                    .earth
                    .direct(self.0.first, 0., azimuth, (length + step).max(0.));
                return (scale > SAME).then(|| (longitude.to_radians(), latitude.to_radians()));
            }
            if length + step <= 0. {
                length *= 0.5;
            } else {
                length += step;
            }
        }
        None
    }
}

/// A simpler version of the equidistant map, for Guam.
pub(super) struct Guam {
    shape: Spheroid,
    origin: f64,
}

impl Guam {
    pub fn new(plan: &Plan) -> Self {
        Self {
            shape: plan.shape,
            origin: plan.shape.distance(plan.values.lat_0),
        }
    }
}

impl Map for Guam {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let x = longitude * self.shape.parallel(latitude);
        let north = self.shape.distance(latitude) - self.origin;
        (longitude.abs() < 0.5).then(|| (x, north + x * longitude * latitude.sin() / 2.))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let mut latitude = self.shape.from_distance(self.origin + y);
        let mut converged = false;
        for _ in 0..16 {
            if !(latitude.abs() < FRAC_PI_2 - 1e-9) {
                return None;
            }
            let bend = x * x * latitude.tan() / self.shape.across(latitude) / 2.;
            let next = self.shape.from_distance(self.origin + y - bend);
            let diff = (next - latitude).abs();
            latitude = next;
            if diff <= 1e-14 {
                converged = true;
                break;
            }
        }
        let parallel = self.shape.parallel(latitude);
        if !converged || !(parallel > SAME) {
            return None;
        }
        let longitude = x / parallel;
        (longitude.abs() < 0.5).then_some((longitude, latitude))
    }
}

/// The Earth from far away, as the ellipsoid that it is.
pub(super) struct Orthographic {
    shape: Spheroid,
    centre: Centre,
    k: f64,
    /// The sine and cosine of the angle by which the map is turned.
    turn: Pair,
    /// How far the shadow of the whole Earth is from the point in the middle.
    shift: f64,
}

impl Orthographic {
    pub fn new(plan: &Plan) -> Self {
        let shape = plan.shape;
        let centre = Centre::at(plan.values.lat_0);
        let first = shape.across(plan.values.lat_0);
        Self {
            shape,
            centre,
            k: plan.values.k,
            turn: plan.values.alpha.sin_cos(),
            shift: shape.e2 * first * centre.sine * centre.cosine,
        }
    }
}

impl Map for Orthographic {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let seen = self.centre.look(longitude, latitude.sin_cos());
        if seen.up < -SAME {
            return None;
        }
        let across = self.shape.across(latitude);
        let (x, y) = (across * seen.east, across * seen.north);
        let y = y + self.shift - self.shape.e2 * across * latitude.sin() * self.centre.cosine;
        let (sine, cosine) = self.turn;
        Some((
            self.k * (cosine * x - sine * y),
            self.k * (sine * x + cosine * y),
        ))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (x, y) = (x / self.k, y / self.k);
        let (sine, cosine) = self.turn;
        let (x, y) = (cosine * x + sine * y, cosine * y - sine * x);
        // The point where the line of sight meets the ellipsoid: a square equation for how high
        // that is above the plane through the middle of the Earth.
        let (down, across) = (self.centre.cosine, self.centre.sine);
        let y = y - self.shift;
        let rest = 1. - self.shape.e2;
        // Along the line of sight, the place is (up * down - y * across, x, up * across + y * down).
        let a = down * down + across * across / rest;
        let b = across * down * y * (1. / rest - 1.);
        let c = x * x + y * y * (across * across + down * down / rest) - 1.;
        let square = b * b - a * c;
        if square < -1e-11 {
            return None;
        }
        let up = (square.max(0.).sqrt() - b) / a;
        let (level, axis) = (up * down - y * across, up * across + y * down);
        let longitude = if x == 0. && level.abs() < 1e-15 {
            0.
        } else {
            x.atan2(level)
        };
        Some((longitude, axis.atan2(rest * x.hypot(level))))
    }
}

/// What a satellite sees that stays above the same place of the equator. Distances on the map
/// are angles.
pub(super) struct Satellite {
    shape: Spheroid,
    height: f64,
    /// Whether the mirror sweeps from west to east, as on GOES.
    sweeps_x: bool,
}

impl Satellite {
    pub fn new(plan: &Plan, sweeps_x: bool) -> Result<Self> {
        let height = plan.values.h / plan.a;
        ensure!(
            height > 0. && height < 1e10,
            "a satellite at a height of {} metres is not possible",
            plan.values.h
        );
        Ok(Self {
            shape: plan.shape,
            height,
            sweeps_x,
        })
    }
}

impl Map for Satellite {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let rest = 1. - self.shape.e2;
        let across = self.shape.across(latitude);
        let (sine, cosine) = latitude.sin_cos();
        let level = across * cosine;
        let (east, near) = (level * longitude.sin(), level * longitude.cos());
        let north = across * rest * sine;
        let away = 1. + self.height - near;
        if away * near - east * east - north * north / rest < 0. {
            return None;
        }
        let (x, y) = if self.sweeps_x {
            (east.atan2(north.hypot(away)), north.atan2(away))
        } else {
            (east.atan2(away), north.atan2(east.hypot(away)))
        };
        Some((self.height * x, self.height * y))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let (x, y) = (x / self.height, y / self.height);
        if x.abs() > FRAC_PI_2 || y.abs() > FRAC_PI_2 {
            return None;
        }
        // The line of sight for one step away from the satellite.
        let (east, north) = if self.sweeps_x {
            (x.tan() / y.cos(), y.tan())
        } else {
            (x.tan(), y.tan() / x.cos())
        };
        let rest = 1. - self.shape.e2;
        let far = 1. + self.height;
        let a = 1. + east * east + north * north / rest;
        let square = far * far - a * (far * far - 1.);
        if square < 0. {
            return None;
        }
        let steps = (far - square.sqrt()) / a;
        let (level, east, north) = (far - steps, steps * east, steps * north);
        let latitude = north.atan2(rest * level.hypot(east));
        Some((east.atan2(level), latitude))
    }
}

/// Maps of towns in Colombia, on a plane at the height of the town.
pub(super) struct Urban {
    shape: Spheroid,
    first: f64,
    height: f64,
}

impl Urban {
    pub fn new(plan: &Plan) -> Self {
        Self {
            shape: plan.shape,
            first: plan.values.lat_0,
            height: plan.values.h / plan.a,
        }
    }
}

impl Map for Urban {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let (shape, first) = (self.shape, self.first);
        let east = longitude * shape.parallel(latitude);
        let along = shape.along(first);
        let bend = first.tan() / (2. * along * shape.across(first)) * east * east;
        let x = east * (1. + self.height / shape.across(first));
        let scale = 1. + self.height / shape.along((latitude + first) / 2.);
        let y = scale * along * (latitude - first + bend);
        (longitude.abs() < 0.5).then_some((x, y))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let latitude = self.first + y / self.shape.along(self.first);
        let start = (x / self.shape.parallel(latitude), latitude);
        search(|east, north| self.forward(east, north), (x, y), start)
    }
}
