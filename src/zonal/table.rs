//! The result of a call on files, and how it is written.
use crate::{
    features::{JsonColumn, Outlines},
    projection::is_same,
};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    borrow::Cow,
    io::{BufWriter, Write},
};

/// How a table is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableFormat {
    /// Comma-separated values. Missing ones are empty.
    Csv,
    /// A list with an object for each zone.
    Json,
    /// An object in each line.
    JsonLines,
    /// A `FeatureCollection` with the outlines of the zones.
    GeoJson,
}

/// Statistics of all zones, in the order of the zones.
#[derive(Debug)]
pub struct ZonalTable {
    /// Number of zones.
    pub rows: usize,
    /// Properties of the zones.
    pub properties: Vec<(String, JsonColumn)>,
    /// The statistics. NaN marks a missing value.
    pub columns: Vec<(String, Vec<f64>)>,
    /// The outlines of the zones as GeoJSON, if they were asked for.
    pub(crate) outlines: Option<Outlines>,
    /// CRS of the zones, if it is known.
    pub crs: Option<String>,
    /// What the caller should know about the result.
    pub warnings: Vec<String>,
}

/// The shortest text that means exactly this number, without a decimal point if it is whole.
pub(crate) fn number(value: f64) -> String {
    match value.abs() {
        // -0 is written like 0.
        0. => "0".into(),
        1e-5..1e16 => value.to_string(),
        _ => format!("{value:e}"),
    }
}

/// The text of a value in a CSV file.
fn plain(value: &str) -> Cow<'_, str> {
    match value.starts_with('"').then(|| serde_json::from_str(value)) {
        Some(Ok(text)) => Cow::Owned(text),
        // Everything but texts stays as it is.
        _ => Cow::Borrowed(value),
    }
}

fn write_csv_field(text: &str, out: &mut dyn Write) -> Result<()> {
    match text.contains([',', '"', '\n', '\r']) {
        true => write!(out, "\"{}\"", text.replace('"', "\"\""))?,
        false => out.write_all(text.as_bytes())?,
    }
    Ok(())
}

/// The CRS as a GeoJSON object says it. The standard knows only longitudes and latitudes, but
/// programs understand this.
fn member(crs: &str) -> Option<Value> {
    if is_same(crs, "EPSG:4326").unwrap_or(false) {
        return None;
    }
    let code = crate::crs::code(crs);
    let crs = code.as_deref().unwrap_or(crs);
    let is_word = |text: &str| !text.is_empty() && text.chars().all(char::is_alphanumeric);
    let code = crs.split_once(':');
    let code = code.filter(|(authority, code)| is_word(authority) && is_word(code));
    let name = match code {
        Some((authority, code)) => format!("urn:ogc:def:crs:{authority}::{code}"),
        None => crs.to_owned(),
    };
    Some(json!({"type": "name", "properties": {"name": name}}))
}

impl ZonalTable {
    /// The outline of a zone as GeoJSON, if the outlines were asked for and it has one.
    pub fn geometry(&self, row: usize) -> Option<&str> {
        self.outlines.as_ref()?.text(row)
    }

    /// Write everything to `out`.
    pub fn write(&self, format: TableFormat, out: &mut dyn Write) -> Result<()> {
        let mut out = BufWriter::with_capacity(1 << 16, out);
        match format {
            TableFormat::Csv => self.write_csv(&mut out)?,
            TableFormat::JsonLines => {
                for row in 0..self.rows {
                    self.write_object(row, &mut out)?;
                    out.write_all(b"\n")?;
                }
            }
            TableFormat::Json => {
                let write = |row: usize, out: &mut dyn Write| self.write_object(row, out);
                out.write_all(b"[")?;
                self.write_list(write, &mut out)?;
                out.write_all(b"]\n")?;
            }
            TableFormat::GeoJson => {
                ensure!(self.outlines.is_some(), "the table has no outlines");
                out.write_all(b"{\"type\":\"FeatureCollection\",")?;
                if let Some(crs) = self.crs.as_deref().and_then(member) {
                    write!(out, "\"crs\":{crs},")?;
                }
                out.write_all(b"\"features\":[")?;
                let write = |row: usize, out: &mut dyn Write| {
                    let outline = self.geometry(row).unwrap_or("null");
                    write!(out, "{{\"type\":\"Feature\",\"geometry\":{outline},")?;
                    out.write_all(b"\"properties\":")?;
                    self.write_object(row, out)?;
                    Ok(out.write_all(b"}")?)
                };
                self.write_list(write, &mut out)?;
                out.write_all(b"]}\n")?;
            }
        }
        Ok(out.flush()?)
    }

    /// Write one item for each row, with commas between them.
    fn write_list(
        &self,
        write: impl Fn(usize, &mut dyn Write) -> Result<()>,
        out: &mut dyn Write,
    ) -> Result<()> {
        for row in 0..self.rows {
            out.write_all(if row > 0 { b",\n" } else { b"\n" })?;
            write(row, out)?;
        }
        Ok(out.write_all(b"\n")?)
    }

