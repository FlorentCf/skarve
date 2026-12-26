//! Map projections: from longitudes and latitudes to a plane, and back.
//!
//! The formulas are those of EPSG's guidance note 7-2 and of J. P. Snyder, "Map Projections: A
//! Working Manual". Where they are approximations, or where nobody but PROJ has written them
//! down, they are the same as in PROJ, so that the results are the same, too.
use super::spheroid::{Spheroid, wrap};
use anyhow::{Result, bail, ensure};
use std::f64::consts::{FRAC_PI_2, PI};

mod azimuths;
mod cones;
mod oblique;
mod rows;
mod transverse;
mod world;

/// The projections, and their parameters in the order of `projected.txt`. This is the same list
/// as in `scripts/crs_tables.py`.
pub(super) const MAPS: [(&str, &str); 66] = [
    ("aea", "lat_0 lon_0 lat_1 lat_2 x_0 y_0"),
    ("aeqd", "lat_0 lon_0 x_0 y_0"),
    ("aitoff", "lon_0 x_0 y_0"),
    ("bonne", "lat_1 lon_0 x_0 y_0"),
    ("cass", "lat_0 lon_0 x_0 y_0"),
    ("cass_hyperbolic", "lat_0 lon_0 x_0 y_0"),
    ("cea", "lat_ts lon_0 x_0 y_0"),
    ("cea_sphere", "lat_ts lon_0 x_0 y_0"),
    ("col_urban", "lat_0 lon_0 h x_0 y_0"),
    ("comill", "lon_0 x_0 y_0"),
    ("crast", "lon_0 x_0 y_0"),
    ("eck1", "lon_0 x_0 y_0"),
    ("eck2", "lon_0 x_0 y_0"),
    ("eck3", "lon_0 x_0 y_0"),
    ("eck4", "lon_0 x_0 y_0"),
    ("eck5", "lon_0 x_0 y_0"),
    ("eck6", "lon_0 x_0 y_0"),
    ("eqc", "lat_ts lat_0 lon_0 x_0 y_0"),
    ("eqdc", "lat_0 lon_0 lat_1 lat_2 x_0 y_0"),
    ("eqearth", "lon_0 x_0 y_0"),
    ("gall", "lon_0 x_0 y_0"),
    ("geos", "lon_0 h x_0 y_0"),
    ("gnom", "lat_0 lon_0 x_0 y_0"),
    ("guam", "lat_0 lon_0 x_0 y_0"),
    ("hammer", "lon_0 x_0 y_0"),
    ("igh", "lon_0 x_0 y_0"),
    ("igh_o", "lon_0 x_0 y_0"),
    ("krovak", "lat_0 lon_0 alpha lat_1 k x_0 y_0"),
    ("labrd", "lat_0 lon_0 alpha k x_0 y_0"),
    ("laea", "lat_0 lon_0 x_0 y_0"),
    ("laea_sphere", "lat_0 lon_0 x_0 y_0"),
    ("lcc", "lat_0 lon_0 lat_1 lat_2 k x_0 y_0"),
    ("loxim", "lat_1 lon_0 x_0 y_0"),
    ("mbtfpq", "lon_0 x_0 y_0"),
    ("merc", "lat_ts lon_0 k x_0 y_0"),
    ("mill", "lon_0 x_0 y_0"),
    ("mod_krovak", "lat_0 lon_0 alpha lat_1 k x_0 y_0"),
    ("moll", "lon_0 x_0 y_0"),
    ("natearth", "lon_0 x_0 y_0"),
    ("natearth2", "lon_0 x_0 y_0"),
    ("nsper", "lat_0 lon_0 h x_0 y_0"),
    ("nzmg", "lat_0 lon_0 x_0 y_0"),
    ("omerc", "lat_0 lon_0 alpha gamma k x_0 y_0"),
    ("omerc_origin", "lat_0 lon_0 alpha gamma k x_0 y_0"),
    ("omerc_points", "lat_0 lat_1 lon_1 lat_2 lon_2 k x_0 y_0"),
    ("ortho", "lat_0 lon_0 alpha k x_0 y_0"),
    ("ortho_sphere", "lat_0 lon_0 x_0 y_0"),
    ("patterson", "lon_0 x_0 y_0"),
    ("poly", "lat_0 lon_0 x_0 y_0"),
    ("qua_aut", "lon_0 x_0 y_0"),
    ("robin", "lon_0 x_0 y_0"),
    ("sinu", "lon_0 x_0 y_0"),
    ("somerc", "lat_0 lon_0 k x_0 y_0"),
    ("stere", "lat_0 lon_0 lat_ts k x_0 y_0"),
    ("sterea", "lat_0 lon_0 k x_0 y_0"),
    ("times", "lon_0 x_0 y_0"),
    ("tmerc", "lat_0 lon_0 k x_0 y_0"),
    ("tpeqd", "lat_1 lon_1 lat_2 lon_2 x_0 y_0"),
    ("vandg", "lon_0 x_0 y_0"),
    ("wag4", "lon_0 x_0 y_0"),
    ("wag5", "lon_0 x_0 y_0"),
    ("wag7", "lon_0 x_0 y_0"),
    ("webmerc", "lon_0 x_0 y_0"),
    ("wink1", "lat_ts lon_0 x_0 y_0"),
    ("wink2", "lat_1 lon_0 x_0 y_0"),
    ("wintri", "lat_1 lon_0 x_0 y_0"),
];

