//! Whole-file multi-zone `skarve zonal-stats` CLI command.
//!
//! Reads GeoJSON / GeoJSONSeq / WKB natively in every build (including `--no-default-features`)
//! and GeoPackage / Shapefile / FlatGeobuf / GeoParquet via GDAL/OGR when compiled with `gdal`.

use anyhow::{Context, Result, anyhow, bail, ensure};
use raster_engine::session::{Session, ZonalResult, request};
use serde_json::{Map, Value, json};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
    sync::atomic::AtomicBool,
};

const MAX_ZONES_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_SPEC_FILE_BYTES: u64 = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutputFormat {
    Csv,
    Json,
    Jsonl,
    GeoJson,
}

#[derive(Clone, Debug)]
enum IncludeMode {
    None,
    All,
    Columns(Vec<String>),
}

enum ZoneGeoms {
    Json(Vec<Value>),
    Wkb {
        data: Vec<u8>,
        offsets: Vec<i64>,
        geojson: Option<Vec<Value>>,
    },
}

impl ZoneGeoms {
    fn len(&self) -> usize {
        match self {
            Self::Json(v) => v.len(),
            Self::Wkb { offsets, .. } => offsets.len().saturating_sub(1),
        }
    }

    fn geojson_at(&self, index: usize) -> Result<Value> {
        match self {
            Self::Json(v) => Ok(v.get(index).cloned().unwrap_or(Value::Null)),
            Self::Wkb {
                geojson: Some(v), ..
            } => Ok(v.get(index).cloned().unwrap_or(Value::Null)),
            Self::Wkb { geojson: None, .. } => {
                bail!("--format geojson requires GeoJSON or OGR vector input zones")
            }
        }
    }
}

struct LoadedZones {
    geoms: ZoneGeoms,
    crs: Option<String>,
    included_names: Vec<String>,
    included_rows: Vec<Vec<Value>>,
}

struct CliArgs {
    zones_path: String,
    rasters: Vec<String>,
    stats: Vec<String>,
    bands: Vec<usize>,
    weights: Option<String>,
    weights_band: usize,
    weights_crs: Option<String>,
    nodata: Vec<f64>,
    crs: Option<String>,
    raster_crs: Option<String>,
    reproject: bool,
    invalid: String,
    include: IncludeMode,
    layer: Option<String>,
    threads: Option<usize>,
    format: OutputFormat,
    output: Option<String>,
}

fn native_call(session: &mut Session, value: Value, cancel: &AtomicBool) -> Result<Value> {
    let input = serde_json::to_string(&value)?;
    drop(value);
    let response = request(session, &input, cancel);
    let mut envelope: Value = serde_json::from_str(&response)?;
    ensure!(
        envelope["ok"] == true,
        "{}",
        envelope["error"]
            .as_str()
            .unwrap_or("native request failed")
    );
    Ok(envelope["result"].take())
}

fn parse_format(value: &str) -> Result<OutputFormat> {
    match value.to_ascii_lowercase().as_str() {
        "csv" => Ok(OutputFormat::Csv),
        "json" => Ok(OutputFormat::Json),
        "jsonl" | "ndjson" => Ok(OutputFormat::Jsonl),
        "geojson" => Ok(OutputFormat::GeoJson),
        other => bail!("unknown output format {other:?}; expected csv, json, jsonl, or geojson"),
    }
}

fn infer_format(output: Option<&str>) -> OutputFormat {
    let Some(path) = output else {
        return OutputFormat::Csv;
    };
    if path == "-" {
        return OutputFormat::Csv;
    }
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some("geojson") => OutputFormat::GeoJson,
        Some("json") => OutputFormat::Json,
        Some("jsonl" | "ndjson") => OutputFormat::Jsonl,
        _ => OutputFormat::Csv,
    }
}

