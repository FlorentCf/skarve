//! Zones in GeoPackages, which are SQLite files. See <https://www.geopackage.org/spec/>.
use super::{
    Features, Form, Growth, Part, Time, Wanted, check_columns, check_layer, copy_json, find_layer,
    input::{Bytes, Place},
    other_layers, places_of,
    sqlite::{Column, Database, Table, Value},
    unsupported, write_hex, write_json,
};
use crate::{
    geotiff_crs::described_name,
    model::check_cancel,
    parallel,
    shape::{Shape, WkbReader},
};
use anyhow::{Context, Result, bail, ensure};
use std::{borrow::Cow, collections::HashSet, sync::atomic::AtomicBool};

/// Pages with rows that are read in one piece of work.
const PAGES: usize = 64;

/// A table with zones.
struct Layer {
    name: String,
    /// The column with the outlines, if it has one.
    outlines: Option<String>,
    crs: i64,
}

/// How the values of a column are written in JSON.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Boolean,
    /// Numbers of 32 bits, such as 0.1 and not 0.10000000149011612.
    Single,
    Double,
    Time,
    Json,
}

impl Kind {
    fn of(column: &Column, json: &HashSet<String>) -> Self {
        match &column.kind[..] {
            "BOOLEAN" => Self::Boolean,
            "FLOAT" => Self::Single,
            "DOUBLE" | "REAL" | "NUMERIC" => Self::Double,
            "DATETIME" => Self::Time,
            _ if json.contains(&column.name.to_ascii_lowercase()) => Self::Json,
            _ => Self::Plain,
        }
    }

    /// Write a value as JSON, or nothing if it is missing.
    fn write(self, value: &Value<'_>, out: &mut Vec<u8>) -> Result<()> {
        match value {
            Value::Null => Ok(()),
            Value::Integer(value) => match self {
                Self::Boolean => write_json(*value != 0, out),
                // SQLite stores them like this if they are whole.
                Self::Single | Self::Double => write_json(*value as f64, out),
                _ => write_json(value, out),
            },
            Value::Real(value) if !value.is_finite() => Ok(()),
            Value::Real(value) => match self {
                Self::Single if (*value as f32).is_finite() => write_json(*value as f32, out),
                _ => write_json(value, out),
            },
            Value::Text(text) => match self {
                Self::Time => write_json(plain_time(text), out),
                Self::Json => copy_json(text, out),
                _ => write_json(text, out),
            },
            Value::Blob(bytes) => write_hex(bytes, out),
        }
    }
}

/// A date and time without a fraction of a second that is zero.
fn plain_time(text: &str) -> Cow<'_, str> {
    match text.strip_suffix(".000Z") {
        Some(seconds) => format!("{seconds}Z").into(),
        None => text.into(),
    }
}

/// The outline in a value of a column with outlines, as WKB. `None` if it is missing.
fn outline<'a>(value: &Value<'a>, cancel: &AtomicBool) -> Result<Option<&'a [u8]>> {
    let blob = match value {
        Value::Null => return Ok(None),
        Value::Blob(blob) => *blob,
        _ => bail!("its outline is not in the format of GeoPackage"),
    };
    let header = Bytes(blob).part(0, 8)?;
    ensure!(
        header.starts_with(b"GP"),
        "its outline is not in the format of GeoPackage"
    );
    // After the header is a box around the outline, if there is one.
    let extent = match header[3] >> 1 & 7 {
        0 => 0,
        1 => 32,
        2 | 3 => 48,
        4 => 64,
        _ => bail!("its outline is not in the format of GeoPackage"),
    };
    let wkb = blob
        .get(8 + extent..)
        .context("its outline ends too early")?;
    let special = || unsupported("an outline has curves or another special form");
    // Then it is not in WKB.
    ensure!(header[3] & 0x20 == 0, special());
    let kind = WkbReader { bytes: wkb }.header()?.kind;
    ensure!(!(8..=17).contains(&kind), special());
    if kind == 7
        && let Err(error) = Shape::default().read_bytes(wkb, cancel)
    {
        check_cancel(cancel)?;
        // Such as a collection that has curves in it.
        bail!(unsupported(format!("{error:#}")));
    }
    Ok(Some(wkb))
}

