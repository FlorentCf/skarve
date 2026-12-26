//! Maps on a cone, and those that are made of many cones.
use super::{FRAC_PI_2, Map, Pair, Plan, SAME, Spheroid, root};
use anyhow::{Result, ensure};

type Formula = Box<dyn Fn(f64) -> f64 + Send + Sync>;

/// A cone around the axis of the Earth that meets it at one or two parallels, laid out flat.
pub(super) struct Cone {
    /// Which part of a whole turn the map covers. Less than 0 if the tip is in the south.
    share: f64,
    /// How far a parallel is from the tip, with the sign of `share`, and the way back.
    radius: Formula,
    latitude: Formula,
    /// How far the origin is from the tip.
    origin: f64,
    k: f64,
}

impl Cone {
    fn new(
        share: f64,
        radius: impl Fn(f64) -> f64 + Send + Sync + 'static,
        latitude: impl Fn(f64) -> f64 + Send + Sync + 'static,
        plan: &Plan,
    ) -> Result<Self> {
        let origin = radius(plan.values.lat_0);
        let k = plan.values.k;
        ensure!(
            share != 0. && share.is_finite() && origin.is_finite() && k > 0.,
            "there is no cone with standard parallels at the latitudes {} and {}",
            plan.values.lat_1.to_degrees(),
            plan.values.lat_2.to_degrees()
        );
        Ok(Self {
            share,
            radius: Box::new(radius),
            latitude: Box::new(latitude),
            origin,
            k,
        })
    }
}

impl Map for Cone {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let radius = self.k * (self.radius)(latitude);
        let (sine, cosine) = (self.share * longitude).sin_cos();
        Some((radius * sine, self.k * self.origin - radius * cosine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let sign = self.share.signum();
        let (x, y) = (sign * x / self.k, sign * (self.origin - y / self.k));
        let radius = sign * x.hypot(y);
        let longitude = if radius == 0. { 0. } else { x.atan2(y) };
        Some((longitude / self.share, (self.latitude)(radius)))
    }
}

/// One or two parallels at which the scale is right. The slope of a straight line through the
/// values that two functions have there, or for a single parallel, the sine of its latitude.
fn slope(plan: &Plan, rise: impl Fn(f64) -> f64, run: impl Fn(f64) -> f64) -> f64 {
    let (one, two) = (plan.values.lat_1, plan.values.lat_2);
    if (one - two).abs() < SAME {
        one.sin()
    } else if (one + two).abs() < SAME {
        0.
    } else {
        (rise(one) - rise(two)) / (run(two) - run(one))
    }
}

/// The map of J. H. Lambert that shows small shapes as they are.
pub(super) fn conformal(plan: &Plan) -> Result<Cone> {
    let shape = plan.shape;
    let one = plan.values.lat_1;
    let scale = |latitude: f64| shape.parallel(latitude).ln();
    let share = slope(plan, scale, |latitude| shape.stretched(latitude));
    let (width, first) = (shape.parallel(one), shape.stretched(one));
    let radius = move |latitude: f64| {
        if latitude.abs() > FRAC_PI_2 - SAME {
            let is_tip = latitude * share > 0.;
            return if is_tip { 0. } else { f64::INFINITY };
        }
        width * (share * (first - shape.stretched(latitude))).exp() / share
    };
    let latitude = move |radius: f64| {
        if radius == 0. {
            return FRAC_PI_2.copysign(share);
        }
        shape.from_stretched(first - (share * radius / width).ln() / share)
    };
    let two = plan.values.lat_2;
    ensure!(
        width > SAME
            && shape.parallel(two) > SAME
            && one.abs() < FRAC_PI_2 - SAME
            && two.abs() < FRAC_PI_2 - SAME,
        "a standard parallel is a pole"
    );
    Cone::new(share, radius, latitude, plan)
}

/// The map of H. C. Albers that shows areas as large as they are.
pub(super) fn equal_area(plan: &Plan) -> Result<Cone> {
    let shape = plan.shape;
    let one = plan.values.lat_1;
    let square = |latitude: f64| shape.parallel(latitude).powi(2);
    let share = slope(plan, square, |latitude| shape.area(latitude));
    let whole = square(one) + share * shape.area(one);
    let radius = move |latitude: f64| {
        let square = whole - share * shape.area(latitude);
        // Rounding must not matter at the tip.
        let square = if square.abs() < 1e-15 { 0. } else { square };
        square.sqrt() / share
    };
    let latitude = move |radius: f64| {
        let area = (whole - (share * radius).powi(2)) / share;
        shape.from_area(area).unwrap_or(f64::NAN)
    };
    Cone::new(share, radius, latitude, plan)
}

/// The map on which the distances along the meridians are right.
pub(super) fn equidistant(plan: &Plan) -> Result<Cone> {
    let shape = plan.shape;
    let one = plan.values.lat_1;
    let scale = |latitude: f64| shape.parallel(latitude);
    let share = slope(plan, scale, |latitude| shape.distance(latitude));
    let tip = shape.distance(one) + shape.parallel(one) / share;
    let radius = move |latitude: f64| tip - shape.distance(latitude);
    let latitude = move |radius: f64| shape.from_distance(tip - radius);
    Cone::new(share, radius, latitude, plan)
}

/// The map of R. Bonne: all parallels are parts of circles around the same point, and as long as
/// they really are.
pub(super) struct Bonne {
    shape: Spheroid,
    /// The radius of the parallel in the middle, and how far that is from the equator.
    radius: f64,
    first: f64,
}

impl Bonne {
    pub fn new(plan: &Plan) -> Result<Self> {
        let shape = plan.shape;
        let first = plan.values.lat_1;
        ensure!(
            first.abs() > SAME,
            "the parallel in the middle is the equator"
        );
        Ok(Self {
            shape,
            radius: shape.parallel(first) / first.sin(),
            first: shape.distance(first),
        })
    }
}

impl Map for Bonne {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let radius = self.radius + self.first - self.shape.distance(latitude);
        if radius.abs() < SAME {
            return Some((0., self.radius));
        }
        let (sine, cosine) = (self.shape.parallel(latitude) * longitude / radius).sin_cos();
        Some((radius * sine, self.radius - radius * cosine))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let sign = self.radius.signum() * if self.radius == 0. { 0. } else { 1. };
        let sign = if sign == 0. {
            self.first.signum()
        } else {
            sign
        };
        let y = self.radius - y;
        let radius = sign * x.hypot(y);
        let latitude = self.shape.from_distance(self.radius + self.first - radius);
        let wide = self.shape.parallel(latitude);
        if wide < SAME {
            if radius.abs() < SAME || (x.abs() < SAME && sign * y >= -SAME) {
                return Some((0., latitude));
            }
            return None;
        }
        Some((radius * (sign * x).atan2(sign * y) / wide, latitude))
    }
}

