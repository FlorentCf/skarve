//! Multi-core file-to-table zonal statistics (`skarve_zonal_stats`) and
//! persistent BLAKE3-checksummed `SKZP` v2 stencil plans (`skarve_prepare_zones`, `skarve_apply_plan`).

use crate::{
    cache::build_source_spec,
    geom_util::geojson_str_to_wkb,
    raster_ops::{parse_raster_list_with_opts, split_csv},
    table_data::SkdTable,
};
use anyhow::{Context, Result, bail, ensure};
use raster_engine::{Include, Skarve, Weights, ZonalStats, ZonalTable};
use serde_json::{Value, json};
use std::{ffi::c_char, sync::atomic::AtomicBool};

#[repr(C)]
pub struct SkdZonalStatsParams {
    pub zones: *const c_char,
    pub raster: *const c_char,
    pub stats: *const c_char,
    pub bands: *const c_char,
    pub include: *const c_char,
    pub layer: *const c_char,
    pub crs: *const c_char,
    pub raster_crs: *const c_char,
    pub has_reproject: bool,
    pub reproject: bool,
    pub has_nodata: bool,
    pub nodata: f64,
    pub weights: *const c_char,
    pub invalid: *const c_char,
    pub has_threads: bool,
    pub threads: i64,
    pub names: *const c_char,
    pub has_geometries: bool,
    pub geometries: bool,
}

#[repr(C)]
pub struct SkdPrepareZonesParams {
    pub zones: *const c_char,
    pub raster: *const c_char,
    pub output_plan: *const c_char,
    pub include: *const c_char,
    pub layer: *const c_char,
    pub crs: *const c_char,
    pub has_reproject: bool,
    pub reproject: bool,
    pub invalid: *const c_char,
    pub has_threads: bool,
    pub threads: i64,
}

#[repr(C)]
pub struct SkdApplyPlanParams {
    pub plan_path: *const c_char,
    pub raster: *const c_char,
    pub stats: *const c_char,
    pub bands: *const c_char,
    pub weights: *const c_char,
    pub has_nodata: bool,
    pub nodata: f64,
    pub raster_crs: *const c_char,
    pub names: *const c_char,
    pub has_threads: bool,
    pub threads: i64,
    pub has_max_bytes: bool,
    pub max_bytes: i64,
}