/// The layers of a file.
fn layers(database: &Database, cancel: &AtomicBool) -> Result<Vec<Layer>> {
    let names = ["gpkg_contents", "gpkg_geometry_columns"];
    let mut tables = database.tables(&names, cancel)?.into_iter();
    let contents = tables.next().flatten();
    let contents = contents.ok_or_else(|| unsupported("it is not a GeoPackage"))?;
    let mut outlines = Vec::new();
    if let Some(table) = tables.next().flatten() {
        let columns = ["table_name", "column_name", "srs_id"];
        database.small(&table, &columns, cancel, |row| {
            if let [Value::Text(table), Value::Text(column), crs] = row {
                outlines.push((table.to_string(), column.to_string(), crs.integer()));
            }
            Ok(())
        })?;
    }
    let (mut layers, mut others) = (Vec::new(), Vec::new());
    database.small(&contents, &["table_name", "data_type"], cancel, |row| {
        let [Value::Text(name), Value::Text(kind)] = row else {
            return Ok(());
        };
        let is_it = |(table, _, _): &&(String, String, _)| table.eq_ignore_ascii_case(name);
        let of = outlines.iter().find(is_it);
        let layer = |of: Option<&(String, String, Option<i64>)>| Layer {
            name: name.to_string(),
            outlines: of.map(|(_, column, _)| column.clone()),
            crs: of.and_then(|(_, _, crs)| *crs).unwrap_or(-1),
        };
        match &**kind {
            "features" => layers.push(layer(of)),
            // Tables without outlines.
            "attributes" | "aspatial" => others.push(layer(None)),
            _ => {}
        }
        Ok(())
    })?;
    layers.append(&mut others);
    Ok(layers)
}

/// The CRS with a number in this file, as a code or a description.
fn find_crs(
    database: &Database,
    table: &Table,
    id: i64,
    cancel: &AtomicBool,
) -> Result<Option<String>> {
    let columns = [
        "srs_id",
        "srs_name",
        "organization",
        "organization_coordsys_id",
        "definition_12_063",
        "definition",
    ];
    let mut found = None;
    database.small(table, &columns, cancel, |row| {
        // Those with -1 and 0 say that nobody knows it, and GDAL has another one for that.
        let name = row[1].text().unwrap_or_default();
        if row[0].integer() != Some(id) || id <= 0 || name.eq_ignore_ascii_case("undefined srs") {
            return Ok(());
        }
        let authority = row[2].text().unwrap_or_default().to_ascii_uppercase();
        let mut definitions = row[4..].iter().filter_map(Value::text);
        found = match (&authority[..], row[3].integer()) {
            ("EPSG" | "ESRI", Some(code)) => Some(format!("{authority}:{code}")),
            _ => (definitions.find(|text| text.contains('[')))
                .and_then(|wkt| described_name(wkt, false)),
        };
        Ok(())
    })?;
    Ok(found)
}

/// The columns of a table that have JSON in them, in small letters.
fn json_columns(
    database: &Database,
    table: &Table,
    of: &str,
    cancel: &AtomicBool,
) -> Result<HashSet<String>> {
    let mut found = HashSet::new();
    let columns = ["table_name", "column_name", "mime_type"];
    database.small(table, &columns, cancel, |row| {
        if let [Value::Text(table), Value::Text(column), Value::Text(kind)] = row
            && table.eq_ignore_ascii_case(of)
            && kind == "application/json"
        {
            found.insert(column.to_ascii_lowercase());
        }
        Ok(())
    })?;
    Ok(found)
}