    fn write_csv(&self, out: &mut dyn Write) -> Result<()> {
        let names = self.properties.iter().map(|(name, _)| name);
        let names = names.chain(self.columns.iter().map(|(name, _)| name));
        for (i, name) in names.enumerate() {
            out.write_all(if i > 0 { b"," } else { b"" })?;
            write_csv_field(name, out)?;
        }
        out.write_all(b"\n")?;
        let is_alone = self.properties.len() + self.columns.len() == 1;
        let write = |i: usize, text: &str, out: &mut dyn Write| -> Result<()> {
            out.write_all(if i > 0 { b"," } else { b"" })?;
            match text {
                // Many programs leave out empty lines.
                "" if is_alone => Ok(out.write_all(b"\"\"")?),
                _ => write_csv_field(text, out),
            }
        };
        for row in 0..self.rows {
            for (i, (_, values)) in self.properties.iter().enumerate() {
                write(i, &values.get(row).map(plain).unwrap_or_default(), out)?;
            }
            for (i, (_, values)) in (self.properties.len()..).zip(&self.columns) {
                let value = Some(values[row]).filter(|value| value.is_finite());
                write(i, &value.map(number).unwrap_or_default(), out)?;
            }
            out.write_all(b"\n")?;
        }
        Ok(())
    }

    /// Write a row as an object.
    fn write_object(&self, row: usize, out: &mut dyn Write) -> Result<()> {
        let mut comma: &[u8] = b"{";
        let mut write = |name: &str, value: &str| -> Result<()> {
            out.write_all(comma)?;
            serde_json::to_writer(&mut *out, name)?;
            comma = b",";
            Ok(write!(out, ":{value}")?)
        };
        for (name, values) in &self.properties {
            write(name, values.get(row).unwrap_or("null"))?;
        }
        for (name, values) in &self.columns {
            let value = values[row];
            let value = if value.is_finite() {
                number(value)
            } else {
                "null".into()
            };
            write(name, &value)?;
        }
        Ok(out.write_all(if comma == b"{" { b"{}" } else { b"}" })?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{Form, Include, tests::read_geojson};

    fn table() -> ZonalTable {
        let zones = r#"[
            {"type": "Feature", "geometry": {"type":"Point","coordinates":[1,2]},
             "properties": {"na,me": "a, \"b\""}},
            {"type": "Feature", "geometry": null, "properties": null},
            {"type": "Feature", "geometry": null, "properties": {"na,me": 1.50}}
        ]"#;
        let zones = read_geojson(zones, &Include::Everything, Form::GeoJson).unwrap();
        ZonalTable {
            rows: 3,
            properties: zones.columns,
            columns: vec![("mean".into(), vec![1.5, f64::NAN, -0.])],
            outlines: Some(zones.outlines),
            crs: Some("EPSG:32631".into()),
            warnings: Vec::new(),
        }
    }

    fn write(table: &ZonalTable, format: TableFormat) -> String {
        let mut out = Vec::new();
        table.write(format, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn numbers_are_short_and_exact() {
        for (value, text) in [
            (0., "0"),
            (-0., "0"),
            (5., "5"),
            (-2.5, "-2.5"),
            (0.1, "0.1"),
            (1e-5, "0.00001"),
            (1.5e-7, "1.5e-7"),
            (123456789012345., "123456789012345"),
            (1e16, "1e16"),
            (f64::MAX, "1.7976931348623157e308"),
            (f64::from_bits(1), "5e-324"),
        ] {
            assert_eq!(number(value), text);
            assert_eq!(serde_json::from_str::<f64>(text).unwrap(), value);
        }
    }

    #[test]
    fn all_formats_have_the_same_values() {
        let mut table = table();
        let csv = "\"na,me\",mean\n\"a, \"\"b\"\"\",1.5\n,\n1.50,0\n";
        assert_eq!(write(&table, TableFormat::Csv), csv);
        let rows = [
            r#"{"na,me":"a, \"b\"","mean":1.5}"#,
            r#"{"na,me":null,"mean":null}"#,
            r#"{"na,me":1.50,"mean":0}"#,
        ];
        let lines = rows.map(|row| format!("{row}\n")).concat();
        assert_eq!(write(&table, TableFormat::JsonLines), lines);
        let list = format!("[\n{}\n]\n", rows.join(",\n"));
        assert_eq!(write(&table, TableFormat::Json), list);

        let expected = |crs: Option<&str>| {
            let mut collection = json!({"type": "FeatureCollection", "features": [
                {"type": "Feature", "geometry": {"type": "Point", "coordinates": [1, 2]},
                 "properties": {"na,me": "a, \"b\"", "mean": 1.5}},
                {"type": "Feature", "geometry": null, "properties": {"na,me": null, "mean": null}},
                {"type": "Feature", "geometry": null, "properties": {"na,me": 1.5, "mean": 0}},
            ]});
            if let Some(name) = crs {
                collection["crs"] = json!({"type": "name", "properties": {"name": name}});
            }
            collection
        };
        for (crs, name) in [
            (Some("EPSG:32631"), Some("urn:ogc:def:crs:EPSG::32631")),
            (Some("EPSG:4326"), None),
            (None, None),
        ] {
            table.crs = crs.map(str::to_owned);
            let written = write(&table, TableFormat::GeoJson);
            assert_eq!(
                serde_json::from_str::<Value>(&written).unwrap(),
                expected(name)
            );
        }
        table.outlines = None;
        assert!(table.write(TableFormat::GeoJson, &mut Vec::new()).is_err());
    }

    #[test]
    fn a_lonely_missing_value_is_no_empty_line() {
        let mut table = table();
        table.properties.clear();
        assert_eq!(write(&table, TableFormat::Csv), "mean\n1.5\n\"\"\n0\n");
        table.columns.clear();
        assert_eq!(write(&table, TableFormat::JsonLines), "{}\n{}\n{}\n");
        table.rows = 0;
        assert_eq!(write(&table, TableFormat::Json), "[\n]\n");
    }
}
