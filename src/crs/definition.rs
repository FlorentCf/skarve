//! What a definition says about a CRS in any notation, and what the tables know about it.
use super::{
    Crs, Datum,
    datum::{Numbers, WGS_84, numbers},
    methods::{Conversion, Parameter},
    projjson, strings,
    tables::{self, Geographic, plain},
    wkt,
};
use anyhow::{Result, ensure};

/// A CRS as somebody has written it down.
#[derive(Debug)]
pub(super) struct Definition {
    pub name: String,
    /// Its number in the dataset of EPSG or Esri.
    pub number: Option<u32>,
    pub base: Base,
    /// `None` if its coordinates are longitudes and latitudes.
    pub conversion: Option<Conversion>,
}

/// The longitudes and latitudes that a CRS is based on.
#[derive(Debug, Default)]
pub(super) struct Base {
    pub name: String,
    pub number: Option<u32>,
    pub datum: String,
    pub datum_number: Option<u32>,
    /// Both half axes of the ellipsoid in metres.
    pub axes: (f64, f64),
    /// The prime meridian in degrees east of Greenwich.
    pub meridian: f64,
    /// The degrees in its unit.
    pub unit: f64,
    /// The way to WGS 84.
    pub shift: Option<Numbers>,
}

impl Definition {
    /// The one with a number, if it is in the tables. Some definitions say nothing else that is
    /// understood.
    pub fn numbered(number: u32) -> Option<Self> {
        Crs::of_number(number).map(|_| Self {
            name: String::new(),
            number: Some(number),
            base: Base::default(),
            conversion: None,
        })
    }

    /// `None` if this is only a name.
    pub fn read(text: &str) -> Result<Option<Self>> {
        if text.starts_with('{') {
            projjson::read(text).map(Some)
        } else if wkt::is_wkt(text) {
            wkt::read(text).map(Some)
        } else if text.contains("proj=") || text.contains("init=") {
            strings::read(text).map(Some)
        } else {
            Ok(None)
        }
    }

    /// What the definition says. If the CRS with its number is the same, or if the rest is not
    /// understood, then what the tables say about the number.
    pub fn crs(&self) -> Result<Crs> {
        let listed = self.number.and_then(Crs::of_number);
        if self.base.axes == (0., 0.) && self.conversion.is_none() {
            if let Some(listed) = listed {
                return Ok(listed);
            }
        }
        let has_axes = self
            .conversion
            .as_ref()
            .is_some_and(|conversion| conversion.axes.is_some());
        match (self.described(), listed) {
            (Ok(crs), Some(listed)) if !crs.is_like(&listed, has_axes) => Ok(crs),
            (Ok(_), Some(listed)) => Ok(listed),
            (Err(fault), Some(listed)) if is_unknown_projection(&fault) => Ok(listed),
            (described, _) => described,
        }
    }

    fn described(&self) -> Result<Crs> {
        let (a, b) = self.base.axes;
        ensure!(
            a.is_finite() && 0. < b && b <= a && self.base.meridian.is_finite(),
            "an ellipsoid with half axes of {a} and {b} metres is impossible"
        );
        let conversion = self.conversion.as_ref();
        let map = conversion.map(|conversion| conversion.read(&self.name, (a, b)));
        let crs = Crs {
            number: None,
            datum: self.base.datum(),
            meridian: self.base.meridian,
            unit: self.base.unit,
            map: map.transpose()?,
        };
        Ok(crs.of_the_web())
    }
}

/// Whether a failure is solely an unknown projection method (which may still be known by EPSG/Esri
/// code in the tables) rather than an explicit invalid parameter or axis conflict.
fn is_unknown_projection(fault: &anyhow::Error) -> bool {
    let text = fault.to_string();
    text.starts_with("the projection ") && text.ends_with(" is not known")
}

impl Definition {
    /// Add the way to another CRS. Explicit non-zero 7-parameter shifts to WGS 84 are honored.
    pub fn bind(&mut self, target: Definition, shift: Option<Numbers>) -> Result<()> {
        let is_right = target.base.datum().known == Some(WGS_84);
        if self.base.datum().known.is_none() {
            ensure!(
                is_right && shift.is_some(),
                "its way to {} is not known",
                target.name
            );
            self.base.shift = shift;
        } else if let Some(custom) = shift
            && custom != [0.; 7]
        {
            ensure!(is_right, "its way to {} is not known", target.name);
            self.base.shift = Some(custom);
            self.base.number = None;
            self.base.datum_number = None;
            self.base.datum.clear();
            self.base.name.clear();
        } else {
            ensure!(is_right, "its way to {} is not known", target.name);
        }
        Ok(())
    }
}