fn parse_args(args: &[String]) -> Result<CliArgs> {
    let mut positional = Vec::new();
    let mut flags: BTreeMap<String, String> = BTreeMap::new();
    let mut iter = args.iter();
    while let Some(raw) = iter.next() {
        if raw == "-o" {
            let value = iter
                .next()
                .ok_or_else(|| anyhow!("-o requires an output path"))?;
            ensure!(
                flags.insert("--output".into(), value.clone()).is_none(),
                "duplicate option --output"
            );
            continue;
        }
        if let Some(rest) = raw.strip_prefix("--") {
            let (flag, inline_val) = match rest.split_once('=') {
                Some((k, v)) => (format!("--{k}"), Some(v.to_owned())),
                None => (raw.clone(), None),
            };
            if matches!(flag.as_str(), "--reproject" | "--allow-rotated") {
                ensure!(
                    inline_val.is_none(),
                    "{flag} is a boolean flag and takes no value"
                );
                ensure!(
                    flags.insert(flag.clone(), "true".into()).is_none(),
                    "duplicate option {flag}"
                );
                continue;
            }
            let value = match inline_val {
                Some(v) => v,
                None => {
                    let v = iter
                        .next()
                        .ok_or_else(|| anyhow!("{flag} requires a value"))?;
                    ensure!(!v.starts_with("--"), "{flag} requires a value");
                    v.clone()
                }
            };
            ensure!(
                flags.insert(flag.clone(), value).is_none(),
                "duplicate option {flag}"
            );
        } else {
            positional.push(raw.clone());
        }
    }

    ensure!(
        positional.len() >= 2,
        "zonal-stats requires ZONES and at least one RASTER; see skarve --help"
    );
    let zones_path = positional.remove(0);
    let rasters = positional;

    let mut stats_str = flags.remove("--stats");
    for alias in ["--statistics", "--metrics"] {
        if let Some(v) = flags.remove(alias) {
            ensure!(
                stats_str.is_none(),
                "--stats, --statistics, and --metrics are mutually exclusive"
            );
            stats_str = Some(v);
        }
    }
    let stats: Vec<String> = match stats_str {
        Some(s) => s
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        None => vec!["count".into(), "min".into(), "max".into(), "mean".into()],
    };
    ensure!(!stats.is_empty(), "--stats requires at least one statistic");

    let bands: Vec<usize> = match flags.remove("--bands") {
        Some(s) => s
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|tok| {
                let b = tok
                    .parse::<usize>()
                    .with_context(|| format!("invalid band number {tok:?}"))?;
                ensure!(b >= 1, "band numbers in zonal-stats start at 1 (got 0)");
                Ok(b)
            })
            .collect::<Result<_>>()?,
        None => Vec::new(),
    };

    let weights = flags.remove("--weights");
    let weights_band = match flags.remove("--weights-band") {
        Some(v) => {
            let b = v
                .parse::<usize>()
                .with_context(|| format!("invalid --weights-band {v:?}"))?;
            ensure!(b >= 1, "--weights-band starts at 1");
            b
        }
        None => 1,
    };
    let weights_crs = flags.remove("--weights-crs");

    let nodata: Vec<f64> = match flags.remove("--nodata") {
        Some(s) => s
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|tok| {
                tok.parse::<f64>()
                    .with_context(|| format!("invalid --nodata value {tok:?}"))
            })
            .collect::<Result<_>>()?,
        None => Vec::new(),
    };

    let crs = flags.remove("--crs");
    let raster_crs = flags.remove("--raster-crs");
    let reproject = flags.remove("--reproject").is_some();
    let _allow_rotated = flags.remove("--allow-rotated");
    let invalid = flags
        .remove("--invalid")
        .unwrap_or_else(|| "error".to_owned());
    ensure!(
        matches!(invalid.as_str(), "error" | "null" | "repair"),
        "--invalid must be error, null, or repair"
    );

    let include = match flags.remove("--include") {
        None => IncludeMode::None,
        Some(v) if v.eq_ignore_ascii_case("all") => IncludeMode::All,
        Some(v) => {
            let cols: Vec<String> = v
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            ensure!(!cols.is_empty(), "--include requires column names or 'all'");
            IncludeMode::Columns(cols)
        }
    };

    let layer = flags.remove("--layer");
    let threads = match flags.remove("--threads") {
        Some(v) => {
            let n = v
                .parse::<usize>()
                .with_context(|| format!("invalid --threads {v:?}"))?;
            ensure!(n >= 1, "--threads must be at least 1");
            Some(n)
        }
        None => None,
    };

    let output = flags.remove("--output");
    let format = match flags.remove("--format") {
        Some(f) => parse_format(&f)?,
        None => infer_format(output.as_deref()),
    };

    ensure!(
        flags.is_empty(),
        "unknown zonal-stats option(s): {:?}",
        flags.keys().collect::<Vec<_>>()
    );

    Ok(CliArgs {
        zones_path,
        rasters,
        stats,
        bands,
        weights,
        weights_band,
        weights_crs,
        nodata,
        crs,
        raster_crs,
        reproject,
        invalid,
        include,
        layer,
        threads,
        format,
        output,
    })
}

