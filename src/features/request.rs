//! Zones of a file for the bindings, which ask for them in JSON.
use super::{Features, Form, Include, Outlines, Wanted, read, write_json};
use crate::{parallel, zonal::Zones};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{io::Write, sync::atomic::AtomicBool};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    path: String,
    #[serde(default)]
    layer: Option<String>,
    #[serde(default)]
    include: Option<Requested>,
    /// Whether to answer with the values of these properties, or only with their names.
    #[serde(default = "yes")]
    values: bool,
    #[serde(default)]
    geometries: Form,
    #[serde(default)]
    threads: Option<usize>,
    #[serde(default)]
    exact_integers: bool,
}

fn yes() -> bool {
    true
}

/// Which properties to read.
#[derive(Deserialize)]
#[serde(untagged, expecting = "`include` is true, false, or a list of names")]
enum Requested {
    All(bool),
    Some(Vec<String>),
}

impl From<Option<Requested>> for Include {
    fn from(requested: Option<Requested>) -> Self {
        match requested {
            None | Some(Requested::All(false)) => Self::Nothing,
            Some(Requested::All(true)) => Self::Everything,
            Some(Requested::Some(names)) => Self::These(names),
        }
    }
}

/// What is known about the zones besides their outlines, as JSON.
fn describe(zones: &Features, have_values: bool, exact_integers: bool) -> Result<String> {
    let capacity: usize = 128
        + zones
            .columns
            .iter()
            .map(|(name, values)| {
                name.len() + 32 + if have_values { values.byte_hint() } else { 0 }
            })
            .sum::<usize>();
    let mut out = Vec::with_capacity(capacity);
    write!(out, "{{\"rows\":{},\"crs\":", zones.outlines.len())?;
    write_json(&zones.crs, &mut out)?;
    out.extend(b",\"implied_crs\":");
    write_json(zones.implied_crs, &mut out)?;
    out.extend(b",\"warnings\":");
    write_json(&zones.warnings, &mut out)?;
    out.extend(b",\"columns\":[");
    for (i, (name, values)) in zones.columns.iter().enumerate() {
        out.extend(if i > 0 {
            &b",{\"name\":"[..]
        } else {
            b"{\"name\":"
        });
        write_json(name, &mut out)?;
        if let Some((_, kind)) = zones.times.iter().find(|(other, _)| other == name) {
            out.extend(b",\"kind\":");
            write_json(kind, &mut out)?;
        }
        out.extend(b",\"values\":[");
        if have_values && exact_integers {
            let (wide_integers, wide_nested) = values.write_json_array_exact(&mut out)?;
            out.push(b']');
            if !wide_integers.is_empty() {
                out.extend(b",\"wide_integers\":");
                write_json(&wide_integers, &mut out)?;
            }
            if !wide_nested.is_empty() {
                out.extend(b",\"wide_nested\":");
                write_json(&wide_nested, &mut out)?;
            }
            out.push(b'}');
        } else {
            if have_values {
                values.write_json_array(&mut out);
            }
            out.extend(b"]}");
        }
    }
    out.extend(b"]}");
    Ok(String::from_utf8(out)?)
}

/// Read the zones of a file. Returns the answer as JSON, and the outlines.
pub(crate) fn run(request: &str, cancel: &AtomicBool) -> Result<(String, Outlines)> {
    let request: Request = serde_json::from_str(request).context("invalid request")?;
    ensure!(
        request.path != "-",
        "zones from the standard input are only for the command line"
    );
    let wanted = Wanted {
        path: &request.path,
        layer: request.layer.as_deref(),
        include: &request.include.into(),
        values: request.values,
        form: request.geometries,
    };
    let threads = parallel::effective_threads(request.threads);
    let found = read(&wanted, threads, cancel)?;
    Ok((
        describe(&found, request.values, request.exact_integers)?,
        found.outlines,
    ))
}