impl Base {
    /// One of the tables, if its numbers or names say so and it has the same shape of the Earth.
    fn datum(&self) -> Datum {
        if self.shift.is_some_and(|shift| shift != [0.; 7]) {
            return Datum {
                axes: self.axes,
                known: None,
                other: None,
                shift: self.shift,
                name: self.datum.clone(),
            };
        }
        let is_right = |system: &Geographic| {
            let (a, b) = system.axes;
            (a - self.axes.0).abs() < 1. && (b - self.axes.1).abs() < 1.
        };
        let known = self.number.and_then(tables::geographic).filter(is_right);
        let known = known
            .or_else(|| tables::of_datum(self.datum_number?, is_right))
            .or_else(|| tables::named(&plain(&self.datum), is_right))
            .or_else(|| tables::named(&plain(&self.name), is_right));
        let Some(known) = known else {
            return Datum {
                axes: self.axes,
                known: None,
                other: None,
                shift: self.shift,
                name: self.datum.clone(),
            };
        };
        let mut datum = Datum::from(known);
        let is_near = |one: f64, other: f64| (one - other).abs() < 1e-3;
        if !(is_near(datum.axes.0, self.axes.0) && is_near(datum.axes.1, self.axes.1)) {
            datum.axes = self.axes;
        }
        datum
    }
}

/// The way to WGS 84 that definitions have with names for its numbers.
pub(super) fn shift(method: &str, parameters: &[Parameter]) -> Option<Numbers> {
    let method = plain(method);
    let of = |name: &str| parameters.iter().find(|given| plain(&given.name) == name);
    let metres = |name| Some(of(name)?.value * of(name)?.unit.unwrap_or(1.));
    let moved = ["xaxistranslation", "yaxistranslation", "zaxistranslation"].map(metres);
    let [Some(x), Some(y), Some(z)] = moved else {
        return None;
    };
    // In a coordinate frame, the axes are turned and not the points.
    let sign = if method.contains("coordinateframe") {
        -1.
    } else {
        1.
    };
    let seconds = |name| {
        of(name).map_or(0., |given| {
            let seconds = given.unit.map_or(1., |unit| unit.to_degrees() * 3600.);
            sign * given.value * seconds
        })
    };
    let [rx, ry, rz] = ["xaxisrotation", "yaxisrotation", "zaxisrotation"].map(seconds);
    let scale = of("scaledifference").map_or(0., |given| match given.unit {
        // Either as a dimensionless factor near 1 (`unity`), or in parts per million.
        Some(unit) if (unit - 1.).abs() < 1e-9 && (given.value - 1.).abs() < 0.1 => {
            (given.value - 1.) * 1e6
        }
        Some(unit) => given.value * unit * 1e6,
        None => given.value,
    });
    let is_simple = method.contains("translation");
    let is_known = is_simple || method.contains("vector") || sign < 0.;
    let is_known = is_known && !method.contains("time") && !method.contains("molodensky");
    numbers(&[x, y, z, rx, ry, rz, scale]).filter(|_| is_known)
}

/// The directions of the first two axes of a map, so that x comes first. On a map around a pole,
/// both point to the north or to the south, and it is clear what is meant.
pub(super) fn points(directions: &[&str]) -> Option<[u8; 2]> {
    let first = |direction: &&str| {
        let direction = direction.to_ascii_lowercase();
        let known = ["east", "north", "west", "south"].contains(&direction.as_str());
        known.then(|| direction.as_bytes()[0])
    };
    let [one, other] = directions.get(..2)? else {
        return None;
    };
    Some(match [first(one)?, first(other)?] {
        [b'n' | b's', b'n' | b's'] | [b'n', b'e'] => *b"en",
        [b'n', b'w'] => *b"wn",
        [b'e' | b'w', b'e' | b'w'] => return None,
        points => points,
    })
}
