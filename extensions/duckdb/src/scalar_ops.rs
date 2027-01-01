//! Vectorized native-SQL scalar functions on DuckDB `GEOMETRY`, `GEOMETRY('<CRS>')`, and WKB `BLOB`:
//! - `skarve_zonal` -> STRUCT(count, coverage, sum, mean, min, max DOUBLE)
//! - `skarve_zonal_map` -> MAP(VARCHAR, DOUBLE)
//! - `skarve_zonal_bands` -> MAP(BIGINT, DOUBLE)
//! - `skarve_zonal_json` -> VARCHAR
//! - `skarve_stat` / `skarve_sum` / `skarve_mean` / `skarve_min` / `skarve_max` / `skarve_count` / `skarve_median` -> DOUBLE
//! - `skarve_sample` -> DOUBLE
//! - `skarve_sample_bands` -> MAP(BIGINT, DOUBLE)
//! - `skarve_crs_equal` -> BOOLEAN
//! - `skarve_crs_normalize` -> VARCHAR

use crate::{
    cache::{PooledHandle, PooledSkarve, build_source_spec},
    geom_util::{
        crs_equal_pure_rust, crs_strings_conflict, parse_wkb_point, wkb_polygon_bbox_midpoint,
    },
    raster_ops::split_csv,
    table_data::{decode_raw_scalar_le, normalize_pixel_sample, parse_hex_u64, raw_scalar_width},
};
use anyhow::{Context, Result, bail, ensure};
use raster_engine::{Skarve, model::Grid, re_free_string, source_buffer::re_read_window};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    ffi::{CStr, CString},
    sync::{Arc, atomic::AtomicBool},
};

pub const STRUCT_STATS: [&str; 6] = ["count", "coverage", "sum", "mean", "min", "max"];

/* ============================================================================
 * 1. Vectorized Zonal Scalar Bind & Per-Thread State (Direct Rust `Skarve::zonal_stats`)
 * ============================================================================ */

pub struct SkdScalarBind {
    pub raster: String,
    pub crs: Option<String>,
    pub reproject: bool,
    pub invalid: String,
    pub bands: Vec<usize>, // 1-based
    pub stats: Vec<String>,
    pub stat_cstrs: Vec<CString>,
    pub cache_readers: bool,
    pub header_cache_dir: Option<String>,
    pub allow_http: bool,
}

pub struct SkdScalarState {
    pub bind: Arc<SkdScalarBind>,
    pub pooled: PooledSkarve,
    pub request_val: Value,
    pub wkb_data: Vec<u8>,
    pub wkb_offsets: Vec<i64>,
}

