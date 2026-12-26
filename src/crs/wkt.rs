//! Definitions as well-known text (WKT): that of GDAL, that of Esri, and that of ISO 19162.
use super::{
    datum::numbers,
    definition::{Base, Definition, points, shift},
    methods::{Conversion, Parameter, angle, length},
    names::number,
    strings,
    tables::plain,
};
use anyhow::{Context, Result, bail, ensure};
use std::borrow::Cow;

/// A word with a list in brackets, whose parts may be such words, too.
struct Node<'a> {
    word: &'a str,
    parts: Vec<Part<'a>>,
}

enum Part<'a> {
    /// A name in quotes, a number, or a word without a list.
    Text(Cow<'a, str>),
    Node(Node<'a>),
}

/// Lists in lists in lists. Real definitions have less than ten.
const MAX_DEPTH: usize = 32;

/// Take the next part from a text.
fn next<'a>(text: &mut &'a str, depth: usize) -> Result<Part<'a>> {
    *text = text.trim_start();
    if let Some(name) = text.strip_prefix('"') {
        // Two quotes stand for one in a name.
        let mut end = 0;
        loop {
            end += name[end..].find('"').context("a name has no end")?;
            if !name[end + 1..].starts_with('"') {
                break;
            }
            end += 2;
        }
        *text = &name[end + 1..];
        let name = &name[..end];
        let has_quotes = name.contains('"');
        return Ok(Part::Text(match has_quotes {
            true => name.replace("\"\"", "\"").into(),
            false => name.into(),
        }));
    }
    let end = text
        .find(['[', ']', '(', ')', ',', '"'])
        .unwrap_or(text.len());
    let word = text[..end].trim_end();
    *text = &text[end..];
    let Some(list) = text.strip_prefix(['[', '(']) else {
        return Ok(Part::Text(word.into()));
    };
    ensure!(depth < MAX_DEPTH, "there are too many brackets in brackets");
    *text = list;
    let mut parts = Vec::new();
    loop {
        parts.push(next(text, depth + 1)?);
        *text = text.trim_start();
        let is_end = text.starts_with([']', ')']);
        ensure!(
            is_end || text.starts_with(','),
            "brackets and commas are missing"
        );
        *text = &text[1..];
        if is_end {
            return Ok(Part::Node(Node { word, parts }));
        }
    }
}

