//! Integration tests for `skarve zonal-stats` (and `skarve zonal` alias) CLI subcommand.

use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

/// Write a valid uncompressed Float32 GeoTIFF (EPSG:32631 or EPSG:4326) with zero external tools.
fn write_geotiff(
    path: &Path,
    width: u32,
    height: u32,
    bands: &[Vec<f32>],
    transform: [f64; 6],
    epsg: u16,
    nodata: f64,
) {
    let num_bands = bands.len() as u32;
    let mut pixels = Vec::with_capacity((width * height * num_bands * 4) as usize);
    for y in 0..height as usize {
        for x in 0..width as usize {
            for b in bands {
                pixels.extend_from_slice(&b[y * width as usize + x].to_le_bytes());
            }
        }
    }

    let pixel_scale = [transform[1].abs(), transform[5].abs(), 0.0f64];
    let tiepoint = [0.0f64, 0.0, 0.0, transform[0], transform[3], 0.0];
    let (model_type, crs_key): (u16, u16) = if epsg == 4326 { (2, 2048) } else { (1, 3072) };
    let geokeys: [u16; 16] = [
        1, 1, 0, 3, 1024, 0, 1, model_type, 1025, 0, 1, 1, crs_key, 0, 1, epsg,
    ];
    let mut nodata_bytes = format!("{nodata}\0").into_bytes();

    let mut out = Vec::new();
    out.extend_from_slice(b"II");
    out.extend_from_slice(&42u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // patched with IFD offset

    let pixel_offset = out.len() as u32;
    out.extend_from_slice(&pixels);
    let align = |buf: &mut Vec<u8>| {
        if buf.len() % 2 == 1 {
            buf.push(0);
        }
    };

    let bps_offset = if num_bands > 2 {
        align(&mut out);
        let off = out.len() as u32;
        for _ in 0..num_bands {
            out.extend_from_slice(&32u16.to_le_bytes());
        }
        Some(off)
    } else {
        None
    };
    let sf_offset = if num_bands > 2 {
        align(&mut out);
        let off = out.len() as u32;
        for _ in 0..num_bands {
            out.extend_from_slice(&3u16.to_le_bytes());
        }
        Some(off)
    } else {
        None
    };

    align(&mut out);
    let scale_offset = out.len() as u32;
    for v in pixel_scale {
        out.extend_from_slice(&v.to_le_bytes());
    }

    align(&mut out);
    let tie_offset = out.len() as u32;
    for v in tiepoint {
        out.extend_from_slice(&v.to_le_bytes());
    }

    align(&mut out);
    let gk_offset = out.len() as u32;
    for v in geokeys {
        out.extend_from_slice(&v.to_le_bytes());
    }

    let nd_len = nodata_bytes.len() as u32;
    let nd_val = if nodata_bytes.len() > 4 {
        align(&mut out);
        let off = out.len() as u32;
        out.extend_from_slice(&nodata_bytes);
        off
    } else {
        nodata_bytes.resize(4, 0);
        u32::from_le_bytes(nodata_bytes[..4].try_into().unwrap())
    };

    align(&mut out);
    let ifd_offset = out.len() as u32;
    out[4..8].copy_from_slice(&ifd_offset.to_le_bytes());

    let mut entries: Vec<(u16, u16, u32, u32)> = vec![
        (256, 4, 1, width),
        (257, 4, 1, height),
        (
            258,
            3,
            num_bands,
            bps_offset.unwrap_or(if num_bands == 1 { 32 } else { 32 | (32 << 16) }),
        ),
        (259, 3, 1, 1),
        (262, 3, 1, 1),
        (273, 4, 1, pixel_offset),
        (277, 3, 1, num_bands),
        (278, 4, 1, height),
        (279, 4, 1, pixels.len() as u32),
        (284, 3, 1, 1),
        (
            339,
            3,
            num_bands,
            sf_offset.unwrap_or(if num_bands == 1 { 3 } else { 3 | (3 << 16) }),
        ),
        (33550, 12, 3, scale_offset),
        (33922, 12, 6, tie_offset),
        (34735, 3, geokeys.len() as u32, gk_offset),
        (42113, 2, nd_len, nd_val),
    ];
    entries.sort_by_key(|e| e.0);

    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for (tag, ty, count, val) in entries {
        out.extend_from_slice(&tag.to_le_bytes());
        out.extend_from_slice(&ty.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        out.extend_from_slice(&val.to_le_bytes());
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    fs::write(path, out).unwrap();
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
    json!({
        "type": "Polygon",
        "coordinates": [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]]
    })
}

#[test]
fn cli_zonal_stats_supports_files_stacks_external_weights_and_formats() {
    let dir = tempfile::tempdir().unwrap();
    let (w, h) = (8usize, 8usize);
    let transform = [500_000.0, 10.0, 0.0, 6_000_000.0, 0.0, -10.0];
    let mut vals = vec![0.0f32; w * h];
    let mut wts = vec![0.0f32; w * h];
    let mut cls = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            vals[i] = if x == 0 && y == 0 {
                -9999.0
            } else {
                (y * 10 + x + 1) as f32
            };
            wts[i] = (1 + (x % 3)) as f32;
            cls[i] = if (x + y) % 2 == 0 { 1.0 } else { 2.0 };
        }
    }

    let val_tif = dir.path().join("values.tif");
    let wt_tif = dir.path().join("weights.tif");
    let coarse_tif = dir.path().join("coarse.tif");
    write_geotiff(
        &val_tif,
        w as u32,
        h as u32,
        &[vals],
        transform,
        32631,
        -9999.0,
    );
    write_geotiff(
        &wt_tif,
        w as u32,
        h as u32,
        &[cls, wts],
        transform,
        32631,
        -9999.0,
    );
    write_geotiff(
        &coarse_tif,
        4,
        4,
        &[vec![12.5f32; 16]],
        [500_000.0, 20.0, 0.0, 6_000_000.0, 0.0, -20.0],
        32631,
        -9999.0,
    );

    let zones_path = dir.path().join("zones.geojson");
    let fc = json!({
        "type": "FeatureCollection",
        "features": [
            {
                "type": "Feature",
                "properties": {"name": "alpha", "tag": "a,b"},
                "geometry": rect(500_000.0, 5_999_960.0, 500_040.0, 6_000_000.0)
            },
            {
                "type": "Feature",
                "properties": {"name": "outside", "tag": "none"},
                "geometry": rect(502_000.0, 5_998_000.0, 502_050.0, 5_998_050.0)
            }
        ]
    });
    fs::write(&zones_path, serde_json::to_string(&fc).unwrap()).unwrap();

    let bin = env!("CARGO_BIN_EXE_raster-engine");

    // 1. Default CSV to stdout with --include and CSV quoting of "a,b"
    let out_csv = Command::new(bin)
        .args([
            "zonal-stats",
            zones_path.to_str().unwrap(),
            val_tif.to_str().unwrap(),
            "--crs",
            "EPSG:32631",
            "--include",
            "name,tag",
            "--stats",
            "count,min,max,min_center_x,max_center_y",
        ])
        .output()
        .unwrap();
    assert!(
        out_csv.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_csv.stderr)
    );
    let csv_text = String::from_utf8(out_csv.stdout).unwrap();
    let lines: Vec<&str> = csv_text.lines().collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], "name,tag,count,min,max,min_center_x,max_center_y");
    assert_eq!(lines[1], "alpha,\"a,b\",15,2,34,500015,5999965");
    assert_eq!(lines[2], "outside,none,0,,,,");

    // 2. Alias `zonal`, external weights raster, weighted_cv, and GeoJSON file output
    let gj_out = dir.path().join("result.geojson");
    let out_w = Command::new(bin)
        .args([
            "zonal",
            zones_path.to_str().unwrap(),
            val_tif.to_str().unwrap(),
            "--crs",
            "EPSG:32631",
            "--weights",
            wt_tif.to_str().unwrap(),
            "--weights-band",
            "2",
            "--stats",
            "weighted_mean,weighted_cv",
            "--include",
            "name",
            "-o",
            gj_out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        out_w.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_w.stderr)
    );
    let parsed_gj: Value = serde_json::from_str(&fs::read_to_string(&gj_out).unwrap()).unwrap();
    assert_eq!(parsed_gj["type"], "FeatureCollection");
    assert_eq!(parsed_gj["features"][0]["properties"]["name"], "alpha");
    assert!(
        parsed_gj["features"][0]["properties"]["weighted_mean"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    assert!(
        parsed_gj["features"][0]["properties"]["weighted_cv"]
            .as_f64()
            .unwrap()
            > 0.0
    );
    assert!(parsed_gj["features"][1]["properties"]["weighted_mean"].is_null());

    // 3. Multi-raster aligned stack AND mixed-grid stack in JSON output
    let out_stack = Command::new(bin)
        .args([
            "zonal-stats",
            zones_path.to_str().unwrap(),
            val_tif.to_str().unwrap(),
            wt_tif.to_str().unwrap(),
            "--crs",
            "EPSG:32631",
            "--stats",
            "mean",
            "--format",
            "json",
        ])
        .output()
        .unwrap();
    assert!(
        out_stack.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_stack.stderr)
    );
    let rows: Vec<Value> = serde_json::from_slice(&out_stack.stdout).unwrap();
    assert!(rows[0]["values_mean"].as_f64().is_some());
    assert!(rows[0]["weights_band_1_mean"].as_f64().is_some());
    assert!(rows[0]["weights_band_2_mean"].as_f64().is_some());

    let out_mixed = Command::new(bin)
        .args([
            "zonal-stats",
            zones_path.to_str().unwrap(),
            val_tif.to_str().unwrap(),
            coarse_tif.to_str().unwrap(),
            "--crs",
            "EPSG:32631",
            "--stats",
            "mean",
            "--format",
            "jsonl",
        ])
        .output()
        .unwrap();
    assert!(
        out_mixed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out_mixed.stderr)
    );
    let first_line: Value = serde_json::from_str(
        std::str::from_utf8(&out_mixed.stdout)
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(first_line["coarse_mean"].as_f64().unwrap(), 12.5);

    // 4. Fail-closed on CRS mismatch without --reproject (zones default to EPSG:4326 vs EPSG:32631)
    let bad_crs = Command::new(bin)
        .args([
            "zonal-stats",
            zones_path.to_str().unwrap(),
            val_tif.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!bad_crs.status.success());
    let err_msg = String::from_utf8_lossy(&bad_crs.stderr);
    assert!(
        err_msg.contains("reprojection"),
        "expected explicit CRS mismatch error, got: {err_msg}"
    );
}