fn geojson_crs(doc: &Value) -> Option<String> {
    doc.get("crs")
        .and_then(|c| c.get("properties"))
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn collect_features_from_json_items(
    items: Vec<Value>,
    include: &IncludeMode,
    crs: Option<String>,
) -> Result<LoadedZones> {
    let mut geoms = Vec::with_capacity(items.len());
    let mut raw_props: Vec<Option<Map<String, Value>>> = Vec::with_capacity(items.len());
    let mut all_keys: Vec<String> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();

    for item in items {
        if item.is_null() {
            geoms.push(Value::Null);
            raw_props.push(None);
            continue;
        }
        let ty = item.get("type").and_then(Value::as_str);
        if ty == Some("Feature") {
            let geom = item.get("geometry").cloned().unwrap_or(Value::Null);
            let props = item.get("properties").and_then(Value::as_object).cloned();
            if matches!(include, IncludeMode::All)
                && let Some(ref map) = props
            {
                for k in map.keys() {
                    if seen_keys.insert(k.clone()) {
                        all_keys.push(k.clone());
                    }
                }
            }
            geoms.push(geom);
            raw_props.push(props);
        } else {
            geoms.push(item);
            raw_props.push(None);
        }
    }

    let included_names = match include {
        IncludeMode::None => Vec::new(),
        IncludeMode::All => all_keys,
        IncludeMode::Columns(cols) => cols.clone(),
    };
    let included_rows = if included_names.is_empty() {
        Vec::new()
    } else {
        raw_props
            .into_iter()
            .map(|props| {
                included_names
                    .iter()
                    .map(|col| {
                        props
                            .as_ref()
                            .and_then(|m| m.get(col))
                            .cloned()
                            .unwrap_or(Value::Null)
                    })
                    .collect()
            })
            .collect()
    };

    Ok(LoadedZones {
        geoms: ZoneGeoms::Json(geoms),
        crs,
        included_names,
        included_rows,
    })
}

fn load_geojson_file(path: &str, include: &IncludeMode) -> Result<LoadedZones> {
    let mut bytes = Vec::new();
    File::open(path)
        .with_context(|| format!("failed to open zones file {path}"))?
        .take(MAX_ZONES_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_ZONES_FILE_BYTES,
        "zones file exceeds 1 GiB CLI limit"
    );
    let doc: Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("failed to parse GeoJSON zones file {path}"))?;
    let crs = geojson_crs(&doc).or_else(|| Some("EPSG:4326".to_owned()));
    let items = if let Some(arr) = doc.as_array() {
        arr.clone()
    } else if doc.get("type").and_then(Value::as_str) == Some("FeatureCollection") {
        doc.get("features")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| anyhow!("GeoJSON FeatureCollection is missing a features array"))?
    } else {
        vec![doc]
    };
    collect_features_from_json_items(items, include, crs)
}

fn load_geojsonl_file(path: &str, include: &IncludeMode) -> Result<LoadedZones> {
    let file = File::open(path).with_context(|| format!("failed to open zones file {path}"))?;
    let reader = BufReader::new(file.take(MAX_ZONES_FILE_BYTES + 1));
    let mut items = Vec::new();
    let mut total_bytes: u64 = 0;
    for (idx, line) in reader.lines().enumerate() {
        let line = line?;
        total_bytes = total_bytes.saturating_add(line.len() as u64 + 1);
        ensure!(
            total_bytes <= MAX_ZONES_FILE_BYTES,
            "zones file exceeds 1 GiB CLI limit"
        );
        let trimmed = line.trim().trim_start_matches('\u{001e}').trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .with_context(|| format!("invalid GeoJSON on line {} of {path}", idx + 1))?;
        items.push(val);
    }
    collect_features_from_json_items(items, include, Some("EPSG:4326".to_owned()))
}

