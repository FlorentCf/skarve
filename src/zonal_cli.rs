//! The command `skarve zonal-stats`.
use anyhow::{Context, Result, anyhow, bail, ensure};
use raster_engine::{Include, TableFormat, Weights, ZonalStats};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Write},
    path::Path,
    str::FromStr,
    sync::atomic::AtomicBool,
};

const HELP: &str = "\
Statistics of the pixels in every zone of a file. A pixel that lies partly in a zone counts with
exactly the part that does.

  skarve zonal-stats ZONES RASTER... [OPTIONS]

ZONES is GeoJSON (.geojson or .json, or .geojsonl with one zone in each line), a GeoPackage (.gpkg),
shapefile (.shp), FlatGeobuf (.fgb), GeoParquet (.parquet) or WKB (.wkb), such a file in a ZIP file,
or - for GeoJSON from the standard input. GeoJSON and FlatGeobuf can have .gz at the end. Builds with
GDAL also read all its other vector formats.

RASTER is a GeoTIFF, Zarr or SKV file, a pattern such as 'tiles/*.tif' for files that together are
one raster, or @SPEC.json for a source specification.

Both can also be on a server or in a bucket: https://, s3://, gs:// or az://. For private buckets,
the keys are those of the programs aws, gcloud and az.

What to measure:
  --stats LIST          such as count,mean,p90; by default count,min,max,mean
  --bands LIST          bands of each raster, counted from 1; by default all
  --weights WEIGHTS     what pixels weigh in weighted_mean and others: the number of a band of the
                        raster, 'area' for their area on the ground, or another raster
  --weights-band BAND   band of the raster with the weights, if it has several
  --nodata LIST         values that mark missing pixels, besides those that the rasters name

Coordinates:
  --reproject           move the zones to the CRS of the raster if they have another one
  --crs CRS             CRS of the zones, if their file does not say it
  --raster-crs CRS      CRS of the rasters, if they do not say it
  --weights-crs CRS     CRS of the raster with the weights, if it does not say it
  --allow-rotated       accept rasters whose rows do not run from west to east
  --invalid CHOICE      zones whose area is not clear: error (by default), null for no statistics,
                        or repair

Result:
  --include LIST        properties of the zones to put before the statistics, or all
  --names LIST          names of the rasters in the columns; by default those of their files
  --format FORMAT       csv, json, jsonl or geojson; by default what the output is called, or csv
  -o, --output FILE     by default the standard output

  --layer NAME          layer of the file with the zones; by default the first
  --threads NUMBER      by default all cores
";
const FORMATS: [(&str, TableFormat); 5] = [
    ("csv", TableFormat::Csv),
    ("json", TableFormat::Json),
    ("jsonl", TableFormat::JsonLines),
    ("ndjson", TableFormat::JsonLines),
    ("geojson", TableFormat::GeoJson),
];
const OPTIONS: [&str; 17] = [
    "stats",
    "bands",
    "names",
    "weights",
    "weights-band",
    "weights-crs",
    "nodata",
    "crs",
    "raster-crs",
    "invalid",
    "include",
    "layer",
    "threads",
    "format",
    "output",
    "reproject",
    "allow-rotated",
];

/// The words in a list with commas or spaces between them.
fn words(list: &str) -> impl Iterator<Item = &str> {
    list.split([',', ' ']).filter(|word| !word.is_empty())
}

fn number<T: FromStr>(option: &str, text: &str) -> Result<T> {
    let number = text.parse().ok();
    number.with_context(|| format!("--{option} cannot be {text:?}"))
}

/// Separate what has a name from what has none. Options can be written as `--name value` or
/// `--name=value`.
fn split(args: &[String]) -> Result<(Vec<&str>, BTreeMap<&str, &str>)> {
    let mut plain = Vec::new();
    let mut options = BTreeMap::new();
    let mut args = args.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        let name = match arg {
            "-o" => "output",
            _ => match arg.strip_prefix("--") {
                Some(name) => name,
                None => {
                    plain.push(arg);
                    continue;
                }
            },
        };
        let (name, value) = match name.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (name, None),
        };
        ensure!(
            OPTIONS.contains(&name),
            "there is no option --{name}; there are --{}",
            OPTIONS.join(", --")
        );
        let value = match name {
            "reproject" | "allow-rotated" => {
                ensure!(value.is_none(), "--{name} has no value");
                ""
            }
            _ => value
                .or_else(|| args.next())
                .with_context(|| format!("--{name} needs a value"))?,
        };
        ensure!(
            options.insert(name, value).is_none(),
            "--{name} is there twice"
        );
    }
    Ok((plain, options))
}

/// A path or address, or `@` and the path of a file with a source specification.
fn raster(arg: &str, crs: Option<&str>, allow_rotated: bool) -> Result<Value> {
    let mut spec = match arg.strip_prefix('@') {
        None => json!({ "location": arg }),
        Some(path) => {
            let text = std::fs::read(path).with_context(|| format!("cannot read {path}"))?;
            let spec = serde_json::from_slice(&text).ok().filter(Value::is_object);
            spec.with_context(|| format!("{path} is no source specification"))?
        }
    };
    if let Some(crs) = crs {
        spec["crs"] = crs.into();
    }
    if allow_rotated {
        spec["allow_rotated"] = true.into();
    }
    Ok(spec)
}

