//! Zones of a file for the bindings, which ask for them in JSON.
use super::{Include, Outlines, Values, Wanted, read};
use crate::{parallel, zonal::Zones};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::atomic::AtomicBool;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    path: String,
    #[serde(default)]
    layer: Option<String>,
    #[serde(default)]
    include: Option<Requested>,
    #[serde(default)]
    geometries: bool,
    #[serde(default)]
    threads: Option<usize>,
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

/// What is known about the zones besides their outlines.
#[derive(Serialize)]
struct Answer<'a> {
    rows: usize,
    /// CRS that the file names.
    crs: Option<&'a str>,
    /// CRS that is meant if it names none.
    implied_crs: Option<&'a str>,
    columns: Vec<Column<'a>>,
}

#[derive(Serialize)]
struct Column<'a> {
    name: &'a str,
    values: &'a Values,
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
        geometries: request.geometries,
    };
    let threads = parallel::effective_threads(request.threads);
    let found = read(&wanted, threads, cancel)?;
    let columns = found.columns.iter();
    let answer = Answer {
        rows: found.outlines.len(),
        crs: found.crs.as_deref(),
        implied_crs: found.implied_crs,
        columns: columns
            .map(|(name, values)| Column { name, values })
            .collect(),
    };
    Ok((serde_json::to_string(&answer)?, found.outlines))
}
