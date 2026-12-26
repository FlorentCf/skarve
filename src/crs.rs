//! Coordinate reference systems (CRSs), without the help of GDAL or PROJ.
//!
//! The tables have the systems of EPSG and Esri. Others are read from their definition as WKT,
//! PROJJSON or PROJ string. The way from one to another is as exact as in PROJ if both have the
//! same datum. Otherwise it is mostly right to a few metres, as that of PROJ is without grids.
use anyhow::{Context, Result, bail, ensure};
use geo::Coord;
use std::{cell::RefCell, thread::LocalKey};

mod datum;
mod definition;
mod grid_mapping;
mod maps;
mod methods;
mod names;
mod projjson;
mod spheroid;
mod strings;
mod tables;
mod wkt;

use datum::{Numbers, Shifts, WGS_84_AXES, within_half_a_turn};
use definition::Definition;
pub(crate) use grid_mapping::{Unit, describe as from_grid_mapping};
use maps::{Projection, Values};
use spheroid::Spheroid;
pub(crate) use strings::meridian;
pub(crate) use tables::{Geographic, half_axes, inverse_flattening};
use tables::{Projected, plain};

/// The number of the usual map of the web.
const WEB_MERCATOR: u32 = 3857;

/// Definitions are much shorter than this.
const MAX_TEXT_BYTES: usize = 1 << 20;

/// The last question about a CRS, and its answer. The zones and the files of a raster mostly have
/// the same one as those before.
type Last<T> = RefCell<(String, T)>;

thread_local! {
    static ARE_DEGREES: Last<bool> = const { RefCell::new((String::new(), false)) };
    static CODE: Last<Option<String>> = const { RefCell::new((String::new(), None)) };
}

fn ask<T: Clone>(
    last: &'static LocalKey<Last<T>>,
    text: &str,
    answer: impl FnOnce(Result<Crs>) -> T,
) -> T {
    last.with_borrow_mut(|last| {
        if last.0 != text {
            *last = (text.to_owned(), answer(Crs::read(text)));
        }
        last.1.clone()
    })
}

/// Whether the coordinates of a CRS are longitudes and latitudes in degrees.
pub(crate) fn are_degrees(crs: &str) -> bool {
    ask(&ARE_DEGREES, crs, |crs| {
        crs.is_ok_and(|crs| crs.is_in_degrees())
    })
}

/// The code of a CRS such as `EPSG:2154`, if it is one of the systems of EPSG and Esri.
pub(crate) fn code(crs: &str) -> Option<String> {
    ask(&CODE, crs, |crs| crs.ok()?.code())
}

/// How many units of a CRS one unit of some coordinates is. 1 if one of both is not understood.
pub(crate) fn factor(crs: &str, unit: Option<Unit>) -> Result<f64> {
    let (Some(unit), Ok(known)) = (unit, Crs::read(crs)) else {
        return Ok(1.);
    };
    let factor = known.factor(unit).with_context(|| {
        let crs = crate::projection::title(crs);
        format!("the units of the coordinates do not match the CRS {crs}")
    })?;
    // Both kinds of feet are often taken for the other one.
    Ok(if (factor - 1.).abs() < 1e-5 {
        1.
    } else {
        factor
    })
}

/// The number of a system or a datum as a part of WKT.
pub(crate) fn authority(number: u32) -> String {
    format!(",AUTHORITY[\"{}\",\"{number}\"]", tables::authority(number))
}

/// What longitudes and latitudes are based on.
#[derive(Clone, Debug)]
pub(crate) struct Datum {
    /// Both half axes of the ellipsoid in metres.
    axes: (f64, f64),
    /// The number of the system in degrees that stands for all with this datum and meridian.
    known: Option<u32>,
    /// Another one that definitions name for the same places.
    other: Option<u32>,
    /// How to get to WGS 84, if only the definition says so.
    shift: Option<Numbers>,
    name: String,
}

