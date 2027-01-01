//! Optional DuckDB loadable extension for Skarve (`skarve.duckdb_extension`).
//!
//! Exposes Skarve's exact fractional-coverage raster engine, lossless SKV compiler,
//! reusable SKZP v2 stencil plans, point-on-raster sampling, pure-Rust CRS engine,
//! and standalone GeoParquet 2.0/1.x spatial vector engine directly inside DuckDB SQL
//! over DuckDB's stable C Extension API (`v1.5.6`, compatible with DuckDB 1.5.6 and 2.0.x),
//! without adding DuckDB as a dependency to Skarve core.

mod cache;
mod geom_util;
mod geoparquet_ops;
mod raster_ops;
mod scalar_ops;
mod table_data;
mod zonal_table;

use anyhow::{Context, Result, anyhow, ensure};
use cache::clear_all_caches;
use geom_util::{crs_equal_pure_rust, crs_normalize_pure_rust};
use geoparquet_ops::{QueryGeoParquetOpts, build_geoparquet_info, build_query_geoparquet};
use raster_ops::{
    CompileSkvOpts, ReadPixelsOpts, build_cache_info, build_compile_skv, build_export_header,
    build_raster_info, build_read_pixels, build_stats_list, build_verify_skv,
};
use scalar_ops::{
    SkdSampleBind, SkdSampleState, SkdScalarBind, SkdScalarState, build_sample_bind,
    build_scalar_bind, eval_sample_chunk, eval_scalar_chunk, init_sample_state, init_scalar_state,
};
use serde_json::Value;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
    sync::Arc,
};
use table_data::SkdTable;
use zonal_table::{
    SkdApplyPlanParams, SkdPrepareZonesParams, SkdZonalStatsParams, run_apply_plan,
    run_prepare_zones, run_zonal_stats_table,
};

const SKARVE_DUCKDB_VERSION: &CStr =
    c"skarve 0.6.0 (duckdb extension v0.1.0, c_api v1.5.6, fast-codecs+geoparquet, zero-gdal)";

unsafe extern "C" {
    fn skarve_duckdb_init_c_api(info: *mut c_void, access: *mut c_void) -> bool;
}

/// Exported DuckDB C Extension API (`C_STRUCT`) entry point (`<extension>_init_c_api`).
///
/// # Safety
/// Invoked by DuckDB's extension loader with valid `duckdb_extension_info` and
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

fn finish_table(
    res: std::thread::Result<Result<SkdTable>>,
    err_out: *mut *mut c_char,
    fn_name: &str,
) -> *mut SkdTable {
    match res {
        Ok(Ok(table)) => Box::into_raw(Box::new(table)),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, format!("internal panic in {fn_name}"));
            ptr::null_mut()
        }
    }
}

/* ============================================================================
 * Basic utility FFI exports
 * ============================================================================ */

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

#[unsafe(no_mangle)]
pub extern "C" fn skd_cache_clear() -> i64 {
    catch_unwind(clear_all_caches).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_crs_equal(
    a: *const c_char,
    b: *const c_char,
    out_equal: *mut bool,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<bool> {
        let sa = unsafe { req_cstr(a, "crs_a")? };
        let sb = unsafe { req_cstr(b, "crs_b")? };
        crs_equal_pure_rust(&sa, &sb)
    }));
    match res {
        Ok(Ok(eq)) => {
            unsafe { *out_equal = eq };
            true
        }
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            false
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_crs_equal");
            false
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_crs_normalize(
    crs: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut c_char {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<String> {
        let s = unsafe { req_cstr(crs, "crs")? };
        crs_normalize_pure_rust(&s)
    }));
    match res {
        Ok(Ok(norm)) => CString::new(norm.replace('\0', " "))
            .map(CString::into_raw)
            .unwrap_or(ptr::null_mut()),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_crs_normalize");
            ptr::null_mut()
        }
    }
}

