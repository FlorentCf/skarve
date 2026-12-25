//! A query as the bindings send it: options in JSON, and zones in JSON or in an Arrow array.
use super::{Column, Invalid, Query, Statistic, Table, Weighting, WkbArray, Zones};
use crate::{session::Session, source::are_distinct};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;
use std::sync::atomic::AtomicBool;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    /// Id under which the raster was opened.
    source: String,
    /// CRS of the zones.
    crs: String,
    statistics: Vec<String>,
    /// Counted from 1. If there are none, all bands of the raster.
    #[serde(default)]
    bands: Vec<usize>,
    #[serde(default)]
    weights: Option<Weights>,
    /// Values that mark missing pixels, besides those that the raster itself names.
    #[serde(default)]
    nodata: Vec<f64>,
    #[serde(default)]
    reproject: bool,
    #[serde(default)]
    invalid: Invalid,
    #[serde(default)]
    threads: Option<usize>,
    /// GeoJSON geometries, unless the zones are passed as an Arrow array.
    #[serde(default)]
    zones: Option<Vec<Value>>,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "weights are the number of a band, or \"area\", or another raster"
)]
enum Weights {
    /// The band that holds them, counted from 1.
    Band(usize),
    OfPixels(WeightsOfPixels),
    /// A band from another registered raster.
    Raster {
        source: String,
        #[serde(default = "default_weight_band")]
        band: usize,
    },
}

fn default_weight_band() -> usize {
    1
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum WeightsOfPixels {
    /// Their area on the ground.
    Area,
}

/// Run a query. Returns the name of each column with the table.
pub(crate) fn run(
    session: &Session,
    request: Value,
    zones: Option<WkbArray<'_>>,
    cancel: &AtomicBool,
) -> Result<(Vec<String>, Table)> {
    let request: Request = serde_json::from_value(request).context("invalid request")?;
    let source = session.reader(&request.source)?;
    let count = source.metadata().bands.len();
    let from_one = |band: usize| {
        ensure!(
            (1..=count).contains(&band),
            "there is no band {band}; the raster has bands 1 to {count}"
        );
        Ok(band - 1)
    };
    let bands: Vec<usize> = if request.bands.is_empty() {
        (0..count).collect()
    } else {
        let bands = request.bands.iter().map(|&band| from_one(band));
        bands.collect::<Result<_>>()?
    };
    for (i, name) in request.statistics.iter().enumerate() {
        ensure!(
            !request.statistics[..i].contains(name),
            "{name} was asked for twice"
        );
    }
    ensure!(are_distinct(&bands), "a band was asked for twice");
    let zones: &dyn Zones = match (&zones, &request.zones) {
        (Some(zones), None) => zones,
        (None, Some(zones)) => zones,
        _ => anyhow::bail!("a query needs zones, either as an Arrow array or in the request"),
    };
    let weights = match request.weights {
        None => Weighting::None,
        Some(Weights::Band(band)) => Weighting::Band(from_one(band)?),
        Some(Weights::OfPixels(WeightsOfPixels::Area)) => Weighting::Area,
        Some(Weights::Raster {
            source: weights_id,
            band,
        }) => {
            let weights_source = session.reader(&weights_id)?;
            let w_count = weights_source.metadata().bands.len();
            ensure!(
                (1..=w_count).contains(&band),
                "there is no band {band}; the weights raster has bands 1 to {w_count}"
            );
            Weighting::Source {
                source: weights_source,
                band: band - 1,
            }
        }
    };
    let statistics = request.statistics.iter().map(|name| Statistic::parse(name));
    let table = super::run(&Query {
        source,
        zones,
        crs: &request.crs,
        reproject: request.reproject,
        bands: bands.clone(),
        weights,
        nodata: request.nodata,
        statistics: statistics.collect::<Result<_>>()?,
        invalid: request.invalid,
        threads: request.threads,
        cancel,
    })?;
    let name = |column: &Column| {
        let mut name = request.statistics[column.statistic].clone();
        if bands.len() > 1 {
            name = format!("band_{}_{name}", bands[column.band] + 1);
        }
        match column.class {
            Some(value) => format!("{name}_{value}"),
            None => name,
        }
    };
    Ok((table.columns.iter().map(name).collect(), table))
}