/// The parameters of a projection. Some have the same as another one, and are only in definitions.
pub(super) fn keys(kind: &str) -> &'static str {
    let listed = match kind {
        "geos_x" => "geos",
        "goode" => "igh",
        // The latitude of its new pole, and the longitudes that the meridian through it has.
        "turned" => return "lat_0 lon_0 lon_1",
        kind => kind,
    };
    let known = MAPS.iter().find(|(known, _)| *known == listed);
    known.map_or("", |(_, keys)| keys)
}

/// Angles that differ by less, in radians, are the same.
const SAME: f64 = 1e-10;

/// A place in longitude and latitude, or a point on a map.
type Pair = (f64, f64);

/// What a map does with longitudes that are counted from its middle, and with latitudes. All
/// angles are in radians, and the longer half axis of the Earth is 1.
trait Map: Send + Sync {
    /// `None` if the place is not on the map.
    fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair>;
    /// `None` if the map shows nothing there.
    fn inverse(&self, x: f64, y: f64) -> Option<Pair>;
    /// Whether the map begins again at its edge, as those on a cylinder do.
    fn goes_on(&self) -> bool {
        false
    }
}

/// The parameters of a projection. Angles are in degrees, offsets in the unit of the system, and
/// the height is in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Values {
    pub lat_0: f64,
    pub lon_0: f64,
    pub lat_ts: f64,
    pub lat_1: f64,
    pub lon_1: f64,
    pub lat_2: f64,
    pub lon_2: f64,
    pub alpha: f64,
    pub gamma: f64,
    pub k: f64,
    pub h: f64,
    pub x_0: f64,
    pub y_0: f64,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            lat_0: 0.,
            lon_0: 0.,
            lat_ts: 0.,
            lat_1: 0.,
            lon_1: 0.,
            lat_2: 0.,
            lon_2: 0.,
            alpha: 0.,
            gamma: 0.,
            k: 1.,
            h: 0.,
            x_0: 0.,
            y_0: 0.,
        }
    }
}