impl Datum {
    fn has_same_shape(&self, other: &Self) -> bool {
        let is_near = |one: f64, other: f64| (one - other).abs() < 1e-3;
        is_near(self.axes.0, other.axes.0) && is_near(self.axes.1, other.axes.1)
    }

    /// The name in letters and digits, if it says anything. Many only say that there is none.
    fn short_name(&self) -> Option<String> {
        const EMPTY: [&str; 5] = [
            "unknown",
            "unnamed",
            "notspecified",
            "undefined",
            "userdefined",
        ];
        let name = plain(&self.name);
        let says_nothing = name.is_empty() || name == "custom";
        (!says_nothing && !EMPTY.iter().any(|start| name.starts_with(start))).then_some(name)
    }

    /// Whether only the ellipsoid is known.
    fn is_unknown(&self) -> bool {
        self.known.is_none() && self.shift.is_none() && self.short_name().is_none()
    }

    fn is_same(&self, other: &Self) -> bool {
        let has_same_shape = self.has_same_shape(other);
        if self.known.is_some() && other.known.is_some() {
            let is_other = |one: &Self, two: &Self| one.other.is_some() && one.other == two.known;
            let has_same_number =
                self.known == other.known || is_other(self, other) || is_other(other, self);
            return has_same_shape && has_same_number;
        }
        let has_other_name = match (self.short_name(), other.short_name()) {
            (Some(one), Some(other)) => one != other,
            _ => false,
        };
        let is_unknown = self.known.is_none() && other.known.is_none();
        let same_shift = match (self.shift, other.shift) {
            // Converting an abridged WKT2 factor to ppm can change the last digits.
            // Compare the actual factors used in the transformation.
            (Some(a), Some(b)) => {
                a[..6] == b[..6] && datum::scale_factor(a[6]) == datum::scale_factor(b[6])
            }
            (None, None) => true,
            _ => false,
        };
        has_same_shape && is_unknown && same_shift && !has_other_name
    }
}

/// A CRS that is understood. Its x comes first, or its longitude.
#[derive(Clone, Debug)]
pub(crate) struct Crs {
    /// Its number, if it is known by that.
    number: Option<u32>,
    datum: Datum,
    /// The prime meridian in degrees east of Greenwich.
    meridian: f64,
    /// The degrees in the unit of longitudes and latitudes.
    unit: f64,
    /// `None` if its coordinates are longitudes and latitudes.
    map: Option<Projected>,
}

impl Crs {
    /// Any name or definition of a CRS.
    pub fn read(text: &str) -> Result<Self> {
        let text = text.trim();
        ensure!(
            text.len() <= MAX_TEXT_BYTES,
            "the definition of a CRS is longer than 1 MiB"
        );
        if let Some(crs) = Self::named(text) {
            return Ok(crs);
        }
        if let Some(definition) = Definition::read(text)? {
            return definition.crs();
        }
        // Such as NAD27.
        let known = tables::named(&plain(text), |_| true);
        known
            .map(Self::from)
            .context("nobody knows a CRS with this name")
    }

    /// One of the systems of EPSG and Esri, by its number.
    fn of_number(number: u32) -> Option<Self> {
        // The number that everybody used before there was an official one.
        let number = if number == 900913 {
            WEB_MERCATOR
        } else {
            number
        };
        let number = Some(number);
        let Some((base, map)) = tables::projected(number?) else {
            let crs = tables::geographic(number?).map(Self::from)?;
            return Some(Self { number, ..crs });
        };
        let crs = Self {
            map: Some(map),
            unit: 1.,
            ..tables::geographic(base)?.into()
        };
        Some(Self {
            number,
            ..crs.normalized()
        })
    }

    /// See [`code`].
    fn code(&self) -> Option<String> {
        let is_right =
            |number: &u32| Self::of_number(*number).is_some_and(|crs| self.is_same(&crs));
        let number = self.number.or_else(|| match &self.map {
            None => self.datum.known.filter(is_right),
            Some(map) => {
                let bases = tables::relatives(self.datum.known?);
                let all = tables::maps(&bases, map.kind);
                let same = all.filter(|(number, _, other)| {
                    map.is_same(other, self.datum.axes) && is_right(number)
                });
                let best = same.min_by_key(|&(number, base, _)| {
                    let place = bases.iter().position(|other| *other == base);
                    (tables::authority(number) != "EPSG", place, number)
                });
                best.map(|(number, ..)| number)
            }
        })?;
        Some(format!("{}:{number}", tables::authority(number)))
    }