fn format_of(options: &BTreeMap<&str, &str>, output: Option<&str>) -> Result<TableFormat> {
    let suffix = output.map(|path| Path::new(path).extension().unwrap_or_default());
    let suffix = suffix.map(|suffix| suffix.to_string_lossy().into_owned());
    let wanted = options.get("format").map(|name| (*name).to_owned());
    let wanted = wanted.or(suffix).unwrap_or_else(|| "csv".into());
    let is_wanted = |(name, _): &&(&str, _)| wanted.eq_ignore_ascii_case(name);
    let found = FORMATS.iter().find(is_wanted);
    let (_, format) = found.with_context(|| {
        let names: Vec<&str> = FORMATS.iter().map(|(name, _)| *name).collect();
        let names = names.join(", ");
        format!("results cannot be written as {wanted:?}; --format can be {names}")
    })?;
    Ok(*format)
}

pub(crate) fn run(args: &[String], cancel: &AtomicBool) -> Result<()> {
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print!("{HELP}");
        return Ok(());
    }
    let (plain, options) = split(args)?;
    let option = |name: &str| options.get(name).copied();
    let text = |name: &str| option(name).map(str::to_owned);
    let list = |name: &str| -> Vec<String> {
        let list = option(name).unwrap_or_default();
        words(list).map(str::to_owned).collect()
    };
    let [zones, rasters @ ..] = &plain[..] else {
        bail!(
            "a file with zones and one or more rasters are needed; see skarve zonal-stats --help"
        );
    };
    ensure!(
        !rasters.is_empty(),
        "{zones} are the zones, but there is no raster"
    );
    let output = option("output").filter(|path| *path != "-");
    let format = format_of(&options, output)?;
    if let Some(folder) = output.and_then(|path| Path::new(path).parent()) {
        let is_there = folder.as_os_str().is_empty() || folder.is_dir();
        ensure!(is_there, "there is no folder {}", folder.display());
    }

    let allow_rotated = option("allow-rotated").is_some();
    let weights_band = option("weights-band").map(|band| number("weights-band", band));
    let weights = match option("weights") {
        None => None,
        Some("area") => Some(Weights::Area),
        Some(band) if band.parse::<usize>().is_ok() => {
            Some(Weights::Band(number("weights", band)?))
        }
        Some(path) => {
            let spec = raster(path, option("weights-crs"), allow_rotated)?;
            Some(Weights::Raster(spec, weights_band.transpose()?))
        }
    };
    let has_raster = matches!(weights, Some(Weights::Raster(..)));
    for name in ["weights-band", "weights-crs"] {
        ensure!(
            has_raster || option(name).is_none(),
            "--{name} is for weights from another raster"
        );
    }
    let bands = list("bands");
    let bands = bands.iter().map(|band| number("bands", band));
    let nodata = list("nodata");
    let nodata = nodata.iter().map(|value| number("nodata", value));
    let specs = rasters.iter().map(|arg| raster(arg, None, allow_rotated));
    let query = ZonalStats {
        layer: text("layer"),
        crs: text("crs"),
        include: match option("include") {
            None => Include::Nothing,
            Some("all") => Include::Everything,
            // Names can have spaces.
            Some(names) => Include::These(names.split(',').map(str::to_owned).collect()),
        },
        names: list("names"),
        raster_crs: text("raster-crs"),
        bands: bands.collect::<Result<_>>()?,
        weights,
        nodata: nodata.collect::<Result<_>>()?,
        reproject: option("reproject").is_some(),
        threads: option("threads")
            .map(|n| number("threads", n))
            .transpose()?,
        geometries: format == TableFormat::GeoJson,
        ..ZonalStats::new(*zones, specs.collect::<Result<Vec<_>>>()?)
    };
    let query = ZonalStats {
        statistics: if option("stats").is_some() {
            list("stats")
        } else {
            query.statistics
        },
        invalid: text("invalid").unwrap_or(query.invalid),
        ..query
    };

    let table = query.run(cancel).map_err(|error| {
        // The library calls the options by the names that they have there.
        let text = format!("{error:#}");
        let text = text.replace("`reproject`", "--reproject");
        anyhow!(text.replace("`crs` in the source specification", "--raster-crs"))
    })?;
    for warning in &table.warnings {
        eprintln!("Warning: {warning}");
    }
    let mut out: Box<dyn Write> = match output {
        None => Box::new(io::stdout().lock()),
        Some(path) => {
            let file = File::create(path);
            Box::new(file.with_context(|| format!("cannot write {path}"))?)
        }
    };
    match table.write(format, &mut out) {
        // Another program such as `head` needs no more lines.
        Err(error) if is_closed(&error) => Ok(()),
        written => written.with_context(|| format!("cannot write {}", output.unwrap_or("-"))),
    }
}

fn is_closed(error: &anyhow::Error) -> bool {
    let error = error.downcast_ref::<io::Error>();
    error.is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
}