impl Values {
    pub fn get_mut(&mut self, key: &str) -> Option<&mut f64> {
        Some(match key {
            "lat_0" => &mut self.lat_0,
            "lon_0" => &mut self.lon_0,
            "lat_ts" => &mut self.lat_ts,
            "lat_1" => &mut self.lat_1,
            "lon_1" => &mut self.lon_1,
            "lat_2" => &mut self.lat_2,
            "lon_2" => &mut self.lon_2,
            "alpha" => &mut self.alpha,
            "gamma" => &mut self.gamma,
            "k" => &mut self.k,
            "h" => &mut self.h,
            "x_0" => &mut self.x_0,
            "y_0" => &mut self.y_0,
            _ => return None,
        })
    }

    /// The angles in radians.
    fn radians(mut self) -> Self {
        for angle in [
            &mut self.lat_0,
            &mut self.lon_0,
            &mut self.lat_ts,
            &mut self.lat_1,
            &mut self.lon_1,
            &mut self.lat_2,
            &mut self.lon_2,
            &mut self.alpha,
            &mut self.gamma,
        ] {
            *angle = angle.to_radians();
        }
        self
    }
}

/// What the maps are made of.
struct Plan {
    shape: Spheroid,
    /// The longer half axis in metres.
    a: f64,
    values: Values,
}

/// The way from longitudes and latitudes in radians to the coordinates of a system, and back.
pub(super) struct Projection {
    map: Box<dyn Map>,
    /// The longitude in the middle of the map.
    middle: f64,
    /// The longer half axis in the unit of the system.
    size: f64,
    offsets: [f64; 2],
    /// Where x and y point: `e`, `n`, `w` or `s`.
    axes: [u8; 2],
}

impl std::fmt::Debug for Projection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Projection").finish_non_exhaustive()
    }
}

impl Projection {
    /// The half axes and the unit are in metres.
    pub fn new(
        kind: &str,
        values: &Values,
        (a, b): (f64, f64),
        unit: f64,
        axes: [u8; 2],
    ) -> Result<Self> {
        ensure!(
            a > 0.
                && b > 0.
                && b <= a
                && a.is_finite()
                && unit > 0.
                && unit.is_finite()
                && values.k > 0.
                && values.k.is_finite(),
            "half axes of {a} and {b} metres, scale {}, or a unit of {unit} metres are impossible",
            values.k
        );
        let mut plan = Plan {
            shape: Spheroid::new(a, b),
            a,
            values: values.radians(),
        };
        if matches!(kind, "cea_sphere" | "laea_sphere" | "mill" | "vandg") {
            // A sphere with the same area.
            plan.a *= (plan.shape.whole_area() / 2.).sqrt();
            plan.shape = Spheroid::sphere();
        } else if kind == "turned" {
            // Its coordinates are angles.
            plan.a = 1.;
        }
        let mut middle = plan.values.lon_0;
        let map = make(kind, &plan, &mut middle)?;
        ensure!(
            middle.is_finite() && values.x_0.is_finite() && values.y_0.is_finite(),
            "the parameters of the projection {kind} are impossible"
        );
        Ok(Self {
            map,
            middle,
            size: plan.a / unit,
            offsets: [values.x_0, values.y_0],
            axes,
        })
    }

    /// `None` if a place is not on the map.
    pub fn forward(&self, longitude: f64, latitude: f64) -> Option<Pair> {
        // More than one turn and a half is no longitude but a mistake.
        if !(longitude.abs() <= 10. && latitude.abs() <= FRAC_PI_2 + SAME) {
            return None;
        }
        let latitude = latitude.clamp(-FRAC_PI_2, FRAC_PI_2);
        let (x, y) = self.map.forward(wrap(longitude - self.middle), latitude)?;
        let [x_0, y_0] = self.offsets;
        let [x, y] = self.axes.map(|axis| match axis {
            b'e' => x_0 + x * self.size,
            b'n' => y_0 + y * self.size,
            b'w' => x_0 - x * self.size,
            _ => y_0 - y * self.size,
        });
        (x.is_finite() && y.is_finite()).then_some((x, y))
    }