    /// Whether its coordinates are longitudes and latitudes in degrees. The poles may be others
    /// than those of the Earth.
    fn is_in_degrees(&self) -> bool {
        let unit = match &self.map {
            Some(map) if map.kind == "turned" => map.unit.to_degrees(),
            Some(_) => return false,
            None => self.unit,
        };
        (unit - 1.).abs() < 1e-9
    }

    /// Whether its coordinates are longitudes and latitudes in degrees between the poles of the
    /// Earth.
    pub fn is_base(&self) -> bool {
        self.map.is_none() && self.is_in_degrees()
    }

    /// See [`factor`].
    fn factor(&self, unit: Unit) -> Result<f64> {
        let map = self.map.as_ref();
        let kind = map.map_or("", |map| map.kind);
        let size = map.map_or(self.unit, |map| map.unit);
        match unit {
            // Programs write `degrees_east` for all longitudes, also for those in grads.
            Unit::Angle(1.) if map.is_none() => Ok(1.),
            Unit::Angle(degrees) if map.is_none() => Ok(degrees / size),
            Unit::Angle(degrees) if kind == "turned" => Ok(degrees.to_radians() / size),
            // Satellites measure angles.
            Unit::Angle(degrees) if kind.starts_with("geos") => {
                Ok(degrees.to_radians() * map.map_or(0., |map| map.values.h) / size)
            }
            Unit::Length(metres) if !["", "turned"].contains(&kind) => Ok(metres / size),
            Unit::Angle(_) => bail!("coordinates in degrees do not belong to this map"),
            Unit::Length(_) => bail!("these coordinates are not longitudes and latitudes"),
        }
    }

    /// The CRS with the longitudes and latitudes in degrees that this one is based on, as text.
    pub fn base(&self) -> String {
        let base = Self {
            number: None,
            unit: 1.,
            map: None,
            ..self.clone()
        };
        base.code().unwrap_or_else(|| base.describe())
    }

    /// Both half axes of the ellipsoid in metres.
    pub fn axes(&self) -> (f64, f64) {
        self.datum.axes
    }

    /// Longitudes and latitudes as WKT.
    fn describe(&self) -> String {
        let a = self.datum.axes.0;
        let flattening = inverse_flattening(self.datum.axes);
        let name = match self.datum.name.replace('"', "\"\"") {
            name if name.is_empty() => "unknown".to_owned(),
            name => name,
        };
        let shift = self.datum.shift.map(|shift| {
            let numbers = shift.map(|number| number.to_string());
            format!(",TOWGS84[{}]", numbers.join(","))
        });
        let number = self
            .datum
            .known
            .and_then(tables::geographic)
            .map(|system| system.datum);
        let number = number.filter(|number| *number != 0).map(authority);
        format!(
            "GEOGCS[\"unknown\",DATUM[\"{name}\",SPHEROID[\"unknown\",{a},{flattening}]{}{}],\
             PRIMEM[\"unknown\",{}],UNIT[\"degree\",0.0174532925199433]]",
            shift.unwrap_or_default(),
            number.unwrap_or_default(),
            self.meridian
        )
    }

    /// Conventions used in both the tables and definitions in files.
    fn normalized(mut self) -> Self {
        // Esri's Cape and Hartebeesthoek94 Lo grids express west and south
        // with a scale of -1. Only accept that for a matching grid.
        if let Some(map) = self.map.as_mut()
            && map.kind == "tmerc"
            && map.values.k == -1.
            && self.meridian == 0.
            && (102470..=102489).any(|code| {
                tables::projected(code).is_some_and(|(base, lo)| {
                    self.datum.known == Some(base) && map.is_same(&lo, self.datum.axes)
                })
            })
        {
            map.values.k = 1.;
            map.axes = *b"ws";
        }
        self.of_the_web()
    }