fn resolve_effective_crs(
    geom_crs: Option<String>,
    explicit_crs: Option<String>,
) -> Result<Option<String>> {
    let gc = geom_crs.and_then(|s| {
        let t = s.trim();
        (!t.is_empty()).then(|| t.to_owned())
    });
    let ec = explicit_crs.and_then(|s| {
        let t = s.trim();
        (!t.is_empty()).then(|| t.to_owned())
    });
    match (gc, ec) {
        (Some(g), Some(e)) => {
            if crs_strings_conflict(&g, &e) {
                bail!(
                    "conflicting CRS definitions: GEOMETRY column declares '{}' while explicit crs argument declares '{}'",
                    g,
                    e
                );
            }
            Ok(Some(e))
        }
        (Some(g), None) => Ok(Some(g)),
        (None, Some(e)) => Ok(Some(e)),
        (None, None) => Ok(None),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn build_scalar_bind(
    raster: &str,
    geom_crs: Option<String>,
    explicit_crs: Option<String>,
    reproject: bool,
    invalid: String,
    bands_csv: Option<String>,
    single_band: Option<i64>,
    stats_csv: Option<String>,
    cache_readers: bool,
    header_cache_dir: Option<String>,
    allow_http: bool,
) -> Result<Arc<SkdScalarBind>> {
    let effective_crs = resolve_effective_crs(geom_crs, explicit_crs)?;

    // Fail fast at SQL bind time: inspect raster & verify bands.
    let mut engine = Skarve::new();
    let spec = build_source_spec(raster, header_cache_dir.as_deref(), allow_http);
    let mut source = engine.infuse_spec(spec)?;
    let info = source.inspect()?;
    let band_count = info["metadata"]["bands"].as_array().map_or(0, Vec::len);
    ensure!(band_count > 0, "raster has no bands");

    let bands: Vec<usize> = if let Some(csv) = bands_csv {
        let trimmed = csv.trim();
        if trimmed.is_empty() || trimmed == "*" || trimmed.eq_ignore_ascii_case("all") {
            (1..=band_count).collect()
        } else {
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for tok in split_csv(trimmed) {
                let b: usize = tok
                    .parse()
                    .with_context(|| format!("invalid 1-based band number '{tok}'"))?;
                ensure!(
                    (1..=band_count).contains(&b),
                    "band {b} out of range for raster with {band_count} band(s)"
                );
                if seen.insert(b) {
                    out.push(b);
                }
            }
            ensure!(!out.is_empty(), "bands must specify at least one band");
            out
        }
    } else if let Some(b) = single_band {
        ensure!(b >= 1, "band is 1-based and must be >= 1 (got {b})");
        let bu = b as usize;
        ensure!(
            bu <= band_count,
            "band {bu} out of range for raster with {band_count} band(s)"
        );
        vec![bu]
    } else {
        vec![1usize]
    };

    let stats: Vec<String> = match stats_csv {
        Some(csv) => {
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for s in split_csv(&csv) {
                let key = s.to_ascii_lowercase();
                if seen.insert(key) {
                    out.push(s);
                }
            }
            ensure!(!out.is_empty(), "stats must specify at least one statistic");
            out
        }
        None => STRUCT_STATS.iter().map(|s| (*s).to_owned()).collect(),
    };

    let stat_cstrs: Vec<CString> = stats
        .iter()
        .map(|s| CString::new(s.replace('\0', "_")))
        .collect::<std::result::Result<_, _>>()?;

    Ok(Arc::new(SkdScalarBind {
        raster: raster.to_owned(),
        crs: effective_crs,
        reproject,
        invalid: if invalid.trim().is_empty() {
            "error".to_owned()
        } else {
            invalid
        },
        bands,
        stats,
        stat_cstrs,
        cache_readers,
        header_cache_dir,
        allow_http,
    }))
}

pub fn init_scalar_state(bind: Arc<SkdScalarBind>) -> Result<SkdScalarState> {
    let pooled = PooledSkarve::checkout(
        &bind.raster,
        bind.header_cache_dir.as_deref(),
        bind.allow_http,
        bind.cache_readers,
    )?;

    let mut req = json!({
        "rasters": [{"source": "r0"}],
        "bands": bind.bands,
        "statistics": bind.stats,
        "reproject": bind.reproject,
        "invalid": bind.invalid,
        "threads": 1,
    });
    if let Some(ref crs) = bind.crs {
        req["crs"] = Value::String(crs.clone());
    }

    Ok(SkdScalarState {
        bind,
        pooled,
        request_val: req,
        wkb_data: Vec::with_capacity(64 * 1024),
        wkb_offsets: Vec::with_capacity(2049),
    })
}

/// Evaluate one vectorized DuckDB chunk directly through `Skarve::zonal_stats`
/// with reusable scratch buffers and zero Arrow/JSON envelope overhead.
pub unsafe fn eval_scalar_chunk(
    state: &mut SkdScalarState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
) -> Result<Option<Vec<(String, Vec<f64>)>>> {
    state.wkb_data.clear();
    state.wkb_offsets.clear();
    state.wkb_offsets.push(0i64);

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
    if state.wkb_data.capacity() < total_bytes {
        state.wkb_data.reserve(total_bytes - state.wkb_data.len());
    }
    if state.wkb_offsets.capacity() < count + 1 {
        state
            .wkb_offsets
            .reserve(count + 1 - state.wkb_offsets.len());
    }

    for i in 0..count {
        let p = unsafe { *wkb_ptrs.add(i) };
        if !p.is_null() {
            let len = unsafe { *wkb_lens.add(i) };
            let slice = unsafe { std::slice::from_raw_parts(p, len) };
            state.wkb_data.extend_from_slice(slice);
        }
        state.wkb_offsets.push(state.wkb_data.len() as i64);
    }

    let req = state.request_val.clone();
    let res = state
        .pooled
        .engine_mut()
        .zonal_stats(req, Some((&state.wkb_data, &state.wkb_offsets)));
    match res {
        Ok(zr) => Ok(Some(zr.columns)),
        Err(e) => {
            // Quarantine handle if source identity failed mid-query so no stale reader persists.
            state.pooled.mark_unhealthy();
            Err(e)
        }
    }
}

/* ============================================================================
 * 2. Vectorized Point-on-Raster Sampling (`skarve_sample` & `skarve_sample_bands`)
 * ============================================================================ */

pub struct SkdSampleBind {
    pub raster: String,
    pub grid: Grid,
    pub det: f64,
    pub bands_0based: Vec<usize>,
    pub bands_1based: Vec<i64>,
    pub effective_crs: Option<String>,
    pub needs_reproject: bool,
    pub cache_readers: bool,
    pub header_cache_dir: Option<String>,
    pub allow_http: bool,
}

pub struct SkdSampleState {
    pub bind: Arc<SkdSampleBind>,
    pub pooled: PooledHandle,
    pub scratch_buf: Vec<u8>,
}

#[allow(clippy::too_many_arguments)]
pub fn build_sample_bind(
    raster: &str,
    geom_crs: Option<String>,
    explicit_crs: Option<String>,
    reproject: bool,
    bands_csv: Option<String>,
    single_band: Option<i64>,
    cache_readers: bool,
    header_cache_dir: Option<String>,
    allow_http: bool,
) -> Result<Arc<SkdSampleBind>> {
    let effective_crs = resolve_effective_crs(geom_crs, explicit_crs)?;

    let mut engine = Skarve::new();
    let spec = build_source_spec(raster, header_cache_dir.as_deref(), allow_http);
    let mut source = engine.infuse_spec(spec)?;
    let info = source.inspect()?;
    let g = &info["metadata"]["grid"];
    let width = g["width"].as_u64().context("missing grid.width")? as usize;
    let height = g["height"].as_u64().context("missing grid.height")? as usize;
    let crs = g["crs"].as_str().unwrap_or("").to_owned();
    let tf = g["transform"]
        .as_array()
        .filter(|a| a.len() == 6)
        .context("missing grid.transform")?;
    let transform: [f64; 6] = [
        tf[0].as_f64().unwrap_or(0.0),
        tf[1].as_f64().unwrap_or(0.0),
        tf[2].as_f64().unwrap_or(0.0),
        tf[3].as_f64().unwrap_or(0.0),
        tf[4].as_f64().unwrap_or(0.0),
        tf[5].as_f64().unwrap_or(0.0),
    ];
    let det = transform[1] * transform[5] - transform[2] * transform[4];
    ensure!(
        det.abs() > 0.0 && det.is_finite(),
        "singular raster affine transform"
    );

    let band_count = info["metadata"]["bands"].as_array().map_or(0, Vec::len);
    ensure!(band_count > 0, "raster has no bands");

    let bands_1based: Vec<i64> = if let Some(csv) = bands_csv {
        let trimmed = csv.trim();
        if trimmed.is_empty() || trimmed == "*" || trimmed.eq_ignore_ascii_case("all") {
            (1..=band_count as i64).collect()
        } else {
            let mut seen = HashSet::new();
            let mut out = Vec::new();
            for tok in split_csv(trimmed) {
                let b: i64 = tok
                    .parse()
                    .with_context(|| format!("invalid 1-based band number '{tok}'"))?;
                ensure!(
                    b >= 1 && (b as usize) <= band_count,
                    "band {b} out of range for raster with {band_count} band(s)"
                );
                if seen.insert(b) {
                    out.push(b);
                }
            }
            ensure!(!out.is_empty(), "bands must specify at least one band");
            out
        }
    } else if let Some(b) = single_band {
        ensure!(
            b >= 1 && (b as usize) <= band_count,
            "band {b} out of range for raster with {band_count} band(s)"
        );
        vec![b]
    } else {
        vec![1i64]
    };

    let bands_0based: Vec<usize> = bands_1based.iter().map(|&b| (b - 1) as usize).collect();

    // Strict CRS validation at bind time (never silent reprojection).
    let needs_reproject = if let Some(ref ecrs) = effective_crs {
        if crs.is_empty() || crs == "LOCAL" {
            false
        } else if crs_equal_pure_rust(ecrs, &crs)? {
            false
        } else {
            ensure!(
                reproject,
                "query CRS '{}' does not match raster CRS '{}'; reprojection is not implicit (pass reproject=true to explicitly reproject)",
                ecrs,
                crs
            );
            true
        }
    } else {
        false
    };

    Ok(Arc::new(SkdSampleBind {
        raster: raster.to_owned(),
        grid: Grid {
            width,
            height,
            transform,
            crs,
        },
        det,
        bands_0based,
        bands_1based,
        effective_crs,
        needs_reproject,
        cache_readers,
        header_cache_dir,
        allow_http,
    }))
}

pub fn init_sample_state(bind: Arc<SkdSampleBind>) -> Result<SkdSampleState> {
    let pooled = PooledHandle::checkout(
        &bind.raster,
        bind.header_cache_dir.as_deref(),
        bind.allow_http,
        bind.cache_readers,
    )?;
    Ok(SkdSampleState {
        bind,
        pooled,
        scratch_buf: vec![0u8; 64 * 1024],
    })
}

fn reproject_point_to_grid(
    x: f64,
    y: f64,
    src_crs: &str,
    grid: &Grid,
) -> Result<Option<(f64, f64)>> {
    let eps = (x.abs().max(y.abs()).max(1.0) * 1e-9).clamp(1e-9, 1e-4);
    let sq = json!({
        "type": "Polygon",
        "coordinates": [[
            [x - eps, y - eps],
            [x + eps, y - eps],
            [x + eps, y + eps],
            [x - eps, y + eps],
            [x - eps, y - eps]
        ]]
    });
    let cancel = AtomicBool::new(false);
    let (moved, _) = raster_engine::geometry::prepare_geometry(&sq, src_crs, grid, true, &cancel)?;
    let wkb_hex = moved["hex"].as_str();
    let Some(hex) = wkb_hex else {
        return Ok(None);
    };
    let mut bytes = Vec::with_capacity(hex.len() / 2);
    for pair in hex.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char)
            .to_digit(16)
            .context("invalid hex digit")? as u8;
        let lo = (pair[1] as char)
            .to_digit(16)
            .context("invalid hex digit")? as u8;
        bytes.push((hi << 4) | lo);
    }
    wkb_polygon_bbox_midpoint(&bytes)
}

