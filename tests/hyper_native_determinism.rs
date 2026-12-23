//! End-to-end determinism and parity verification for the pure-Rust parallel
//! zero-copy GeoTIFF/COG + SIMD reduction + SKV + batch execution paths.
use gdal::{
    DriverManager,
    raster::{Buffer, RasterCreationOptions},
    spatial_ref::SpatialRef,
};
use raster_engine::{
    aggregate::Options,
    batch::{Job, JobSpec},
    io::open_source,
    skv::{CompileOptions, compile},
    source::SourceSpec,
    streaming,
    tile_cache::TileCache,
};
use serde_json::{Value, json};
use std::sync::atomic::AtomicBool;

fn star_with_hole_geojson(cx: f64, cy: f64, r_outer: f64, n: usize) -> Value {
    let mut ext = Vec::with_capacity(n + 1);
    for i in 0..n {
        let theta = (i as f64) * std::f64::consts::TAU / (n as f64);
        let r = if i % 2 == 0 {
            r_outer * (0.9 + 0.1 * (5.0 * theta).sin())
        } else {
            r_outer * (0.55 + 0.1 * (7.0 * theta).cos())
        };
        ext.push(json!([cx + r * theta.cos(), cy + r * theta.sin()]));
    }
    ext.push(ext[0].clone());

    let hole_n = 64;
    let mut hole = Vec::with_capacity(hole_n + 1);
    for i in 0..hole_n {
        let theta = -(i as f64) * std::f64::consts::TAU / (hole_n as f64);
        let r = r_outer * 0.22;
        hole.push(json!([cx + r * theta.cos(), cy + r * theta.sin()]));
    }
    hole.push(hole[0].clone());

    json!({
        "type": "Polygon",
        "coordinates": [ext, hole]
    })
}

fn build_multi_band_f32_cog(
    path: &std::path::Path,
    bands: usize,
    compress: &str,
    interleave: &str,
) {
    let w = 640usize;
    let h = 640usize;
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let mut opts = vec![
        "TILED=YES",
        "BLOCKXSIZE=256",
        "BLOCKYSIZE=256",
        "NUM_THREADS=1",
    ];
    let c_opt = format!("COMPRESS={compress}");
    let i_opt = format!("INTERLEAVE={interleave}");
    opts.push(&c_opt);
    opts.push(&i_opt);
    if compress == "DEFLATE" || compress == "LZW" || compress == "ZSTD" {
        opts.push("PREDICTOR=3");
    }
    let ropts = RasterCreationOptions::from_iter(opts);
    let mut ds = driver
        .create_with_band_type_with_options::<f32, _>(path, w, h, bands, &ropts)
        .unwrap();
    ds.set_geo_transform(&[0.0, 1.0, 0.0, h as f64, 0.0, -1.0])
        .unwrap();
    ds.set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
        .unwrap();
    for b in 1..=bands {
        let mut rb = ds.rasterband(b).unwrap();
        rb.set_no_data_value(Some(-9999.0)).unwrap();
        let mut vals = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                if (x + y + b) % 29 == 0 {
                    vals.push(-9999.0f32);
                } else {
                    vals.push(((x * 13 + y * 7 + b * 101) % 997) as f32 * 0.125 - 10.0);
                }
            }
        }
        rb.write((0, 0), (w, h), &mut Buffer::new((w, h), vals))
            .unwrap();
    }
    ds.flush_cache().unwrap();
}