fn convert_zonal_table(table: ZonalTable, include_geoms: bool) -> Result<SkdTable> {
    let rows = table.rows;
    let mut out = SkdTable::new(rows);
    out.push_row_index("zone_index")?;
    for (name, prop_col) in &table.properties {
        out.push_json_column(name, prop_col)?;
    }
    if include_geoms {
        let mut geoms: Vec<Option<Vec<u8>>> = Vec::with_capacity(rows);
        for r in 0..rows {
            match table.geometry(r) {
                Some(gj) => geoms.push(Some(geojson_str_to_wkb(gj)?)),
                None => geoms.push(None),
            }
        }
        out.push_geometry("geom", geoms)?;
    }
    for (name, values) in table.columns {
        out.push_stats_f64(&name, values)?;
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub fn run_zonal_stats_table(
    zones: String,
    raster_raw: String,
    stats_csv: Option<String>,
    bands_csv: Option<String>,
    include_raw: Option<String>,
    layer: Option<String>,
    crs: Option<String>,
    raster_crs: Option<String>,
    reproject: bool,
    nodata: Option<f64>,
    weights_raw: Option<String>,
    invalid: Option<String>,
    threads: Option<usize>,
    names_csv: Option<String>,
    geometries: bool,
    header_cache_dir: Option<&str>,
    allow_http: bool,
) -> Result<SkdTable> {
    let rasters = parse_raster_list_with_opts(&raster_raw, header_cache_dir, allow_http)?;
    let mut job = ZonalStats::new(zones, rasters);
    job.reproject = reproject;
    job.geometries = geometries;

    if let Some(csv) = stats_csv {
        let stats = split_csv(&csv);
        ensure!(
            !stats.is_empty(),
            "stats must contain at least one statistic"
        );
        job.statistics = stats;
    }
    if let Some(csv) = bands_csv {
        let mut bands = Vec::new();
        for tok in split_csv(&csv) {
            let b: usize = tok
                .parse()
                .with_context(|| format!("invalid 1-based band number '{tok}'"))?;
            ensure!(b >= 1, "band numbers are 1-based (got {b})");
            bands.push(b);
        }
        job.bands = bands;
    }
    if let Some(inc) = include_raw {
        let trimmed = inc.trim();
        if trimmed == "*" || trimmed.eq_ignore_ascii_case("all") {
            job.include = Include::Everything;
        } else if !trimmed.is_empty() {
            job.include = Include::These(split_csv(trimmed));
        }
    }
    if let Some(ly) = layer.filter(|s| !s.trim().is_empty()) {
        job.layer = Some(ly);
    }
    if let Some(c) = crs.filter(|s| !s.trim().is_empty()) {
        job.crs = Some(c);
    }
    if let Some(rc) = raster_crs.filter(|s| !s.trim().is_empty()) {
        job.raster_crs = Some(rc);
    }
    if let Some(nd) = nodata {
        job.nodata = vec![nd];
    }
    if let Some(w) = weights_raw {
        let trimmed = w.trim();
        if trimmed.eq_ignore_ascii_case("area") {
            job.weights = Some(Weights::Area);
        } else if let Ok(band_num) = trimmed.parse::<usize>() {
            ensure!(band_num >= 1, "weight band number must be >= 1");
            job.weights = Some(Weights::Band(band_num));
        } else if !trimmed.is_empty() {
            job.weights = Some(Weights::Raster(Value::String(trimmed.to_owned()), None));
        }
    }
    if let Some(inv) = invalid.filter(|s| !s.trim().is_empty()) {
        job.invalid = inv;
    }
    if let Some(t) = threads {
        ensure!(t >= 1, "threads must be >= 1");
        job.threads = Some(t);
    }
    if let Some(nc) = names_csv {
        let names = split_csv(&nc);
        if !names.is_empty() {
            job.names = names;
        }
    }

    let cancel = AtomicBool::new(false);
    let table = job.run(&cancel)?;
    convert_zonal_table(table, geometries)
}

/* ============================================================================
 * skarve_prepare_zones(zones, raster, output_plan, ...)
 * ============================================================================ */

#[allow(clippy::too_many_arguments)]
pub fn run_prepare_zones(
    zones_path: String,
    raster_path: String,
    output_plan: String,
    include_raw: Option<String>,
    layer: Option<String>,
    crs: Option<String>,
    reproject: bool,
    invalid: Option<String>,
    threads: Option<usize>,
    header_cache_dir: Option<&str>,
    allow_http: bool,
) -> Result<SkdTable> {
    let mut engine = Skarve::new();
    let r_spec = build_source_spec(&raster_path, header_cache_dir, allow_http);
    let r_meta = engine.request(json!({
        "op": "register_source",
        "id": "r0",
        "spec": r_spec,
    }))?;
    let raster_crs = r_meta["metadata"]["grid"]["crs"]
        .as_str()
        .unwrap_or("")
        .to_owned();

    let wanted_include = match include_raw.as_deref().map(str::trim) {
        None | Some("") => Include::Nothing,
        Some("*") | Some("all") | Some("ALL") => Include::Everything,
        Some(csv) => Include::These(split_csv(csv)),
    };

    let (wkb_bytes, wkb_offsets, detected_crs, columns_json) = load_zones_for_plan(
        &mut engine,
        &zones_path,
        &r_spec,
        layer.as_deref(),
        &wanted_include,
        crs.as_deref(),
        reproject,
        invalid.as_deref(),
        threads,
    )?;

    let effective_crs = crs
        .filter(|s| !s.trim().is_empty())
        .or(detected_crs)
        .unwrap_or(raster_crs);

    let mut prep_req = json!({
        "id": "plan0",
        "raster": "r0",
        "crs": effective_crs,
        "reproject": reproject,
        "invalid": invalid.unwrap_or_else(|| "error".to_owned()),
        "columns": columns_json,
    });
    if let Some(t) = threads {
        ensure!(t >= 1, "threads must be >= 1");
        prep_req["threads"] = json!(t);
    }

    let info = engine.prepare_zones(prep_req, Some((&wkb_bytes, &wkb_offsets)))?;
    let saved = engine.save_zonal_plan("plan0", &output_plan)?;

    let mut tbl = SkdTable::new(1);
    tbl.push_str("plan_path", vec![Some(output_plan)])?;
    tbl.push_i64("zones", vec![info["rows"].as_u64().map(|v| v as i64)])?;
    tbl.push_i64(
        "touching",
        vec![info["touching"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64("tiles", vec![info["tiles"].as_u64().map(|v| v as i64)])?;
    tbl.push_i64("bytes", vec![saved["bytes"].as_u64().map(|v| v as i64)])?;
    tbl.push_str("blake3", vec![saved["blake3"].as_str().map(str::to_owned)])?;
    tbl.push_f64("build_ms", vec![info["build_ms"].as_f64()])?;
    tbl.push_f64("write_ms", vec![saved["write_ms"].as_f64()])?;
    Ok(tbl)
}

#[allow(clippy::too_many_arguments)]
fn load_zones_for_plan(
    engine: &mut Skarve,
    zones_path: &str,
    raster_spec: &Value,
    layer: Option<&str>,
    include: &Include,
    crs: Option<&str>,
    reproject: bool,
    invalid: Option<&str>,
    threads: Option<usize>,
) -> Result<(Vec<u8>, Vec<i64>, Option<String>, Vec<Value>)> {
    let lower = zones_path.to_ascii_lowercase();
    if (lower.ends_with(".parquet") || lower.ends_with(".geoparquet")) && layer.is_none() {
        let cols_opt = match include {
            Include::Nothing => Some(Vec::new()),
            Include::Everything => None,
            Include::These(v) => Some(v.clone()),
        };
        let spec = raster_engine::vector_query::VectorQuerySpec {
            source: zones_path.to_owned(),
            columns: cols_opt,
            include_geometry: true,
            crs: crs.map(str::to_owned),
            ..Default::default()
        };
        let res = engine.query_geoparquet(&spec)?;
        let geom_col_name = res.metrics.geometry_column.clone();
        let detected_crs = if res.metrics.dataset_crs.is_empty() {
            None
        } else {
            Some(res.metrics.dataset_crs.clone())
        };
        let (wkb_bytes, wkb_offsets, attr_cols) =
            crate::geoparquet_ops::extract_wkb_and_json_columns(&res, &geom_col_name)?;
        return Ok((wkb_bytes, wkb_offsets, detected_crs, attr_cols));
    }

    // Universal path supporting GeoJSON, GeoPackage, Shapefile, FlatGeobuf, ZIP, etc.
    let mut job = ZonalStats::new(zones_path, [raster_spec.clone()]);
    job.statistics = vec!["count".to_owned()];
    job.include = include.clone();
    job.layer = layer.map(str::to_owned);
    job.crs = crs.map(str::to_owned);
    job.reproject = reproject;
    job.geometries = true;
    if let Some(inv) = invalid {
        job.invalid = inv.to_owned();
    }
    job.threads = threads;
    let cancel = AtomicBool::new(false);
    let table = job.run(&cancel)?;

    let mut wkb_bytes = Vec::new();
    let mut wkb_offsets = Vec::with_capacity(table.rows + 1);
    wkb_offsets.push(0i64);
    for r in 0..table.rows {
        if let Some(gj) = table.geometry(r) {
            let wkb = geojson_str_to_wkb(gj)?;
            wkb_bytes.extend_from_slice(&wkb);
        }
        wkb_offsets.push(wkb_bytes.len() as i64);
    }

    let mut cols_json = Vec::with_capacity(table.properties.len());
    for (name, jcol) in &table.properties {
        let mut vals = Vec::with_capacity(table.rows);
        for item in jcol.iter() {
            match item {
                None => vals.push(Value::Null),
                Some(txt) => {
                    let v = serde_json::from_str::<Value>(txt)
                        .unwrap_or_else(|_| Value::String(txt.to_owned()));
                    vals.push(v);
                }
            }
        }
        cols_json.push(json!({
            "name": name,
            "values": vals,
        }));
    }

    Ok((wkb_bytes, wkb_offsets, table.crs, cols_json))
}

/* ============================================================================
 * skarve_apply_plan(plan_path, raster, ...)
 * ============================================================================ */

#[allow(clippy::too_many_arguments)]
pub fn run_apply_plan(
    plan_path: String,
    raster_raw: String,
    stats_csv: Option<String>,
    bands_csv: Option<String>,
    weights_raw: Option<String>,
    nodata: Option<f64>,
    raster_crs: Option<String>,
    names_csv: Option<String>,
    threads: Option<usize>,
    max_bytes: Option<usize>,
    header_cache_dir: Option<&str>,
    allow_http: bool,
) -> Result<SkdTable> {
    let mut engine = Skarve::new();

    // Load persisted SKZP v2 plan with full lossless integer column hydration.
    let mut load_req = json!({
        "op": "load_zonal_plan",
        "id": "plan0",
        "path": plan_path,
        "exact_integers": false,
    });
    if let Some(mb) = max_bytes {
        load_req["max_bytes"] = json!(mb);
    }
    let plan_info = engine.request(load_req)?;

    let rasters_specs = parse_raster_list_with_opts(&raster_raw, header_cache_dir, allow_http)?;
    let custom_names = names_csv.map(|c| split_csv(&c)).unwrap_or_default();
    if !custom_names.is_empty() {
        ensure!(
            custom_names.len() == rasters_specs.len(),
            "names count ({}) must match raster count ({})",
            custom_names.len(),
            rasters_specs.len()
        );
    }
    let have_names = rasters_specs.len() > 1 || !custom_names.is_empty();

    let mut req_rasters = Vec::with_capacity(rasters_specs.len());
    for (i, rspec) in rasters_specs.iter().enumerate() {
        let id = format!("r{i}");
        let spec_obj = match rspec {
            Value::String(loc) => json!({ "location": loc }),
            other => other.clone(),
        };
        engine.request(json!({
            "op": "register_source",
            "id": id,
            "spec": spec_obj,
        }))?;
        let name = if have_names {
            if let Some(n) = custom_names.get(i) {
                Value::String(n.clone())
            } else {
                let loc = rspec
                    .as_str()
                    .or_else(|| rspec["location"].as_str())
                    .unwrap_or("raster");
                let nr = engine
                    .request(json!({ "op": "raster_name", "location": loc }))
                    .ok()
                    .and_then(|v| v["name"].as_str().map(str::to_owned))
                    .unwrap_or_else(|| format!("raster_{}", i + 1));
                Value::String(nr)
            }
        } else {
            Value::Null
        };
        req_rasters.push(json!({ "source": id, "name": name }));
    }

    let statistics = match stats_csv {
        Some(csv) => {
            let s = split_csv(&csv);
            ensure!(!s.is_empty(), "stats must contain at least one statistic");
            s
        }
        None => vec![
            "count".to_owned(),
            "min".to_owned(),
            "max".to_owned(),
            "mean".to_owned(),
        ],
    };

    let mut req = json!({
        "plan": "plan0",
        "rasters": req_rasters,
        "statistics": statistics,
    });

    if let Some(csv) = bands_csv {
        let mut bands = Vec::new();
        for tok in split_csv(&csv) {
            let b: usize = tok
                .parse()
                .with_context(|| format!("invalid 1-based band number '{tok}'"))?;
            ensure!(b >= 1, "band numbers are 1-based (got {b})");
            bands.push(b);
        }
        req["bands"] = json!(bands);
    }

    if let Some(w) = weights_raw {
        let trimmed = w.trim();
        if trimmed.eq_ignore_ascii_case("area") {
            req["weights"] = json!("area");
        } else if let Ok(band_num) = trimmed.parse::<usize>() {
            ensure!(band_num >= 1, "weight band number must be >= 1");
            req["weights"] = json!(band_num);
        } else if !trimmed.is_empty() {
            engine.request(json!({
                "op": "register_source",
                "id": "w0",
                "spec": { "location": trimmed },
            }))?;
            req["weights"] = json!({ "source": "w0" });
        }
    }

    if let Some(nd) = nodata {
        if nd.is_finite() {
            req["nodata"] = json!([nd]);
        }
    }
    if let Some(rc) = raster_crs.filter(|s| !s.trim().is_empty()) {
        req["raster_crs"] = json!(rc);
    }
    if let Some(t) = threads {
        ensure!(t >= 1, "threads must be >= 1");
        req["threads"] = json!(t);
    }

    let result = engine.zonal_stats_plan(req)?;
    let rows = result.rows;

    let mut out = SkdTable::new(rows);
    out.push_row_index("zone_index")?;

    // Hydrate persisted feature columns from the SKZP v2 plan.
    if let Some(cols) = plan_info["columns"].as_array() {
        for col in cols {
            let cname = col["name"].as_str().unwrap_or("col");
            let vals = col["values"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if vals.len() != rows {
                bail!(
                    "corrupt zonal plan column '{cname}': length {} != rows {rows}",
                    vals.len()
                );
            }
            out.push_json_values(cname, vals)?;
        }
    }

    for (name, values) in result.columns {
        out.push_stats_f64(&name, values)?;
    }
    Ok(out)
}