    /// `None` if the map shows nothing there. Longitudes are at most half a turn from the middle
    /// of the map.
    pub fn inverse(&self, x: f64, y: f64) -> Option<Pair> {
        if !(x.is_finite() && y.is_finite()) {
            return None;
        }
        let [x_0, y_0] = self.offsets;
        let (mut east, mut north) = (0., 0.);
        for (axis, value) in self.axes.into_iter().zip([x, y]) {
            match axis {
                b'e' => east = (value - x_0) / self.size,
                b'n' => north = (value - y_0) / self.size,
                b'w' => east = (x_0 - value) / self.size,
                _ => north = (y_0 - value) / self.size,
            }
        }
        let (longitude, latitude) = self.map.inverse(east, north)?;
        // The edge of a raster often is the edge of its map.
        let is_within = longitude.abs() <= PI + 1e-9;
        let longitude = if is_within {
            longitude
        } else {
            wrap(longitude)
        };
        let is_there = latitude.abs() <= FRAC_PI_2 + 1e-9 && longitude.is_finite();
        (is_there && (is_within || self.map.goes_on())).then(|| {
            let latitude = latitude.clamp(-FRAC_PI_2, FRAC_PI_2);
            (longitude + self.middle, latitude)
        })
    }
}

/// Make a map. Some have their middle somewhere else than their parameters say.
fn make(kind: &str, plan: &Plan, middle: &mut f64) -> Result<Box<dyn Map>> {
    if let Some(map) = rows::make(kind, plan)? {
        return Ok(map);
    }
    Ok(match kind {
        "aea" => Box::new(cones::equal_area(plan)?),
        "aeqd" => azimuths::equidistant(plan),
        "aitoff" => Box::new(world::Aitoff { also: None }),
        "bonne" => Box::new(cones::Bonne::new(plan)?),
        "cass" => transverse::cassini(plan, false),
        "cass_hyperbolic" => transverse::cassini(plan, true),
        "col_urban" => Box::new(azimuths::Urban::new(plan)),
        "eqdc" => Box::new(cones::equidistant(plan)?),
        "geos" => Box::new(azimuths::Satellite::new(plan, false)?),
        "geos_x" => Box::new(azimuths::Satellite::new(plan, true)?),
        "gnom" => azimuths::gnomonic(plan),
        "guam" => Box::new(azimuths::Guam::new(plan)),
        "hammer" => Box::new(world::Hammer),
        "goode" => Box::new(world::Goode::whole()),
        "igh" => Box::new(world::Goode::land()),
        "igh_o" => Box::new(world::Goode::oceans()),
        "krovak" => Box::new(oblique::Krovak::new(plan, false)?),
        "labrd" => Box::new(oblique::Laborde::new(plan)?),
        "laea" | "laea_sphere" => Box::new(azimuths::EqualArea::new(plan)),
        "lcc" => Box::new(cones::conformal(plan)?),
        "mod_krovak" => Box::new(oblique::Krovak::new(plan, true)?),
        "nsper" => Box::new(azimuths::View::from_above(plan)?),
        "nzmg" => Box::new(oblique::NewZealand),
        "omerc" => Box::new(oblique::Hotine::new(plan, true, middle)?),
        "omerc_origin" => Box::new(oblique::Hotine::new(plan, false, middle)?),
        "omerc_points" => Box::new(oblique::Hotine::through_points(plan, middle)?),
        "ortho" => Box::new(azimuths::Orthographic::new(plan)),
        "ortho_sphere" => Box::new(azimuths::View::from_infinity(plan)),
        "poly" => Box::new(cones::Polyconic::new(plan)),
        "somerc" => Box::new(oblique::Swiss::new(plan)),
        "stere" => Box::new(azimuths::Stereographic::new(plan)),
        "sterea" => Box::new(oblique::Dutch::new(plan)),
        "tmerc" => Box::new(transverse::Mercator::new(plan)),
        "tpeqd" => Box::new(world::TwoPoints::new(plan, middle)?),
        "turned" => Box::new(world::Turned::new(plan)),
        "vandg" => Box::new(world::Grinten),
        "wag7" => Box::new(world::Wagner),
        "wintri" => Box::new(world::Aitoff {
            also: Some(plan.values.lat_1.cos()),
        }),
        _ => bail!("the projection {kind} is not known"),
    })
}

