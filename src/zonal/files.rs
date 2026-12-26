//! The whole way from files to statistics, for Rust and for the command line.
use super::{Zones, request, table::ZonalTable};
use crate::{
    features::{Form, Include, Wanted, read},
    parallel,
    projection::{is_same, title},
    session::Session,
    source::LOCAL_CRS,
};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::atomic::AtomicBool;

/// Where the weights of pixels come from.
#[derive(Clone, Debug)]
pub enum Weights {
    /// The band of each raster with this number, counted from 1.
    Band(usize),
    /// Their area on the ground.
    Area,
    /// Another raster, and the number of its band, which only a raster with one band can go without.
    Raster(Value, Option<usize>),
}

/// Statistics of the pixels in every zone of a file.
///
/// A pixel that lies partly in a zone counts with exactly the part that does.
///
/// ```no_run
/// use raster_engine::{Include, TableFormat, ZonalStats};
/// use std::{fs::File, sync::atomic::AtomicBool};
///
/// # fn main() -> anyhow::Result<()> {
/// let table = ZonalStats {
///     statistics: vec!["mean".into(), "p90".into()],
///     include: Include::These(vec!["name".into()]),
///     ..ZonalStats::new("counties.geojson", ["elevation.tif"])
/// }
/// .run(&AtomicBool::new(false))?;
/// table.write(TableFormat::Csv, &mut File::create("result.csv")?)?;
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct ZonalStats {
    /// Path or address of a file with the zones: GeoJSON, GeoPackage, shapefile, FlatGeobuf,
    /// GeoParquet or WKB, also in a ZIP file, or with GDAL another vector format.
    pub zones: String,
    /// Layer of this file. By default the first.
    pub layer: Option<String>,
    /// CRS of the zones, if the file does not say it itself.
    pub crs: Option<String>,
    /// Properties of the zones to put before the statistics.
    pub include: Include,
    /// Paths or addresses, or source specifications.
    pub rasters: Vec<Value>,
    /// What the names of the columns of each raster begin with. By default the names of the files.
    pub names: Vec<String>,
    /// CRS of the rasters, if they do not say it themselves.
    pub raster_crs: Option<String>,
    /// Bands of each raster, counted from 1. All if there are none here.
    pub bands: Vec<usize>,
    pub weights: Option<Weights>,
    /// Values that mark missing pixels, besides those that the rasters themselves name.
    pub nodata: Vec<f64>,
    /// Such as `mean` or `p90`.
    pub statistics: Vec<String>,
    /// Allow to move zones to the CRS of the rasters.
    pub reproject: bool,
    /// What to do about zones whose area is not clear: `error`, `null` or `repair`.
    pub invalid: String,
    /// Number of threads. All cores by default.
    pub threads: Option<usize>,
    /// Whether the result should have the outlines of the zones, which GeoJSON needs.
    pub geometries: bool,
}

impl ZonalStats {
    /// The number of pixels, their mean, and the smallest and largest value.
    pub fn new<R: Into<Value>>(
        zones: impl Into<String>,
        rasters: impl IntoIterator<Item = R>,
    ) -> Self {
        Self {
            zones: zones.into(),
            layer: None,
            crs: None,
            include: Include::Nothing,
            rasters: rasters.into_iter().map(Into::into).collect(),
            names: Vec::new(),
            raster_crs: None,
            bands: Vec::new(),
            weights: None,
            nodata: Vec::new(),
            statistics: ["count", "min", "max", "mean"].map(str::to_owned).to_vec(),
            reproject: false,
            invalid: "error".into(),
            threads: None,
            geometries: false,
        }
    }

