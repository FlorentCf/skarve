//! Zones in GeoJSON: a collection, a list, a single one, or one in each line.
use super::{
    Features, LONGITUDE_LATITUDE, PIECE, Part, Unsupported, Wanted, check_columns, unless_null,
    unsupported,
};
use crate::{parallel, shape::Shape};
use anyhow::{Context, Result, bail, ensure};
use serde::{
    Deserialize, Deserializer,
    de::{IgnoredAny, MapAccess, Visitor},
};
use serde_json::{Value, value::RawValue};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    fmt,
    sync::atomic::AtomicBool,
};

/// Any GeoJSON object.
#[derive(Deserialize)]
struct Object<'a> {
    #[serde(borrow, default, rename = "type")]
    kind: Cow<'a, str>,
    #[serde(borrow, default)]
    crs: Option<&'a RawValue>,
    #[serde(borrow, default)]
    features: Option<Vec<&'a RawValue>>,
    #[serde(borrow, default)]
    geometry: Option<&'a RawValue>,
    #[serde(borrow, default)]
    properties: Option<&'a RawValue>,
}

/// A zone that was not parsed yet.
#[derive(Clone, Copy, Default)]
struct Feature<'a> {
    geometry: Option<&'a RawValue>,
    properties: Option<&'a RawValue>,
}

/// Go to the next object. In GeoJSON text sequences, a control character is between them.
fn next_object(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '\u{1e}' | '\u{feff}'))
}

/// The text with `null` for NaN and infinity, if it has them outside of names and texts. JSON does
/// not know them, but for example Python writes them.
fn without_nan(text: &str) -> Option<String> {
    let mut found = String::new();
    // How much of the text is in `found`.
    let mut done = 0;
    let mut at = 0;
    let mut is_in_text = false;
    while let Some(byte) = text.as_bytes().get(at) {
        let word = match byte {
            b'"' => {
                is_in_text = !is_in_text;
                None
            }
            b'\\' => {
                // What follows cannot end the text.
                at += 1;
                None
            }
            b'N' | b'I' | b'-' if !is_in_text => {
                let words = ["NaN", "Infinity", "-Infinity"];
                let is_here = |word: &&str| text.as_bytes()[at..].starts_with(word.as_bytes());
                words.into_iter().find(is_here)
            }
            _ => None,
        };
        if let Some(word) = word {
            found.push_str(&text[done..at]);
            found.push_str("null");
            done = at + word.len();
        }
        at += word.map_or(1, str::len);
    }
    (done > 0).then(|| found + &text[done..])
}

/// The features and geometries in a text, and the CRS that it names.
fn split(text: &str) -> Result<(Vec<&RawValue>, Option<String>)> {
    let mut found = Vec::new();
    let mut crs = None;
    let mut rest = next_object(text);
    ensure!(!rest.is_empty(), "there is nothing in it");
    while !rest.is_empty() {
        let mut values = serde_json::Deserializer::from_str(rest).into_iter::<&RawValue>();
        let value = values.next().context("there is no GeoJSON")??;
        rest = next_object(&rest[values.byte_offset()..]);
        if value.get().starts_with('[') {
            found.extend(serde_json::from_str::<Vec<&RawValue>>(value.get())?);
            continue;
        }
        if !value.get().starts_with('{') {
            found.push(value);
            continue;
        }
        let object: Object<'_> = serde_json::from_str(value.get())?;
        crs = crs.or(object.crs.and_then(name_of));
        match &*object.kind {
            "FeatureCollection" => {
                found.extend(object.features.context("the collection has no features")?);
            }
            "Topology" => bail!(unsupported("it is TopoJSON, and not GeoJSON")),
            "" if object.features.is_some() => {
                bail!(unsupported("it is the JSON of ArcGIS, and not GeoJSON"));
            }
            _ => found.push(value),
        }
    }
    Ok((found, crs))
}

/// The CRS in the member that GeoJSON had for it until 2016, and that programs still use.
fn name_of(crs: &RawValue) -> Option<String> {
    let crs: Value = serde_json::from_str(crs.get()).ok()?;
    let properties = &crs["properties"];
    match &properties["code"] {
        Value::Number(code) => Some(format!("EPSG:{code}")),
        _ => properties["name"].as_str().map(str::to_owned),
    }
}

/// Calls a function with each property of a zone.
struct Properties<F>(F);