fn load_wkb_file(path: &str, include: &IncludeMode) -> Result<LoadedZones> {
    ensure!(
        matches!(include, IncludeMode::None),
        "--include is not available for raw .wkb zone files"
    );
    let mut data = Vec::new();
    File::open(path)
        .with_context(|| format!("failed to open WKB zones file {path}"))?
        .take(MAX_ZONES_FILE_BYTES + 1)
        .read_to_end(&mut data)?;
    ensure!(
        data.len() as u64 <= MAX_ZONES_FILE_BYTES,
        "WKB file exceeds 1 GiB CLI limit"
    );
    let offsets = vec![0i64, i64::try_from(data.len())?];
    Ok(LoadedZones {
        geoms: ZoneGeoms::Wkb {
            data,
            offsets,
            geojson: None,
        },
        crs: None,
        included_names: Vec::new(),
        included_rows: Vec::new(),
    })
}

#[cfg(feature = "gdal")]
fn field_value_to_json(val: gdal::vector::FieldValue) -> Value {
    use gdal::vector::FieldValue;
    match val {
        FieldValue::IntegerValue(v) => json!(v),
        FieldValue::Integer64Value(v) => json!(v),
        FieldValue::RealValue(v) => {
            if v.is_finite() {
                json!(v)
            } else {
                Value::Null
            }
        }
        FieldValue::StringValue(v) => Value::String(v),
        FieldValue::IntegerListValue(v) => json!(v),
        FieldValue::Integer64ListValue(v) => json!(v),
        FieldValue::RealListValue(v) => json!(v),
        FieldValue::DateValue(v) => Value::String(v.to_string()),
        FieldValue::DateTimeValue(v) => Value::String(v.to_string()),
        FieldValue::StringListValue(v) => json!(v),
    }
}

#[cfg(feature = "gdal")]
fn load_ogr_file(
    path: &str,
    layer_name: Option<&str>,
    include: &IncludeMode,
    need_geojson: bool,
) -> Result<LoadedZones> {
    use gdal::{Dataset, DatasetOptions, GdalOpenFlags, vector::LayerAccess};

    let ds = Dataset::open_ex(
        path,
        DatasetOptions {
            open_flags: GdalOpenFlags::GDAL_OF_READONLY | GdalOpenFlags::GDAL_OF_VECTOR,
            ..Default::default()
        },
    )
    .with_context(|| format!("failed to open vector zones dataset {path}"))?;

    let mut layer = match layer_name {
        Some(name) => ds
            .layer_by_name(name)
            .with_context(|| format!("layer {name:?} not found in {path}"))?,
        None => ds
            .layer(0)
            .with_context(|| format!("no vector layer found in {path}"))?,
    };

    let crs = layer.spatial_ref().and_then(|srs| {
        if !srs.is_geographic() && !srs.is_projected() {
            return None;
        }
        srs.authority().or_else(|_| srs.to_wkt()).ok()
    });

    let mut data: Vec<u8> = Vec::new();
    let mut offsets: Vec<i64> = vec![0];
    let mut geojson: Option<Vec<Value>> = need_geojson.then(Vec::new);
    let mut all_keys: Vec<String> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut raw_rows: Vec<HashMap<String, Value>> = Vec::new();
    let collect_props = !matches!(include, IncludeMode::None);

    for feature in layer.features() {
        match feature.geometry() {
            Some(geom) if !geom.is_empty() => {
                let wkb = geom.wkb().context("failed to export OGR geometry to WKB")?;
                data.extend_from_slice(&wkb);
                offsets.push(i64::try_from(data.len())?);
                if let Some(ref mut gj) = geojson {
                    let s = geom
                        .json()
                        .context("failed to export OGR geometry to GeoJSON")?;
                    gj.push(serde_json::from_str(&s)?);
                }
            }
            _ => {
                offsets.push(i64::try_from(data.len())?);
                if let Some(ref mut gj) = geojson {
                    gj.push(Value::Null);
                }
            }
        }
        if collect_props {
            let mut row = HashMap::new();
            for (name, field) in feature.fields() {
                if matches!(include, IncludeMode::All) && seen_keys.insert(name.clone()) {
                    all_keys.push(name.clone());
                }
                let val = field.map(field_value_to_json).unwrap_or(Value::Null);
                row.insert(name, val);
            }
            raw_rows.push(row);
        }
    }

    let included_names = match include {
        IncludeMode::None => Vec::new(),
        IncludeMode::All => all_keys,
        IncludeMode::Columns(cols) => cols.clone(),
    };
    let included_rows = if included_names.is_empty() {
        Vec::new()
    } else {
        raw_rows
            .into_iter()
            .map(|row| {
                included_names
                    .iter()
                    .map(|col| row.get(col).cloned().unwrap_or(Value::Null))
                    .collect()
            })
            .collect()
    };

    Ok(LoadedZones {
        geoms: ZoneGeoms::Wkb {
            data,
            offsets,
            geojson,
        },
        crs,
        included_names,
        included_rows,
    })
}