pub(super) fn read(
    place: &Place<'_>,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let input = place.open(cancel)?;
    let (mut log, mut journal) = (None, None);
    if let Place::Folder(_) = place {
        log = place.open_beside("-wal")?;
        journal = place.open_beside("-journal")?;
    }
    // With this file, SQLite undoes what a program has only half written.
    if let Some(journal) = journal.filter(|journal| journal.len() > 0) {
        let is_used = journal.read(0, 1)?[0] != 0;
        if is_used {
            bail!(unsupported(
                "another program is writing it, or has stopped before it was done with that"
            ));
        }
    }
    let database = Database::open(input, log, cancel)?;
    let layers = layers(&database, cancel)?;
    let names: Vec<String> = layers.iter().map(|layer| layer.name.clone()).collect();
    ensure!(!names.is_empty(), "it has no layers");
    // A file in a ZIP file is a layer of that, which stands for the first one in the file.
    let is_file = |name: &&str| {
        matches!(place, Place::Packed(..))
            && find_layer(name, &names).is_none()
            && place.stem().eq_ignore_ascii_case(name)
    };
    let wanted_layer = wanted.layer.filter(|name| !is_file(name));
    let layer = &layers[check_layer(wanted_layer, &names)?];

    let tables = [&layer.name, "gpkg_spatial_ref_sys", "gpkg_data_columns"];
    let mut tables = database.tables(&tables, cancel)?.into_iter();
    let mut next = || tables.next().flatten();
    let table = next().with_context(|| format!("there is no table {}", layer.name))?;
    let crs = next().filter(|_| layer.outlines.is_some());
    let crs = crs.map(|crs| find_crs(&database, &crs, layer.crs, cancel));
    let json = next().map(|json| json_columns(&database, &json, &layer.name, cancel));
    let json = json.transpose()?.unwrap_or_default();

    let is_named = |column: &Column, name: &str| column.name.eq_ignore_ascii_case(name);
    let outlines = layer.outlines.as_ref().map(|name| {
        let found = table
            .columns
            .iter()
            .position(|column| is_named(column, name));
        found.with_context(|| format!("the table {} has no column {name}", layer.name))
    });
    let outlines = outlines.transpose()?;
    let is_property = |at: usize| Some(at) != table.key && Some(at) != outlines;
    let all = table.columns.iter().enumerate();
    let all: Vec<_> = all.filter(|(at, _)| is_property(*at)).collect();
    let known = || {
        all.iter()
            .map(|(_, column)| column.name.clone())
            .collect::<Vec<_>>()
    };
    let names = wanted.include.names(|| Ok(known()))?;
    let known_places = places_of(all.iter().map(|(_, column)| &column.name[..]));
    check_columns(&names, |name| known_places.contains_key(name), known)?;
    let columns = names.iter().filter_map(|name| known_places.get(&name[..]));
    let columns: Vec<_> = columns.map(|at| &all[*at]).collect();
    let kinds: Vec<Kind> = columns
        .iter()
        .map(|(_, column)| Kind::of(column, &json))
        .collect();
    let places: Vec<usize> = columns.iter().map(|(at, _)| *at).chain(outlines).collect();

    let growth = Growth::of(database.bytes());
    let leaves = database.leaves(&table, cancel)?;
    let count = leaves.numbers.len();
    let read = |i: usize| {
        let mut part = Part::new(kinds.len());
        let mut pages = database.pages();
        for leaf in i * PAGES..count.min((i + 1) * PAGES) {
            check_cancel(cancel)?;
            database.read_rows(&mut pages, &leaves, leaf, cancel, |row, content| {
                let values = database.values(&table, &places, row, content)?;
                add(&mut part, &kinds, &values, wanted.form, cancel)
                    .with_context(|| format!("the zone with the number {row}"))?;
                part.count(&growth)
            })?;
        }
        Ok(part)
    };
    let parts = parallel::map_indexed(threads, count.div_ceil(PAGES), cancel, read)?;
    database.check_unchanged()?;
    let time = |(_, column): &&(usize, &Column)| {
        let kind = match &column.kind[..] {
            "DATE" => Time::Date,
            "DATETIME" => Time::DateTime,
            _ => return None,
        };
        Some((column.name.clone(), kind))
    };
    let mut found = Features {
        crs: crs.transpose()?.flatten(),
        times: columns.iter().filter_map(time).collect(),
        ..Features::from_parts(names, parts)
    };
    let is_there = |layer: &&Layer| layer.outlines.is_some();
    if wanted_layer.is_none() && layers.iter().filter(is_there).count() > 1 {
        let names = layers
            .iter()
            .filter(is_there)
            .map(|layer| layer.name.clone());
        found
            .warnings
            .push(other_layers(&names.collect::<Vec<_>>()));
    }
    Ok(found)
}

/// Add a zone, given the values of its properties, and then its outline if the layer has them.
fn add(
    part: &mut Part,
    kinds: &[Kind],
    values: &[Value<'_>],
    form: Form,
    cancel: &AtomicBool,
) -> Result<()> {
    let (properties, rest) = values.split_at(kinds.len());
    for ((column, kind), value) in part.columns.iter_mut().zip(kinds).zip(properties) {
        column.push(|out| kind.write(value, out))?;
    }
    let outline = rest.first().map(|value| outline(value, cancel));
    let outline = outline.transpose()?.flatten();
    part.outlines.push(|out| match outline {
        Some(wkb) => form.write(out, |_, out| Ok(out.extend(wkb))),
        None => Ok(()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::Unsupported;

    #[test]
    fn outlines_of_a_special_form_are_for_other_programs() {
        let wkb = [
            1_u8, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        let read = |flags: u8, content: &[u8]| {
            let blob = [b"GP", &[0, flags][..], &[0; 4], content].concat();
            let found = outline(&Value::Blob(&blob), &AtomicBool::new(false));
            found.map(|wkb| wkb.map(<[u8]>::to_vec))
        };
        assert_eq!(read(1, &wkb).unwrap().unwrap(), wkb);
        // What follows has a format of its own.
        assert!(read(0x21, b"abcdef").unwrap_err().is::<Unsupported>());
        let curve = [1, 8, 0, 0, 0, 0, 0, 0, 0];
        assert!(read(1, &curve).unwrap_err().is::<Unsupported>());
        assert!(!read(1, b"abcdef").unwrap_err().is::<Unsupported>());
    }

    #[test]
    fn numbers_that_do_not_fit_into_their_column_stay_as_they_are() {
        let write = |value| {
            let mut out = Vec::new();
            Kind::Single.write(&Value::Real(value), &mut out).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert_eq!(write(0.1), "0.1");
        assert_eq!(write(1e300), "1e+300");
        assert_eq!(write(f64::INFINITY), "");
    }
}
