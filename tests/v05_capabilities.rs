use raster_engine::{
    CarveOptions, Skarve,
    arrow_abi::{ArrowArray, ArrowSchema, release_arrow_array, release_arrow_schema},
    memory_source::{MemoryBandInput, MemoryStorage},
    model::Grid,
    re_call, re_cleave_arrow, re_drop, re_free_string, re_new,
    skv::CompileOptions,
    source::RawScalarType,
};
use serde_json::{Value, json};
use std::{
    ffi::{CStr, CString},
    io::{Read, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Value {
    json!({
        "type": "Polygon",
        "coordinates": [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]]
    })
}

#[test]
fn v05_memory_rotated_subpixel_partial_mapreduce_and_arrow_abi() {
    let mut sk = Skarve::new();

    // 1. Subpixel rotated analytical coverage (triggers precise.rs exact BigRational 2x2 affine inverse!)
    let theta = 30.0_f64.to_radians();
    let s = 4.0_f64;
    let rot_grid = Grid {
        width: 32,
        height: 32,
        transform: [
            1000.0,
            s * theta.cos(),
            s * theta.sin(),
            2000.0,
            s * theta.sin(),
            -s * theta.cos(),
        ],
        crs: "EPSG:3857".into(),
    };
    let mut const_bytes = Vec::with_capacity(32 * 32 * 8);
    for _ in 0..(32 * 32) {
        const_bytes.extend_from_slice(&16.0_f64.to_le_bytes());
    }
    let band_in = MemoryBandInput {
        scalar_type: RawScalarType::Float64,
        samples_le: MemoryStorage::Owned(const_bytes.into()),
        mask: None,
        nodata: None,
        scale: 1.0,
        offset: 0.0,
        unit: None,
        description: String::new(),
    };
    {
        let mut src = sk
            .infuse_memory(rot_grid.clone(), vec![band_in], true)
            .expect("rotated memory source");
        // Tiny subpixel box ~0.2m x 0.2m = 0.04 m^2; cell area = 16 m^2 -> fraction ≈ 0.0025.
        // Note: 1040.3_f64 - 1040.1_f64 differs from decimal 0.2 by ~6.8e-14 in IEEE-754 binary64,
        // and precise.rs computes the exact rational area of the submitted binary64 vertices!
        let det = (rot_grid.transform[1] * rot_grid.transform[5]
            - rot_grid.transform[2] * rot_grid.transform[4])
            .abs();
        let exact_box_area = (1040.3_f64 - 1040.1_f64) * (1960.3_f64 - 1960.1_f64);
        let expected_frac = exact_box_area / det;
        let subpixel = rect(1040.1, 1960.1, 1040.3, 1960.3);
        let res = src
            .carve(
                &subpixel,
                &CarveOptions {
                    metrics: vec!["sum".into(), "support".into(), "mean".into()],
                    ..Default::default()
                },
            )
            .unwrap();
        let b0 = &res["bands"][0];
        assert!(
            (b0["covered_cell_equivalents"].as_f64().unwrap() - expected_frac).abs() < 1e-16,
            "got {}, expected {}",
            b0["covered_cell_equivalents"],
            expected_frac
        );
        assert!((b0["covered_cell_equivalents"].as_f64().unwrap() - 0.0025).abs() < 5e-15);
        assert!((b0["fractional_sum"].as_f64().unwrap() - 16.0 * expected_frac).abs() < 1e-15);
        assert!((b0["coverage_weighted_mean"].as_f64().unwrap() - 16.0).abs() < 1e-13);
    }

    // 2. Distributed partial Map-Reduce + multi-core SKV compile ("band" and "row_group_v1") + order-stat pruning
    let dir = tempfile::tempdir().unwrap();
    let w = 512usize;
    let h = 512usize;
    let mut b0_bytes = Vec::with_capacity(w * h * 4);
    let mut b1_bytes = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            // Realistic spatial gradient + local variation so interior SKV tiles have ordered [min, max] intervals!
            let v0 = (y as f32) * 2.0 + ((i * 73) % 16) as f32 * 0.5 - 10.0;
            let v1 = (x as f32) * 1.5 + ((i * 19) % 8) as f32 + 1.0;
            b0_bytes.extend_from_slice(&v0.to_le_bytes());
            b1_bytes.extend_from_slice(&v1.to_le_bytes());
        }
    }
    let grid = Grid {
        width: w,
        height: h,
        transform: [0.0, 2.0, 0.0, 1024.0, 0.0, -2.0],
        crs: "EPSG:3857".into(),
    };
    let skv_band = dir.path().join("band_layout.skv");
    let skv_rg = dir.path().join("rg_layout.skv");
    let zone = rect(17.25, 33.75, 989.5, 991.25);
    let stats: Vec<String> = [
        "sum", "support", "mean", "min", "max", "count", "variance", "stddev", "median",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let order_stats: Vec<String> = ["sum", "support", "mean", "min", "max", "count", "median"]
        .into_iter()
        .map(String::from)
        .collect();

    let (direct, direct_order, p0, p1) = {
        let mut mem_src = sk
            .infuse_memory(
                grid,
                vec![
                    MemoryBandInput {
                        scalar_type: RawScalarType::Float32,
                        samples_le: MemoryStorage::Owned(b0_bytes.into()),
                        mask: None,
                        nodata: None,
                        scale: 1.0,
                        offset: 0.0,
                        unit: None,
                        description: String::new(),
                    },
                    MemoryBandInput {
                        scalar_type: RawScalarType::Float32,
                        samples_le: MemoryStorage::Owned(b1_bytes.into()),
                        mask: None,
                        nodata: None,
                        scale: 1.0,
                        offset: 0.0,
                        unit: None,
                        description: String::new(),
                    },
                ],
                false,
            )
            .unwrap();
        let direct = mem_src
            .carve(
                &zone,
                &CarveOptions {
                    metrics: stats.clone(),
                    ..Default::default()
                },
            )
            .unwrap();
        let direct_order = mem_src
            .carve(
                &zone,
                &CarveOptions {
                    metrics: order_stats.clone(),
                    ..Default::default()
                },
            )
            .unwrap();

        let p0 = mem_src
            .carve_partial(
                &zone,
                &CarveOptions {
                    metrics: stats.clone(),
                    ..Default::default()
                },
                Some([0, 0, 256, 512]),
            )
            .unwrap();
        let p1 = mem_src
            .carve_partial(
                &zone,
                &CarveOptions {
                    metrics: stats.clone(),
                    ..Default::default()
                },
                Some([256, 0, 256, 512]),
            )
            .unwrap();
        mem_src
            .compile(
                skv_band.to_str().unwrap(),
                &CompileOptions {
                    chunk_edge: 64,
                    payload_layout: "band".into(),
                    ..CompileOptions::default()
                },
            )
            .unwrap();
        mem_src
            .compile(
                skv_rg.to_str().unwrap(),
                &CompileOptions {
                    chunk_edge: 64,
                    band_group: 2,
                    payload_layout: "row_group_v1".into(),
                    ..CompileOptions::default()
                },
            )
            .unwrap();
        (direct, direct_order, p0, p1)
    };

    let merged_rev = sk.merge_partials(&[p1.clone(), p0.clone()]).unwrap();
    let merged_fwd = sk.merge_partials(&[p0, p1]).unwrap();
    // Arrival-order invariance: 0.00e+00 bit-for-bit identical across all fields!
    assert_eq!(merged_rev["bands"], merged_fwd["bands"]);
    for b in 0..2 {
        for exact_key in [
            "fractional_sum",
            "covered_cell_equivalents",
            "coverage_weighted_mean",
            "min",
            "max",
            "valid_cell_count",
            "median",
        ] {
            assert_eq!(
                merged_rev["bands"][b][exact_key],
                direct["bands"][b][exact_key]
            );
        }
        for moment_key in ["variance", "stddev"] {
            let got = merged_rev["bands"][b][moment_key].as_f64().unwrap();
            let exp = direct["bands"][b][moment_key].as_f64().unwrap();
            assert!((got - exp).abs() <= 1e-13 * exp.abs().max(1.0));
        }
    }

    // Verify full SKV integrity and order-stat summary pruning across both layouts!
    for skv_path in [&skv_band, &skv_rg] {
        let verified = sk
            .request(json!({"op": "verify_skv", "spec": {"location": skv_path.to_str().unwrap(), "format": "skv"}}))
            .unwrap();
        assert_eq!(verified["verified"], true);
        let mut skv_src = sk.infuse(skv_path.to_str().unwrap()).unwrap();
        let r_skv_order = skv_src
            .carve(
                &zone,
                &CarveOptions {
                    metrics: order_stats.clone(),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(r_skv_order["bands"], direct_order["bands"]);
        assert!(
            r_skv_order["work"]["eligible_raw_interior_tiles_avoided"]
                .as_u64()
                .unwrap()
                >= 2,
            "expected interior tile pruning, got work={}",
            r_skv_order["work"]
        );
    }

    // 3. C ABI `re_cleave_arrow` roundtrip with zero leaks
    unsafe {
        let handle = re_new();
        assert!(!handle.is_null());
        let reg = CString::new(
            json!({
                "op": "register_source",
                "id": "skv0",
                "spec": {"location": skv_band.to_str().unwrap()}
            })
            .to_string(),
        )
        .unwrap();
        let ptr = re_call(handle, reg.as_ptr());
        let reg_resp: Value = serde_json::from_str(CStr::from_ptr(ptr).to_str().unwrap()).unwrap();
        re_free_string(ptr);
        assert_eq!(reg_resp["ok"], true);

        let job = CString::new(
            json!({
                "zones": [
                    {"id": "z0", "version": "1", "geometry": rect(10.0, 10.0, 100.0, 100.0)},
                    {"id": "z1", "version": "1", "geometry": rect(120.0, 120.0, 300.0, 300.0)}
                ],
                "slices": [{"id": "s0", "source": "skv0"}],
                "crs": "EPSG:3857",
                "options": {"statistics": ["sum", "support", "mean", "min", "max", "variance", "median"]}
            })
            .to_string(),
        )
        .unwrap();
        let mut out_arr = std::mem::zeroed::<ArrowArray>();
        let mut out_sch = std::mem::zeroed::<ArrowSchema>();
        let res_ptr = re_cleave_arrow(handle, job.as_ptr(), &mut out_arr, &mut out_sch);
        let arrow_resp: Value =
            serde_json::from_str(CStr::from_ptr(res_ptr).to_str().unwrap()).unwrap();
        re_free_string(res_ptr);
        assert_eq!(arrow_resp["ok"], true);
        assert_eq!(arrow_resp["result"]["rows"], 4); // 2 zones * 2 bands = 4 rows
        assert_eq!(out_arr.length, 4);
        assert_eq!(out_sch.n_children, 14);
        release_arrow_array(&mut out_arr);
        release_arrow_schema(&mut out_sch);
        re_drop(handle);
    }
}

#[test]
fn v05_remote_cog_gap_coalescing_reduces_http_gets_and_forbids_skv() {
    use gdal::{
        DriverManager,
        raster::{Buffer, RasterCreationOptions},
        spatial_ref::SpatialRef,
    };

    let dir = tempfile::tempdir().unwrap();
    let cog_path = dir.path().join("gapped.tif");
    {
        let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
        let opts = RasterCreationOptions::from_iter([
            "TILED=YES",
            "BLOCKXSIZE=64",
            "BLOCKYSIZE=64",
            "COMPRESS=NONE",
        ]);
        let mut ds = driver
            .create_with_band_type_with_options::<f32, _>(&cog_path, 256, 64, 1, &opts)
            .unwrap();
        let sr = SpatialRef::from_epsg(3857).unwrap();
        ds.set_spatial_ref(&sr).unwrap();
        ds.set_geo_transform(&[0.0, 1.0, 0.0, 64.0, 0.0, -1.0])
            .unwrap();
        let vals: Vec<f32> = (0..(256 * 64)).map(|i| (i % 97) as f32).collect();
        let mut buf = Buffer::new((256, 64), vals);
        ds.rasterband(1)
            .unwrap()
            .write((0, 0), (256, 64), &mut buf)
            .unwrap();
        ds.flush_cache().unwrap();
    }
    let bytes = Arc::new(std::fs::read(&cog_path).unwrap());
    let gets = Arc::new(AtomicUsize::new(0));
    let stop = Arc::new(AtomicBool::new(false));
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}/gapped.tif", listener.local_addr().unwrap());

    let srv_bytes = Arc::clone(&bytes);
    let srv_gets = Arc::clone(&gets);
    let srv_stop = Arc::clone(&stop);
    let server = thread::spawn(move || {
        while !srv_stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_nonblocking(false).unwrap();
                    let mut req = Vec::new();
                    let mut b = [0u8; 1];
                    while !req.ends_with(b"\r\n\r\n") {
                        if stream.read_exact(&mut b).is_err() {
                            break;
                        }
                        req.push(b[0]);
                    }
                    let text = String::from_utf8_lossy(&req);
                    if text.starts_with("HEAD ") {
                        write!(
                            stream,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nETag: \"v05\"\r\nConnection: close\r\n\r\n",
                            srv_bytes.len()
                        )
                        .unwrap();
                    } else if text.starts_with("GET ") {
                        srv_gets.fetch_add(1, Ordering::Relaxed);
                        let range_line = text
                            .lines()
                            .find(|l| l.to_ascii_lowercase().starts_with("range:"))
                            .unwrap();
                        let spec = range_line.split('=').nth(1).unwrap().trim();
                        let (a, b_end) = spec.split_once('-').unwrap();
                        let start: usize = a.parse().unwrap();
                        let end: usize = b_end.parse::<usize>().unwrap().min(srv_bytes.len() - 1);
                        let slice = &srv_bytes[start..=end];
                        write!(
                            stream,
                            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{end}/{}\r\nAccept-Ranges: bytes\r\nETag: \"v05\"\r\nConnection: close\r\n\r\n",
                            slice.len(),
                            srv_bytes.len()
                        )
                        .unwrap();
                        stream.write_all(slice).unwrap();
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(std::time::Duration::from_millis(1));
                }
                Err(_) => break,
            }
        }
    });

    // MultiPolygon touching ONLY tile 0 (x in 0..64) and tile 2 (x in 128..192), skipping tile 1 (64*64*4 = 16 KiB gap)!
    let disjoint_mp = json!({
        "type": "MultiPolygon",
        "coordinates": [
            [[[10.0, 10.0], [50.0, 10.0], [50.0, 50.0], [10.0, 50.0], [10.0, 10.0]]],
            [[[140.0, 10.0], [180.0, 10.0], [180.0, 50.0], [140.0, 50.0], [140.0, 10.0]]]
        ]
    });

    let mut sk = Skarve::new();
    // Without gap coalescing (coalesce_gap_bytes = 0): tile 0 and tile 2 require 2 separate tile GETs
    let (res_no_gap, gets_no_gap) = {
        gets.store(0, Ordering::Relaxed);
        let mut s0 = sk
            .infuse_spec(json!({
                "location": url,
                "http": {"allow_http": true, "fused_open": true, "metadata_prefetch_bytes": 4096, "coalesce_gap_bytes": 0}
            }))
            .unwrap();
        let before = gets.load(Ordering::Relaxed);
        let r = s0.carve(&disjoint_mp, &CarveOptions::default()).unwrap();
        let after = gets.load(Ordering::Relaxed);
        (r, after - before)
    };

    // With coalesce_gap_bytes = 32768 (32 KiB >= 16 KiB tile 1 gap): tile 0 and tile 2 merge into 1 single GET!
    let (res_coalesced, gets_coalesced) = {
        gets.store(0, Ordering::Relaxed);
        let mut s1 = sk
            .infuse_spec(json!({
                "location": url,
                "http": {"allow_http": true, "fused_open": true, "metadata_prefetch_bytes": 4096, "coalesce_gap_bytes": 32768}
            }))
            .unwrap();
        let before = gets.load(Ordering::Relaxed);
        let r = s1.carve(&disjoint_mp, &CarveOptions::default()).unwrap();
        let after = gets.load(Ordering::Relaxed);
        (r, after - before)
    };

    stop.store(true, Ordering::Relaxed);
    let _ = server.join();

    assert_eq!(res_no_gap["bands"], res_coalesced["bands"]);
    assert!(
        gets_coalesced < gets_no_gap,
        "expected gap coalescing to reduce tile GETs: no_gap={gets_no_gap}, coalesced={gets_coalesced}"
    );

    // SKV must strictly reject non-zero coalesce_gap_bytes!
    let skv_err = sk.infuse_spec(json!({
        "location": "https://example.invalid/data.skv",
        "format": "skv",
        "http": {"coalesce_gap_bytes": 4096}
    }));
    assert!(skv_err.is_err());
}