fn load_zones(
    path: &str,
    layer: Option<&str>,
    include: &IncludeMode,
    need_geojson: bool,
) -> Result<LoadedZones> {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    match ext.as_deref() {
        Some("geojson" | "json") => load_geojson_file(path, include),
        Some("geojsonl" | "ndjson" | "geojsonseq") => load_geojsonl_file(path, include),
        Some("wkb") => load_wkb_file(path, include),
        _ => {
            #[cfg(feature = "gdal")]
            {
                load_ogr_file(path, layer, include, need_geojson)
            }
            #[cfg(not(feature = "gdal"))]
            {
                let _ = (layer, need_geojson);
                bail!(
                    "vector format for {path:?} requires a GDAL-enabled build; \
                     standalone builds natively read .geojson, .json, .geojsonl, .ndjson, and .wkb"
                )
            }
        }
    }
}

fn read_spec_file(path: &str) -> Result<Value> {
    let mut bytes = Vec::new();
    File::open(path)
        .with_context(|| format!("failed to open source spec {path}"))?
        .take(MAX_SPEC_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_SPEC_FILE_BYTES,
        "source spec file exceeds 4 MiB"
    );
    Ok(serde_json::from_slice(&bytes)?)
}

fn make_raster_spec(arg: &str, crs_override: Option<&str>) -> Result<Value> {
    let mut spec = if let Some(path) = arg.strip_prefix('@') {
        read_spec_file(path)?
    } else {
        json!({"location": arg})
    };
    let obj = spec
        .as_object_mut()
        .ok_or_else(|| anyhow!("raster spec must be a JSON object"))?;
    let format = obj.get("format").and_then(Value::as_str).unwrap_or("");
    let location = obj.get("location").and_then(Value::as_str).unwrap_or("");
    let is_skv = format == "skv"
        || location
            .split(['?', '#'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .ends_with(".skv");
    if !is_skv && format != "mosaic" && !obj.contains_key("allow_rotated") {
        obj.insert("allow_rotated".into(), Value::Bool(true));
    }
    if let Some(crs) = crs_override
        && !obj.contains_key("crs")
    {
        obj.insert("crs".into(), Value::String(crs.to_owned()));
    }
    Ok(spec)
}

fn raster_prefix(arg: &str, index: usize) -> String {
    let raw = arg.strip_prefix('@').unwrap_or(arg);
    let clean = raw.split(['?', '#']).next().unwrap_or(raw);
    let stem = Path::new(clean)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim();
    if stem.is_empty() {
        format!("raster_{}", index + 1)
    } else {
        stem.to_owned()
    }
}

fn unique_prefixes(rasters: &[String]) -> Vec<String> {
    let mut used: HashMap<String, usize> = HashMap::new();
    rasters
        .iter()
        .enumerate()
        .map(|(i, arg)| {
            let base = raster_prefix(arg, i);
            let count = used.entry(base.clone()).or_insert(0);
            *count += 1;
            if *count == 1 {
                base
            } else {
                format!("{base}_{count}")
            }
        })
        .collect()
}

fn run_single_query(
    session: &Session,
    source_id: &str,
    crs: &str,
    cli: &CliArgs,
    bands: &[usize],
    weights_json: &Option<Value>,
    geoms: &ZoneGeoms,
    cancel: &AtomicBool,
) -> Result<ZonalResult> {
    let mut req = json!({
        "source": source_id,
        "crs": crs,
        "statistics": cli.stats,
        "reproject": cli.reproject,
        "invalid": cli.invalid,
    });
    if !bands.is_empty() {
        req["bands"] = json!(bands);
    }
    if let Some(w) = weights_json {
        req["weights"] = w.clone();
    }
    if !cli.nodata.is_empty() {
        req["nodata"] = json!(cli.nodata);
    }
    if let Some(t) = cli.threads {
        req["threads"] = json!(t);
    }
    match geoms {
        ZoneGeoms::Json(vals) => {
            req["zones"] = Value::Array(vals.clone());
            session.zonal_stats(req, None, cancel)
        }
        ZoneGeoms::Wkb { data, offsets, .. } => {
            session.zonal_stats(req, Some((data.as_slice(), offsets.as_slice())), cancel)
        }
    }
}

/// Rename columns returned by a stacked query (`band_<global>_<stat>`) into
/// `<prefix>_<stat>` (1 band selected for that member) or `<prefix>_band_<local>_<stat>`.
fn rename_stack_columns(
    columns: Vec<(String, Vec<f64>)>,
    prefixes: &[String],
    member_band_counts: &[usize],
    selected_bands: &[usize],
) -> Result<Vec<(String, Vec<f64>)>> {
    // Map global 1-based band index -> (member_idx, local 1-based band index, member_selected_count)
    let mut global_map: HashMap<usize, (usize, usize, usize)> = HashMap::new();
    let mut offset = 0usize;
    for (member_idx, &count) in member_band_counts.iter().enumerate() {
        let local_list: Vec<usize> = if selected_bands.is_empty() {
            (1..=count).collect()
        } else {
            selected_bands.to_vec()
        };
        let member_sel_count = local_list.len();
        for local_b in local_list {
            global_map.insert(offset + local_b, (member_idx, local_b, member_sel_count));
        }
        offset += count;
    }

    let total_selected = global_map.len();
    let mut out = Vec::with_capacity(columns.len());
    for (col_name, values) in columns {
        let renamed = if total_selected == 1 {
            format!("{}_{}", prefixes[0], col_name)
        } else if let Some(rest) = col_name.strip_prefix("band_")
            && let Some((num_str, stat_suffix)) = rest.split_once('_')
            && let Ok(global_b) = num_str.parse::<usize>()
            && let Some(&(member_idx, local_b, member_sel_count)) = global_map.get(&global_b)
        {
            let prefix = &prefixes[member_idx];
            if member_sel_count == 1 {
                format!("{prefix}_{stat_suffix}")
            } else {
                format!("{prefix}_band_{local_b}_{stat_suffix}")
            }
        } else {
            col_name
        };
        out.push((renamed, values));
    }
    Ok(out)
}

fn format_f64_csv(v: f64) -> String {
    if !v.is_finite() {
        return String::new();
    }
    let clean = if v == 0.0 { 0.0 } else { v };
    clean.to_string()
}

fn write_csv_field<W: Write>(out: &mut W, text: &str) -> io::Result<()> {
    if text.contains([',', '"', '\n', '\r']) {
        out.write_all(b"\"")?;
        for b in text.bytes() {
            if b == b'"' {
                out.write_all(b"\"\"")?;
            } else {
                out.write_all(&[b])?;
            }
        }
        out.write_all(b"\"")
    } else {
        out.write_all(text.as_bytes())
    }
}

fn value_to_csv(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn f64_to_json(v: f64) -> Value {
    if !v.is_finite() {
        return Value::Null;
    }
    let clean = if v == 0.0 { 0.0 } else { v };
    json!(clean)
}

fn write_output(
    format: OutputFormat,
    output_path: Option<&str>,
    zones: &LoadedZones,
    columns: &[(String, Vec<f64>)],
) -> Result<()> {
    let stdout = io::stdout();
    let mut writer: Box<dyn Write> = match output_path {
        None | Some("-") => Box::new(BufWriter::new(stdout.lock())),
        Some(path) => {
            Box::new(BufWriter::new(File::create(path).with_context(|| {
                format!("failed to create output file {path}")
            })?))
        }
    };
    let n_rows = zones.geoms.len();

    match format {
        OutputFormat::Csv => {
            let mut first = true;
            for name in &zones.included_names {
                if !first {
                    writer.write_all(b",")?;
                }
                first = false;
                write_csv_field(&mut writer, name)?;
            }
            for (name, _) in columns {
                if !first {
                    writer.write_all(b",")?;
                }
                first = false;
                write_csv_field(&mut writer, name)?;
            }
            writer.write_all(b"\n")?;
            for row_idx in 0..n_rows {
                let mut first = true;
                if let Some(inc) = zones.included_rows.get(row_idx) {
                    for val in inc {
                        if !first {
                            writer.write_all(b",")?;
                        }
                        first = false;
                        let s = value_to_csv(val);
                        write_csv_field(&mut writer, &s)?;
                    }
                }
                for (_, col) in columns {
                    if !first {
                        writer.write_all(b",")?;
                    }
                    first = false;
                    let s = format_f64_csv(col[row_idx]);
                    writer.write_all(s.as_bytes())?;
                }
                writer.write_all(b"\n")?;
            }
        }
        OutputFormat::Json => {
            writer.write_all(b"[")?;
            for row_idx in 0..n_rows {
                if row_idx > 0 {
                    writer.write_all(b",")?;
                }
                let mut obj = Map::with_capacity(zones.included_names.len() + columns.len());
                if let Some(inc) = zones.included_rows.get(row_idx) {
                    for (k, v) in zones.included_names.iter().zip(inc.iter()) {
                        obj.insert(k.clone(), v.clone());
                    }
                }
                for (name, col) in columns {
                    obj.insert(name.clone(), f64_to_json(col[row_idx]));
                }
                serde_json::to_writer(&mut writer, &Value::Object(obj))?;
            }
            writer.write_all(b"]\n")?;
        }
        OutputFormat::Jsonl => {
            for row_idx in 0..n_rows {
                let mut obj = Map::with_capacity(zones.included_names.len() + columns.len());
                if let Some(inc) = zones.included_rows.get(row_idx) {
                    for (k, v) in zones.included_names.iter().zip(inc.iter()) {
                        obj.insert(k.clone(), v.clone());
                    }
                }
                for (name, col) in columns {
                    obj.insert(name.clone(), f64_to_json(col[row_idx]));
                }
                serde_json::to_writer(&mut writer, &Value::Object(obj))?;
                writer.write_all(b"\n")?;
            }
        }
        OutputFormat::GeoJson => {
            writer.write_all(b"{\"type\":\"FeatureCollection\",\"features\":[")?;
            for row_idx in 0..n_rows {
                if row_idx > 0 {
                    writer.write_all(b",")?;
                }
                let geom = zones.geoms.geojson_at(row_idx)?;
                let mut props = Map::with_capacity(zones.included_names.len() + columns.len());
                if let Some(inc) = zones.included_rows.get(row_idx) {
                    for (k, v) in zones.included_names.iter().zip(inc.iter()) {
                        props.insert(k.clone(), v.clone());
                    }
                }
                for (name, col) in columns {
                    props.insert(name.clone(), f64_to_json(col[row_idx]));
                }
                let feature = json!({
                    "type": "Feature",
                    "geometry": geom,
                    "properties": Value::Object(props),
                });
                serde_json::to_writer(&mut writer, &feature)?;
            }
            writer.write_all(b"]}\n")?;
        }
    }
    writer.flush()?;
    Ok(())
}

pub(crate) fn run(session: &mut Session, args: &[String], cancel: &AtomicBool) -> Result<()> {
    let cli = parse_args(args)?;
    let zones = load_zones(
        &cli.zones_path,
        cli.layer.as_deref(),
        &cli.include,
        cli.format == OutputFormat::GeoJson,
    )?;
    let crs = cli
        .crs
        .clone()
        .or_else(|| zones.crs.clone())
        .ok_or_else(|| {
            anyhow!("zones have no embedded CRS; pass --crs (for example --crs EPSG:4326)")
        })?;

    let mut weights_registered = false;
    let weights_json: Option<Value> = match cli.weights.as_deref() {
        None => None,
        Some("area") => Some(Value::String("area".into())),
        Some(w) if !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit()) => {
            let band = w
                .parse::<usize>()
                .with_context(|| format!("invalid weights band {w:?}"))?;
            ensure!(band >= 1, "--weights band number starts at 1");
            Some(json!(band))
        }
        Some(w) => {
            let w_spec = make_raster_spec(w, cli.weights_crs.as_deref())?;
            native_call(
                session,
                json!({"op": "register_source", "id": "cli_weights", "spec": w_spec}),
                cancel,
            )?;
            weights_registered = true;
            Some(json!({"source": "cli_weights", "band": cli.weights_band}))
        }
    };

    let work_result: Result<Vec<(String, Vec<f64>)>> = (|| {
        if cli.rasters.len() == 1 {
            let spec = make_raster_spec(&cli.rasters[0], cli.raster_crs.as_deref())?;
            native_call(
                session,
                json!({"op": "register_source", "id": "cli_raster", "spec": spec}),
                cancel,
            )?;
            let res = run_single_query(
                session,
                "cli_raster",
                &crs,
                &cli,
                &cli.bands,
                &weights_json,
                &zones.geoms,
                cancel,
            );
            let _ = native_call(
                session,
                json!({"op": "close_source", "source": "cli_raster"}),
                cancel,
            );
            return Ok(res?.columns);
        }

        let prefixes = unique_prefixes(&cli.rasters);
        let child_specs: Vec<Value> = cli
            .rasters
            .iter()
            .map(|r| make_raster_spec(r, cli.raster_crs.as_deref()))
            .collect::<Result<_>>()?;

        // Fast path: try opening all rasters as one aligned parallel stack.
        let can_stack = !matches!(weights_json, Some(Value::Number(_)));
        if can_stack {
            let stack_spec = json!({
                "format": "stack",
                "allow_rotated": true,
                "sources": child_specs,
            });
            if let Ok(meta) = native_call(
                session,
                json!({"op": "register_source", "id": "cli_stack", "spec": stack_spec}),
                cancel,
            ) {
                let member_counts: Vec<usize> = meta["access_layout"]["member_band_counts"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_u64().map(|n| n as usize))
                            .collect()
                    })
                    .unwrap_or_default();
                let stacked_bands: Result<Vec<usize>> = if cli.bands.is_empty() {
                    Ok(Vec::new())
                } else {
                    let mut out = Vec::new();
                    let mut offset = 0usize;
                    for &mc in &member_counts {
                        for &b in &cli.bands {
                            ensure!(
                                (1..=mc).contains(&b),
                                "there is no band {b}; a stacked raster has bands 1 to {mc}"
                            );
                            out.push(offset + b);
                        }
                        offset += mc;
                    }
                    Ok(out)
                };
                let res = stacked_bands.and_then(|sb| {
                    run_single_query(
                        session,
                        "cli_stack",
                        &crs,
                        &cli,
                        &sb,
                        &weights_json,
                        &zones.geoms,
                        cancel,
                    )
                });
                let _ = native_call(
                    session,
                    json!({"op": "close_source", "source": "cli_stack"}),
                    cancel,
                );
                let result = res?;
                if member_counts.len() == prefixes.len() {
                    return rename_stack_columns(
                        result.columns,
                        &prefixes,
                        &member_counts,
                        &cli.bands,
                    );
                }
                return Ok(result.columns);
            }
        }

        // Mixed-grid or per-raster band-weight fallback: execute each raster and merge columns.
        let mut merged: Vec<(String, Vec<f64>)> = Vec::new();
        for (idx, child_spec) in child_specs.into_iter().enumerate() {
            native_call(
                session,
                json!({"op": "register_source", "id": "cli_raster", "spec": child_spec}),
                cancel,
            )?;
            let res = run_single_query(
                session,
                "cli_raster",
                &crs,
                &cli,
                &cli.bands,
                &weights_json,
                &zones.geoms,
                cancel,
            );
            let _ = native_call(
                session,
                json!({"op": "close_source", "source": "cli_raster"}),
                cancel,
            );
            let prefix = &prefixes[idx];
            for (name, values) in res?.columns {
                merged.push((format!("{prefix}_{name}"), values));
            }
        }
        Ok(merged)
    })();

    if weights_registered {
        let _ = native_call(
            session,
            json!({"op": "close_source", "source": "cli_weights"}),
            cancel,
        );
    }

    let columns = work_result?;
    write_output(cli.format, cli.output.as_deref(), &zones, &columns)
}