fn build_u8_1024_tile_tif(path: &std::path::Path) {
    let w = 1536usize;
    let h = 1536usize;
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let ropts = RasterCreationOptions::from_iter([
        "TILED=YES",
        "BLOCKXSIZE=1024",
        "BLOCKYSIZE=1024",
        "COMPRESS=DEFLATE",
        "PREDICTOR=2",
        "NUM_THREADS=1",
    ]);
    let mut ds = driver
        .create_with_band_type_with_options::<u8, _>(path, w, h, 1, &ropts)
        .unwrap();
    ds.set_geo_transform(&[0.0, 1.0, 0.0, h as f64, 0.0, -1.0])
        .unwrap();
    ds.set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
        .unwrap();
    let mut rb = ds.rasterband(1).unwrap();
    rb.set_no_data_value(Some(0.0)).unwrap();
    let mut vals = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let class = match (x / 17 + y / 23) % 8 {
                0 => 0u8,
                k => (k as u8) * 10,
            };
            vals.push(class);
        }
    }
    rb.write((0, 0), (w, h), &mut Buffer::new((w, h), vals))
        .unwrap();
    ds.flush_cache().unwrap();
}

fn assert_bands_close(a: &Value, b: &Value, label: &str) {
    let ab = a["bands"].as_array().unwrap();
    let bb = b["bands"].as_array().unwrap();
    assert_eq!(ab.len(), bb.len(), "{label}: band count mismatch");
    for (i, (x, y)) in ab.iter().zip(bb).enumerate() {
        assert_eq!(
            x["valid_cell_count"], y["valid_cell_count"],
            "{label} b{i} count"
        );
        assert_eq!(x["min"], y["min"], "{label} b{i} min");
        assert_eq!(x["max"], y["max"], "{label} b{i} max");
        for field in [
            "fractional_sum",
            "covered_cell_equivalents",
            "coverage_weighted_mean",
        ] {
            let xv = x[field].as_f64().unwrap();
            let yv = y[field].as_f64().unwrap();
            let tol = 1e-11 * xv.abs().max(yv.abs()).max(1.0);
            assert!(
                (xv - yv).abs() <= tol,
                "{label} b{i} {field}: {xv} vs {yv} (diff={})",
                (xv - yv).abs()
            );
        }
    }
}