/* ============================================================================
 * Table function builders returning `*mut SkdTable`
 * ============================================================================ */

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_raster_info_bind(
    raster: *const c_char,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let loc = unsafe { req_cstr(raster, "raster")? };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        build_raster_info(&loc, hcd.as_deref(), allow_http)
    }));
    finish_table(res, err_out, "skarve_raster_info")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_stats_list_bind(err_out: *mut *mut c_char) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(build_stats_list));
    finish_table(res, err_out, "skarve_stats_list")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_cache_info_bind(err_out: *mut *mut c_char) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(build_cache_info));
    finish_table(res, err_out, "skarve_cache_info")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_read_pixels_bind(
    raster: *const c_char,
    has_band: bool,
    band: i64,
    has_bbox: bool,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
    skip_nodata: bool,
    has_max_pixels: bool,
    max_pixels: i64,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let r = unsafe { req_cstr(raster, "raster")? };
        let b = if has_band {
            ensure!(band >= 1, "band is 1-based and must be >= 1");
            band as usize
        } else {
            1usize
        };
        let mp = if has_max_pixels {
            ensure!(max_pixels >= 1, "max_pixels must be >= 1");
            max_pixels as usize
        } else {
            0usize
        };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        build_read_pixels(&ReadPixelsOpts {
            raster: r,
            band_1based: b,
            bbox: has_bbox.then_some([min_x, min_y, max_x, max_y]),
            skip_nodata,
            max_pixels: mp,
            header_cache_dir: hcd,
            allow_http,
        })
    }));
    finish_table(res, err_out, "skarve_read_pixels")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_compile_skv_bind(
    source: *const c_char,
    output: *const c_char,
    has_chunk_edge: bool,
    chunk_edge: i64,
    has_band_group: bool,
    band_group: i64,
    payload_layout: *const c_char,
    codec: *const c_char,
    predictor: *const c_char,
    has_level: bool,
    level: i64,
    has_summaries: bool,
    summaries: bool,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let src = unsafe { req_cstr(source, "source")? };
        let out = unsafe { req_cstr(output, "output")? };
        let ce = if has_chunk_edge {
            ensure!(chunk_edge >= 0, "chunk_edge must be >= 0");
            Some(chunk_edge as usize)
        } else {
            None
        };
        let bg = if has_band_group {
            ensure!(band_group >= 1, "band_group must be >= 1");
            Some(band_group as usize)
        } else {
            None
        };
        let lvl = if has_level {
            ensure!((0..=9).contains(&level), "compression_level must be 0..=9");
            Some(level as u32)
        } else {
            None
        };
        build_compile_skv(&CompileSkvOpts {
            source: src,
            output: out,
            chunk_edge: ce,
            band_group: bg,
            payload_layout: unsafe { opt_cstr(payload_layout)? },
            codec: unsafe { opt_cstr(codec)? },
            predictor: unsafe { opt_cstr(predictor)? },
            compression_level: lvl,
            summaries: has_summaries.then_some(summaries),
            allow_http,
        })
    }));
    finish_table(res, err_out, "skarve_compile_skv")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_verify_skv_bind(
    path: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { req_cstr(path, "path")? };
        build_verify_skv(&p)
    }));
    finish_table(res, err_out, "skarve_verify_skv")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_export_header_bind(
    source: *const c_char,
    output: *const c_char,
    include_directory: bool,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let src = unsafe { req_cstr(source, "source")? };
        let out = unsafe { req_cstr(output, "output")? };
        build_export_header(&src, &out, include_directory, allow_http)
    }));
    finish_table(res, err_out, "skarve_export_header")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_zonal_stats_bind(
    params: *const SkdZonalStatsParams,
    default_reproject: bool,
    default_invalid: *const c_char,
    default_threads: i64,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { params.as_ref() }.context("null params")?;
        let zones = unsafe { req_cstr(p.zones, "zones")? };
        let raster = unsafe { req_cstr(p.raster, "raster")? };
        let reproject = if p.has_reproject {
            p.reproject
        } else {
            default_reproject
        };
        let invalid = unsafe { opt_cstr(p.invalid)? }
            .or_else(|| unsafe { opt_cstr(default_invalid).ok().flatten() });
        let threads = if p.has_threads {
            ensure!(p.threads >= 1, "threads must be >= 1");
            Some(p.threads as usize)
        } else if default_threads > 0 {
            Some(default_threads as usize)
        } else {
            None
        };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        run_zonal_stats_table(
            zones,
            raster,
            unsafe { opt_cstr(p.stats)? },
            unsafe { opt_cstr(p.bands)? },
            unsafe { opt_cstr(p.include)? },
            unsafe { opt_cstr(p.layer)? },
            unsafe { opt_cstr(p.crs)? },
            unsafe { opt_cstr(p.raster_crs)? },
            reproject,
            p.has_nodata.then_some(p.nodata),
            unsafe { opt_cstr(p.weights)? },
            invalid,
            threads,
            unsafe { opt_cstr(p.names)? },
            p.has_geometries && p.geometries,
            hcd.as_deref(),
            allow_http,
        )
    }));
    finish_table(res, err_out, "skarve_zonal_stats")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_prepare_zones_bind(
    params: *const SkdPrepareZonesParams,
    default_reproject: bool,
    default_invalid: *const c_char,
    default_threads: i64,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { params.as_ref() }.context("null params")?;
        let zones = unsafe { req_cstr(p.zones, "zones")? };
        let raster = unsafe { req_cstr(p.raster, "raster")? };
        let output_plan = unsafe { req_cstr(p.output_plan, "output_plan")? };
        let reproject = if p.has_reproject {
            p.reproject
        } else {
            default_reproject
        };
        let invalid = unsafe { opt_cstr(p.invalid)? }
            .or_else(|| unsafe { opt_cstr(default_invalid).ok().flatten() });
        let threads = if p.has_threads {
            ensure!(p.threads >= 1, "threads must be >= 1");
            Some(p.threads as usize)
        } else if default_threads > 0 {
            Some(default_threads as usize)
        } else {
            None
        };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        run_prepare_zones(
            zones,
            raster,
            output_plan,
            unsafe { opt_cstr(p.include)? },
            unsafe { opt_cstr(p.layer)? },
            unsafe { opt_cstr(p.crs)? },
            reproject,
            invalid,
            threads,
            hcd.as_deref(),
            allow_http,
        )
    }));
    finish_table(res, err_out, "skarve_prepare_zones")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_apply_plan_bind(
    params: *const SkdApplyPlanParams,
    default_threads: i64,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { params.as_ref() }.context("null params")?;
        let plan_path = unsafe { req_cstr(p.plan_path, "plan_path")? };
        let raster = unsafe { req_cstr(p.raster, "raster")? };
        let threads = if p.has_threads {
            ensure!(p.threads >= 1, "threads must be >= 1");
            Some(p.threads as usize)
        } else if default_threads > 0 {
            Some(default_threads as usize)
        } else {
            None
        };
        let max_bytes = if p.has_max_bytes {
            ensure!(p.max_bytes >= 1, "max_bytes must be >= 1");
            Some(p.max_bytes as usize)
        } else {
            None
        };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        run_apply_plan(
            plan_path,
            raster,
            unsafe { opt_cstr(p.stats)? },
            unsafe { opt_cstr(p.bands)? },
            unsafe { opt_cstr(p.weights)? },
            p.has_nodata.then_some(p.nodata),
            unsafe { opt_cstr(p.raster_crs)? },
            unsafe { opt_cstr(p.names)? },
            threads,
            max_bytes,
            hcd.as_deref(),
            allow_http,
        )
    }));
    finish_table(res, err_out, "skarve_apply_plan")
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_geoparquet_info_bind(
    source: *const c_char,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let src = unsafe { req_cstr(source, "source")? };
        build_geoparquet_info(&src)
    }));
    finish_table(res, err_out, "skarve_geoparquet_info")
}