impl<'de, F: FnMut(Cow<'de, str>) -> Option<usize>> Properties<F> {
    /// Put values into `row`, at the places that the function gives for their names.
    fn read(self, properties: &'de RawValue, row: &mut [Option<&'de RawValue>]) -> Result<()> {
        struct Row<'a, 'de, F>(F, &'a mut [Option<&'de RawValue>]);
        impl<'de, F: FnMut(Cow<'de, str>) -> Option<usize>> Visitor<'de> for Row<'_, 'de, F> {
            type Value = ();

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("the properties of a zone")
            }

            fn visit_unit<E>(self) -> Result<(), E> {
                Ok(())
            }

            fn visit_map<A: MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
                while let Some(Name(name)) = map.next_key()? {
                    match (self.0)(name) {
                        Some(at) => self.1[at] = unless_null(map.next_value()?),
                        None => {
                            map.next_value::<IgnoredAny>()?;
                        }
                    }
                }
                Ok(())
            }
        }
        let mut properties = serde_json::Deserializer::from_str(properties.get());
        Ok(properties.deserialize_any(Row(self.0, row))?)
    }
}

#[derive(Deserialize)]
struct Name<'a>(#[serde(borrow)] Cow<'a, str>);

/// The names of all properties, in the order in which they appear.
fn all_names(features: &[Feature<'_>], threads: usize, cancel: &AtomicBool) -> Result<Vec<String>> {
    let names_of = |i: usize| {
        let mut known = HashSet::new();
        let mut names = Vec::new();
        for feature in features.iter().skip(i * PIECE).take(PIECE) {
            let mut keep = |name: Cow<'_, str>| {
                if !known.contains(&*name) {
                    known.insert(name.clone().into_owned());
                    names.push(name.into_owned());
                }
                None
            };
            if let Some(properties) = feature.properties {
                Properties(&mut keep).read(properties, &mut [])?;
            }
        }
        Ok(names)
    };
    let count = features.len().div_ceil(PIECE);
    let names = parallel::map_indexed(threads, count, cancel, names_of)?;
    let mut known = HashSet::new();
    let names = names.into_iter().flatten();
    Ok(names.filter(|name| known.insert(name.clone())).collect())
}

/// Read the zones in a text.
pub(super) fn read(
    text: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let changed;
    let (texts, crs) = match split(text) {
        Ok(found) => found,
        Err(error) if error.is::<Unsupported>() => return Err(error),
        Err(error) => {
            changed = without_nan(text);
            split(changed.as_deref().ok_or(error)?)?
        }
    };
    let parse = |i: usize| {
        let some = texts.iter().skip(i * PIECE).take(PIECE);
        let some = some.map(|text| {
            if !text.get().starts_with('{') {
                let geometry = unless_null(text);
                return Ok(Feature {
                    geometry,
                    properties: None,
                });
            }
            let object: Object<'_> = serde_json::from_str(text.get())?;
            let is_feature = object.kind == "Feature" || object.geometry.is_some();
            Ok(match is_feature {
                true => Feature {
                    geometry: object.geometry,
                    properties: object.properties,
                },
                false => Feature {
                    geometry: Some(text),
                    properties: None,
                },
            })
        });
        some.collect::<Result<Vec<_>>>()
    };
    let count = texts.len().div_ceil(PIECE);
    let features = parallel::map_indexed(threads, count, cancel, parse)?.concat();

    let names = (wanted.include).names(|| all_names(&features, threads, cancel))?;
    let places: HashMap<&str, usize> = names.iter().map(|name| &name[..]).zip(0..).collect();
    let read = |i: usize| {
        let some = &features[i * PIECE..features.len().min((i + 1) * PIECE)];
        let mut part = Part::new(names.len());
        let mut shape = Shape::default();
        let mut row = vec![None; names.len()];
        let mut was_found = vec![false; names.len()];
        for feature in some {
            row.fill(None);
            let mut find = |name: Cow<'_, str>| {
                let at = places.get(&*name).copied()?;
                was_found[at] = true;
                Some(at)
            };
            if let Some(properties) = feature.properties.filter(|_| !names.is_empty()) {
                Properties(&mut find).read(properties, &mut row)?;
            }
            for (column, value) in part.columns.iter_mut().zip(&row) {
                let value = value.map_or("", RawValue::get);
                column.push(|out| Ok(out.extend(value.as_bytes())))?;
            }
            part.outlines.push(|out| match feature.geometry {
                Some(text) => wanted.form.convert(text, &mut shape, out, cancel),
                None => Ok(()),
            })?;
        }
        Ok((part, was_found))
    };
    let parts = parallel::map_indexed(threads, count, cancel, read)?;
    let (parts, were_found): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
    if !features.is_empty() {
        let has = |name: &str| were_found.iter().any(|found| found[places[name]]);
        let known = || all_names(&features, threads, cancel).unwrap_or_default();
        check_columns(&names, has, known)?;
    }
    Ok(Features {
        crs,
        implied_crs: Some(LONGITUDE_LATITUDE),
        ..Features::from_parts(names, parts)
    })
}
