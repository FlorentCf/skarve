//! Optional DuckDB loadable extension for Skarve (`skarve.duckdb_extension`).
//!
//! Exposes Skarve's exact fractional-coverage raster engine directly inside DuckDB SQL
//! over DuckDB's stable C Extension API (`v1.5.6`, compatible with DuckDB 1.5.6 and 2.0.x)
//! without adding DuckDB as a dependency to Skarve core.

use anyhow::{Context, Result, anyhow, bail, ensure};
use raster_engine::{
    Handle, Include, JsonColumn, Skarve, Weights, ZonalStats, ZonalTable,
    arrow_abi::{ArrowArray, ArrowSchema},
    re_call, re_drop, re_free_string, re_new, re_zonal_stats,
};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    sync::{Arc, atomic::AtomicBool},
};

const SKARVE_DUCKDB_VERSION: &CStr =
    c"skarve 0.6.0 (duckdb extension v0.1.0, c_api v1.5.6, zero-gdal)";

const SKD_COL_BIGINT: u32 = 0;
const SKD_COL_DOUBLE: u32 = 1;
const SKD_COL_BOOLEAN: u32 = 2;
const SKD_COL_VARCHAR: u32 = 3;

unsafe extern "C" {
    fn skarve_duckdb_init_c_api(info: *mut c_void, access: *mut c_void) -> bool;
}

/// Exported DuckDB C Extension API (`C_STRUCT`) entry point (`<extension>_init_c_api`).
///
/// # Safety
/// Called by DuckDB's extension loader with valid `duckdb_extension_info` and
/// `duckdb_extension_access` pointers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skarve_init_c_api(info: *mut c_void, access: *mut c_void) -> bool {
    catch_unwind(AssertUnwindSafe(|| unsafe {
        skarve_duckdb_init_c_api(info, access)
    }))
    .unwrap_or(false)
}

fn set_err(err_out: *mut *mut c_char, msg: impl Into<String>) {
    if err_out.is_null() {
        return;
    }
    let clean = msg.into().replace('\0', " ");
    if let Ok(cs) = CString::new(clean) {
        unsafe {
            *err_out = cs.into_raw();
        }
    }
}

unsafe fn opt_cstr(ptr: *const c_char) -> Result<Option<String>> {
    if ptr.is_null() {
        return Ok(None);
    }
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .context("argument is not valid UTF-8")?;
    Ok(Some(s.to_owned()))
}

unsafe fn req_cstr(ptr: *const c_char, name: &str) -> Result<String> {
    unsafe { opt_cstr(ptr)? }.ok_or_else(|| anyhow!("{name} must not be null"))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { CString::from_raw(ptr) });
        }));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn skd_version_str() -> *const c_char {
    SKARVE_DUCKDB_VERSION.as_ptr()
}

/* ============================================================================
 * 1. skarve_raster_info(raster VARCHAR)
 * ============================================================================ */

pub struct SkdRasterInfo {
    rows: Vec<RasterInfoRow>,
}

struct RasterInfoRow {
    location: String,
    format: String,
    width: i64,
    height: i64,
    band_count: i64,
    crs: String,
    pixel_width: f64,
    pixel_height: f64,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
    band: i64,
    scalar_type: String,
    nodata: Option<f64>,
    scale: f64,
    offset: f64,
    unit: Option<String>,
    description: Option<String>,
}

