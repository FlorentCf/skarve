//! Zones in GeoJSON: a collection, a list, a single one, or one in each line.
use super::{
    Features, Growth, Include, LONGITUDE_LATITUDE, PIECE, Part, Piece, Unsupported, Wanted,
    check_columns, refusal, unless_null, unsupported,
};
use crate::{
    model::check_cancel,
    parallel,
    projection::{is_same, title},
    shape::Shape,
};
use anyhow::{Context, Result, bail, ensure};
use serde::{
    Deserialize, Deserializer,
    de::{IgnoredAny, MapAccess, Visitor},
};
use serde_json::{Value, value::RawValue};
use std::{borrow::Cow, collections::HashMap, fmt, sync::atomic::AtomicBool};

/// Any GeoJSON object.
#[derive(Default, Deserialize)]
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

/// Go to the next object. In GeoJSON text sequences, a control character is between them.
fn next_object(text: &str) -> &str {
    text.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '\u{1e}' | '\u{feff}'))
}

/// The text with `null` for NaN and infinity, if it has them outside of names and texts. JSON does
/// not know them, but for example Python writes them.
fn without_nan(text: &str, cancel: &AtomicBool) -> Result<Option<String>> {
    let mut found = String::new();
    // How much of the text is in `found`.
    let mut done = 0;
    let mut at = 0;
    let mut is_in_text = false;
    let mut next_check = 0;
    while let Some(byte) = text.as_bytes().get(at) {
        if at >= next_check {
            check_cancel(cancel)?;
            next_check = at + (1 << 20);
        }
        let word = match byte {
            b'"' => {
                is_in_text = !is_in_text;
                None
            }
            b'\\' if is_in_text => {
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
    Ok((done > 0).then(|| found + &text[done..]))
}

/// The first value in a text, and what follows it.
fn first<'a, T: Deserialize<'a>>(text: &'a str) -> Result<(T, &'a str)> {
    let mut values = serde_json::Deserializer::from_str(text).into_iter();
    let value = values.next().context("there is no GeoJSON")??;
    Ok((value, &text[values.byte_offset()..]))
}

/// The features and geometries in a text.
struct Items<'a> {
    /// The text of each, and what its collection says about its CRS.
    all: Vec<(&'a str, Option<&'a RawValue>)>,
    /// What the first collection says about that, which can be empty.
    crs: Option<&'a RawValue>,
}

fn split<'a>(text: &'a str, cancel: &AtomicBool) -> Result<Items<'a>> {
    let (mut all, mut crs) = (Vec::new(), None);
    let mut rest = next_object(text);
    ensure!(!rest.is_empty(), "there is nothing in it");
    while !rest.is_empty() {
        check_cancel(cancel)?;
        let (features, named, others) = match rest.as_bytes()[0] {
            b'{' => {
                let (object, others) = first::<Object<'_>>(rest)?;
                let named = object.crs;
                (features_of(object)?, named, others)
            }
            b'[' => {
                let (items, others) = first(rest)?;
                (Some(items), None, others)
            }
            _ => (None, None, first::<IgnoredAny>(rest)?.1),
        };
        match features {
            Some(features) => {
                all.extend(features.into_iter().map(|feature| (feature.get(), named)));
                crs = crs.or(named);
            }
            None => all.push((&rest[..rest.len() - others.len()], None)),
        }
        rest = next_object(others);
    }
    Ok(Items { all, crs })
}

/// The features of a collection. `None` for another object, which is a zone itself.
fn features_of(object: Object<'_>) -> Result<Option<Vec<&RawValue>>> {
    match &*object.kind {
        "FeatureCollection" => {
            let features = object.features.context("the collection has no features")?;
            Ok(Some(features))
        }
        "Topology" => bail!(unsupported("it is TopoJSON, and not GeoJSON")),
        "" if object.features.is_some() => {
            bail!(unsupported("it is the JSON of ArcGIS, and not GeoJSON"));
        }
        _ => Ok(None),
    }
}