    /// Old definitions have the maps of the web as those of a sphere. Its longitudes and
    /// latitudes are meant to be the ones of WGS 84.
    fn of_the_web(self) -> Self {
        let is_plain = |map: &Projected| {
            let plain = |kind| Projected {
                kind,
                values: Values::default(),
                unit: 1.,
                axes: *b"en",
            };
            ["merc", "webmerc"]
                .iter()
                .any(|kind| map.is_same(&plain(*kind), WGS_84_AXES))
        };
        let is_old = self.map.as_ref().is_some_and(is_plain)
            && self.datum.axes == (WGS_84_AXES.0, WGS_84_AXES.0)
            && self.datum.shift.is_none()
            && self.meridian == 0.;
        let web = is_old.then(|| Self::of_number(WEB_MERCATOR)).flatten();
        web.unwrap_or(self)
    }

    /// Whether both have the same coordinates for the same places.
    pub fn is_same(&self, other: &Self) -> bool {
        // Many definitions of maps do not say their datum. If all the rest is the same as in the
        // other one, that is the map they mean.
        let is_meant = || {
            let is_unknown = self.datum.is_unknown() || other.datum.is_unknown();
            self.map.is_some() && is_unknown && self.datum.has_same_shape(&other.datum)
        };
        (self.datum.is_same(&other.datum) || is_meant()) && self.has_same_map(other)
    }

    /// Whether this can be the other one, which is in the tables. What definitions often do not
    /// say does not count, such as the datum and the axes.
    fn is_like(&self, listed: &Self, has_axes: bool) -> bool {
        let is_near = |one: f64, other: f64| (one - other).abs() < 1.;
        let (one, other) = (&self.datum, &listed.datum);
        let has_same_shape = is_near(one.axes.0, other.axes.0) && is_near(one.axes.1, other.axes.1);
        let mut crs = self.clone();
        if let (Some(map), Some(listed)) = (&mut crs.map, &listed.map) {
            if !has_axes {
                map.axes = listed.axes;
            }
            if listed.kind.strip_suffix("_sphere") == Some(map.kind) {
                map.kind = listed.kind;
            }
        }
        has_same_shape
            && ((one.known.is_none() && one.shift.is_none()) || one.is_same(other))
            && crs.has_same_map(listed)
    }

    fn has_same_map(&self, other: &Self) -> bool {
        // That of Paris has more digits in some definitions than in others.
        let is_near = |one: f64, other: f64| (one - other).abs() < 1e-8;
        is_near(self.meridian, other.meridian)
            && match (&self.map, &other.map) {
                (None, None) => is_near(self.unit, other.unit),
                (Some(one), Some(other)) => one.is_same(other, self.datum.axes),
                _ => false,
            }
    }
}

impl From<tables::Geographic> for Crs {
    fn from(system: tables::Geographic) -> Self {
        Self {
            number: Some(system.code),
            datum: system.into(),
            meridian: system.meridian,
            unit: system.unit,
            map: None,
        }
    }
}