fn build_raster_info(location: &str) -> Result<SkdRasterInfo> {
    let mut engine = Skarve::new();
    let mut source = engine.infuse(location)?;
    let info = source.inspect()?;
    let meta = &info["metadata"];
    let grid = &meta["grid"];
    let width = grid["width"].as_u64().context("missing grid.width")? as i64;
    let height = grid["height"].as_u64().context("missing grid.height")? as i64;
    let crs = grid["crs"].as_str().unwrap_or("").to_owned();
    let tf = grid["transform"]
        .as_array()
        .filter(|a| a.len() == 6)
        .context("missing 6-element grid.transform")?;
    let t: [f64; 6] = [
        tf[0].as_f64().unwrap_or(0.0),
        tf[1].as_f64().unwrap_or(0.0),
        tf[2].as_f64().unwrap_or(0.0),
        tf[3].as_f64().unwrap_or(0.0),
        tf[4].as_f64().unwrap_or(0.0),
        tf[5].as_f64().unwrap_or(0.0),
    ];
    let w_f = width as f64;
    let h_f = height as f64;
    let corners = [
        (t[0], t[3]),
        (t[0] + t[1] * w_f, t[3] + t[4] * w_f),
        (t[0] + t[2] * h_f, t[3] + t[5] * h_f),
        (
            t[0] + t[1] * w_f + t[2] * h_f,
            t[3] + t[4] * w_f + t[5] * h_f,
        ),
    ];
    let min_x = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
    let max_x = corners
        .iter()
        .map(|c| c.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
    let max_y = corners
        .iter()
        .map(|c| c.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let pixel_width = t[1].hypot(t[4]);
    let pixel_height = t[2].hypot(t[5]);

    let format = info["diagnostics"]["format"]
        .as_str()
        .or_else(|| info["identity"]["format"].as_str())
        .or_else(|| info["access_layout"]["format"].as_str())
        .unwrap_or("native")
        .to_owned();

    let bands = meta["bands"].as_array().context("missing metadata.bands")?;
    let raw_bands = info["rawMetadata"]["bands"].as_array();
    let band_count = bands.len() as i64;
    let mut rows = Vec::with_capacity(bands.len());

    for (idx, b) in bands.iter().enumerate() {
        let description = raw_bands
            .and_then(|rb| rb.get(idx))
            .and_then(|v| v["description"].as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        rows.push(RasterInfoRow {
            location: location.to_owned(),
            format: format.clone(),
            width,
            height,
            band_count,
            crs: crs.clone(),
            pixel_width,
            pixel_height,
            min_x,
            min_y,
            max_x,
            max_y,
            band: (idx + 1) as i64,
            scalar_type: b["data_type"].as_str().unwrap_or("unknown").to_owned(),
            nodata: b["nodata"].as_f64(),
            scale: b["scale"].as_f64().unwrap_or(1.0),
            offset: b["offset"].as_f64().unwrap_or(0.0),
            unit: b["unit"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
            description,
        });
    }
    Ok(SkdRasterInfo { rows })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_bind(
    raster: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut SkdRasterInfo {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let loc = unsafe { req_cstr(raster, "raster")? };
        build_raster_info(&loc)
    }));
    match res {
        Ok(Ok(info)) => Box::into_raw(Box::new(info)),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_raster_info");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_free(info: *mut SkdRasterInfo) {
    if !info.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(info) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_rows(info: *const SkdRasterInfo) -> usize {
    if info.is_null() {
        return 0;
    }
    unsafe { &*info }.rows.len()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_cell_str(
    info: *const SkdRasterInfo,
    row: usize,
    col: usize,
    ptr_out: *mut *const c_char,
    len_out: *mut usize,
) -> bool {
    let Some(r) = (unsafe { info.as_ref() }).and_then(|t| t.rows.get(row)) else {
        return false;
    };
    let s: Option<&str> = match col {
        0 => Some(&r.location),
        1 => Some(&r.format),
        5 => Some(&r.crs),
        13 => Some(&r.scalar_type),
        17 => r.unit.as_deref(),
        18 => r.description.as_deref(),
        _ => None,
    };
    let Some(s) = s else {
        return false;
    };
    unsafe {
        *ptr_out = s.as_ptr().cast::<c_char>();
        *len_out = s.len();
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_cell_i64(
    info: *const SkdRasterInfo,
    row: usize,
    col: usize,
    val_out: *mut i64,
) -> bool {
    let Some(r) = (unsafe { info.as_ref() }).and_then(|t| t.rows.get(row)) else {
        return false;
    };
    let v = match col {
        2 => r.width,
        3 => r.height,
        4 => r.band_count,
        12 => r.band,
        _ => return false,
    };
    unsafe {
        *val_out = v;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_cell_f64(
    info: *const SkdRasterInfo,
    row: usize,
    col: usize,
    val_out: *mut f64,
) -> bool {
    let Some(r) = (unsafe { info.as_ref() }).and_then(|t| t.rows.get(row)) else {
        return false;
    };
    let v = match col {
        6 => Some(r.pixel_width),
        7 => Some(r.pixel_height),
        8 => Some(r.min_x),
        9 => Some(r.min_y),
        10 => Some(r.max_x),
        11 => Some(r.max_y),
        14 => r.nodata,
        15 => Some(r.scale),
        16 => Some(r.offset),
        _ => None,
    };
    let Some(v) = v.filter(|x| !x.is_nan()) else {
        return false;
    };
    unsafe {
        *val_out = v;
    }
    true
}

/* ============================================================================
 * 2. skarve_zonal_stats(zones VARCHAR, raster VARCHAR, named params...)
 * ============================================================================ */

#[repr(C)]
pub struct SkdZonalStatsParams {
    pub zones: *const c_char,
    pub raster: *const c_char,
    pub stats: *const c_char,
    pub bands: *const c_char,
    pub include: *const c_char,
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
}

enum TypedColumn {
    ZoneIndex(usize),
    BigInt(Vec<Option<i64>>),
    Double(Vec<Option<f64>>),
    Bool(Vec<Option<bool>>),
    Varchar(Vec<Option<String>>),
    StatsF64(Vec<f64>),
}

struct OutputColumn {
    name: CString,
    kind: u32,
    data: TypedColumn,
}

pub struct SkdZonalTable {
    rows: usize,
    columns: Vec<OutputColumn>,
}

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

fn json_col_to_typed(col: &JsonColumn) -> (u32, TypedColumn) {
    let mut parsed: Vec<Option<Value>> = Vec::with_capacity(col.len());
    let mut saw_bool = false;
    let mut saw_int = false;
    let mut saw_float = false;
    let mut saw_other = false;

    for item in col.iter() {
        match item {
            None => parsed.push(None),
            Some(txt) => match serde_json::from_str::<Value>(txt) {
                Ok(Value::Null) => parsed.push(None),
                Ok(v @ Value::Bool(_)) => {
                    saw_bool = true;
                    parsed.push(Some(v));
                }
                Ok(Value::Number(n)) => {
                    if n.is_i64() {
                        saw_int = true;
                    } else {
                        saw_float = true;
                    }
                    parsed.push(Some(Value::Number(n)));
                }
                Ok(v) => {
                    saw_other = true;
                    parsed.push(Some(v));
                }
                Err(_) => {
                    saw_other = true;
                    parsed.push(Some(Value::String(txt.to_owned())));
                }
            },
        }
    }

    if saw_bool && !saw_int && !saw_float && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_bool()))
            .collect();
        return (SKD_COL_BOOLEAN, TypedColumn::Bool(out));
    }
    if saw_int && !saw_float && !saw_bool && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_i64()))
            .collect();
        return (SKD_COL_BIGINT, TypedColumn::BigInt(out));
    }
    if (saw_int || saw_float) && !saw_bool && !saw_other {
        let out = parsed
            .into_iter()
            .map(|o| o.and_then(|v| v.as_f64()).filter(|x| !x.is_nan()))
            .collect();
        return (SKD_COL_DOUBLE, TypedColumn::Double(out));
    }
    let out = parsed
        .into_iter()
        .map(|o| {
            o.map(|v| match v {
                Value::String(s) => s,
                other => other.to_string(),
            })
        })
        .collect();
    (SKD_COL_VARCHAR, TypedColumn::Varchar(out))
}

fn convert_zonal_table(table: ZonalTable) -> Result<SkdZonalTable> {
    let rows = table.rows;
    let mut columns = Vec::with_capacity(1 + table.properties.len() + table.columns.len());
    columns.push(OutputColumn {
        name: CString::new("zone_index")?,
        kind: SKD_COL_BIGINT,
        data: TypedColumn::ZoneIndex(rows),
    });
    for (name, prop_col) in table.properties {
        let (kind, data) = json_col_to_typed(&prop_col);
        columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind,
            data,
        });
    }
    for (name, values) in table.columns {
        columns.push(OutputColumn {
            name: CString::new(name.replace('\0', "_"))?,
            kind: SKD_COL_DOUBLE,
            data: TypedColumn::StatsF64(values),
        });
    }
    Ok(SkdZonalTable { rows, columns })
}

fn run_zonal_stats_table(params: &SkdZonalStatsParams) -> Result<SkdZonalTable> {
    let zones = unsafe { req_cstr(params.zones, "zones")? };
    let raster = unsafe { req_cstr(params.raster, "raster")? };

    let mut job = ZonalStats::new(zones, [Value::String(raster)]);
    if let Some(stats_csv) = unsafe { opt_cstr(params.stats)? } {
        let stats = split_csv(&stats_csv);
        ensure!(
            !stats.is_empty(),
            "stats must contain at least one statistic"
        );
        job.statistics = stats;
    }
    if let Some(bands_csv) = unsafe { opt_cstr(params.bands)? } {
        let mut bands = Vec::new();
        for tok in split_csv(&bands_csv) {
            let b: usize = tok
                .parse()
                .with_context(|| format!("invalid 1-based band number '{tok}'"))?;
            ensure!(b >= 1, "band numbers are 1-based (got {b})");
            bands.push(b);
        }
        job.bands = bands;
    }
    if let Some(inc) = unsafe { opt_cstr(params.include)? } {
        let trimmed = inc.trim();
        if trimmed == "*" || trimmed.eq_ignore_ascii_case("all") {
            job.include = Include::Everything;
        } else if !trimmed.is_empty() {
            job.include = Include::These(split_csv(trimmed));
        }
    }
    if let Some(crs) = unsafe { opt_cstr(params.crs)? } {
        if !crs.trim().is_empty() {
            job.crs = Some(crs);
        }
    }
    if let Some(rcrs) = unsafe { opt_cstr(params.raster_crs)? } {
        if !rcrs.trim().is_empty() {
            job.raster_crs = Some(rcrs);
        }
    }
    if params.has_reproject {
        job.reproject = params.reproject;
    }
    if params.has_nodata {
        job.nodata = vec![params.nodata];
    }
    if let Some(w) = unsafe { opt_cstr(params.weights)? } {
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
    if let Some(inv) = unsafe { opt_cstr(params.invalid)? } {
        if !inv.trim().is_empty() {
            job.invalid = inv;
        }
    }
    if params.has_threads {
        ensure!(params.threads >= 1, "threads must be >= 1");
        job.threads = Some(params.threads as usize);
    }

    let cancel = AtomicBool::new(false);
    let table = job.run(&cancel)?;
    convert_zonal_table(table)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_bind(
    params: *const SkdZonalStatsParams,
    err_out: *mut *mut c_char,
) -> *mut SkdZonalTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { params.as_ref() }.context("null params")?;
        run_zonal_stats_table(p)
    }));
    match res {
        Ok(Ok(table)) => Box::into_raw(Box::new(table)),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_zonal_stats");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_free(table: *mut SkdZonalTable) {
    if !table.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(table) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_rows(table: *const SkdZonalTable) -> usize {
    unsafe { table.as_ref() }.map_or(0, |t| t.rows)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_cols(table: *const SkdZonalTable) -> usize {
    unsafe { table.as_ref() }.map_or(0, |t| t.columns.len())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_col_name(
    table: *const SkdZonalTable,
    col: usize,
) -> *const c_char {
    unsafe { table.as_ref() }
        .and_then(|t| t.columns.get(col))
        .map_or(ptr::null(), |c| c.name.as_ptr())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_col_kind(table: *const SkdZonalTable, col: usize) -> u32 {
    unsafe { table.as_ref() }
        .and_then(|t| t.columns.get(col))
        .map_or(SKD_COL_DOUBLE, |c| c.kind)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_cell_i64(
    table: *const SkdZonalTable,
    row: usize,
    col: usize,
    val_out: *mut i64,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let val = match &c.data {
        TypedColumn::ZoneIndex(rows) if row < *rows => Some(row as i64),
        TypedColumn::BigInt(v) => v.get(row).copied().flatten(),
        _ => None,
    };
    let Some(v) = val else { return false };
    unsafe {
        *val_out = v;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_cell_f64(
    table: *const SkdZonalTable,
    row: usize,
    col: usize,
    val_out: *mut f64,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let val = match &c.data {
        TypedColumn::Double(v) => v.get(row).copied().flatten(),
        TypedColumn::StatsF64(v) => v.get(row).copied().filter(|x| !x.is_nan()),
        _ => None,
    };
    let Some(v) = val else { return false };
    unsafe {
        *val_out = v;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_cell_bool(
    table: *const SkdZonalTable,
    row: usize,
    col: usize,
    val_out: *mut bool,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let TypedColumn::Bool(v) = &c.data else {
        return false;
    };
    let Some(b) = v.get(row).copied().flatten() else {
        return false;
    };
    unsafe {
        *val_out = b;
    }
    true
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_cell_str(
    table: *const SkdZonalTable,
    row: usize,
    col: usize,
    ptr_out: *mut *const c_char,
    len_out: *mut usize,
) -> bool {
    let Some(c) = (unsafe { table.as_ref() }).and_then(|t| t.columns.get(col)) else {
        return false;
    };
    let TypedColumn::Varchar(v) = &c.data else {
        return false;
    };
    let Some(s) = v.get(row).and_then(|o| o.as_deref()) else {
        return false;
    };
    unsafe {
        *ptr_out = s.as_ptr().cast::<c_char>();
        *len_out = s.len();
    }
    true
}

/* ============================================================================
 * 3. Vectorized scalar functions: skarve_zonal & skarve_zonal_json
 * ============================================================================ */

const STRUCT_STATS: [&str; 6] = ["count", "coverage", "sum", "mean", "min", "max"];

pub struct SkdScalarBind {
    raster: String,
    crs: Option<String>,
    reproject: bool,
    band: usize, // 1-based
    stats: Vec<String>,
}

pub struct SkdScalarState {
    bind: Arc<SkdScalarBind>,
    handle: *mut Handle,
    request_json: CString,
}

impl Drop for SkdScalarState {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { re_drop(self.handle) };
            self.handle = ptr::null_mut();
        }
    }
}

fn call_envelope(handle: *mut Handle, payload: &Value) -> Result<Value> {
    let encoded = CString::new(serde_json::to_string(payload)?)?;
    let raw = unsafe { re_call(handle, encoded.as_ptr()) };
    ensure!(!raw.is_null(), "re_call returned null");
    let txt = unsafe { CStr::from_ptr(raw) }.to_str()?.to_owned();
    unsafe { re_free_string(raw) };
    let env: Value = serde_json::from_str(&txt)?;
    if env["ok"] != Value::Bool(true) {
        bail!(
            "{}",
            env["error"].as_str().unwrap_or("skarve native call failed")
        );
    }
    Ok(env["result"].clone())
}

fn normalize_crs_token(crs: &str) -> String {
    let trimmed = crs.trim();
    if trimmed.eq_ignore_ascii_case("OGC:CRS84") || trimmed.eq_ignore_ascii_case("CRS84") {
        return "EPSG:4326".to_owned();
    }
    trimmed.to_owned()
}

fn crs_strings_conflict(a: &str, b: &str) -> bool {
    let na = normalize_crs_token(a);
    let nb = normalize_crs_token(b);
    if na.eq_ignore_ascii_case(&nb) {
        return false;
    }
    // Check if PROJJSON carries an authority id matching the other token (e.g. EPSG:4326 / OGC:CRS84)
    let extract_auth = |s: &str| -> Option<String> {
        let v: Value = serde_json::from_str(s).ok()?;
        let id = v.get("id")?;
        let auth = id.get("authority")?.as_str()?;
        let code = id.get("code").and_then(|c| {
            c.as_str()
                .map(str::to_owned)
                .or_else(|| c.as_i64().map(|n| n.to_string()))
        })?;
        Some(normalize_crs_token(&format!("{auth}:{code}")))
    };
    let aa = extract_auth(a).unwrap_or(na);
    let ab = extract_auth(b).unwrap_or(nb);
    !aa.eq_ignore_ascii_case(&ab)
}

fn build_scalar_bind(
    raster: &str,
    geom_crs: Option<String>,
    explicit_crs: Option<String>,
    has_reproject: bool,
    reproject: bool,
    has_band: bool,
    band: i64,
    stats_csv: Option<String>,
) -> Result<Arc<SkdScalarBind>> {
    let geom_crs = geom_crs.and_then(|s| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_owned())
        }
    });
    let explicit_crs = explicit_crs.and_then(|s| {
        let t = s.trim();
        if t.is_empty() {
            None
        } else {
            Some(t.to_owned())
        }
    });

    let effective_crs = match (geom_crs, explicit_crs) {
        (Some(gc), Some(ec)) => {
            if crs_strings_conflict(&gc, &ec) {
                bail!(
                    "conflicting CRS definitions: GEOMETRY column declares '{}' while explicit crs argument declares '{}'",
                    gc,
                    ec
                );
            }
            Some(ec)
        }
        (Some(gc), None) => Some(gc),
        (None, Some(ec)) => Some(ec),
        (None, None) => None,
    };

    let band_1based = if has_band {
        ensure!(band >= 1, "band is 1-based and must be >= 1 (got {band})");
        band as usize
    } else {
        1usize
    };

    let stats = match stats_csv {
        Some(csv) => {
            let parsed = split_csv(&csv);
            ensure!(
                !parsed.is_empty(),
                "stats must specify at least one statistic"
            );
            parsed
        }
        None => STRUCT_STATS.iter().map(|s| (*s).to_owned()).collect(),
    };

    // Fail fast at SQL bind time: verify raster opens and band is in bounds.
    let mut engine = Skarve::new();
    let mut source = engine.infuse(raster)?;
    let info = source.inspect()?;
    let band_count = info["metadata"]["bands"].as_array().map_or(0, Vec::len);
    ensure!(
        band_1based <= band_count,
        "band {band_1based} out of range for raster with {band_count} band(s)"
    );

    Ok(Arc::new(SkdScalarBind {
        raster: raster.to_owned(),
        crs: effective_crs,
        reproject: if has_reproject { reproject } else { false },
        band: band_1based,
        stats,
    }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_bind(
    raster: *const c_char,
    geom_crs: *const c_char,
    explicit_crs: *const c_char,
    has_reproject: bool,
    reproject: bool,
    has_band: bool,
    band: i64,
    stats_csv: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut SkdScalarBind {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let r = unsafe { req_cstr(raster, "raster")? };
        let gc = unsafe { opt_cstr(geom_crs)? };
        let ec = unsafe { opt_cstr(explicit_crs)? };
        let sc = unsafe { opt_cstr(stats_csv)? };
        build_scalar_bind(&r, gc, ec, has_reproject, reproject, has_band, band, sc)
    }));
    match res {
        Ok(Ok(arc)) => Arc::into_raw(arc) as *mut SkdScalarBind,
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve scalar bind");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_bind_copy(data: *mut c_void) -> *mut c_void {
    if data.is_null() {
        return ptr::null_mut();
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        Arc::increment_strong_count(data as *const SkdScalarBind);
    }));
    data
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_bind_free(data: *mut c_void) {
    if !data.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Arc::from_raw(data as *const SkdScalarBind) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_init(
    bind_ptr: *const SkdScalarBind,
    err_out: *mut *mut c_char,
) -> *mut SkdScalarState {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<SkdScalarState> {
        ensure!(!bind_ptr.is_null(), "null scalar bind data");
        unsafe { Arc::increment_strong_count(bind_ptr) };
        let bind = unsafe { Arc::from_raw(bind_ptr) };

        let handle = re_new();
        ensure!(
            !handle.is_null(),
            "failed to allocate Skarve session handle"
        );

        let reg = call_envelope(
            handle,
            &json!({
                "op": "register_source",
                "id": "r0",
                "spec": { "location": bind.raster }
            }),
        );
        if let Err(e) = reg {
            unsafe { re_drop(handle) };
            return Err(e);
        }

        let mut req = json!({
            "rasters": [{"source": "r0"}],
            "bands": [bind.band],
            "statistics": bind.stats,
            "reproject": bind.reproject,
            "threads": 1,
        });
        if let Some(ref crs) = bind.crs {
            req["crs"] = Value::String(crs.clone());
        }
        let request_json = CString::new(serde_json::to_string(&req)?)?;

        Ok(SkdScalarState {
            bind,
            handle,
            request_json,
        })
    }));
    match res {
        Ok(Ok(state)) => Box::into_raw(Box::new(state)),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve scalar init");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_state_free(state: *mut c_void) {
    if !state.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(state as *mut SkdScalarState) });
        }));
    }
}

struct OwnedArrowPair {
    array: ArrowArray,
    schema: ArrowSchema,
}

impl OwnedArrowPair {
    fn empty() -> Self {
        Self {
            array: unsafe { std::mem::zeroed() },
            schema: unsafe { std::mem::zeroed() },
        }
    }
}

impl Drop for OwnedArrowPair {
    fn drop(&mut self) {
        if let Some(rel) = self.array.release {
            unsafe { rel(&mut self.array) };
        }
        if let Some(rel) = self.schema.release {
            unsafe { rel(&mut self.schema) };
        }
    }
}

/// Evaluate one vectorized DuckDB chunk of WKB polygons through `re_zonal_stats`
/// using the thread-local persistent Skarve handle + open `WindowSource` + `TileCache`.
fn eval_chunk_arrow(
    state: &mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
) -> Result<Option<OwnedArrowPair>> {
    let mut offsets: Vec<i64> = Vec::with_capacity(count + 1);
    offsets.push(0);
    let mut total_bytes: usize = 0;
    let mut null_count: usize = 0;
    for i in 0..count {
        let p = unsafe { *wkb_ptrs.add(i) };
        if p.is_null() {
            null_count += 1;
        } else {
            total_bytes = total_bytes
                .checked_add(unsafe { *wkb_lens.add(i) })
                .context("WKB chunk byte overflow")?;
        }
    }
    if null_count == count {
        return Ok(None);
    }

    let mut data: Vec<u8> = Vec::with_capacity(total_bytes);
    let mut validity: Vec<u8> = vec![0u8; count.div_ceil(8)];
    for i in 0..count {
        let p = unsafe { *wkb_ptrs.add(i) };
        if !p.is_null() {
            let len = unsafe { *wkb_lens.add(i) };
            let slice = unsafe { std::slice::from_raw_parts(p, len) };
            data.extend_from_slice(slice);
            validity[i / 8] |= 1u8 << (i % 8);
        }
        offsets.push(data.len() as i64);
    }

    let validity_ptr = if null_count > 0 {
        validity.as_ptr().cast::<c_void>()
    } else {
        ptr::null()
    };
    let mut buffers: [*const c_void; 3] = [
        validity_ptr,
        offsets.as_ptr().cast::<c_void>(),
        data.as_ptr().cast::<c_void>(),
    ];

    unsafe extern "C" fn noop_release_array(_: *mut ArrowArray) {}
    unsafe extern "C" fn noop_release_schema(_: *mut ArrowSchema) {}

    let zones_array = ArrowArray {
        length: count as i64,
        null_count: null_count as i64,
        offset: 0,
        n_buffers: 3,
        n_children: 0,
        buffers: buffers.as_mut_ptr(),
        children: ptr::null_mut(),
        dictionary: ptr::null_mut(),
        release: Some(noop_release_array),
        private_data: ptr::null_mut(),
    };
    let zones_schema = ArrowSchema {
        format: c"Z".as_ptr(), // Arrow LargeBinary
        name: c"geom".as_ptr(),
        metadata: ptr::null(),
        flags: 2, // ARROW_FLAG_NULLABLE
        n_children: 0,
        children: ptr::null_mut(),
        dictionary: ptr::null_mut(),
        release: Some(noop_release_schema),
        private_data: ptr::null_mut(),
    };

    let mut out = OwnedArrowPair::empty();
    let raw = unsafe {
        re_zonal_stats(
            state.handle,
            state.request_json.as_ptr(),
            &zones_array,
            &zones_schema,
            &mut out.array,
            &mut out.schema,
        )
    };
    ensure!(!raw.is_null(), "re_zonal_stats returned null");
    let txt = unsafe { CStr::from_ptr(raw) }.to_str()?.to_owned();
    unsafe { re_free_string(raw) };
    let env: Value = serde_json::from_str(&txt)?;
    if env["ok"] != Value::Bool(true) {
        bail!(
            "{}",
            env["error"].as_str().unwrap_or("re_zonal_stats failed")
        );
    }
    Ok(Some(out))
}

unsafe fn read_arrow_f64_col<'a>(
    out: &'a OwnedArrowPair,
    col_idx: usize,
) -> Result<(String, Option<&'a [u8]>, &'a [f64])> {
    let n_children = out.array.n_children as usize;
    ensure!(
        col_idx < n_children && (col_idx as i64) < out.schema.n_children,
        "result column index {col_idx} out of bounds ({n_children})"
    );
    let child_arr = unsafe { &*(*out.array.children.add(col_idx)) };
    let child_sch = unsafe { &*(*out.schema.children.add(col_idx)) };
    let name = unsafe { CStr::from_ptr(child_sch.name) }
        .to_str()?
        .to_owned();
    let rows = child_arr.length as usize;
    ensure!(child_arr.n_buffers >= 2, "expected 2 buffers on f64 child");
    let valid_ptr = unsafe { *child_arr.buffers.add(0) }.cast::<u8>();
    let data_ptr = unsafe { *child_arr.buffers.add(1) }.cast::<f64>();
    let valid = if valid_ptr.is_null() {
        None
    } else {
        Some(unsafe { std::slice::from_raw_parts(valid_ptr, rows.div_ceil(8)) })
    };
    let values = if rows == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data_ptr, rows) }
    };
    Ok((name, valid, values))
}