/// Whether a text looks like this notation.
pub(super) fn is_wkt(text: &str) -> bool {
    let word = text.split(['[', '(']).next().unwrap_or("").trim();
    word.len() < text.trim_end().len()
        && !word.is_empty()
        && word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub(super) fn read(mut text: &str) -> Result<Definition> {
    let Part::Node(tree) = next(&mut text, 0)? else {
        bail!("there is nothing in brackets");
    };
    // Files of Esri may have a definition for heights after the comma.
    let rest = text.trim();
    ensure!(
        rest.is_empty() || rest.starts_with(','),
        "there is something after the last bracket"
    );
    tree.crs().or_else(|fault| {
        let text = fault.to_string();
        let is_semantic = text.contains("its axes point to")
            || text.contains("its coordinates are")
            || text.contains("its axes have different units")
            || text.contains("its way to")
            || text.contains("impossible")
            || text.contains("above the ground");
        if is_semantic {
            return Err(fault);
        }
        tree.id().and_then(Definition::numbered).ok_or(fault)
    })
}

impl<'a> Node<'a> {
    fn is(&self, words: &[&str]) -> bool {
        words
            .iter()
            .any(|word| self.word.eq_ignore_ascii_case(word))
    }

    fn nodes(&self) -> impl Iterator<Item = &Node<'a>> {
        self.parts.iter().filter_map(|part| match part {
            Part::Node(node) => Some(node),
            Part::Text(_) => None,
        })
    }

    fn all<'s>(&'s self, words: &'s [&'s str]) -> impl Iterator<Item = &'s Node<'a>> {
        self.nodes().filter(|node| node.is(words))
    }

    fn find(&self, words: &[&str]) -> Option<&Node<'a>> {
        self.nodes().find(|node| node.is(words))
    }

    fn text(&self, at: usize) -> Option<&str> {
        match self.parts.get(at)? {
            Part::Text(text) => Some(text),
            Part::Node(_) => None,
        }
    }

    fn number(&self, at: usize) -> Result<f64> {
        let number = self
            .text(at)
            .and_then(|text| text.trim().parse::<f64>().ok());
        let number = number.filter(|number| number.is_finite());
        number.with_context(|| format!("{} has no number where one is expected", self.word))
    }

    fn name(&self) -> String {
        self.text(0).unwrap_or("").to_owned()
    }

    /// Its number in the dataset of EPSG or Esri.
    fn id(&self) -> Option<u32> {
        let id = self.find(&["AUTHORITY", "ID"])?;
        number(id.text(0)?, id.text(1)?)
    }

    /// The first of its units, or that of its horizontal axes (which must agree).
    fn unit(&self) -> Result<Option<f64>> {
        const UNITS: &[&str] = &["UNIT", "LENGTHUNIT", "ANGLEUNIT", "SCALEUNIT"];
        let read_unit = |unit: &Node<'a>| -> Result<f64> {
            let size = unit.number(1)?;
            ensure!(size > 0., "the unit {} has an impossible size", unit.name());
            Ok(size)
        };
        if let Some(unit) = self.find(UNITS) {
            return Ok(Some(read_unit(unit)?));
        }
        let mut axes = self.all(&["AXIS"]);
        let Some(first) = axes.next().and_then(|axis| axis.find(UNITS)) else {
            return Ok(None);
        };
        let first_size = read_unit(first)?;
        if let Some(second) = axes.next().and_then(|axis| axis.find(UNITS)) {
            let second_size = read_unit(second)?;
            ensure!(
                (first_size / second_size - 1.).abs() < 1e-9,
                "its axes have different units"
            );
        }
        Ok(Some(first_size))
    }

    fn crs(&self) -> Result<Definition> {
        if self.is(&["PROJCS", "PROJCRS", "PROJECTEDCRS"]) {
            return self.projected();
        }
        if self.is(&[
            "GEOGCS",
            "GEOGCRS",
            "GEOGRAPHICCRS",
            "GEODCRS",
            "GEODETICCRS",
        ]) {
            return self.geographic();
        }
        if self.is(&["COMPD_CS", "COMPOUNDCRS"]) {
            // The first one is for places, and the others are for heights or times.
            let place = self.nodes().next().context("its parts are missing")?;
            return place.crs();
        }
        if self.is(&["BOUNDCRS"]) {
            return self.bound();
        }
        bail!("it is not tied to the Earth, as it is a {}", self.word)
    }

    fn geographic(&self) -> Result<Definition> {
        for axis in self.all(&["AXIS"]) {
            let direction = axis.text(1).unwrap_or("").to_ascii_lowercase();
            let is_usual = !direction.starts_with("geocentric") && direction != "west";
            ensure!(
                is_usual && direction != "south",
                "its axes point to the {direction}"
            );
        }
        let kind = self
            .find(&["CS"])
            .and_then(|cs| cs.text(0))
            .unwrap_or("ellipsoidal");
        ensure!(
            kind.eq_ignore_ascii_case("ellipsoidal"),
            "its coordinates are {kind}"
        );
        let (name, number) = (self.name(), self.id());
        let mut base = match self.find(&["BASEGEODCRS", "BASEGEOGCRS"]) {
            Some(base) => {
                let conversion = self.find(&["DERIVINGCONVERSION"]);
                let conversion = conversion.context("how it was derived is missing")?;
                let unit = self.unit()?.map_or(1., angle).to_radians();
                return Ok(Definition {
                    name,
                    number,
                    base: base.base()?,
                    conversion: Some(conversion.conversion(unit, None)?),
                });
            }
            None => self.base()?,
        };
        base.number = number;
        Ok(Definition {
            name,
            number,
            base,
            conversion: None,
        })
    }

    /// Longitudes and latitudes, with what they are based on.
    fn base(&self) -> Result<Base> {
        let datum = self.find(&["DATUM", "ENSEMBLE", "GEODETICDATUM", "TRF"]);
        let datum = datum.context("its datum is missing")?;
        let ellipsoid = datum.find(&["SPHEROID", "ELLIPSOID"]);
        let ellipsoid = ellipsoid.context("its ellipsoid is missing")?;
        let a = ellipsoid.number(1)? * ellipsoid.unit()?.unwrap_or(1.);
        let flattening = ellipsoid.number(2)?;
        let b = if flattening == 0. {
            a
        } else {
            a - a / flattening
        };
        let shift = datum.find(&["TOWGS84"]).map(|shift| {
            let all = (0..shift.parts.len()).map(|at| shift.number(at));
            numbers(&all.collect::<Result<Vec<_>>>()?).context("TOWGS84 has other numbers")
        });
        let meridian = match self.find(&["PRIMEM", "PRIMEMERIDIAN"]) {
            Some(meridian) => meridian.meridian()?,
            None => 0.,
        };
        Ok(Base {
            name: self.name(),
            number: self.id(),
            datum: datum.name(),
            datum_number: datum.id(),
            axes: (a, b),
            meridian,
            unit: self.unit()?.map_or(1., angle),
            shift: shift.transpose()?,
        })
    }

    /// A prime meridian in degrees.
    fn meridian(&self) -> Result<f64> {
        let value = self.number(1)?;
        let is_paris = (value - 2.5969213).abs() < 1e-7;
        // Some programs write that of Paris in grads without saying so.
        let usual = if is_paris { 0.9 } else { 1. };
        Ok(value * self.unit()?.map_or(usual, angle))
    }

    fn projected(&self) -> Result<Definition> {
        let base = self.find(&["GEOGCS", "BASEGEOGCRS", "BASEGEODCRS"]);
        let base = base
            .context("the CRS in degrees that it is based on is missing")?
            .base()?;
        let unit = length(self.unit()?.unwrap_or(1.));
        let axes: Vec<_> = self
            .all(&["AXIS"])
            .filter_map(|axis| axis.text(1))
            .collect();
        let axes = points(&axes);
        let mut definition = Definition {
            name: self.name(),
            number: self.id(),
            base,
            conversion: None,
        };
        if let Some(noted) = self.noted() {
            if noted.is_web_mercator() {
                definition.base = noted.base;
            }
            definition.conversion = noted.conversion;
            return Ok(definition);
        }
        definition.conversion = Some(Conversion {
            angle: definition.base.unit,
            length: unit,
            ..self
                .find(&["CONVERSION"])
                .unwrap_or(self)
                .conversion(unit, axes)?
        });
        Ok(definition)
    }

    /// GDAL notes a PROJ string for what this notation has no words for.
    fn noted(&self) -> Option<Definition> {
        let is_noted = |node: &&Node| node.text(0).is_some_and(|text| text == "PROJ4");
        let noted = self.all(&["EXTENSION"]).find(is_noted)?;
        let method = self
            .find(&["PROJECTION"])
            .map(Node::name)
            .unwrap_or_default();
        let noted = strings::read(noted.text(1)?).ok()?;
        // These two are clear without the note, but for the maps of the web.
        let is_clear = ["Polar_Stereographic", "Mercator_1SP"].contains(&method.as_str());
        (!is_clear || noted.is_web_mercator()).then_some(noted)
    }

    /// A projection with its parameters.
    fn conversion(&self, unit: f64, axes: Option<[u8; 2]>) -> Result<Conversion> {
        let method = self.find(&["METHOD", "PROJECTION"]);
        let parameters = self.all(&["PARAMETER"]).map(Node::parameter);
        Ok(Conversion {
            method: method.context("its projection is missing")?.name(),
            parameters: parameters.collect::<Result<_>>()?,
            angle: 1.,
            length: 1.,
            unit,
            axes,
        })
    }

    fn parameter(&self) -> Result<Parameter> {
        Ok(Parameter {
            name: self.name(),
            value: self.number(1)?,
            unit: self.unit()?,
        })
    }

    /// A CRS with the way to another one.
    fn bound(&self) -> Result<Definition> {
        let part = |word| {
            self.find(&[word])
                .with_context(|| format!("its {word} is missing"))
        };
        let crs = |word| {
            part(word)?
                .nodes()
                .next()
                .context("a CRS is missing")?
                .crs()
        };
        let mut source = crs("SOURCECRS")?;
        let way = part("ABRIDGEDTRANSFORMATION")?;
        if way
            .all(&["PARAMETERFILE"])
            .any(|file| file.text(1) == Some("@null"))
        {
            // This says that there is no difference.
            return Ok(source);
        }
        let method = way.find(&["METHOD"]).map(Node::name).unwrap_or_default();
        let mut parameters = way
            .all(&["PARAMETER"])
            .map(Node::parameter)
            .collect::<Result<Vec<_>>>()?;
        for parameter in &mut parameters {
            // In an ISO 19162 ABRIDGEDTRANSFORMATION the unitless scale is a factor.
            // A SCALEUNIT, if present, says how to interpret the number instead.
            if parameter.unit.is_none() && plain(&parameter.name) == "scaledifference" {
                ensure!(
                    parameter.value > 0.,
                    "the scale of the transformation is impossible"
                );
                parameter.value = (parameter.value - 1.) * 1e6;
            }
        }
        let known = shift(&method, &parameters);
        source.bind(crs("TARGETCRS")?, known)?;
        Ok(source)
    }
}