/// The CRS in the member that GeoJSON had for it until 2016, and that programs still write. If it is
/// not known, the error is what the member says.
fn name_of(crs: &RawValue) -> Result<String, String> {
    let read: Value = serde_json::from_str(crs.get()).unwrap_or_default();
    let about = &read["properties"];
    let name = [&read, &about["name"], &about["urn"]].map(Value::as_str);
    if let Some(name) = name.into_iter().flatten().find(|name| !name.is_empty()) {
        return Ok(name.to_owned());
    }
    let kind = read["type"].as_str().unwrap_or_default();
    match &about["code"] {
        Value::Number(code) if kind.eq_ignore_ascii_case("EPSG") => Ok(format!("EPSG:{code}")),
        Value::String(code) if kind.eq_ignore_ascii_case("EPSG") => Ok(format!("EPSG:{code}")),
        _ => Err(crs.get().chars().take(100).collect()),
    }
}

/// What a geometry says about its CRS. PostGIS writes it there.
fn crs_of(geometry: &RawValue) -> Option<&RawValue> {
    // Most say nothing, and need not be parsed to know that.
    // A JSON key can also be spelled "c\u0072s".
    let says_it = geometry.get().contains("\"crs\"") || geometry.get().contains('\\');
    let read = || serde_json::from_str::<Object<'_>>(geometry.get()).ok()?.crs;
    says_it.then(read).flatten()
}

/// Zones, and what is said about their CRS. Of those that follow each other and say the same, only
/// the first.
#[derive(Default)]
struct NamedCrs<'a>(Vec<(usize, Option<&'a RawValue>)>);

impl<'a> NamedCrs<'a> {
    fn add(&mut self, zone: usize, crs: Option<&'a RawValue>) {
        let text = |crs: Option<&'a RawValue>| crs.map(RawValue::get);
        let is_known = self.0.last().is_some_and(|last| text(last.1) == text(crs));
        if !is_known {
            self.0.push((zone, crs));
        }
    }

    /// What is said about all zones, which others have looked at in parts. Fails if that is not the
    /// same CRS.
    fn common(parts: impl Iterator<Item = Self>) -> Result<Option<Option<&'a RawValue>>> {
        let mut all = Self::default();
        for (zone, crs) in parts.flat_map(|part| part.0) {
            all.add(zone, crs);
        }
        let name = |crs: Option<&RawValue>| match crs.map(name_of) {
            None => LONGITUDE_LATITUDE.to_owned(),
            Some(name) => name.unwrap_or_else(|text| text),
        };
        let mut all = all.0.into_iter();
        let Some((first, crs)) = all.next() else {
            return Ok(None);
        };
        for (zone, other) in all {
            let says = |crs: Option<&RawValue>| match crs {
                None => "names no CRS".to_owned(),
                Some(_) => format!("is in {}", title(&name(crs))),
            };
            ensure!(
                is_same(&name(crs), &name(other)).unwrap_or(false),
                refusal(format!(
                    "zone {first} {}, but zone {zone} {}",
                    says(crs),
                    says(other)
                ))
            );
        }
        Ok(Some(crs))
    }
}

/// Calls a function with each property of a zone.
struct Properties<F>(F);