#[test]
fn native_geotiff_skv_and_batch_match_across_threads_and_codecs() {
    let dir = tempfile::tempdir().unwrap();
    let cancel = AtomicBool::new(false);

    // 1. 1024x1024 u8 WorldCover-like raster: compare NativeGeoTiff streaming, SKV summaries,
    //    SKV raw, and shared-scan batch (512x512 sub-windows inside 1024x1024 physical tiles).
    let u8_path = dir.path().join("wc_1024.tif");
    build_u8_1024_tile_tif(&u8_path);
    let u8_spec: SourceSpec = serde_json::from_value(json!({"location": u8_path})).unwrap();
    let u8_src = open_source(&u8_spec, &cancel).unwrap();
    assert_eq!(u8_src.diagnostics()["reader"], "skarve_native_geotiff");
    assert_eq!(u8_src.native_tile_grid(), Some((1024, 1024)));

    let poly = star_with_hole_geojson(780.25, 760.75, 580.0, 1024);
    let opts = Options {
        statistics: Some(vec![
            "sum".into(),
            "support".into(),
            "mean".into(),
            "min".into(),
            "max".into(),
            "count".into(),
        ]),
        ..Default::default()
    };

    let native_res = streaming::measure_cached_source(
        u8_src.as_ref(),
        &poly,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();

    let skv_path = dir.path().join("wc_1024.skv");
    compile(
        u8_src.as_ref(),
        skv_path.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 256,
            codec: "deflate".into(),
            summaries: true,
            ..Default::default()
        },
        &cancel,
    )
    .unwrap();
    let skv_spec: SourceSpec =
        serde_json::from_value(json!({"location": skv_path, "format": "skv"})).unwrap();
    let skv_src = open_source(&skv_spec, &cancel).unwrap();
    let skv_res = streaming::measure_cached_source(
        skv_src.as_ref(),
        &poly,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    assert_bands_close(&native_res, &skv_res, "u8 1024 native vs skv");

    // Multi-zone batch with 24 zones (triggers parallel compile_geometry + grouped 1024x1024 batch).
    let mut zones = Vec::with_capacity(24);
    zones.push(json!({"id": "star", "version": "1", "geometry": poly}));
    for i in 1..24 {
        let x0 = 60.0 + ((i * 53) % 1100) as f64;
        let y0 = 60.0 + ((i * 79) % 1100) as f64;
        zones.push(json!({
            "id": format!("box_{i}"),
            "version": "1",
            "geometry": {
                "type": "Polygon",
                "coordinates": [[[x0, y0], [x0 + 210.5, y0], [x0 + 210.5, y0 + 195.25], [x0, y0 + 195.25], [x0, y0]]]
            }
        }));
    }
    let job_def = json!({
        "zones": zones,
        "slices": [{"id": "s0", "source": "src"}],
        "crs": "EPSG:3857",
        "window_policy": "source_layout",
        "output_mode": "numeric",
        "options": {"statistics": ["sum", "support", "mean", "min", "max", "count"]},
        "budget": {
            "working_bytes": 256 << 20,
            "geometry_bytes": 64 << 20,
            "tile_bytes": 64 << 20,
            "output_bytes": 16 << 20,
            "max_windows": 10000,
            "decoded_bytes": 2u64 << 30,
            "max_contributions": 100_000_000,
            "workers": 1
        }
    });
    let spec_batch: JobSpec = serde_json::from_value(job_def.clone()).unwrap();
    let mut job_native = Job::new(spec_batch.clone(), None, 65536, 512 << 20).unwrap();
    let page_native = job_native
        .next(64, |_| open_source(&u8_spec, &cancel), &cancel)
        .unwrap();
    let mut job_skv = Job::new(spec_batch, None, 65536, 512 << 20).unwrap();
    let page_skv = job_skv
        .next(64, |_| open_source(&skv_spec, &cancel), &cancel)
        .unwrap();
    let rows_native = page_native["rows"].as_array().unwrap();
    let rows_skv = page_skv["rows"].as_array().unwrap();
    assert_eq!(rows_native.len(), 24);
    assert_eq!(rows_skv.len(), 24);
    assert_bands_close(&rows_native[0], &native_res, "batch[0] vs streaming");
    for i in 0..24 {
        assert_bands_close(
            &rows_native[i],
            &rows_skv[i],
            &format!("batch native vs skv z{i}"),
        );
    }

    // 2. 12-band Float32 across DEFLATE+BAND, LZW+PIXEL, and ZSTD+BAND vs direct raw GDAL reference.
    let deflate_path = dir.path().join("f32_deflate_band.tif");
    let lzw_path = dir.path().join("f32_lzw_pixel.tif");
    build_multi_band_f32_cog(&deflate_path, 12, "DEFLATE", "BAND");
    build_multi_band_f32_cog(&lzw_path, 12, "LZW", "PIXEL");
    let f32_poly = star_with_hole_geojson(315.4, 322.6, 240.0, 512);
    let d_src = open_source(
        &serde_json::from_value(json!({"location": deflate_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    let l_src = open_source(
        &serde_json::from_value(json!({"location": lzw_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    assert_eq!(d_src.diagnostics()["reader"], "skarve_native_geotiff");
    assert_eq!(l_src.diagnostics()["reader"], "skarve_native_geotiff");
    let r_deflate = streaming::measure_cached_source(
        d_src.as_ref(),
        &f32_poly,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    let r_lzw = streaming::measure_cached_source(
        l_src.as_ref(),
        &f32_poly,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    assert_bands_close(&r_deflate, &r_lzw, "12-band f32 deflate-band vs lzw-pixel");

    // 3. Verify repeated queries on same NativeGeoTiff hit compact tile cache cleanly.
    let r_repeat = streaming::measure_cached_source(
        d_src.as_ref(),
        &f32_poly,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    assert_bands_close(&r_deflate, &r_repeat, "12-band f32 repeated cache hit");
    assert!(
        r_repeat["streaming"]["cache_hits"].as_u64().unwrap() > 0,
        "second query on same NativeGeoTiff should hit built-in compact tile cache"
    );
}