/// The map of F. R. Hassler, with a cone for every parallel.
pub(super) struct Polyconic {
    shape: Spheroid,
    origin: f64,
}

impl Polyconic {
    pub fn new(plan: &Plan) -> Self {
        Self {
            shape: plan.shape,
            origin: plan.shape.distance(plan.values.lat_0),
        }
    }
}

impl Map for Polyconic {
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        let north = self.shape.distance(latitude) - self.origin;
        if latitude.abs() < SAME {
            return Some((longitude, north));
        }
        let turn = longitude * latitude.sin();
        let radius = self.shape.parallel(latitude) / latitude.sin();
        let bend = 2. * (turn / 2.).sin().powi(2);
        Some((radius * turn.sin(), north + radius * bend))
    }

    fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        let y = y + self.origin;
        let up = y.abs();
        // The circle of a parallel is within those of all that are nearer to the equator. This is
        // less than 0 if the point is outside of the circle.
        let miss = |at: f64| {
            let rest = up - self.shape.distance(at);
            at.sin() * (x * x + rest * rest) - 2. * self.shape.parallel(at) * rest
        };
        let latitude = root(miss, 0., FRAC_PI_2);
        if latitude < SAME {
            return Some((x, latitude.copysign(y)));
        }
        let sine = latitude.sin();
        let down = self.shape.parallel(latitude) / sine - (up - self.shape.distance(latitude));
        let longitude = x.atan2(down) / sine;
        (longitude.abs() <= 4.).then(|| (longitude, latitude.copysign(y)))
    }
}