impl Projected {
    /// Whether both maps are the same but for rounding.
    fn is_same(&self, other: &Self, axes: (f64, f64)) -> bool {
        let is_near = |one: f64, other: f64, by: f64| (one - other).abs() < by;
        let (mut one, mut two) = (self.values, other.values);
        if self.kind == "merc" {
            // The same map can have a scale, or a parallel where the scale is right.
            let shape = Spheroid::new(axes.0, axes.1);
            for values in [&mut one, &mut two] {
                values.k *= shape.parallel(values.lat_ts.to_radians());
                values.lat_ts = 0.;
            }
        } else if ["lcc", "aea", "eqdc"].contains(&self.kind) {
            // A cone is the same, whichever of its parallels comes first.
            for values in [&mut one, &mut two] {
                let (first, second) = (values.lat_1, values.lat_2);
                (values.lat_1, values.lat_2) = (first.min(second), first.max(second));
            }
        }
        let is_same = |key: &str| {
            let (Some(&mut one), Some(&mut two)) = (one.get_mut(key), two.get_mut(key)) else {
                return false;
            };
            match key {
                "x_0" | "y_0" | "h" => {
                    is_near(one, two, 1e-6 * one.abs().max(two.abs()).max(1e3) / 1e3)
                }
                // Less than a millimetre on each map of a country.
                "k" => is_near(one, two, 2e-9),
                // A turn more or less makes no difference.
                _ => is_near((one - two + 180.).rem_euclid(360.), 180., 1e-8),
            }
        };
        self.kind == other.kind
            && self.axes == other.axes
            && is_near(self.unit / other.unit, 1., 1e-9)
            && maps::keys(self.kind).split(' ').all(is_same)
    }
}

/// One end of the way from one CRS to another.
struct End {
    map: Option<Projection>,
    meridian: f64,
    unit: f64,
}

impl End {
    fn new(crs: &Crs) -> Result<Self> {
        let map = crs.map.as_ref();
        let map = map
            .map(|map| Projection::new(map.kind, &map.values, crs.datum.axes, map.unit, map.axes));
        Ok(Self {
            map: map.transpose()?,
            meridian: crs.meridian,
            unit: crs.unit,
        })
    }

    /// Degrees from Greenwich.
    fn to_degrees(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        let Some(map) = &self.map else {
            let latitude = y * self.unit;
            let is_there = x.is_finite() && latitude.abs() <= 90. + 1e-9;
            return is_there.then(|| (self.turn(x * self.unit, self.meridian), latitude));
        };
        let (longitude, latitude) = map.inverse(x, y)?;
        let longitude = longitude.to_degrees() + self.meridian;
        Some((within_half_a_turn(longitude), latitude.to_degrees()))
    }

    fn from_degrees(&self, longitude: f64, latitude: f64) -> Option<(f64, f64)> {
        let Some(map) = &self.map else {
            let east = self.turn(longitude, -self.meridian);
            return Some((east / self.unit, latitude / self.unit));
        };
        map.forward(
            (longitude - self.meridian).to_radians(),
            latitude.to_radians(),
        )
    }

    /// A longitude that is counted from another meridian. Those such as 190 stay what they are,
    /// unless they have to change anyway.
    fn turn(&self, longitude: f64, meridian: f64) -> f64 {
        if meridian == 0. {
            longitude
        } else {
            within_half_a_turn(longitude + meridian)
        }
    }
}

/// The way from the points of one CRS to those of another.
pub(crate) struct Transformation {
    from: End,
    to: End,
    shifts: Option<Shifts>,
    /// Whether somebody with grids may know a better way.
    pub may_be_better: bool,
}

impl Transformation {
    pub fn new(from: &Crs, to: &Crs) -> Result<Self> {
        let sizes = [from, to].map(|crs| crs.datum.axes.0);
        ensure!(
            (sizes[0] - sizes[1]).abs() <= 0.005 * sizes[0].max(sizes[1]),
            "one is for a planet with a radius of {} metres, and the other one for {} metres",
            sizes[0],
            sizes[1]
        );
        Ok(Self {
            from: End::new(from)?,
            to: End::new(to)?,
            shifts: Shifts::new(&from.datum, &to.datum),
            may_be_better: datum::may_be_better(&from.datum, &to.datum),
        })
    }

    /// `None` if a point has no place in the other CRS.
    pub fn apply(&self, point: Coord<f64>) -> Option<Coord<f64>> {
        let (mut longitude, mut latitude) = self.from.to_degrees(point.x, point.y)?;
        if let Some(shifts) = &self.shifts {
            (longitude, latitude) = shifts.apply(longitude, latitude);
        }
        let (x, y) = self.to.from_degrees(longitude, latitude)?;
        Some(Coord { x, y })
    }
}

#[cfg(test)]
mod tests;