    /// Read the zones, open the rasters, and measure. A thread that sets `cancel` stops this.
    pub fn run(&self, cancel: &AtomicBool) -> Result<ZonalTable> {
        ensure!(!self.rasters.is_empty(), "there are no rasters");
        ensure!(
            self.names.is_empty() || self.names.len() == self.rasters.len(),
            "there are {} names for {} rasters",
            self.names.len(),
            self.rasters.len()
        );
        let wanted = Wanted {
            path: &self.zones,
            layer: self.layer.as_deref(),
            include: &self.include,
            values: true,
            form: match self.geometries {
                true => Form::GeoJson,
                false => Form::Short,
            },
        };
        let zones = read(&wanted, parallel::effective_threads(self.threads), cancel)?;
        if let (Some(own), Some(named)) = (&self.crs, &zones.crs) {
            ensure!(
                is_same(named, own)?,
                "the zones are in {}, and not in {}",
                title(named),
                title(own)
            );
        }
        let implied = zones.implied_crs.map(str::to_owned);
        let crs = self.crs.clone().or(zones.crs).or(implied);

        let mut session = Session::default();
        let numbered = |(i, spec)| json!({"id": format!("raster_{i}"), "spec": spec});
        let rasters: Vec<Value> = self.rasters.iter().enumerate().map(numbered).collect();
        let weights = match &self.weights {
            Some(Weights::Raster(spec, _)) => json!({"id": "weights", "spec": spec}),
            _ => Value::Null,
        };
        let request = json!({
            "rasters": rasters, "weights": weights, "crs": crs, "raster_crs": self.raster_crs,
        });
        let opened = session.open_rasters(request, cancel)?;
        let have_names = self.rasters.len() > 1 || !self.names.is_empty();
        let mut rasters = Vec::new();
        for (i, raster) in opened["rasters"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let own = self.names.get(i).map(|name| json!(name));
            let name = own.unwrap_or_else(|| raster["name"].clone());
            if let Some(error) = raster["error"].as_str() {
                match name.as_str() {
                    Some(name) if have_names => bail!("raster {name}: {error}"),
                    _ if have_names => bail!("raster_{}: {error}", i + 1),
                    _ => bail!("{error}"),
                }
            }
            let name = if have_names { name } else { Value::Null };
            rasters.push(json!({"source": format!("raster_{i}"), "name": name}));
        }
        if let Some(error) = opened["weights"]["error"].as_str() {
            bail!("the weights raster: {error}");
        }

        let names: Vec<&String> = zones.columns.iter().map(|(name, _)| name).collect();
        let request = json!({
            "rasters": rasters,
            "bands": (!self.bands.is_empty()).then_some(&self.bands),
            "crs": crs,
            "raster_crs": self.raster_crs,
            "statistics": self.statistics,
            "weights": match &self.weights {
                None => Value::Null,
                Some(Weights::Band(band)) => json!(band),
                Some(Weights::Area) => json!("area"),
                Some(Weights::Raster(_, band)) => json!({"source": "weights", "band": band}),
            },
            // NaN and infinity cannot be written in JSON, and always count as missing.
            "nodata": self.nodata.iter().filter(|value| value.is_finite()).collect::<Vec<_>>(),
            "reproject": self.reproject,
            "invalid": self.invalid,
            "threads": self.threads,
            "include": names,
        });
        let outlines: &dyn Zones = &zones.outlines;
        let answer = request::run(&session, &request.to_string(), Some(outlines), cancel)?;

        let of_raster = opened["rasters"][0]["grid"]["crs"]
            .as_str()
            .map(str::to_owned);
        let of_rasters = opened["warnings"].as_array().into_iter().flatten();
        let of_rasters = of_rasters.filter_map(|warning| warning.as_str().map(str::to_owned));
        let warnings = zones.warnings.into_iter().chain(of_rasters);
        Ok(ZonalTable {
            rows: answer.zones,
            properties: zones.columns,
            columns: answer.columns,
            outlines: self.geometries.then_some(zones.outlines),
            crs: crs.or(of_raster).filter(|crs| crs != LOCAL_CRS),
            warnings: warnings.chain(answer.warnings).collect(),
        })
    }
}