/// Evaluate a chunk of WKB `POINT`s against one or more bands using tile-grouped
/// `re_read_source_window` reads. Writes `out_vals[row * nbands + b]` and `out_valid[...]`.
pub unsafe fn eval_sample_chunk(
    state: &mut SkdSampleState,
    count: usize,
    wkb_ptrs: *const *const u8,
    wkb_lens: *const usize,
    out_vals: *mut f64,
    out_valid: *mut u8,
) -> Result<()> {
    let nbands = state.bind.bands_0based.len();
    let t = state.bind.grid.transform;
    let det = state.bind.det;
    let width = state.bind.grid.width;
    let height = state.bind.grid.height;

    // Group in-bounds points by 256x256 tile so nearby points share one window read.
    let mut groups: BTreeMap<(usize, usize), Vec<(usize, usize, usize)>> = BTreeMap::new();

    for i in 0..count {
        let p = unsafe { *wkb_ptrs.add(i) };
        if p.is_null() {
            continue;
        }
        let len = unsafe { *wkb_lens.add(i) };
        let slice = unsafe { std::slice::from_raw_parts(p, len) };
        let Some((x, y)) = parse_wkb_point(slice)? else {
            continue; // POINT EMPTY -> NULL
        };
        let (rx, ry) = if state.bind.needs_reproject {
            let src_crs = state
                .bind
                .effective_crs
                .as_deref()
                .context("missing source CRS for reprojection")?;
            match reproject_point_to_grid(x, y, src_crs, &state.bind.grid)? {
                Some(pt) => pt,
                None => continue, // outside reprojected grid -> NULL
            }
        } else {
            (x, y)
        };

        let dx = rx - t[0];
        let dy = ry - t[3];
        let fc = (t[5] * dx - t[2] * dy) / det;
        let fr = (-t[4] * dx + t[1] * dy) / det;
        if !fc.is_finite() || !fr.is_finite() || fc < 0.0 || fr < 0.0 {
            continue;
        }
        let col = fc.floor() as usize;
        let row = fr.floor() as usize;
        if col >= width || row >= height {
            continue;
        }
        groups
            .entry((col / 256, row / 256))
            .or_default()
            .push((i, col, row));
    }

    if groups.is_empty() {
        return Ok(());
    }

    for pts in groups.values() {
        let mut min_c = usize::MAX;
        let mut max_c = 0usize;
        let mut min_r = usize::MAX;
        let mut max_r = 0usize;
        for &(_, c, r) in pts {
            min_c = min_c.min(c);
            max_c = max_c.max(c);
            min_r = min_r.min(r);
            max_r = max_r.max(r);
        }
        let win_w = max_c - min_c + 1;
        let win_h = max_r - min_r + 1;
        let cells = win_w * win_h;
        let need_bytes = cells * nbands * 9 + nbands * 16 + 64;
        if state.scratch_buf.len() < need_bytes {
            state.scratch_buf.resize(need_bytes, 0u8);
        }

        let req_str = serde_json::to_string(&json!({
            "source": "r0",
            "window": [min_c, min_r, win_w, win_h],
            "bands": state.bind.bands_0based,
            "working_bytes": 64usize << 20,
        }))?;
        let req_c = CString::new(req_str)?;
        let raw_ptr = unsafe {
            re_read_window(
                state.pooled.ptr(),
                req_c.as_ptr(),
                state.scratch_buf.as_mut_ptr(),
                state.scratch_buf.len() as u64,
            )
        };
        ensure!(!raw_ptr.is_null(), "re_read_window returned null");
        let txt = unsafe { CStr::from_ptr(raw_ptr) }.to_str()?.to_owned();
        unsafe { re_free_string(raw_ptr) };
        let env: Value = serde_json::from_str(&txt)?;
        if env["ok"] != Value::Bool(true) {
            state.pooled.mark_unhealthy();
            bail!(
                "{}",
                env["error"]
                    .as_str()
                    .unwrap_or("re_read_source_window failed")
            );
        }
        let desc = &env["result"];
        let bdescs = desc["bands"]
            .as_array()
            .context("missing bands in window descriptor")?;
        ensure!(bdescs.len() == nbands, "window band count mismatch");

        for (bi, bdesc) in bdescs.iter().enumerate() {
            let scalar_type = bdesc["scalarType"].as_str().context("missing scalarType")?;
            let byte_off = bdesc["byteOffset"].as_u64().unwrap_or(0) as usize;
            let mask_off = bdesc["maskOffset"].as_u64().unwrap_or(0) as usize;
            let width_bytes = raw_scalar_width(scalar_type)?;
            let is_f32 = scalar_type == "float32";
            let meta = &bdesc["metadata"];
            let nodata = meta["nodataBits"]
                .as_str()
                .map(parse_hex_u64)
                .transpose()?
                .map(f64::from_bits);
            let scale = meta["scaleBits"]
                .as_str()
                .map(parse_hex_u64)
                .transpose()?
                .map(f64::from_bits)
                .unwrap_or(1.0);
            let offset = meta["offsetBits"]
                .as_str()
                .map(parse_hex_u64)
                .transpose()?
                .map(f64::from_bits)
                .unwrap_or(0.0);

            for &(row_idx, c, r) in pts {
                let cell = (r - min_r) * win_w + (c - min_c);
                let s_off = byte_off + cell * width_bytes;
                let raw_val = decode_raw_scalar_le(
                    scalar_type,
                    &state.scratch_buf[s_off..s_off + width_bytes],
                )?;
                let mask_val = state.scratch_buf[mask_off + cell];
                if let Some(val) =
                    normalize_pixel_sample(raw_val, mask_val, nodata, scale, offset, is_f32)?
                {
                    let slot = row_idx * nbands + bi;
                    unsafe {
                        *out_vals.add(slot) = val;
                        *out_valid.add(slot) = 1;
                    }
                }
            }
        }
    }

    Ok(())
}