impl<'de, F: FnMut(Cow<'de, str>) -> Option<usize>> Properties<F> {
    /// Put values into `row`, at the places that the function gives for their names.
    fn read(self, properties: &'de RawValue, row: &mut Vec<Option<&'de RawValue>>) -> Result<()> {
        struct Row<'a, 'de, F>(F, &'a mut Vec<Option<&'de RawValue>>);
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
                        Some(at) => {
                            if at == self.1.len() {
                                self.1.push(None);
                            }
                            self.1[at] = unless_null(map.next_value()?);
                        }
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

/// The keys in this piece, in file order. Each worker can discover new columns as it
/// reads the values, without a first pass over all the properties.
#[derive(Default)]
struct Keys<'a> {
    places: HashMap<Cow<'a, str>, usize>,
    names: Vec<Cow<'a, str>>,
}

impl<'a> Keys<'a> {
    fn index(&mut self, name: Cow<'a, str>) -> usize {
        if let Some(&i) = self.places.get(&name) {
            return i;
        }
        let i = self.names.len();
        self.places.insert(name.clone(), i);
        self.names.push(name);
        i
    }
}

/// Only on an error, list the alternatives to a missing column. A successful
/// selection need not remember the names of all the columns it skips.
fn alternatives(items: &Items<'_>, cancel: &AtomicBool) -> Result<Vec<String>> {
    let mut keys = Keys::default();
    for &(text, _) in &items.all {
        check_cancel(cancel)?;
        if text.starts_with('{') {
            let object: Object<'_> = serde_json::from_str(text)?;
            if (object.kind == "Feature" || object.geometry.is_some())
                && let Some(properties) = object.properties
            {
                Properties(|name| {
                    keys.index(name);
                    None
                })
                .read(properties, &mut Vec::new())?;
            }
        }
    }
    Ok(keys.names.into_iter().map(Cow::into_owned).collect())
}

/// Inside an array only these four characters can separate JSON tokens.
fn space(c: char) -> bool {
    matches!(c, ' ' | '\n' | '\r' | '\t')
}

/// Only a bare array or the common collection with no other members. In
/// particular, leave any collection with a CRS to the general reader.
fn simple_array(text: &str) -> Option<&str> {
    let mut rest = next_object(text).trim_end();
    if rest.starts_with('{') {
        rest = rest.strip_suffix('}')?.trim_end_matches(space);
        for token in [
            "{",
            r#""type""#,
            ":",
            r#""FeatureCollection""#,
            ",",
            r#""features""#,
            ":",
        ] {
            rest = rest.strip_prefix(token)?.trim_start_matches(space);
        }
    }
    Some(
        rest.strip_prefix('[')?
            .strip_suffix(']')?
            .trim_matches(space),
    )
}

/// Try to share even the first parse among workers. These are only *possible*
/// boundaries. Each slice must parse as one complete object, and the only bytes
/// we omit between objects of an array are whitespace and exactly one comma.
/// A boundary in a string or nested array leaves an incomplete object, so the
/// caller retries with the general reader.
fn simple_objects<'a>(text: &'a str, cancel: &AtomicBool) -> Result<Option<Items<'a>>> {
    let mut all = Vec::new();
    if let Some(array) = simple_array(text) {
        if !array.starts_with('{') || !array.ends_with('}') {
            return Ok(None);
        }
        let mut start = 0;
        for (i, (at, _)) in array.match_indices('}').enumerate() {
            if i % PIECE == 0 {
                check_cancel(cancel)?;
            }
            let rest = array[at + 1..].trim_start_matches(space);
            if let Some(next) = rest.strip_prefix(',') {
                let next = next.trim_start_matches(space);
                if next.starts_with('{') {
                    all.push((&array[start..=at], None));
                    start = array.len() - next.len();
                }
            }
        }
        all.push((&array[start..], None));
    } else {
        for line in text.lines() {
            if all.len() % PIECE == 0 {
                check_cancel(cancel)?;
            }
            let line = next_object(line).trim_end();
            if line.is_empty() {
                continue;
            }
            if !line.starts_with('{') || !line.ends_with('}') {
                return Ok(None);
            }
            all.push((line, None));
        }
    }
    Ok((all.len() >= PIECE).then_some(Items { all, crs: None }))
}

/// Read the zones in a text.
pub(super) fn read(
    text: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    if text.len() >= 1 << 16
        && let Some(items) = simple_objects(text, cancel)?
    {
        if let Ok(found) = read_items(items, text.len(), wanted, threads, cancel, true) {
            return Ok(found);
        }
        check_cancel(cancel)?;
    }
    let changed;
    let items = match split(text, cancel) {
        Ok(found) => found,
        Err(error) if error.is::<Unsupported>() => return Err(error),
        Err(error) => {
            check_cancel(cancel)?;
            changed = without_nan(text, cancel)?;
            split(changed.as_deref().ok_or(error)?, cancel)?
        }
    };
    read_items(items, text.len(), wanted, threads, cancel, false)
}

/// Space for columns missing from part or all of a piece.
fn padding(columns: usize, rows: usize) -> u64 {
    columns as u64 * (size_of::<Piece>() + rows * size_of::<usize>()) as u64
}

