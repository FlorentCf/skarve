//! Raster inspection, pixel reading, SKV compilation/verification, header export,
//! statistics catalog, and reader cache table functions.

use crate::{
    cache::{build_source_spec, cache_snapshot},
    table_data::{
        SkdTable, decode_raw_scalar_le, normalize_pixel_sample, parse_hex_u64, raw_scalar_width,
    },
};
use anyhow::{Context, Result, ensure};
use raster_engine::{Skarve, skv::CompileOptions};
use serde_json::{Value, json};

const DEFAULT_MAX_PIXELS: usize = 1_000_000;
const HARD_MAX_PIXELS: usize = 16_000_000;

/* ============================================================================
 * 1. skarve_raster_info(raster VARCHAR)
 * ============================================================================ */

pub fn build_raster_info(
    location: &str,
    header_cache_dir: Option<&str>,
    allow_http: bool,
) -> Result<SkdTable> {
    let mut engine = Skarve::new();
    let spec = build_source_spec(location, header_cache_dir, allow_http);
    let mut source = engine.infuse_spec(spec)?;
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
    let n = bands.len();

    let mut col_loc = Vec::with_capacity(n);
    let mut col_fmt = Vec::with_capacity(n);
    let mut col_w = Vec::with_capacity(n);
    let mut col_h = Vec::with_capacity(n);
    let mut col_bc = Vec::with_capacity(n);
    let mut col_crs = Vec::with_capacity(n);
    let mut col_pw = Vec::with_capacity(n);
    let mut col_ph = Vec::with_capacity(n);
    let mut col_minx = Vec::with_capacity(n);
    let mut col_miny = Vec::with_capacity(n);
    let mut col_maxx = Vec::with_capacity(n);
    let mut col_maxy = Vec::with_capacity(n);
    let mut col_band = Vec::with_capacity(n);
    let mut col_st = Vec::with_capacity(n);
    let mut col_nd = Vec::with_capacity(n);
    let mut col_sc = Vec::with_capacity(n);
    let mut col_off = Vec::with_capacity(n);
    let mut col_unit = Vec::with_capacity(n);
    let mut col_desc = Vec::with_capacity(n);

    for (idx, b) in bands.iter().enumerate() {
        let description = raw_bands
            .and_then(|rb| rb.get(idx))
            .and_then(|v| v["description"].as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        col_loc.push(Some(location.to_owned()));
        col_fmt.push(Some(format.clone()));
        col_w.push(Some(width));
        col_h.push(Some(height));
        col_bc.push(Some(band_count));
        col_crs.push(Some(crs.clone()));
        col_pw.push(Some(pixel_width));
        col_ph.push(Some(pixel_height));
        col_minx.push(Some(min_x));
        col_miny.push(Some(min_y));
        col_maxx.push(Some(max_x));
        col_maxy.push(Some(max_y));
        col_band.push(Some((idx + 1) as i64));
        col_st.push(Some(
            b["data_type"].as_str().unwrap_or("unknown").to_owned(),
        ));
        col_nd.push(b["nodata"].as_f64());
        col_sc.push(Some(b["scale"].as_f64().unwrap_or(1.0)));
        col_off.push(Some(b["offset"].as_f64().unwrap_or(0.0)));
        col_unit.push(
            b["unit"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(str::to_owned),
        );
        col_desc.push(description);
    }

    let mut tbl = SkdTable::new(n);
    tbl.push_str("location", col_loc)?;
    tbl.push_str("format", col_fmt)?;
    tbl.push_i64("width", col_w)?;
    tbl.push_i64("height", col_h)?;
    tbl.push_i64("band_count", col_bc)?;
    tbl.push_str("crs", col_crs)?;
    tbl.push_f64("pixel_width", col_pw)?;
    tbl.push_f64("pixel_height", col_ph)?;
    tbl.push_f64("min_x", col_minx)?;
    tbl.push_f64("min_y", col_miny)?;
    tbl.push_f64("max_x", col_maxx)?;
    tbl.push_f64("max_y", col_maxy)?;
    tbl.push_i64("band", col_band)?;
    tbl.push_str("scalar_type", col_st)?;
    tbl.push_f64("nodata", col_nd)?;
    tbl.push_f64("scale", col_sc)?;
    tbl.push_f64("offset", col_off)?;
    tbl.push_str("unit", col_unit)?;
    tbl.push_str("description", col_desc)?;
    Ok(tbl)
}

/* ============================================================================
 * 2. skarve_read_pixels(raster, [band, min_x, min_y, max_x, max_y, skip_nodata, max_pixels])
 * ============================================================================ */

pub struct ReadPixelsOpts {
    pub raster: String,
    pub band_1based: usize,
    pub bbox: Option<[f64; 4]>,
    pub skip_nodata: bool,
    pub max_pixels: usize,
    pub header_cache_dir: Option<String>,
    pub allow_http: bool,
}

pub fn build_read_pixels(opts: &ReadPixelsOpts) -> Result<SkdTable> {
    ensure!(opts.band_1based >= 1, "band is 1-based and must be >= 1");
    let max_pixels = if opts.max_pixels == 0 {
        DEFAULT_MAX_PIXELS
    } else {
        ensure!(
            opts.max_pixels <= HARD_MAX_PIXELS,
            "max_pixels exceeds hard cap of {HARD_MAX_PIXELS}"
        );
        opts.max_pixels
    };

    let mut engine = Skarve::new();
    let spec = build_source_spec(
        &opts.raster,
        opts.header_cache_dir.as_deref(),
        opts.allow_http,
    );
    let mut source = engine.infuse_spec(spec)?;
    let info = source.inspect()?;
    let grid = &info["metadata"]["grid"];
    let width = grid["width"].as_u64().context("missing grid.width")? as usize;
    let height = grid["height"].as_u64().context("missing grid.height")? as usize;
    let bands = info["metadata"]["bands"]
        .as_array()
        .context("missing metadata.bands")?;
    ensure!(
        opts.band_1based <= bands.len(),
        "band {} out of range for raster with {} band(s)",
        opts.band_1based,
        bands.len()
    );
    let tf = grid["transform"]
        .as_array()
        .filter(|a| a.len() == 6)
        .context("missing grid.transform")?;
    let t: [f64; 6] = [
        tf[0].as_f64().unwrap_or(0.0),
        tf[1].as_f64().unwrap_or(0.0),
        tf[2].as_f64().unwrap_or(0.0),
        tf[3].as_f64().unwrap_or(0.0),
        tf[4].as_f64().unwrap_or(0.0),
        tf[5].as_f64().unwrap_or(0.0),
    ];

    // Determine pixel window [col_start..col_end, row_start..row_end].
    let (c0, c1, r0, r1) = if let Some([bx0, by0, bx1, by1]) = opts.bbox {
        ensure!(
            bx0 <= bx1 && by0 <= by1,
            "invalid bbox: expected min_x <= max_x and min_y <= max_y"
        );
        let det = t[1] * t[5] - t[2] * t[4];
        ensure!(
            det.abs() > 0.0 && det.is_finite(),
            "singular raster affine transform"
        );
        let inv = |x: f64, y: f64| -> (f64, f64) {
            let dx = x - t[0];
            let dy = y - t[3];
            (
                (t[5] * dx - t[2] * dy) / det,
                (-t[4] * dx + t[1] * dy) / det,
            )
        };
        let cs = [inv(bx0, by0), inv(bx1, by0), inv(bx0, by1), inv(bx1, by1)];
        let min_c = cs.iter().map(|p| p.0).fold(f64::INFINITY, f64::min).floor();
        let max_c = cs
            .iter()
            .map(|p| p.0)
            .fold(f64::NEG_INFINITY, f64::max)
            .ceil();
        let min_r = cs.iter().map(|p| p.1).fold(f64::INFINITY, f64::min).floor();
        let max_r = cs
            .iter()
            .map(|p| p.1)
            .fold(f64::NEG_INFINITY, f64::max)
            .ceil();
        let c0 = (min_c.max(0.0) as usize).min(width);
        let c1 = (max_c.max(0.0) as usize).min(width);
        let r0 = (min_r.max(0.0) as usize).min(height);
        let r1 = (max_r.max(0.0) as usize).min(height);
        (c0, c1, r0, r1)
    } else {
        (0usize, width, 0usize, height)
    };

    if c0 >= c1 || r0 >= r1 {
        let mut empty = SkdTable::new(0);
        empty.push_i64("row", Vec::new())?;
        empty.push_i64("col", Vec::new())?;
        empty.push_f64("x", Vec::new())?;
        empty.push_f64("y", Vec::new())?;
        empty.push_f64("value", Vec::new())?;
        return Ok(empty);
    }

    let win_w = c1 - c0;
    let win_h = r1 - r0;
    let total_win = win_w
        .checked_mul(win_h)
        .context("pixel window size overflow")?;
    ensure!(
        opts.skip_nodata || total_win <= max_pixels,
        "requested window has {total_win} pixels, exceeding max_pixels={max_pixels}; narrow the bbox or raise max_pixels"
    );

    let band_idx0 = opts.band_1based - 1;
    let stripe_rows = (65_536 / win_w).max(1).min(win_h);
    let max_stripe_cells = win_w * stripe_rows;
    let mut raw_buf = vec![0u8; max_stripe_cells * 9 + 64];

    let cap = total_win.min(max_pixels);
    let mut out_row = Vec::with_capacity(cap);
    let mut out_col = Vec::with_capacity(cap);
    let mut out_x = Vec::with_capacity(cap);
    let mut out_y = Vec::with_capacity(cap);
    let mut out_val = Vec::with_capacity(cap);

    let mut cur_r = r0;
    while cur_r < r1 {
        let h = (r1 - cur_r).min(stripe_rows);
        let desc = source.read_window(
            [c0, cur_r, win_w, h],
            vec![band_idx0],
            &mut raw_buf,
            64 << 20,
        )?;
        let bdesc = &desc["bands"][0];
        let scalar_type = bdesc["scalarType"]
            .as_str()
            .context("missing scalarType in window descriptor")?;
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

        for dr in 0..h {
            let rr = cur_r + dr;
            let ry = rr as f64 + 0.5;
            for dc in 0..win_w {
                let cc = c0 + dc;
                let cell = dr * win_w + dc;
                let sample_start = byte_off + cell * width_bytes;
                let raw_val = decode_raw_scalar_le(
                    scalar_type,
                    &raw_buf[sample_start..sample_start + width_bytes],
                )?;
                let mask_val = raw_buf[mask_off + cell];
                let norm =
                    normalize_pixel_sample(raw_val, mask_val, nodata, scale, offset, is_f32)?;
                if opts.skip_nodata && norm.is_none() {
                    continue;
                }
                ensure!(
                    out_row.len() < max_pixels,
                    "valid pixels exceeded max_pixels={max_pixels}; narrow the bbox or raise max_pixels"
                );
                let cx = cc as f64 + 0.5;
                let gx = t[0] + t[1] * cx + t[2] * ry;
                let gy = t[3] + t[4] * cx + t[5] * ry;
                out_row.push(Some(rr as i64));
                out_col.push(Some(cc as i64));
                out_x.push(Some(gx));
                out_y.push(Some(gy));
                out_val.push(norm);
            }
        }
        cur_r += h;
    }

    let n = out_row.len();
    let mut tbl = SkdTable::new(n);
    tbl.push_i64("row", out_row)?;
    tbl.push_i64("col", out_col)?;
    tbl.push_f64("x", out_x)?;
    tbl.push_f64("y", out_y)?;
    tbl.push_f64("value", out_val)?;
    Ok(tbl)
}

/* ============================================================================
 * 3. skarve_compile_skv(source, output, [options...])
 * ============================================================================ */

pub struct CompileSkvOpts {
    pub source: String,
    pub output: String,
    pub chunk_edge: Option<usize>,
    pub band_group: Option<usize>,
    pub payload_layout: Option<String>,
    pub codec: Option<String>,
    pub predictor: Option<String>,
    pub compression_level: Option<u32>,
    pub summaries: Option<bool>,
    pub allow_http: bool,
}

pub fn build_compile_skv(opts: &CompileSkvOpts) -> Result<SkdTable> {
    let mut copt = CompileOptions::default();
    if let Some(edge) = opts.chunk_edge {
        copt.chunk_edge = edge;
    }
    if let Some(bg) = opts.band_group {
        copt.band_group = bg;
    }
    if let Some(ref pl) = opts.payload_layout {
        copt.payload_layout = pl.clone();
    }
    if let Some(ref codec) = opts.codec {
        copt.codec = codec.clone();
    }
    if let Some(ref pred) = opts.predictor {
        copt.predictor = pred.clone();
    }
    if let Some(lvl) = opts.compression_level {
        copt.compression_level = lvl;
    }
    if let Some(sum) = opts.summaries {
        copt.summaries = sum;
    }

    let mut engine = Skarve::new();
    let spec = build_source_spec(&opts.source, None, opts.allow_http);
    let mut source = engine.infuse_spec(spec)?;
    let receipt = source.compile(&opts.output, &copt)?;

    let mut tbl = SkdTable::new(1);
    tbl.push_str("source", vec![Some(opts.source.clone())])?;
    tbl.push_str(
        "output",
        vec![Some(
            receipt["output"]
                .as_str()
                .unwrap_or(&opts.output)
                .to_owned(),
        )],
    )?;
    tbl.push_i64(
        "bytes",
        vec![receipt["byte_length"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64(
        "leaf_chunks",
        vec![receipt["leaf_chunks"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64(
        "width",
        vec![receipt["grid"]["width"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64(
        "height",
        vec![receipt["grid"]["height"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64("bands", vec![receipt["bands"].as_u64().map(|v| v as i64)])?;
    tbl.push_i64(
        "chunk_edge",
        vec![receipt["chunk_edge"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_str(
        "payload_layout",
        vec![receipt["payload_layout"].as_str().map(str::to_owned)],
    )?;
    tbl.push_str("codec", vec![receipt["codec"].as_str().map(str::to_owned)])?;
    tbl.push_str(
        "predictor",
        vec![receipt["predictor"].as_str().map(str::to_owned)],
    )?;
    tbl.push_bool("summaries", vec![receipt["summaries"].as_bool()])?;
    tbl.push_str(
        "root_blake3",
        vec![receipt["root_blake3"].as_str().map(str::to_owned)],
    )?;
    tbl.push_f64("elapsed_ms", vec![receipt["elapsed_ms"].as_f64()])?;
    Ok(tbl)
}

/* ============================================================================
 * 4. skarve_verify_skv(path VARCHAR)
 * ============================================================================ */

pub fn build_verify_skv(path: &str) -> Result<SkdTable> {
    let mut engine = Skarve::new();
    let res = engine.request(json!({
        "op": "verify_skv",
        "spec": { "location": path, "format": "skv" }
    }))?;

    let mut tbl = SkdTable::new(1);
    tbl.push_str("path", vec![Some(path.to_owned())])?;
    tbl.push_bool("verified", vec![res["verified"].as_bool()])?;
    tbl.push_i64("version", vec![res["version"].as_u64().map(|v| v as i64)])?;
    tbl.push_i64(
        "bands",
        vec![res["all_stored_bands"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64(
        "leaf_chunks",
        vec![res["leaf_chunks"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64("records", vec![res["records"].as_u64().map(|v| v as i64)])?;
    tbl.push_i64(
        "summary_states_verified",
        vec![res["summary_states_verified"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_i64(
        "decoded_raw_bytes",
        vec![res["decoded_raw_bytes"].as_u64().map(|v| v as i64)],
    )?;
    tbl.push_str(
        "root_blake3",
        vec![res["root_blake3"].as_str().map(str::to_owned)],
    )?;
    tbl.push_f64("verification_ms", vec![res["verification_ms"].as_f64()])?;
    Ok(tbl)
}

/* ============================================================================
 * 5. skarve_export_header(source VARCHAR, output VARCHAR [, include_directory BOOLEAN])
 * ============================================================================ */

pub fn build_export_header(
    source_path: &str,
    output_path: &str,
    include_directory: bool,
    allow_http: bool,
) -> Result<SkdTable> {
    let resolved_output = if std::path::Path::new(output_path).is_dir() {
        crate::cache::header_cache_file_path(source_path, output_path)
            .to_string_lossy()
            .into_owned()
    } else {
        output_path.to_owned()
    };
    let mut engine = Skarve::new();
    let spec = build_source_spec(source_path, None, allow_http);
    let mut source = engine.infuse_spec(spec)?;
    let res = source.export_header_to_path(&resolved_output, None, include_directory)?;
    let bytes = res["bytes"]
        .as_u64()
        .or_else(|| res["byte_length"].as_u64())
        .or_else(|| std::fs::metadata(&resolved_output).ok().map(|m| m.len()))
        .map(|v| v as i64);

    let mut tbl = SkdTable::new(1);
    tbl.push_str("source", vec![Some(source_path.to_owned())])?;
    tbl.push_str("output", vec![Some(resolved_output)])?;
    tbl.push_i64("bytes", vec![bytes])?;
    tbl.push_bool("include_directory", vec![Some(include_directory)])?;
    Ok(tbl)
}

/* ============================================================================
 * 6. skarve_stats_list() & skarve_cache_info()
 * ============================================================================ */

pub fn build_stats_list() -> Result<SkdTable> {
    const CATALOG: &[(&str, &str, &str)] = &[
        (
            "count",
            "coverage",
            "Sum of fractional pixel coverage fractions over valid cells",
        ),
        (
            "coverage",
            "coverage",
            "Fraction of total zone area covered by valid cells (0..1)",
        ),
        ("valid", "coverage", "Number of valid touched pixels"),
        (
            "missing",
            "coverage",
            "Fractional cell coverage of NoData/masked cells inside the zone",
        ),
        (
            "area",
            "coverage",
            "Geodesic/planar valid area on the ground",
        ),
        (
            "sum",
            "moment",
            "Exact compensated fractional coverage-weighted sum",
        ),
        (
            "mean",
            "moment",
            "Coverage-weighted arithmetic mean over valid cells",
        ),
        (
            "min",
            "order",
            "Minimum valid pixel value touched by the zone",
        ),
        (
            "max",
            "order",
            "Maximum valid pixel value touched by the zone",
        ),
        (
            "std",
            "moment",
            "Population standard deviation (compensated + exact fallback)",
        ),
        (
            "var",
            "moment",
            "Population variance (compensated + exact fallback)",
        ),
        (
            "median",
            "quantile",
            "Exact inverted-CDF coverage-weighted median (interval-certified)",
        ),
        (
            "pXX / qXX",
            "quantile",
            "Arbitrary exact percentile/quantile (e.g. p10, p25, p75, p90, p95, p99)",
        ),
        (
            "majority",
            "categorical",
            "Most-covered pixel class value (exact fractional weights)",
        ),
        (
            "minority",
            "categorical",
            "Least-covered pixel class value (exact fractional weights)",
        ),
        (
            "variety",
            "categorical",
            "Count of distinct valid values inside the zone",
        ),
        (
            "weighted_sum",
            "weighted",
            "Sum weighted by pixel coverage and explicit weight raster/band/area",
        ),
        (
            "weighted_mean",
            "weighted",
            "Mean weighted by pixel coverage and explicit weight raster/band/area",
        ),
    ];
    let mut names = Vec::with_capacity(CATALOG.len());
    let mut cats = Vec::with_capacity(CATALOG.len());
    let mut descs = Vec::with_capacity(CATALOG.len());
    for &(n, c, d) in CATALOG {
        names.push(Some(n.to_owned()));
        cats.push(Some(c.to_owned()));
        descs.push(Some(d.to_owned()));
    }
    let mut tbl = SkdTable::new(CATALOG.len());
    tbl.push_str("name", names)?;
    tbl.push_str("category", cats)?;
    tbl.push_str("description", descs)?;
    Ok(tbl)
}

pub fn build_cache_info() -> Result<SkdTable> {
    let entries = cache_snapshot();
    let n = entries.len();
    let mut r = Vec::with_capacity(n);
    let mut k = Vec::with_capacity(n);
    let mut c = Vec::with_capacity(n);
    let mut h = Vec::with_capacity(n);
    let mut m = Vec::with_capacity(n);
    for (raster, kind, cached, hits, misses) in entries {
        r.push(Some(raster));
        k.push(Some(kind));
        c.push(Some(cached));
        h.push(Some(hits));
        m.push(Some(misses));
    }
    let mut tbl = SkdTable::new(n);
    tbl.push_str("raster", r)?;
    tbl.push_str("kind", k)?;
    tbl.push_i64("cached_handles", c)?;
    tbl.push_i64("hits", h)?;
    tbl.push_i64("misses", m)?;
    Ok(tbl)
}

pub fn parse_bbox_csv(csv: &str) -> Result<[f64; 4]> {
    let parts: Vec<&str> = csv
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    ensure!(
        parts.len() == 4,
        "bbox must have exactly 4 comma-separated numbers: 'min_x,min_y,max_x,max_y'"
    );
    let mut out = [0.0f64; 4];
    for (i, p) in parts.iter().enumerate() {
        out[i] = p
            .parse::<f64>()
            .with_context(|| format!("invalid bbox coordinate '{p}'"))?;
        ensure!(out[i].is_finite(), "bbox coordinate must be finite");
    }
    ensure!(
        out[0] <= out[2] && out[1] <= out[3],
        "invalid bbox: min_x <= max_x and min_y <= max_y required"
    );
    Ok(out)
}

pub fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn parse_raster_list_with_opts(
    raw: &str,
    header_cache_dir: Option<&str>,
    allow_http: bool,
) -> Result<Vec<Value>> {
    let trimmed = raw.trim();
    ensure!(!trimmed.is_empty(), "raster path must not be empty");
    let items: Vec<Value> = if trimmed.starts_with('[') {
        let arr: Vec<Value> = serde_json::from_str(trimmed)
            .context("invalid JSON array for raster list (expected array of strings or specs)")?;
        ensure!(!arr.is_empty(), "raster list must not be empty");
        arr
    } else {
        vec![Value::String(trimmed.to_owned())]
    };
    Ok(items
        .into_iter()
        .map(|item| match item {
            Value::String(loc) => {
                let spec = build_source_spec(&loc, header_cache_dir, allow_http);
                if spec.get("http").is_some() {
                    spec
                } else {
                    Value::String(loc)
                }
            }
            other => other,
        })
        .collect())
}