#[inline]
fn is_valid_cell(valid: Option<&[u8]>, values: &[f64], row: usize) -> Option<f64> {
    if let Some(bm) = valid {
        if (bm[row / 8] & (1u8 << (row % 8))) == 0 {
            return None;
        }
    }
    let v = values[row];
    if v.is_nan() { None } else { Some(v) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_eval_struct(
    state_ptr: *mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    out_count: *mut f64,
    valid_count: *mut u8,
    out_coverage: *mut f64,
    valid_coverage: *mut u8,
    out_sum: *mut f64,
    valid_sum: *mut u8,
    out_mean: *mut f64,
    valid_mean: *mut u8,
    out_min: *mut f64,
    valid_min: *mut u8,
    out_max: *mut f64,
    valid_max: *mut u8,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let state = unsafe { state_ptr.as_mut() }.context("null scalar state")?;
        let Some(out) = eval_chunk_arrow(state, count, wkb_ptrs, wkb_lens)? else {
            return Ok(());
        };
        let dsts: [(*mut f64, *mut u8); 6] = [
            (out_count, valid_count),
            (out_coverage, valid_coverage),
            (out_sum, valid_sum),
            (out_mean, valid_mean),
            (out_min, valid_min),
            (out_max, valid_max),
        ];
        ensure!(
            out.array.n_children as usize == 6,
            "expected 6 struct stat columns, got {}",
            out.array.n_children
        );
        for (c, (dst_val, dst_ok)) in dsts.iter().enumerate() {
            let (_name, valid, values) = unsafe { read_arrow_f64_col(&out, c)? };
            for i in 0..count {
                if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                    unsafe {
                        *dst_ok.add(i) = 0;
                    }
                    continue;
                }
                if let Some(v) = is_valid_cell(valid, values, i) {
                    unsafe {
                        *dst_val.add(i) = v;
                        *dst_ok.add(i) = 1;
                    }
                } else {
                    unsafe {
                        *dst_ok.add(i) = 0;
                    }
                }
            }
        }
        Ok(())
    }));
    match res {
        Ok(Ok(())) => true,
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            false
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_zonal");
            false
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_eval_json(
    state_ptr: *mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    out_jsons: *mut *mut c_char,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let state = unsafe { state_ptr.as_mut() }.context("null scalar state")?;
        let Some(out) = eval_chunk_arrow(state, count, wkb_ptrs, wkb_lens)? else {
            return Ok(());
        };
        let ncols = out.array.n_children as usize;
        let mut cols = Vec::with_capacity(ncols);
        for c in 0..ncols {
            cols.push(unsafe { read_arrow_f64_col(&out, c)? });
        }
        let mut map = serde_json::Map::with_capacity(ncols);
        for i in 0..count {
            if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                unsafe {
                    *out_jsons.add(i) = ptr::null_mut();
                }
                continue;
            }
            map.clear();
            for (name, valid, values) in &cols {
                let v = match is_valid_cell(*valid, values, i) {
                    Some(num) => serde_json::Number::from_f64(num)
                        .map(Value::Number)
                        .unwrap_or(Value::Null),
                    None => Value::Null,
                };
                map.insert(name.clone(), v);
            }
            let encoded = serde_json::to_string(&Value::Object(map.clone()))?;
            let cs = CString::new(encoded)?;
            unsafe {
                *out_jsons.add(i) = cs.into_raw();
            }
        }
        // Keep `bind` read cleanly for clippy/unused check
        let _ = &state.bind;
        Ok(())
    }));
    match res {
        Ok(Ok(())) => true,
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            false
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_zonal_json");
            false
        }
    }
}