/// Where an increasing function is 0, if that is between two arguments, or else the nearer one of
/// them. By the method of T. R. Chandrupatla, which mostly needs less than ten steps.
fn root(function: impl Fn(f64) -> f64, low: f64, high: f64) -> f64 {
    let (mut a, mut b) = ((high, function(high)), (low, function(low)));
    if !(a.1.is_finite() && b.1.is_finite()) {
        return f64::NAN;
    }
    if a.1 <= 0. {
        return high;
    }
    if b.1 >= 0. {
        return low;
    }
    let mut share = 0.5;
    for _ in 0..200 {
        let next = a.0 + share * (b.0 - a.0);
        let next = (next, function(next));
        let c = if (next.1 > 0.) == (a.1 > 0.) {
            a
        } else {
            std::mem::replace(&mut b, a)
        };
        a = next;
        let best = if a.1.abs() < b.1.abs() { a } else { b };
        let least = 2.5e-16 * (best.0.abs() + 0.1) / (b.0 - c.0).abs();
        if best.1 == 0. || least > 0.5 {
            return best.0;
        }
        let part = (a.0 - b.0) / (c.0 - b.0);
        let height = (a.1 - b.1) / (c.1 - b.1);
        share = if height * height < part && (1. - height).powi(2) < 1. - part {
            a.1 / (b.1 - a.1) * c.1 / (b.1 - c.1)
                + (c.0 - a.0) / (b.0 - a.0) * a.1 / (c.1 - a.1) * b.1 / (c.1 - b.1)
        } else {
            0.5
        };
        share = share.clamp(least, 1. - least);
    }
    a.0
}

/// The place that a map shows at a point, found step by step from another place not far away.
fn search(forward: impl Fn(f64, f64) -> Option<Pair>, (x, y): Pair, start: Pair) -> Option<Pair> {
    const STEP: f64 = 1e-6;
    /// About a tenth of a millimetre.
    const ENOUGH: f64 = 1e-11;
    let miss = |(longitude, latitude): Pair| {
        let found = forward(longitude, latitude)?;
        let miss = (found.0 - x, found.1 - y);
        let size = miss.0.hypot(miss.1);
        size.is_finite().then_some((miss, size))
    };
    let mut place = start;
    let (mut here, mut size) = miss(place)?;
    for _ in 0..50 {
        if size < 1e-15 {
            break;
        }
        // How the map changes to the east and to the north.
        let slope = |east: f64, north: f64| {
            let (one, _) = miss((place.0 + east, place.1 + north))?;
            let (other, _) = miss((place.0 - east, place.1 - north))?;
            Some((one.0 - other.0, one.1 - other.1)).map(|d| (d.0 / 2e-6, d.1 / 2e-6))
        };
        let (Some(east), Some(north)) = (slope(STEP, 0.), slope(0., STEP)) else {
            break;
        };
        let scale = east.0 * north.1 - east.1 * north.0;
        let step = (
            (here.0 * north.1 - here.1 * north.0) / scale,
            (here.1 * east.0 - here.0 * east.1) / scale,
        );
        // A shorter step if this one does not lead closer.
        let steps = (0..30).map(|times| 0.5_f64.powi(times));
        let next = steps
            .map(|part| (place.0 - part * step.0, place.1 - part * step.1))
            .filter_map(|next| Some((next, miss(next)?)))
            .find(|(_, (_, found))| *found < size);
        let Some((next, (miss, found))) = next else {
            break;
        };
        (place, here, size) = (next, miss, found);
    }
    (size < ENOUGH).then_some(place)
}