fn read_items(
    items: Items<'_>,
    bytes: usize,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
    single_objects: bool,
) -> Result<Features> {
    let all = matches!(wanted.include, Include::Everything);
    let mut names = wanted.include.names(|| Ok(Vec::new()))?;
    let places = super::places_of(names.iter().map(String::as_str));
    let growth = Growth::of(bytes as u64);
    let read = |i: usize| {
        let mut crs = NamedCrs::default();
        let mut part = Part::new(names.len());
        let mut shape = Shape::default();
        let mut row = vec![None; names.len()];
        let mut keys = Keys::default();
        let mut found = vec![false; names.len()];
        let some = items.all.iter().enumerate().skip(i * PIECE).take(PIECE);
        for (zone, &(text, of_collection)) in some {
            let object = match text.starts_with('{') {
                true => serde_json::from_str::<Object<'_>>(text)?,
                false => Object::default(),
            };
            if single_objects {
                ensure!(
                    object.features.is_none()
                        && !matches!(&*object.kind, "FeatureCollection" | "Topology"),
                    "not a single zone"
                );
            }
            let is_feature = object.kind == "Feature" || object.geometry.is_some();
            let geometry = match is_feature {
                true => object.geometry,
                false => unless_null(serde_json::from_str(text)?),
            };
            if let Some(geometry) = geometry {
                let own = crs_of(geometry).or(object.crs);
                crs.add(zone, own.or(of_collection));
            }
            if is_feature
                && (all || !names.is_empty())
                && let Some(properties) = object.properties
            {
                let find = |name| {
                    if all {
                        Some(keys.index(name))
                    } else {
                        let i = places.get(&*name).copied()?;
                        found[i] = true;
                        Some(i)
                    }
                };
                Properties(find).read(properties, &mut row)?;
            }
            // A new column has no values for the zones before this one.
            if row.len() > part.columns.len() {
                let previous = part.outlines.ends.len();
                let bytes = padding(row.len() - part.columns.len(), previous);
                growth.add(bytes)?;
                part.counted += bytes;
                part.columns.resize_with(row.len(), || Piece {
                    ends: vec![0; previous],
                    ..Piece::default()
                });
            }
            for (column, value) in part.columns.iter_mut().zip(&mut row) {
                let value = value.take().map_or("", RawValue::get);
                column.push(|out| Ok(out.extend_from_slice(value.as_bytes())))?;
            }
            part.outlines.push(|out| match geometry {
                Some(text) => wanted.form.convert(text, &mut shape, out, cancel),
                None => Ok(()),
            })?;
            part.count(&growth)?;
        }
        Ok((part, keys, crs, found))
    };
    let count = items.all.len().div_ceil(PIECE);
    let mut parts = parallel::map_indexed(threads, count, cancel, read)?;
    let crs = parts.iter_mut().map(|(_, _, crs, _)| std::mem::take(crs));
    let crs = NamedCrs::common(crs)?.unwrap_or(items.crs);
    let (crs, warning) = match crs.map(name_of).transpose() {
        Ok(crs) => (crs, None),
        Err(text) => {
            let warning = format!("the zones name a CRS that is not known: {text}");
            (None, Some(warning))
        }
    };

    if all {
        let mut known = Keys::default();
        for (_, keys, _, _) in &parts {
            check_cancel(cancel)?;
            for name in &keys.names {
                known.index(name.clone());
            }
        }
        names = known.names.into_iter().map(Cow::into_owned).collect();
    } else if count > 0 {
        let has = |name: &str| parts.iter().any(|(_, _, _, found)| found[places[name]]);
        check_columns(&names, has, || {
            alternatives(&items, cancel).unwrap_or_default()
        })?;
    }
    let mut ordered = Vec::with_capacity(count);
    for (mut part, keys, _, _) in parts {
        check_cancel(cancel)?;
        if all && keys.names != names {
            let rows = part.outlines.ends.len();
            let missing = names.len() - keys.names.len();
            growth.add(padding(missing, rows))?;
            part.columns = names
                .iter()
                .map(|name| match keys.places.get(&**name) {
                    Some(&i) => std::mem::take(&mut part.columns[i]),
                    None => Piece {
                        ends: vec![0; rows],
                        ..Piece::default()
                    },
                })
                .collect();
        }
        ordered.push(part);
    }
    Ok(Features {
        crs,
        implied_crs: warning.is_none().then_some(LONGITUDE_LATITUDE),
        warnings: warning.into_iter().collect(),
        ..Features::from_parts(names, ordered)
    })
}