#[repr(C)]
pub struct SkdQueryGeoParquetParams {
    pub source: *const c_char,
    pub geometry_column: *const c_char,
    pub columns: *const c_char,
    pub has_include_geometry: bool,
    pub include_geometry: bool,
    pub bbox: *const c_char,
    pub polygon: *const c_char,
    pub crs: *const c_char,
    pub filter_crs: *const c_char,
    pub has_reproject_filter: bool,
    pub reproject_filter: bool,
    pub output: *const c_char,
    pub has_limit: bool,
    pub limit: i64,
    pub has_prune_row_groups: bool,
    pub prune_row_groups: bool,
    pub has_prune_pages: bool,
    pub prune_pages: bool,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_query_geoparquet_bind(
    params: *const SkdQueryGeoParquetParams,
    err_out: *mut *mut c_char,
) -> *mut SkdTable {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let p = unsafe { params.as_ref() }.context("null params")?;
        let source = unsafe { req_cstr(p.source, "source")? };
        let limit = if p.has_limit {
            ensure!(p.limit >= 1, "limit must be >= 1");
            Some(p.limit as usize)
        } else {
            None
        };
        build_query_geoparquet(&QueryGeoParquetOpts {
            source,
            geometry_column: unsafe { opt_cstr(p.geometry_column)? },
            columns: unsafe { opt_cstr(p.columns)? },
            include_geometry: p.has_include_geometry.then_some(p.include_geometry),
            bbox_csv: unsafe { opt_cstr(p.bbox)? },
            polygon_raw: unsafe { opt_cstr(p.polygon)? },
            crs: unsafe { opt_cstr(p.crs)? },
            filter_crs: unsafe { opt_cstr(p.filter_crs)? },
            reproject_filter: p.has_reproject_filter && p.reproject_filter,
            output: unsafe { opt_cstr(p.output)? },
            limit,
            prune_row_groups: p.has_prune_row_groups.then_some(p.prune_row_groups),
            prune_pages: p.has_prune_pages.then_some(p.prune_pages),
        })
    }));
    finish_table(res, err_out, "skarve_query_geoparquet")
}

