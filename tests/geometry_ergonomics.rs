use gdal::{
    DriverManager,
    raster::{Buffer, RasterCreationOptions},
    spatial_ref::{AxisMappingStrategy, CoordTransform, SpatialRef},
};
use raster_engine::{
    api::{CarveOptions, Skarve},
    geometry::{normalize_geometry, wkb_bytes_to_geojson, wkb_to_value},
    model::{Band, Grid, Raster},
    session::{Session, request},
    source::{BandMetadata, RasterMetadata, ReadMetrics, WindowSource},
    spherical,
};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, sync::atomic::AtomicBool};

fn push_u32(buf: &mut Vec<u8>, v: u32, le: bool) {
    if le {
        buf.extend_from_slice(&v.to_le_bytes());
    } else {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn push_f64(buf: &mut Vec<u8>, v: f64, le: bool) {
    if le {
        buf.extend_from_slice(&v.to_le_bytes());
    } else {
        buf.extend_from_slice(&v.to_be_bytes());
    }
}

fn encode_wkb_polygon(rings: &[&[[f64; 2]]], le: bool, srid: Option<u32>) -> Vec<u8> {
    let mut out = Vec::new();
    out.push(if le { 1 } else { 0 });
    let mut ty = 3u32;
    if srid.is_some() {
        ty |= 0x2000_0000;
    }
    push_u32(&mut out, ty, le);
    if let Some(code) = srid {
        push_u32(&mut out, code, le);
    }
    push_u32(&mut out, rings.len() as u32, le);
    for ring in rings {
        push_u32(&mut out, ring.len() as u32, le);
        for &[x, y] in *ring {
            push_f64(&mut out, x, le);
            push_f64(&mut out, y, le);
        }
    }
    out
}

fn encode_wkb_multipolygon(parts: &[Vec<&[[f64; 2]]>], le: bool) -> Vec<u8> {
    let mut out = Vec::new();
    out.push(if le { 1 } else { 0 });
    push_u32(&mut out, 6u32, le);
    push_u32(&mut out, parts.len() as u32, le);
    for rings in parts {
        out.extend_from_slice(&encode_wkb_polygon(rings, le, None));
    }
    out
}

fn write_projected_tiff(
    path: &Path,
    epsg: u32,
    origin_x: f64,
    origin_y: f64,
    pixel_w: f64,
    pixel_h: f64,
    width: usize,
    height: usize,
) {
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let opts = RasterCreationOptions::from_iter(["TILED=YES", "BLOCKXSIZE=16", "BLOCKYSIZE=16"]);
    let mut ds = driver
        .create_with_band_type_with_options::<f32, _>(path, width, height, 1, &opts)
        .unwrap();
    ds.set_geo_transform(&[origin_x, pixel_w, 0.0, origin_y, 0.0, pixel_h])
        .unwrap();
    let sr = SpatialRef::from_epsg(epsg).unwrap();
    ds.set_spatial_ref(&sr).unwrap();
    let mut data = Vec::with_capacity(width * height);
    for r in 0..height {
        for c in 0..width {
            data.push((r * width + c + 1) as f32);
        }
    }
    let mut band = ds.rasterband(1).unwrap();
    let mut buf = Buffer::new((width, height), data);
    band.write((0, 0), (width, height), &mut buf).unwrap();
    ds.flush_cache().unwrap();
}

/// Divide each edge into so many of the same length.
fn with_more_corners(ring: &[[f64; 2]], count: usize) -> Vec<[f64; 2]> {
    let edges = ring.windows(2).flat_map(|edge| {
        (0..count).map(|i| {
            let part = i as f64 / count as f64;
            [0, 1].map(|axis| edge[0][axis] + (edge[1][axis] - edge[0][axis]) * part)
        })
    });
    edges.chain(ring.last().copied()).collect()
}

fn manual_reproject_ring(ring: &[[f64; 2]], src_epsg: u32, dst_epsg: u32) -> Vec<[f64; 2]> {
    let mut src = SpatialRef::from_epsg(src_epsg).unwrap();
    let mut dst = SpatialRef::from_epsg(dst_epsg).unwrap();
    src.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
    dst.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
    let tr = CoordTransform::new(&src, &dst).unwrap();
    let mut xs: Vec<f64> = ring.iter().map(|p| p[0]).collect();
    let mut ys: Vec<f64> = ring.iter().map(|p| p[1]).collect();
    let unique = xs.len() - 1;
    tr.transform_coords(&mut xs[..unique], &mut ys[..unique], &mut [])
        .unwrap();
    xs[unique] = xs[0];
    ys[unique] = ys[0];
    xs.into_iter().zip(ys).map(|(x, y)| [x, y]).collect()
}

fn call_ok(session: &mut Session, req: Value) -> Value {
    let resp = request(session, &req.to_string(), &AtomicBool::new(false));
    let parsed: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(parsed["ok"], true, "expected ok, got: {parsed}");
    parsed["result"].clone()
}

fn call_err(session: &mut Session, req: Value) -> String {
    let resp = request(session, &req.to_string(), &AtomicBool::new(false));
    let parsed: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(parsed["ok"], false, "expected error, got: {parsed}");
    parsed["error"].as_str().unwrap().to_owned()
}

#[test]
fn wkb_polygon_and_multipolygon_match_geojson_bit_for_bit() {
    let dir = tempfile::tempdir().unwrap();
    let tif = dir.path().join("grid.tif");
    write_projected_tiff(&tif, 3857, 0.0, 160.0, 10.0, -10.0, 16, 16);

    let outer = [
        [15.0, 25.0],
        [125.0, 25.0],
        [125.0, 135.0],
        [15.0, 135.0],
        [15.0, 25.0],
    ];
    let hole = [
        [45.0, 55.0],
        [85.0, 55.0],
        [85.0, 95.0],
        [45.0, 95.0],
        [45.0, 55.0],
    ];
    let geojson_poly = json!({
        "type": "Polygon",
        "coordinates": [outer, hole],
    });
    let wkb_le = wkb_to_value(&encode_wkb_polygon(&[&outer, &hole], true, None));
    let wkb_be = wkb_to_value(&encode_wkb_polygon(&[&outer, &hole], false, None));
    let ewkb_srid = wkb_to_value(&encode_wkb_polygon(&[&outer, &hole], true, Some(3857)));

    let part_a = [
        [12.0, 12.0],
        [48.0, 12.0],
        [48.0, 48.0],
        [12.0, 48.0],
        [12.0, 12.0],
    ];
    let part_b = [
        [92.0, 92.0],
        [138.0, 92.0],
        [138.0, 138.0],
        [92.0, 138.0],
        [92.0, 92.0],
    ];
    let geojson_mp = json!({
        "type": "MultiPolygon",
        "coordinates": [[part_a], [part_b]],
    });
    let wkb_mp_le = wkb_to_value(&encode_wkb_multipolygon(
        &[vec![&part_a], vec![&part_b]],
        true,
    ));
    let wkb_mp_be = wkb_to_value(&encode_wkb_multipolygon(
        &[vec![&part_a], vec![&part_b]],
        false,
    ));

    let mut session = Session::default();
    call_ok(
        &mut session,
        json!({"op": "register_source", "id": "src", "spec": {"location": tif.to_str().unwrap()}}),
    );

    let baseline = call_ok(
        &mut session,
        json!({"op": "measure_source", "source": "src", "geometry": geojson_poly, "crs": "EPSG:3857", "statistics": ["sum", "support", "mean", "min", "max", "count"]}),
    );
    for variant in [&wkb_le, &wkb_be, &ewkb_srid] {
        let got = call_ok(
            &mut session,
            json!({"op": "measure_source", "source": "src", "geometry": variant, "crs": "EPSG:3857", "statistics": ["sum", "support", "mean", "min", "max", "count"]}),
        );
        assert_eq!(got["bands"], baseline["bands"]);
    }

    // Measure file and batch paths with WKB
    let file_got = call_ok(
        &mut session,
        json!({"op": "measure_file", "path": tif.to_str().unwrap(), "geometry": wkb_le, "crs": "EPSG:3857", "statistics": ["sum", "support", "mean", "min", "max", "count"]}),
    );
    assert_eq!(file_got["bands"], baseline["bands"]);

    // MultiPolygon equivalence via Skarve high-level Rust API
    let mut sk = Skarve::new();
    let mut src = sk.infuse(tif.to_str().unwrap()).unwrap();
    let opts = CarveOptions {
        metrics: ["sum", "support", "mean", "min", "max", "count"]
            .map(str::to_owned)
            .to_vec(),
        ..Default::default()
    };
    let mp_base = src.carve(&geojson_mp, &opts).unwrap();
    let mp_le = src.carve(&wkb_mp_le, &opts).unwrap();
    let mp_be = src.carve(&wkb_mp_be, &opts).unwrap();
    assert_eq!(mp_le["bands"], mp_base["bands"]);
    assert_eq!(mp_be["bands"], mp_base["bands"]);

    // Batch cleave with mixed GeoJSON & WKB zones
    call_ok(
        &mut session,
        json!({
            "op": "start_job",
            "id": "job-wkb",
            "job": {
                "crs": "EPSG:3857",
                "zones": [
                    {"id": "z-geo", "version": "1", "geometry": geojson_poly},
                    {"id": "z-wkb", "version": "1", "geometry": wkb_le},
                    {"id": "z-mp", "version": "1", "geometry": wkb_mp_be}
                ],
                "slices": [{"id": "s0", "source": "src"}],
                "options": {"statistics": ["sum", "support", "mean", "min", "max", "count"]}
            }
        }),
    );
    let page = call_ok(
        &mut session,
        json!({"op": "next_job", "id": "job-wkb", "max_rows": 10}),
    );
    let rows = page["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["bands"], rows[1]["bands"]);
    assert_eq!(rows[2]["bands"], mp_base["bands"]);
    call_ok(&mut session, json!({"op": "close_job", "id": "job-wkb"}));
}

#[test]
fn wkb_works_with_spherical_policy() {
    struct TinyLonLat {
        meta: RasterMetadata,
        values: Vec<f64>,
    }
    impl WindowSource for TinyLonLat {
        fn metadata(&self) -> &RasterMetadata {
            &self.meta
        }
        fn verify_immutable(&self) -> anyhow::Result<()> {
            Ok(())
        }
        fn read_buffer_bound(&self, w: usize, h: usize, _: &[usize]) -> anyhow::Result<usize> {
            Ok(w * h * 9)
        }
        fn read_selected_window_cancellable(
            &self,
            x: usize,
            y: usize,
            w: usize,
            h: usize,
            _: &[usize],
            _: usize,
            _: &AtomicBool,
        ) -> anyhow::Result<(Raster, ReadMetrics)> {
            let mut grid = self.meta.grid.clone();
            grid.width = w;
            grid.height = h;
            grid.transform[0] += x as f64 * grid.transform[1];
            grid.transform[3] += y as f64 * grid.transform[5];
            let mut values = Vec::with_capacity(w * h);
            for r in 0..h {
                for c in 0..w {
                    values.push(self.values[(y + r) * self.meta.grid.width + (x + c)]);
                }
            }
            Ok((
                Raster {
                    source_id: self.meta.source_id.clone(),
                    grid,
                    bands: vec![Band {
                        values,
                        valid: vec![true; w * h],
                        unit: None,
                    }],
                },
                ReadMetrics::default(),
            ))
        }
    }

    let src = TinyLonLat {
        meta: RasterMetadata {
            grid: Grid {
                width: 4,
                height: 4,
                transform: [2.0, 0.25, 0.0, 51.0, 0.0, -0.25],
                crs: "EPSG:4326".into(),
            },
            source_id: "spherical-wkb".into(),
            bands: vec![BandMetadata {
                data_type: "Float64".into(),
                nodata: None,
                scale: 1.0,
                offset: 0.0,
                unit: None,
                block_size: (4, 4),
            }],
        },
        values: (1..=16).map(|v| v as f64).collect(),
    };
    let ring = [
        [2.1, 50.1],
        [2.9, 50.1],
        [2.9, 50.9],
        [2.1, 50.9],
        [2.1, 50.1],
    ];
    let geojson = json!({"type": "Polygon", "coordinates": [ring]});
    let wkb = wkb_to_value(&encode_wkb_polygon(&[&ring], true, None));
    let cancel = AtomicBool::new(false);
    let r_geo = spherical::measure(&src, &geojson, None, None, 1 << 20, &cancel).unwrap();
    let r_wkb = spherical::measure(&src, &wkb, None, None, 1 << 20, &cancel).unwrap();
    assert_eq!(r_geo["policy_identity"], r_wkb["policy_identity"]);
    assert_eq!(
        r_geo["mass"].as_f64().unwrap().to_bits(),
        r_wkb["mass"].as_f64().unwrap().to_bits()
    );
    assert_eq!(
        r_geo["validPixelEquivalent"].as_f64().unwrap().to_bits(),
        r_wkb["validPixelEquivalent"].as_f64().unwrap().to_bits()
    );
}

#[test]
fn wkb_rejects_invalid_or_unsupported_inputs() {
    let cancel = AtomicBool::new(false);
    let ring = [
        [0.0, 0.0],
        [10.0, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];

    // Empty
    assert!(wkb_bytes_to_geojson(&[], &cancel).is_err());

    // Invalid byte order
    let mut bad_order = encode_wkb_polygon(&[&ring], true, None);
    bad_order[0] = 2;
    assert!(wkb_bytes_to_geojson(&bad_order, &cancel).is_err());

    // Point (type 1)
    let mut point = vec![1u8];
    push_u32(&mut point, 1, true);
    push_f64(&mut point, 1.0, true);
    push_f64(&mut point, 2.0, true);
    assert!(wkb_bytes_to_geojson(&point, &cancel).is_err());

    // 3D EWKB Z flag
    let mut poly_z = encode_wkb_polygon(&[&ring], true, None);
    poly_z[1..5].copy_from_slice(&(3u32 | 0x8000_0000).to_le_bytes());
    assert!(wkb_bytes_to_geojson(&poly_z, &cancel).is_err());

    // ISO 3D PolygonZ (1003)
    let mut iso_z = encode_wkb_polygon(&[&ring], true, None);
    iso_z[1..5].copy_from_slice(&1003u32.to_le_bytes());
    assert!(wkb_bytes_to_geojson(&iso_z, &cancel).is_err());

    // Truncated payload
    let valid = encode_wkb_polygon(&[&ring], true, None);
    assert!(wkb_bytes_to_geojson(&valid[..valid.len() - 4], &cancel).is_err());

    // Trailing bytes
    let mut trailing = valid.clone();
    trailing.push(0x00);
    assert!(wkb_bytes_to_geojson(&trailing, &cancel).is_err());

    // Unclosed ring
    let unclosed = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    assert!(wkb_bytes_to_geojson(&encode_wkb_polygon(&[&unclosed], true, None), &cancel).is_err());

    // Nonfinite coordinate
    let nan_ring = [
        [0.0, 0.0],
        [f64::NAN, 0.0],
        [10.0, 10.0],
        [0.0, 10.0],
        [0.0, 0.0],
    ];
    assert!(wkb_bytes_to_geojson(&encode_wkb_polygon(&[&nan_ring], true, None), &cancel).is_err());

    // Unknown field in JSON WKB envelope
    let bad_env = json!({"type": "WKB", "hex": wkb_to_value(&valid)["hex"], "srid": 4326});
    assert!(normalize_geometry(&bad_env, &cancel).is_err());

    // Odd-length / bad hex
    assert!(normalize_geometry(&json!({"type": "WKB", "hex": "010"}), &cancel).is_err());
    assert!(normalize_geometry(&json!({"type": "WKB", "hex": "zz"}), &cancel).is_err());
}

#[test]
fn opt_in_crs_reprojection_matches_preprojected_bit_for_bit_across_apis() {
    let dir = tempfile::tempdir().unwrap();

    // EPSG:3857 raster around Brussels (~4.35E, 50.85N => ~484_000 E, ~6_595_000 N)
    let tif_3857 = dir.path().join("brussels_3857.tif");
    write_projected_tiff(
        &tif_3857,
        3857,
        450_000.0,
        6_650_000.0,
        5_000.0,
        -5_000.0,
        20,
        20,
    );

    // EPSG:32631 (UTM 31N) raster around Brussels (~595_000 E, ~5_634_000 N)
    let tif_utm = dir.path().join("brussels_utm31n.tif");
    write_projected_tiff(
        &tif_utm,
        32631,
        560_000.0,
        5_680_000.0,
        4_000.0,
        -4_000.0,
        20,
        20,
    );

    // Polygon in EPSG:4326 with an interior hole
    let outer_4326 = [
        [4.20, 50.70],
        [4.60, 50.70],
        [4.60, 51.00],
        [4.20, 51.00],
        [4.20, 50.70],
    ];
    let hole_4326 = [
        [4.32, 50.80],
        [4.46, 50.80],
        [4.46, 50.90],
        [4.32, 50.90],
        [4.32, 50.80],
    ];
    let poly_4326 = json!({"type": "Polygon", "coordinates": [outer_4326, hole_4326]});
    let wkb_4326_bytes = encode_wkb_polygon(&[&outer_4326, &hole_4326], true, Some(4326));
    let wkb_4326 = wkb_to_value(&wkb_4326_bytes);

    let outer_3857 = manual_reproject_ring(&outer_4326, 4326, 3857);
    let hole_3857 = manual_reproject_ring(&hole_4326, 4326, 3857);
    let poly_3857 = json!({"type": "Polygon", "coordinates": [outer_3857, hole_3857]});

    let in_utm = |corners: usize| {
        let rings = [&outer_4326, &hole_4326]
            .map(|ring| manual_reproject_ring(&with_more_corners(ring, corners), 4326, 32631));
        json!({"type": "Polygon", "coordinates": rings})
    };

    let mut session = Session::default();
    call_ok(
        &mut session,
        json!({"op": "register_source", "id": "s3857", "spec": {"location": tif_3857.to_str().unwrap()}}),
    );
    call_ok(
        &mut session,
        json!({"op": "register_source", "id": "sutm", "spec": {"location": tif_utm.to_str().unwrap()}}),
    );

    // 1. Default (no reproject) MUST reject CRS mismatch
    let err = call_err(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_4326, "crs": "EPSG:4326"}),
    );
    assert!(err.contains("CRS"), "unexpected error: {err}");

    let err_false = call_err(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_4326, "crs": "EPSG:4326", "reproject": false}),
    );
    assert!(err_false.contains("CRS"), "unexpected error: {err_false}");

    // Non-boolean reproject rejected
    let err_nonbool = call_err(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_4326, "crs": "EPSG:4326", "reproject": "yes"}),
    );
    assert!(
        err_nonbool.contains("reproject"),
        "unexpected error: {err_nonbool}"
    );

    // 2. Opt-in reprojection on EPSG:3857 matches pre-projected polygon bit-for-bit
    let stats = ["sum", "support", "mean", "min", "max", "count"];
    let ref_3857 = call_ok(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_3857, "crs": "EPSG:3857", "statistics": stats}),
    );
    let got_3857_geo = call_ok(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    let got_3857_wkb = call_ok(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": wkb_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    assert_eq!(got_3857_geo["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(got_3857_wkb["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(got_3857_geo["bands"], ref_3857["bands"]);
    assert_eq!(got_3857_wkb["bands"], ref_3857["bands"]);
    assert!(ref_3857["bands"][0]["fractional_sum"].as_f64().unwrap() > 0.0);

    // 3. On UTM 31N (EPSG:32631), a line between two longitudes and latitudes is a curve
    let [straight, ref_utm] = [1, 200].map(|corners| {
        call_ok(
            &mut session,
            json!({"op": "measure_source", "source": "sutm", "geometry": in_utm(corners), "crs": "EPSG:32631", "statistics": stats}),
        )
    });
    let got_utm = call_ok(
        &mut session,
        json!({"op": "measure_source", "source": "sutm", "geometry": wkb_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    assert_eq!(got_utm["reprojected_from_crs"], "EPSG:4326");
    let sum = |result: &Value| result["bands"][0]["fractional_sum"].as_f64().unwrap();
    let [got, curved, straight] = [&got_utm, &ref_utm, &straight].map(sum);
    // An edge that bends by less than 1/10,000 of a pixel stays straight.
    assert!((got - curved).abs() < 1e-5 * curved, "{got} {curved}");
    assert!((got - straight).abs() > 1e-4 * curved, "{got} {straight}");

    // 4. Resident raster open + compile + measure(plan) + measure(geometry)
    call_ok(
        &mut session,
        json!({"op": "open", "id": "r3857", "path": tif_3857.to_str().unwrap()}),
    );
    let compiled = call_ok(
        &mut session,
        json!({"op": "compile", "source": "r3857", "id": "p1", "geometry": wkb_4326, "crs": "EPSG:4326", "reproject": true}),
    );
    assert_eq!(compiled["reprojected_from_crs"], "EPSG:4326");
    let from_plan = call_ok(
        &mut session,
        json!({"op": "measure", "source": "r3857", "plan": "p1", "statistics": stats}),
    );
    assert_eq!(from_plan["bands"], ref_3857["bands"]);
    let from_geom = call_ok(
        &mut session,
        json!({"op": "measure", "source": "r3857", "geometry": poly_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    assert_eq!(from_geom["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(from_geom["bands"], ref_3857["bands"]);
    // Mutually exclusive plan + reproject
    let err_plan = call_err(
        &mut session,
        json!({"op": "measure", "source": "r3857", "plan": "p1", "reproject": true}),
    );
    assert!(err_plan.contains("plan"), "unexpected error: {err_plan}");

    // 5. measure_file (direct AND persistent prepared index)
    let index_dir = dir.path().join("idx_3857");
    call_ok(
        &mut session,
        json!({"op": "prepare_file", "path": tif_3857.to_str().unwrap(), "index": index_dir.to_str().unwrap()}),
    );
    let mf_direct = call_ok(
        &mut session,
        json!({"op": "measure_file", "path": tif_3857.to_str().unwrap(), "geometry": wkb_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    let mf_indexed = call_ok(
        &mut session,
        json!({"op": "measure_file", "index": index_dir.to_str().unwrap(), "geometry": wkb_4326, "crs": "EPSG:4326", "reproject": true, "statistics": stats}),
    );
    assert_eq!(mf_direct["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(mf_indexed["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(mf_direct["bands"], ref_3857["bands"]);
    assert_eq!(mf_indexed["bands"], ref_3857["bands"]);

    // 6. Batch job with reproject: true
    call_ok(
        &mut session,
        json!({
            "op": "start_job",
            "id": "job-reproj",
            "job": {
                "crs": "EPSG:4326",
                "reproject": true,
                "zones": [
                    {"id": "z-geo", "version": "1", "geometry": poly_4326},
                    {"id": "z-wkb", "version": "1", "geometry": wkb_4326}
                ],
                "slices": [{"id": "s0", "source": "s3857"}],
                "options": {"statistics": stats}
            }
        }),
    );
    let page = call_ok(
        &mut session,
        json!({"op": "next_job", "id": "job-reproj", "max_rows": 10}),
    );
    let rows = page["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["bands"], ref_3857["bands"]);
    assert_eq!(rows[1]["bands"], ref_3857["bands"]);
    call_ok(&mut session, json!({"op": "close_job", "id": "job-reproj"}));

    // 7. Invalid CRS with reproject: true fails closed cleanly
    let bad_crs_err = call_err(
        &mut session,
        json!({"op": "measure_source", "source": "s3857", "geometry": poly_4326, "crs": "LOCAL_UNKNOWN", "reproject": true}),
    );
    assert!(
        bad_crs_err.contains("CRS") || bad_crs_err.contains("reprojection"),
        "unexpected error: {bad_crs_err}"
    );

    // 8. Rust API Source::carve requires explicit crs when reproject == true
    let mut sk = Skarve::new();
    let mut s = sk.infuse(tif_3857.to_str().unwrap()).unwrap();
    let bad_opts = CarveOptions {
        reproject: true,
        ..Default::default()
    };
    assert!(s.carve(&poly_4326, &bad_opts).is_err());

    let ok_opts = CarveOptions {
        crs: Some("EPSG:4326".into()),
        reproject: true,
        metrics: stats.map(str::to_owned).to_vec(),
        ..Default::default()
    };
    let rust_res = s.carve(&wkb_4326, &ok_opts).unwrap();
    assert_eq!(rust_res["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(rust_res["bands"], ref_3857["bands"]);

    // 9. CLI end-to-end with raw .wkb file and --reproject
    let wkb_file = dir.path().join("zone_4326.wkb");
    fs::write(&wkb_file, &wkb_4326_bytes).unwrap();
    let bin = env!("CARGO_BIN_EXE_raster-engine");

    // Without --reproject must fail
    let fail_out = Command::new(bin)
        .args([
            "carve",
            tif_3857.to_str().unwrap(),
            wkb_file.to_str().unwrap(),
            "--crs",
            "EPSG:4326",
            "--bands",
            "0",
            "--metrics",
            "sum,support,mean,min,max,count",
        ])
        .output()
        .unwrap();
    assert!(
        !fail_out.status.success(),
        "expected CLI failure without --reproject"
    );

    // With --reproject must succeed and match ref_3857 bit-for-bit
    let ok_out = Command::new(bin)
        .args([
            "carve",
            tif_3857.to_str().unwrap(),
            wkb_file.to_str().unwrap(),
            "--crs",
            "EPSG:4326",
            "--reproject",
            "--bands",
            "0",
            "--metrics",
            "sum,support,mean,min,max,count",
        ])
        .output()
        .unwrap();
    assert!(
        ok_out.status.success(),
        "CLI carve --reproject failed: stdout={} stderr={}",
        String::from_utf8_lossy(&ok_out.stdout),
        String::from_utf8_lossy(&ok_out.stderr)
    );
    let cli_json: Value = serde_json::from_slice(&ok_out.stdout).unwrap();
    assert_eq!(cli_json["ok"], true);
    assert_eq!(cli_json["result"]["reprojected_from_crs"], "EPSG:4326");
    assert_eq!(cli_json["result"]["bands"], ref_3857["bands"]);
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

#[test]
fn wkb_base64_and_direct_zero_dom_parity_and_validation() {
    let dir = tempfile::tempdir().unwrap();
    let tif = dir.path().join("wkb_b64.tif");
    write_projected_tiff(&tif, 3857, 0.0, 200.0, 10.0, -10.0, 20, 20);
    let cancel = AtomicBool::new(false);

    // 1. Polygon with hole
    let outer = [
        [12.5, 185.5],
        [165.25, 185.5],
        [165.25, 22.75],
        [12.5, 22.75],
        [12.5, 185.5],
    ];
    let hole = [
        [60.0, 140.0],
        [110.0, 140.0],
        [110.0, 80.0],
        [60.0, 80.0],
        [60.0, 140.0],
    ];
    let poly_geo = json!({"type": "Polygon", "coordinates": [outer, hole]});
    let poly_wkb_bytes = encode_wkb_polygon(&[&outer, &hole], true, None);
    let poly_wkb_hex = wkb_to_value(&poly_wkb_bytes);
    let poly_wkb_b64 = json!({"type": "WKB", "base64": encode_base64(&poly_wkb_bytes)});

    // 2. Thin subpixel polygon (triggers precise.rs exact rational fallback)
    let thin = [
        [55.0001, 145.0002],
        [55.0004, 145.0002],
        [55.0004, 145.0005],
        [55.0001, 145.0005],
        [55.0001, 145.0002],
    ];
    let thin_geo = json!({"type": "Polygon", "coordinates": [thin]});
    let thin_wkb_bytes = encode_wkb_polygon(&[&thin], false, Some(3857));
    let thin_wkb_b64 = json!({"type": "WKB", "base64": encode_base64(&thin_wkb_bytes)});

    let mut session = Session::default();
    let reg: Value = serde_json::from_str(&request(
        &mut session,
        &json!({"op": "register_source", "id": "s", "spec": {"location": tif}}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(reg["ok"], true, "{reg}");

    let measure = |session: &mut Session, geom: &Value| -> Value {
        let resp: Value = serde_json::from_str(&request(
            session,
            &json!({
                "op": "measure_source",
                "source": "s",
                "geometry": geom,
                "crs": "EPSG:3857",
                "statistics": ["sum", "support", "mean", "min", "max", "count"]
            })
            .to_string(),
            &cancel,
        ))
        .unwrap();
        assert_eq!(resp["ok"], true, "{resp}");
        resp["result"]["bands"].clone()
    };

    let b_geo = measure(&mut session, &poly_geo);
    let b_hex = measure(&mut session, &poly_wkb_hex);
    let b_b64 = measure(&mut session, &poly_wkb_b64);
    assert_eq!(b_geo, b_hex);
    assert_eq!(b_geo, b_b64);

    let t_geo = measure(&mut session, &thin_geo);
    let t_b64 = measure(&mut session, &thin_wkb_b64);
    assert_eq!(t_geo, t_b64);

    // Batch cleave parity with mixed GeoJSON / WKB hex / WKB base64
    let batch_start: Value = serde_json::from_str(&request(
        &mut session,
        &json!({
            "op": "start_job",
            "id": "b1",
            "job": {
                "zones": [
                    {"id": "z_geo", "version": "1", "geometry": poly_geo},
                    {"id": "z_hex", "version": "1", "geometry": poly_wkb_hex},
                    {"id": "z_b64", "version": "1", "geometry": poly_wkb_b64},
                    {"id": "z_thin", "version": "1", "geometry": thin_wkb_b64}
                ],
                "slices": [{"id": "s0", "source": "s"}],
                "crs": "EPSG:3857",
                "output_mode": "numeric",
                "options": {"statistics": ["sum", "support", "mean", "min", "max", "count"]}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(batch_start["ok"], true, "{batch_start}");
    let page: Value = serde_json::from_str(&request(
        &mut session,
        &json!({"op": "next_job", "id": "b1", "max_rows": 16}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(page["ok"], true, "{page}");
    let rows = page["result"]["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["bands"], rows[1]["bands"]);
    assert_eq!(rows[0]["bands"], rows[2]["bands"]);
    assert_eq!(
        rows[3]["bands"][0]["fractional_sum"],
        t_geo[0]["fractional_sum"]
    );

    // Strict base64 validation errors
    assert!(normalize_geometry(&json!({"type": "WKB", "base64": "abc"}), &cancel).is_err());
    assert!(normalize_geometry(&json!({"type": "WKB", "base64": "!!!!"}), &cancel).is_err());
    assert!(normalize_geometry(&json!({"type": "WKB", "base64": "AB=C"}), &cancel).is_err());
    assert!(
        normalize_geometry(
            &json!({"type": "WKB", "hex": poly_wkb_hex["hex"], "base64": poly_wkb_b64["base64"]}),
            &cancel
        )
        .is_err()
    );
}