/* ============================================================================
 * Vectorized Zonal Scalar FFI exports
 * ============================================================================ */

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_bind(
    raster: *const c_char,
    geom_crs: *const c_char,
    explicit_crs: *const c_char,
    has_reproject: bool,
    reproject: bool,
    default_reproject: bool,
    default_invalid: *const c_char,
    bands_csv: *const c_char,
    has_band: bool,
    band: i64,
    stats_csv: *const c_char,
    cache_readers: bool,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdScalarBind {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let r = unsafe { req_cstr(raster, "raster")? };
        let gc = unsafe { opt_cstr(geom_crs)? };
        let ec = unsafe { opt_cstr(explicit_crs)? };
        let bc = unsafe { opt_cstr(bands_csv)? };
        let sc = unsafe { opt_cstr(stats_csv)? };
        let inv = unsafe { opt_cstr(default_invalid)? }.unwrap_or_else(|| "error".to_owned());
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        build_scalar_bind(
            &r,
            gc,
            ec,
            if has_reproject {
                reproject
            } else {
                default_reproject
            },
            inv,
            bc,
            has_band.then_some(band),
            sc,
            cache_readers,
            hcd,
            allow_http,
        )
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
        init_scalar_state(bind)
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

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_stat_count(state: *const SkdScalarState) -> usize {
    unsafe { state.as_ref() }.map_or(0, |s| s.bind.stats.len())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_stat_name(
    state: *const SkdScalarState,
    idx: usize,
) -> *const c_char {
    unsafe { state.as_ref() }
        .and_then(|s| s.bind.stat_cstrs.get(idx))
        .map_or(ptr::null(), |c| c.as_ptr())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_band_count(state: *const SkdScalarState) -> usize {
    unsafe { state.as_ref() }.map_or(0, |s| s.bind.bands.len())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_band_id(state: *const SkdScalarState, idx: usize) -> i64 {
    unsafe { state.as_ref() }
        .and_then(|s| s.bind.bands.get(idx))
        .copied()
        .unwrap_or(0) as i64
}

/// Evaluate `skarve_zonal` -> 6 fixed columns (count, coverage, sum, mean, min, max).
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
        let Some(cols) = (unsafe { eval_scalar_chunk(state, count, wkb_ptrs, wkb_lens)? }) else {
            return Ok(());
        };
        ensure!(
            cols.len() == 6,
            "expected 6 struct stat columns, got {}",
            cols.len()
        );
        let dsts: [(*mut f64, *mut u8); 6] = [
            (out_count, valid_count),
            (out_coverage, valid_coverage),
            (out_sum, valid_sum),
            (out_mean, valid_mean),
            (out_min, valid_min),
            (out_max, valid_max),
        ];
        for (c, (dst_val, dst_ok)) in dsts.iter().enumerate() {
            let values = &cols[c].1;
            for i in 0..count {
                if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                    unsafe { *dst_ok.add(i) = 0 };
                    continue;
                }
                let v = values[i];
                if !v.is_nan() {
                    unsafe {
                        *dst_val.add(i) = v;
                        *dst_ok.add(i) = 1;
                    }
                } else {
                    unsafe { *dst_ok.add(i) = 0 };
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

/// Evaluate single-stat scalar (`skarve_stat`, `skarve_sum`, `skarve_mean`, `skarve_median`, ...).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_eval_single(
    state_ptr: *mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    out_vals: *mut f64,
    out_valid: *mut u8,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let state = unsafe { state_ptr.as_mut() }.context("null scalar state")?;
        let Some(cols) = (unsafe { eval_scalar_chunk(state, count, wkb_ptrs, wkb_lens)? }) else {
            return Ok(());
        };
        ensure!(
            cols.len() == 1,
            "expected 1 stat column, got {}",
            cols.len()
        );
        let values = &cols[0].1;
        for i in 0..count {
            if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                unsafe { *out_valid.add(i) = 0 };
                continue;
            }
            let v = values[i];
            if !v.is_nan() {
                unsafe {
                    *out_vals.add(i) = v;
                    *out_valid.add(i) = 1;
                }
            } else {
                unsafe { *out_valid.add(i) = 0 };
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
            set_err(err_out, "internal panic in skarve single-stat scalar");
            false
        }
    }
}

/// Evaluate row-major `count * ncols` double matrix for `skarve_zonal_map` & `skarve_zonal_bands`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_scalar_eval_matrix(
    state_ptr: *mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    expected_cols: usize,
    out_vals: *mut f64,
    out_valid: *mut u8,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let state = unsafe { state_ptr.as_mut() }.context("null scalar state")?;
        let Some(cols) = (unsafe { eval_scalar_chunk(state, count, wkb_ptrs, wkb_lens)? }) else {
            return Ok(());
        };
        ensure!(
            cols.len() == expected_cols,
            "expected {expected_cols} result columns, got {}",
            cols.len()
        );
        for (c, (_, values)) in cols.iter().enumerate() {
            for i in 0..count {
                if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                    continue;
                }
                let v = values[i];
                if !v.is_nan() {
                    let slot = i * expected_cols + c;
                    unsafe {
                        *out_vals.add(slot) = v;
                        *out_valid.add(slot) = 1;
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
            set_err(err_out, "internal panic in skarve matrix scalar");
            false
        }
    }
}

/// Evaluate `skarve_zonal_json` -> compact JSON string per row.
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
        let Some(cols) = (unsafe { eval_scalar_chunk(state, count, wkb_ptrs, wkb_lens)? }) else {
            return Ok(());
        };
        let mut map = serde_json::Map::with_capacity(cols.len());
        for i in 0..count {
            if unsafe { (*wkb_ptrs.add(i)).is_null() } {
                unsafe { *out_jsons.add(i) = ptr::null_mut() };
                continue;
            }
            map.clear();
            for (name, values) in &cols {
                let num = values[i];
                let v = if num.is_nan() {
                    Value::Null
                } else {
                    serde_json::Number::from_f64(num)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                };
                map.insert(name.clone(), v);
            }
            let encoded = serde_json::to_string(&Value::Object(map.clone()))?;
            let cs = CString::new(encoded)?;
            unsafe { *out_jsons.add(i) = cs.into_raw() };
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
            set_err(err_out, "internal panic in skarve_zonal_json");
            false
        }
    }
}

/* ============================================================================
 * Vectorized Point Sampling FFI exports (`skarve_sample`, `skarve_sample_bands`)
 * ============================================================================ */

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_bind(
    raster: *const c_char,
    geom_crs: *const c_char,
    explicit_crs: *const c_char,
    has_reproject: bool,
    reproject: bool,
    default_reproject: bool,
    bands_csv: *const c_char,
    has_band: bool,
    band: i64,
    cache_readers: bool,
    header_cache_dir: *const c_char,
    allow_http: bool,
    err_out: *mut *mut c_char,
) -> *mut SkdSampleBind {
    let res = catch_unwind(AssertUnwindSafe(|| {
        let r = unsafe { req_cstr(raster, "raster")? };
        let gc = unsafe { opt_cstr(geom_crs)? };
        let ec = unsafe { opt_cstr(explicit_crs)? };
        let bc = unsafe { opt_cstr(bands_csv)? };
        let hcd = unsafe { opt_cstr(header_cache_dir)? };
        build_sample_bind(
            &r,
            gc,
            ec,
            if has_reproject {
                reproject
            } else {
                default_reproject
            },
            bc,
            has_band.then_some(band),
            cache_readers,
            hcd,
            allow_http,
        )
    }));
    match res {
        Ok(Ok(arc)) => Arc::into_raw(arc) as *mut SkdSampleBind,
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_sample bind");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_bind_copy(data: *mut c_void) -> *mut c_void {
    if data.is_null() {
        return ptr::null_mut();
    }
    let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
        Arc::increment_strong_count(data as *const SkdSampleBind);
    }));
    data
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_bind_free(data: *mut c_void) {
    if !data.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Arc::from_raw(data as *const SkdSampleBind) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_init(
    bind_ptr: *const SkdSampleBind,
    err_out: *mut *mut c_char,
) -> *mut SkdSampleState {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<SkdSampleState> {
        ensure!(!bind_ptr.is_null(), "null sample bind data");
        unsafe { Arc::increment_strong_count(bind_ptr) };
        let bind = unsafe { Arc::from_raw(bind_ptr) };
        init_sample_state(bind)
    }));
    match res {
        Ok(Ok(state)) => Box::into_raw(Box::new(state)),
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            ptr::null_mut()
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_sample init");
            ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_state_free(state: *mut c_void) {
    if !state.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            drop(unsafe { Box::from_raw(state as *mut SkdSampleState) });
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_band_count(state: *const SkdSampleState) -> usize {
    unsafe { state.as_ref() }.map_or(0, |s| s.bind.bands_1based.len())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_band_id(state: *const SkdSampleState, idx: usize) -> i64 {
    unsafe { state.as_ref() }
        .and_then(|s| s.bind.bands_1based.get(idx))
        .copied()
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn skd_sample_eval(
    state_ptr: *mut SkdSampleState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    out_vals: *mut f64,
    out_valid: *mut u8,
    err_out: *mut *mut c_char,
) -> bool {
    let res = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        let state = unsafe { state_ptr.as_mut() }.context("null sample state")?;
        unsafe { eval_sample_chunk(state, count, wkb_ptrs, wkb_lens, out_vals, out_valid) }
    }));
    match res {
        Ok(Ok(())) => true,
        Ok(Err(e)) => {
            set_err(err_out, format!("{e:#}"));
            false
        }
        Err(_) => {
            set_err(err_out, "internal panic in skarve_sample");
            false
        }
    }
}
