use gdal::{
    DriverManager,
    raster::{Buffer, RasterCreationOptions},
    spatial_ref::SpatialRef,
};
use raster_engine::{
    aggregate::Options,
    io::open_source,
    ordered_source::POLICY,
    serving_profile::{
        self, expected_view, expected_view_sha256, interpretation_sha256, selector_sha256,
    },
    session::{Session, request},
    skv::{CompileOptions, compile},
    source::SourceSpec,
    source_buffer,
    streaming::measure_cached_source,
    tile_cache::TileCache,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

#[derive(Clone, Debug)]
struct ObservedRequest {
    method: String,
    start: Option<u64>,
    end: Option<u64>,
    if_match: Option<String>,
}

struct MockRangeServer {
    port: u16,
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
    etag: Arc<Mutex<String>>,
    _require_if_match_on_get: Arc<AtomicBool>,
    log: Arc<Mutex<Vec<ObservedRequest>>>,
}

impl MockRangeServer {
    fn start(bytes: Vec<u8>, require_if_match_on_get: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_w = stop.clone();
        let etag = Arc::new(Mutex::new("\"etag-v1\"".to_owned()));
        let etag_w = etag.clone();
        let req_im = Arc::new(AtomicBool::new(require_if_match_on_get));
        let req_im_w = req_im.clone();
        let log = Arc::new(Mutex::new(Vec::new()));
        let log_w = log.clone();
        let bytes = Arc::new(bytes);
        let worker = thread::spawn(move || {
            let mut handles = Vec::new();
            while !stop_w.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut conn, _)) => {
                        let _ = conn.set_nonblocking(false);
                        let _ = conn.set_nodelay(true);
                        let bytes = bytes.clone();
                        let etag_w = etag_w.clone();
                        let req_im_w = req_im_w.clone();
                        let log_w = log_w.clone();
                        handles.push(thread::spawn(move || {
                            let _ = conn.set_read_timeout(Some(Duration::from_secs(3)));
                            loop {
                                let mut data = Vec::new();
                                let mut byte = [0u8; 1];
                                let mut closed = false;
                                while !data.ends_with(b"\r\n\r\n") && data.len() < 16384 {
                                    match conn.read_exact(&mut byte) {
                                        Ok(()) => data.push(byte[0]),
                                        Err(_) => {
                                            closed = true;
                                            break;
                                        }
                                    }
                                }
                                if closed || data.is_empty() {
                                    break;
                                }
                                let req = String::from_utf8_lossy(&data).to_string();
                                let method = req
                                    .lines()
                                    .next()
                                    .unwrap_or("")
                                    .split_whitespace()
                                    .next()
                                    .unwrap_or("")
                                    .to_owned();
                                let if_match = req.lines().find_map(|l| {
                                    l.to_ascii_lowercase()
                                        .strip_prefix("if-match:")
                                        .map(|v| v.trim().to_owned())
                                });
                                let current_etag = etag_w.lock().unwrap().clone();
                                if method == "HEAD" {
                                    log_w.lock().unwrap().push(ObservedRequest {
                                        method,
                                        start: None,
                                        end: None,
                                        if_match: if_match.clone(),
                                    });
                                    if if_match
                                        .as_deref()
                                        .is_some_and(|v| v != current_etag.as_str())
                                    {
                                        let _ = conn.write_all(
                                            b"HTTP/1.1 412 Precondition Failed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                        );
                                        break;
                                    }
                                    let resp = format!(
                                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: {current_etag}\r\nAccept-Ranges: bytes\r\nConnection: keep-alive\r\n\r\n",
                                        bytes.len()
                                    );
                                    if conn.write_all(resp.as_bytes()).is_err() {
                                        break;
                                    }
                                    continue;
                                }
                                let range = req
                                    .lines()
                                    .find_map(|l| {
                                        l.to_ascii_lowercase()
                                            .strip_prefix("range: bytes=")
                                            .map(|v| v.trim().to_owned())
                                    })
                                    .unwrap();
                                let (a, b) = range.split_once('-').unwrap();
                                let start: u64 = a.parse().unwrap();
                                let end: u64 =
                                    b.parse::<u64>().unwrap().min((bytes.len() - 1) as u64);
                                log_w.lock().unwrap().push(ObservedRequest {
                                    method,
                                    start: Some(start),
                                    end: Some(end),
                                    if_match: if_match.clone(),
                                });
                                let bad_if_match = if req_im_w.load(Ordering::Relaxed) {
                                    if_match.as_deref() != Some(current_etag.as_str())
                                } else {
                                    if_match
                                        .as_deref()
                                        .is_some_and(|v| v != current_etag.as_str())
                                };
                                if bad_if_match {
                                    let _ = conn.write_all(
                                        b"HTTP/1.1 412 Precondition Failed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                    );
                                    break;
                                }
                                let head = format!(
                                    "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {start}-{end}/{}\r\nETag: {current_etag}\r\nAccept-Ranges: bytes\r\nConnection: keep-alive\r\n\r\n",
                                    end - start + 1,
                                    bytes.len()
                                );
                                let mut resp = Vec::with_capacity(head.len() + (end - start + 1) as usize);
                                resp.extend_from_slice(head.as_bytes());
                                resp.extend_from_slice(&bytes[start as usize..=end as usize]);
                                if conn.write_all(&resp).is_err() {
                                    break;
                                }
                            }
                        }));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(1));
                    }
                    Err(_) => break,
                }
            }
            for h in handles {
                let _ = h.join();
            }
        });
        Self {
            port,
            stop,
            worker: Some(worker),
            etag,
            _require_if_match_on_get: req_im,
            log,
        }
    }
    fn drain(&self) -> Vec<ObservedRequest> {
        let mut g = self.log.lock().unwrap();
        let out = g.clone();
        g.clear();
        out
    }
    fn set_etag(&self, value: &str) {
        *self.etag.lock().unwrap() = value.to_owned();
    }
}
impl Drop for MockRangeServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        let _ = self.worker.take().unwrap().join();
    }
}

fn make_cog(path: &Path, width: usize, height: usize, bands: usize, block: usize, overviews: bool) {
    let raw = path.with_extension("raw.tif");
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let mut ds = driver
        .create_with_band_type::<f32, _>(&raw, width, height, bands)
        .unwrap();
    ds.set_geo_transform(&[0., 1., 0., height as f64, 0., -1.])
        .unwrap();
    ds.set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
        .unwrap();
    for b in 1..=bands {
        let vals: Vec<f32> = (0..width * height)
            .map(|i| (((i * 2654435761usize) ^ (b * 97)) % 1000) as f32 * 0.25)
            .collect();
        let mut band = ds.rasterband(b).unwrap();
        band.set_no_data_value(Some(-9999.0)).unwrap();
        band.write(
            (0, 0),
            (width, height),
            &mut Buffer::new((width, height), vals),
        )
        .unwrap();
    }
    ds.flush_cache().unwrap();
    let ovr = if overviews {
        "OVERVIEWS=AUTO"
    } else {
        "OVERVIEWS=NONE"
    };
    let cog = ds
        .create_copy(
            &DriverManager::get_driver_by_name("COG").unwrap(),
            path,
            &RasterCreationOptions::from_iter([
                &format!("BLOCKSIZE={block}"),
                "COMPRESS=DEFLATE",
                ovr,
            ]),
        )
        .unwrap();
    drop(cog);
    drop(ds);
    let _ = fs::remove_file(raw);
}

fn make_band_tiled_tiff(path: &Path, width: usize, height: usize, bands: usize, block: usize) {
    let driver = DriverManager::get_driver_by_name("GTiff").unwrap();
    let opts = RasterCreationOptions::from_iter([
        "TILED=YES",
        &format!("BLOCKXSIZE={block}"),
        &format!("BLOCKYSIZE={block}"),
        "INTERLEAVE=BAND",
        "COMPRESS=DEFLATE",
    ]);
    let mut ds = driver
        .create_with_band_type_with_options::<f32, _>(path, width, height, bands, &opts)
        .unwrap();
    ds.set_geo_transform(&[0., 1., 0., height as f64, 0., -1.])
        .unwrap();
    ds.set_spatial_ref(&SpatialRef::from_epsg(3857).unwrap())
        .unwrap();
    for b in 1..=bands {
        let vals: Vec<f32> = (0..width * height)
            .map(|i| (((i * 2654435761usize) ^ (b * 97)) % 1000) as f32 * 0.25)
            .collect();
        let mut band = ds.rasterband(b).unwrap();
        band.set_no_data_value(Some(-9999.0)).unwrap();
        band.write(
            (0, 0),
            (width, height),
            &mut Buffer::new((width, height), vals),
        )
        .unwrap();
    }
    ds.flush_cache().unwrap();
}

#[test]
fn fused_open_for_presigned_and_pinned_cog_uses_single_http_request() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cog.tif");
    make_cog(&path, 512, 512, 1, 128, true);
    let bytes = fs::read(&path).unwrap();
    let sha = format!("{:x}", Sha256::digest(&bytes));
    let cancel = AtomicBool::new(false);
    let local = open_source(
        &serde_json::from_value(json!({"location": path})).unwrap(),
        &cancel,
    )
    .unwrap();

    // 1. Presigned URL with metadata_prefetch_bytes fuses registration + header into 1 GET.
    let srv = MockRangeServer::start(bytes.clone(), false);
    let presigned: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/cog.tif?X-Amz-Signature=sig", srv.port),
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    let src = open_source(&presigned, &cancel).unwrap();
    let reqs = srv.drain();
    assert_eq!(reqs.len(), 1, "expected single fused open GET: {reqs:?}");
    assert_eq!(reqs[0].method, "GET");
    assert_eq!(reqs[0].start, Some(0));
    assert_eq!(reqs[0].end, Some(65535));
    assert_eq!(src.diagnostics()["metadata_prefix_seed_bytes"], 65536);
    assert_eq!(src.metadata().grid, local.metadata().grid);

    // 2. Overview open on presigned COG also opens in 1 GET when header + IFDs fit in prefix.
    let ovr_spec: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/cog.tif?X-Amz-Signature=sig", srv.port),
        "overview": 0,
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    let _ovr = open_source(&ovr_spec, &cancel).unwrap();
    let ovr_reqs = srv.drain();
    assert_eq!(
        ovr_reqs.len(),
        1,
        "overview open should reuse cached prefix without extra RTTs: {ovr_reqs:?}"
    );

    // 3. Plain URL + pinned TrustedManifest ETag fuses registration + header with If-Match on req #1.
    let strict_srv = MockRangeServer::start(bytes.clone(), true);
    let pinned: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/cog.tif", strict_srv.port),
        "identity": {"sha256": sha, "byte_length": bytes.len(), "policy": "trusted_manifest", "etag": "\"etag-v1\""},
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    let pinned_src = open_source(&pinned, &cancel).unwrap();
    let pinned_reqs = strict_srv.drain();
    assert_eq!(
        pinned_reqs.len(),
        1,
        "pinned manifest open should be 1 conditional GET: {pinned_reqs:?}"
    );
    assert_eq!(pinned_reqs[0].method, "GET");
    assert_eq!(pinned_reqs[0].if_match.as_deref(), Some("\"etag-v1\""));
    assert_eq!(pinned_src.metadata().grid, local.metadata().grid);

    // Pin mismatch fails closed on request #1.
    let wrong_pin: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/cog.tif", strict_srv.port),
        "identity": {"sha256": sha, "byte_length": bytes.len(), "policy": "trusted_manifest", "etag": "\"stale\""},
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    assert!(open_source(&wrong_pin, &cancel).is_err());
    assert_eq!(strict_srv.drain().len(), 1);

    // 4. Plain URL WITHOUT pinned ETag keeps HEAD -> conditional GET (2 reqs total, no trailing HEAD).
    let plain: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/cog.tif", strict_srv.port),
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    let _plain_src = open_source(&plain, &cancel).unwrap();
    let plain_reqs = strict_srv.drain();
    assert_eq!(
        plain_reqs.len(),
        2,
        "plain non-pinned open should be HEAD + conditional GET only: {plain_reqs:?}"
    );
    assert_eq!(plain_reqs[0].method, "HEAD");
    assert_eq!(plain_reqs[1].method, "GET");
    assert_eq!(plain_reqs[1].if_match.as_deref(), Some("\"etag-v1\""));

    // 5. Small TIFF smaller than metadata_prefetch_bytes clamps cleanly in 1 request.
    let tiny_path = dir.path().join("tiny.tif");
    make_band_tiled_tiff(&tiny_path, 32, 32, 1, 32);
    let tiny_bytes = fs::read(&tiny_path).unwrap();
    assert!(tiny_bytes.len() < 65536);
    let tiny_srv = MockRangeServer::start(tiny_bytes.clone(), false);
    let tiny_spec: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/tiny.tif?sig=1", tiny_srv.port),
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536}
    }))
    .unwrap();
    let tiny_src = open_source(&tiny_spec, &cancel).unwrap();
    let tiny_reqs = tiny_srv.drain();
    assert_eq!(tiny_reqs.len(), 1);
    assert_eq!(tiny_reqs[0].end, Some((tiny_bytes.len() - 1) as u64));
    assert_eq!(
        tiny_src.diagnostics()["metadata_prefix_seed_bytes"],
        tiny_bytes.len() as u64
    );

    // 6. Pre-cancelled fused open performs 0 requests.
    let cancelled = AtomicBool::new(true);
    assert!(open_source(&presigned, &cancelled).is_err());
    assert!(srv.drain().is_empty());
}

#[test]
fn cog_and_band_tiff_coalesce_across_windows_and_honor_max_concurrency() {
    let dir = tempfile::tempdir().unwrap();
    let cog_path = dir.path().join("pixel4.tif");
    make_cog(&cog_path, 1024, 1024, 4, 256, false);
    let band_path = dir.path().join("band4.tif");
    make_band_tiled_tiff(&band_path, 1024, 1024, 4, 256);
    let cancel = AtomicBool::new(false);

    // Polygon intersecting 2x2 tiles across two non-contiguous tile rows (cols 0..512, rows 512..1024).
    let geom = json!({
        "type": "Polygon",
        "coordinates": [[[100.0, 100.0], [400.0, 100.0], [400.0, 400.0], [100.0, 400.0], [100.0, 100.0]]]
    });
    let opts = Options {
        bands: vec![0, 1, 2, 3],
        statistics: Some(vec!["sum".into(), "mean".into()]),
        ..Default::default()
    };

    // Reject out-of-range max_concurrency before touching network.
    for bad in [0usize, 9usize] {
        let bad_spec: SourceSpec = serde_json::from_value(json!({
            "location": "http://127.0.0.1:9/bad.tif",
            "http": {"allow_http": true, "max_concurrency": bad}
        }))
        .unwrap();
        assert!(open_source(&bad_spec, &cancel).is_err());
    }

    // 1. 4-band PIXEL COG: 4 tiles coalesce into 2 ranges even at max_concurrency=1, and run in parallel at max_concurrency=4.
    let local_cog = open_source(
        &serde_json::from_value(json!({"location": cog_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    let expected_cog = measure_cached_source(
        local_cog.as_ref(),
        &geom,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    let cog_srv = MockRangeServer::start(fs::read(&cog_path).unwrap(), false);
    for conc in [1usize, 4usize] {
        let spec: SourceSpec = serde_json::from_value(json!({
            "location": format!("http://127.0.0.1:{}/pixel4.tif?sig=1", cog_srv.port),
            "http": {"allow_http": true, "metadata_prefetch_bytes": 65536, "cache_bytes": 8 << 20, "max_concurrency": conc}
        }))
        .unwrap();
        let src = open_source(&spec, &cancel).unwrap();
        assert_eq!(cog_srv.drain().len(), 1);
        let actual = measure_cached_source(
            src.as_ref(),
            &geom,
            "EPSG:3857",
            &opts,
            &cancel,
            &mut TileCache::default(),
            0.0,
        )
        .unwrap();
        assert_eq!(actual["bands"], expected_cog["bands"]);
        let reqs = cog_srv.drain();
        let data_gets: Vec<_> = reqs
            .iter()
            .filter(|r| r.method == "GET" && !(r.start == Some(0) && r.end == Some(0)))
            .collect();
        assert_eq!(
            data_gets.len(),
            2,
            "2x2 COG tiles should coalesce into 2 row GETs (conc={conc}): {data_gets:?}"
        );
        if conc > 1 {
            assert!(
                src.diagnostics()["remote"]["parallel_batches"]
                    .as_u64()
                    .unwrap()
                    > 0
            );
        }
    }

    // 2. 4-band BAND-interleaved TIFF: 4 tiles x 4 bands = 16 tiles coalesce into 8 GETs,
    //    and a subsequent adjacent read_window reuses cached tiles without duplicate downloads.
    let local_band = open_source(
        &serde_json::from_value(json!({"location": band_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    let expected_band = measure_cached_source(
        local_band.as_ref(),
        &geom,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    let band_srv = MockRangeServer::start(fs::read(&band_path).unwrap(), false);
    let band_spec: SourceSpec = serde_json::from_value(json!({
        "location": format!("http://127.0.0.1:{}/band4.tif?sig=1", band_srv.port),
        "http": {"allow_http": true, "metadata_prefetch_bytes": 65536, "cache_bytes": 8 << 20, "max_concurrency": 4}
    }))
    .unwrap();
    let band_src = open_source(&band_spec, &cancel).unwrap();
    assert_eq!(band_srv.drain().len(), 1);
    let actual_band = measure_cached_source(
        band_src.as_ref(),
        &geom,
        "EPSG:3857",
        &opts,
        &cancel,
        &mut TileCache::default(),
        0.0,
    )
    .unwrap();
    assert_eq!(actual_band["bands"], expected_band["bands"]);
    let carve_data_gets: Vec<_> = band_srv
        .drain()
        .into_iter()
        .filter(|r| r.method == "GET" && !(r.start == Some(0) && r.end == Some(0)))
        .collect();
    assert_eq!(
        carve_data_gets.len(),
        8,
        "4x4 band tiles should coalesce into 8 GETs: {carve_data_gets:?}"
    );
    assert!(
        band_src.diagnostics()["remote"]["parallel_batches"]
            .as_u64()
            .unwrap()
            > 0
    );

    // Adjacent read_window overlaps tile (1,2) already cached by carve + new tiles; no byte range may be fetched twice.
    let win_req = source_buffer::Request {
        source: "s".into(),
        window: [400, 400, 350, 350],
        bands: vec![0, 1, 2, 3],
        working_bytes: 64 << 20,
    };
    let mut expected_out = vec![0u8; 8 << 20];
    let mut actual_out = vec![0u8; 8 << 20];
    let exp_meta =
        source_buffer::read(local_band.as_ref(), &win_req, &mut expected_out, &cancel).unwrap();
    let act_meta =
        source_buffer::read(band_src.as_ref(), &win_req, &mut actual_out, &cancel).unwrap();
    let used = exp_meta["byteLength"].as_u64().unwrap() as usize;
    assert_eq!(act_meta["byteLength"].as_u64().unwrap() as usize, used);
    assert_eq!(&actual_out[..used], &expected_out[..used]);
    let win_data_gets: Vec<_> = band_srv
        .drain()
        .into_iter()
        .filter(|r| r.method == "GET" && !(r.start == Some(0) && r.end == Some(0)))
        .collect();
    for a in &carve_data_gets {
        for b in &win_data_gets {
            let (a0, a1) = (a.start.unwrap(), a.end.unwrap());
            let (b0, b1) = (b.start.unwrap(), b.end.unwrap());
            assert!(
                a1 < b0 || b1 < a0,
                "already-cached range was fetched again: carve={a:?} win={b:?}"
            );
        }
    }
}

#[test]
fn serving_profile_remote_uses_single_open_and_single_final_verification() {
    let dir = tempfile::tempdir().unwrap();
    let direct_path = dir.path().join("direct.tif");
    let skv_path = dir.path().join("accel.skv");
    make_band_tiled_tiff(&direct_path, 64, 64, 2, 64);
    let cancel = AtomicBool::new(false);
    let raw_src = open_source(
        &serde_json::from_value(json!({"location": direct_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    compile(
        raw_src.as_ref(),
        skv_path.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 64,
            band_group: 2,
            payload_layout: "row_group_v1".into(),
            ..Default::default()
        },
        &cancel,
    )
    .unwrap();
    let skv_src = open_source(
        &serde_json::from_value(json!({"location": skv_path, "format": "skv"})).unwrap(),
        &cancel,
    )
    .unwrap();
    let (raw, _) = raw_src
        .read_raw_selected_window_cancellable(0, 0, 64, 64, &[0, 1], 32 << 20, &cancel)
        .unwrap();
    let mut samples = Sha256::new();
    let mut masks = Sha256::new();
    for b in &raw.bands {
        samples.update(&b.samples_le);
        masks.update(&b.mask);
    }
    let direct_expected = expected_view(&raw_src.metadata().grid, raw_src.raw_metadata().unwrap());
    let accel_expected = expected_view(&skv_src.metadata().grid, skv_src.raw_metadata().unwrap());
    let direct_bytes = fs::read(&direct_path).unwrap();
    let skv_bytes = fs::read(&skv_path).unwrap();
    let srv = MockRangeServer::start(direct_bytes.clone(), true);
    let sha = |b: &[u8]| format!("{:x}", Sha256::digest(b));
    let direct_spec = json!({
        "location": format!("http://127.0.0.1:{}/direct.tif", srv.port),
        "format": "geotiff",
        "identity": {"sha256": sha(&direct_bytes), "byte_length": direct_bytes.len(), "policy": "trusted_manifest", "etag": "\"etag-v1\""},
        "http": {"allow_http": true, "cache_bytes": 1 << 20, "metadata_prefetch_bytes": 65536}
    });
    let accel_spec = json!({
        "location": skv_path,
        "format": "skv",
        "identity": {"sha256": sha(&skv_bytes), "byte_length": skv_bytes.len(), "policy": "verify"},
        "http": {"cache_bytes": 0}
    });
    let pin = |spec: &Value, expected: &serving_profile::ExpectedView| {
        json!({
            "sha256": spec["identity"]["sha256"],
            "byte_length": spec["identity"]["byte_length"],
            "selector_sha256": selector_sha256(&serde_json::from_value::<SourceSpec>(spec.clone()).unwrap()).unwrap(),
            "expected_view_sha256": expected_view_sha256(expected).unwrap()
        })
    };
    let profile = json!({
        "schema": serving_profile::SCHEMA,
        "profile_id": "cold-start-profile-v1",
        "view_id": "view-64x64",
        "numerical_policy": POLICY,
        "direct": {"spec": direct_spec, "expected": direct_expected},
        "accelerated": {"spec": accel_spec, "expected": accel_expected},
        "attestation": {
            "kind": "owner_verified_full_view_v1",
            "verifier": "test-v1",
            "receipt_sha256": sha(b"test-v1"),
            "checks": ["typed_sample_bits", "mask_bytes", "full_interpretation"],
            "samples_sha256": format!("{:x}", samples.finalize()),
            "masks_sha256": format!("{:x}", masks.finalize()),
            "interpretation_sha256": interpretation_sha256(&direct_expected).unwrap(),
            "cells_per_band": 4096,
            "direct": pin(&direct_spec, &direct_expected),
            "accelerated": pin(&accel_spec, &accel_expected)
        },
        "accelerated_when": {
            "enabled": false,
            "access_classes": ["controlled"],
            "bands": [0, 1],
            "polygons": [1, 1],
            "windows": [1, 1],
            "selected_cells": [1, 4096],
            "envelope_width": [1, 64],
            "envelope_height": [1, 64],
            "envelope_cells": [1, 4096]
        }
    });
    let selections = json!({
        "bands": [0, 1],
        "polygons": [{"id": "p1", "windows": [{"window": [0, 0, 64, 64], "runs": [[0, 100]]}]}]
    });
    let cmd = json!({
        "op": "measure_ordered_profile",
        "profile": profile,
        "request": selections,
        "numerical_policy": POLICY,
        "view_id": "view-64x64",
        "access_class": "controlled"
    });
    let mut session = Session::default();
    let resp: Value =
        serde_json::from_str(&request(&mut session, &cmd.to_string(), &cancel)).unwrap();
    assert_eq!(resp["ok"], true, "{resp}");
    let reqs = srv.drain();
    // Entire file fits in 64KiB fused open GET + 1 final HEAD verification = 2 total HTTP requests!
    assert_eq!(
        reqs.len(),
        2,
        "expected 1 fused GET + 1 final HEAD: {reqs:?}"
    );
    assert_eq!(reqs[0].method, "GET");
    assert_eq!(reqs[0].if_match.as_deref(), Some("\"etag-v1\""));
    assert_eq!(reqs[1].method, "HEAD");
    assert_eq!(reqs[1].if_match.as_deref(), Some("\"etag-v1\""));

    // Mutated ETag fails closed immediately.
    srv.set_etag("\"etag-v2\"");
    let fail: Value =
        serde_json::from_str(&request(&mut session, &cmd.to_string(), &cancel)).unwrap();
    assert_eq!(fail["ok"], false);
}

#[test]
fn fused_open_eliminates_open_and_initial_head_while_verifying_final_etag() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("public_cog.tif");
    make_cog(&path, 256, 256, 2, 128, false);
    let raw = fs::read(&path).unwrap();
    let srv = MockRangeServer::start(raw, false);
    let cancel = AtomicBool::new(false);

    // Public COG spec with fused_open=true (no trusted_manifest required).
    let spec = json!({
        "location": format!("http://127.0.0.1:{}/public_cog.tif", srv.port),
        "format": "geotiff",
        "http": {
            "allow_http": true,
            "cache_bytes": 4 << 20,
            "metadata_prefetch_bytes": 16384,
            "max_range_bytes": 8 << 20,
            "max_concurrency": 4,
            "fused_open": true
        }
    });
    let poly = json!({
        "type": "Polygon",
        "coordinates": [[[10.5, 10.5], [140.25, 10.5], [140.25, 140.25], [10.5, 140.25], [10.5, 10.5]]]
    });
    let mut session = Session::default();
    let open_resp: Value = serde_json::from_str(&request(
        &mut session,
        &json!({"op": "register_source", "id": "pub_cog", "spec": spec}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_resp["ok"], true, "{open_resp}");

    // Opening with fused_open=true must start with GET (no initial HEAD).
    let open_reqs = srv.drain();
    assert!(!open_reqs.is_empty());
    assert_eq!(
        open_reqs[0].method, "GET",
        "fused_open must issue GET first instead of HEAD: {open_reqs:?}"
    );
    assert!(
        open_reqs.iter().all(|r| r.method == "GET"),
        "fused_open should not issue HEAD during open: {open_reqs:?}"
    );

    // First query skips redundant start-of-query HEAD, sends If-Match on payload GETs,
    // and finishes with mandatory final HEAD verification.
    let q1: Value = serde_json::from_str(&request(
        &mut session,
        &json!({
            "op": "measure_source",
            "source": "pub_cog",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(q1["ok"], true, "{q1}");
    let q1_reqs = srv.drain();
    let q1_heads: Vec<_> = q1_reqs.iter().filter(|r| r.method == "HEAD").collect();
    assert_eq!(
        q1_heads.len(),
        1,
        "first query after fused_open must issue exactly 1 final HEAD: {q1_reqs:?}"
    );
    assert_eq!(q1_reqs.last().unwrap().method, "HEAD");
    for r in &q1_reqs {
        assert_eq!(
            r.if_match.as_deref(),
            Some("\"etag-v1\""),
            "every post-open request must pin strong ETag: {r:?}"
        );
    }

    // Second query on same handle verifies at both start and end (2 HEADs).
    let q2: Value = serde_json::from_str(&request(
        &mut session,
        &json!({
            "op": "measure_source",
            "source": "pub_cog",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(q2["ok"], true, "{q2}");
    assert_eq!(q1["result"]["bands"], q2["result"]["bands"]);
    let q2_reqs = srv.drain();
    let q2_heads: Vec<_> = q2_reqs.iter().filter(|r| r.method == "HEAD").collect();
    assert_eq!(
        q2_heads.len(),
        2,
        "subsequent queries must verify immutable ETag at start and end: {q2_reqs:?}"
    );

    // Mutated ETag on server must fail closed immediately.
    srv.set_etag("\"etag-v2\"");
    let q3: Value = serde_json::from_str(&request(
        &mut session,
        &json!({
            "op": "measure_source",
            "source": "pub_cog",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(q3["ok"], false, "mutated ETag must fail closed: {q3}");
}

#[test]
fn remote_streaming_multi_wave_prefetch_covers_all_tiles() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("multiwave_band.tif");
    // 512x512, 4 bands, 128x128 tiles = 64 tiles total (~1.5 MiB compressed/uncompressed)
    // With cache_bytes = 256 KiB (wave_cap = 192 KiB), query spans multiple waves!
    make_band_tiled_tiff(&path, 512, 512, 4, 128);
    let raw = fs::read(&path).unwrap();
    let srv = MockRangeServer::start(raw, false);
    let cancel = AtomicBool::new(false);

    let spec = json!({
        "location": format!("http://127.0.0.1:{}/multiwave_band.tif", srv.port),
        "format": "geotiff",
        "http": {
            "allow_http": true,
            "cache_bytes": 256 << 10,
            "metadata_prefetch_bytes": 16384,
            "max_range_bytes": 4 << 20,
            "max_concurrency": 4,
            "fused_open": true
        }
    });
    let poly = json!({
        "type": "Polygon",
        "coordinates": [[[10.5, 10.5], [500.25, 10.5], [500.25, 500.25], [10.5, 500.25], [10.5, 10.5]]]
    });
    let mut session = Session::default();
    let open_resp: Value = serde_json::from_str(&request(
        &mut session,
        &json!({"op": "register_source", "id": "mw", "spec": spec}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_resp["ok"], true, "{open_resp}");
    let _ = srv.drain();

    let q1: Value = serde_json::from_str(&request(
        &mut session,
        &json!({
            "op": "measure_source",
            "source": "mw",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(q1["ok"], true, "{q1}");
    let reqs = srv.drain();
    let gets = reqs.iter().filter(|r| r.method == "GET").count();
    let heads = reqs.iter().filter(|r| r.method == "HEAD").count();
    // 64 physical tiles coalesced across multiple cache-bounded waves must take far fewer
    // than 64 single-tile GETs (typically ~6-12 coalesced GETs) and exactly 1 final HEAD!
    assert!(
        gets <= 20,
        "multi-wave prefetch should coalesce all 64 tiles across waves, got {gets} GETs"
    );
    assert_eq!(heads, 1, "expected exactly 1 final HEAD after fused_open");
}

#[test]
fn remote_skv_fused_open_and_single_wave_prefetch() {
    let dir = tempfile::tempdir().unwrap();
    let tif_path = dir.path().join("skv_remote_src.tif");
    // 1024x1024 Float32 TIFF compiled to fine 64x64 SKV chunks (256 leaves) with summaries
    // so a large circle hits dozens of interior summaries + >50 boundary leaves!
    make_band_tiled_tiff(&tif_path, 1024, 1024, 1, 128);
    let cancel = AtomicBool::new(false);
    let local_tif = open_source(
        &serde_json::from_value(json!({"location": tif_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    let skv_path = dir.path().join("skv_remote.skv");
    compile(
        local_tif.as_ref(),
        skv_path.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 64,
            summaries: true,
            codec: "deflate".into(),
            compression_level: 3,
            predictor: "byte_delta_v1".into(),
            ..Default::default()
        },
        &cancel,
    )
    .unwrap();

    // Large circular polygon covering ~60% of the raster (both interior summaries & many boundary leaves).
    let mut ring = Vec::with_capacity(65);
    for i in 0..64 {
        let th = (i as f64) * std::f64::consts::TAU / 64.0;
        ring.push(vec![512.0 + 380.0 * th.cos(), 512.0 + 380.0 * th.sin()]);
    }
    ring.push(ring[0].clone());
    let poly = json!({"type": "Polygon", "coordinates": [ring]});

    // Local SKV ground truth.
    let mut local_sess = Session::default();
    let open_local: Value = serde_json::from_str(&request(
        &mut local_sess,
        &json!({
            "op": "register_source",
            "id": "local_skv",
            "spec": {"location": skv_path, "format": "skv", "use_summaries": true}
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_local["ok"], true, "{open_local}");
    let expected: Value = serde_json::from_str(&request(
        &mut local_sess,
        &json!({
            "op": "measure_source",
            "source": "local_skv",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(expected["ok"], true, "{expected}");

    // Remote SKV with fused_open + boundary_read_ahead + max_concurrency=8.
    let srv = MockRangeServer::start(fs::read(&skv_path).unwrap(), false);
    let mut remote_sess = Session::default();
    let open_remote: Value = serde_json::from_str(&request(
        &mut remote_sess,
        &json!({
            "op": "register_source",
            "id": "remote_skv",
            "spec": {
                "location": format!("http://127.0.0.1:{}/skv_remote.skv", srv.port),
                "format": "skv",
                "use_summaries": true,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "boundary_read_ahead": true,
                    "fused_open": true,
                    "max_concurrency": 8
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_remote["ok"], true, "{open_remote}");
    let open_reqs = srv.drain();
    assert_eq!(
        open_reqs.iter().filter(|r| r.method == "HEAD").count(),
        0,
        "fused_open SKV must skip initial HEAD: {open_reqs:?}"
    );
    assert_eq!(
        open_reqs.iter().filter(|r| r.method == "GET").count(),
        1,
        "fused_open SKV must open with a single bootstrap GET: {open_reqs:?}"
    );

    let actual: Value = serde_json::from_str(&request(
        &mut remote_sess,
        &json!({
            "op": "measure_source",
            "source": "remote_skv",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual["ok"], true, "{actual}");
    assert_eq!(actual["result"]["bands"], expected["result"]["bands"]);
    let query_reqs = srv.drain();
    assert_eq!(
        query_reqs.iter().filter(|r| r.method == "HEAD").count(),
        1,
        "first query after fused_open SKV must execute exactly 1 final HEAD: {query_reqs:?}"
    );

    // Mutated ETag on server must fail closed on the next query.
    srv.set_etag("\"etag-v2\"");
    let failed: Value = serde_json::from_str(&request(
        &mut remote_sess,
        &json!({
            "op": "measure_source",
            "source": "remote_skv",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        failed["ok"], false,
        "mutated SKV ETag must fail closed: {failed}"
    );
}

#[test]
fn header_cache_zero_rtt_cog_roundtrip_presigned_rotation_and_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let cog_path = dir.path().join("multi16_cog.tif");
    make_cog(&cog_path, 512, 512, 16, 128, false);
    let srv = MockRangeServer::start(fs::read(&cog_path).unwrap(), false);
    let cancel = AtomicBool::new(false);

    let poly = json!({
        "type": "Polygon",
        "coordinates": [[[60.5, 60.5], [310.25, 60.5], [310.25, 290.75], [60.5, 290.75], [60.5, 60.5]]]
    });
    let outside_poly = json!({
        "type": "Polygon",
        "coordinates": [[[600.0, 600.0], [650.0, 600.0], [650.0, 650.0], [600.0, 650.0], [600.0, 600.0]]]
    });
    let stats = json!(["sum", "support", "mean", "min", "max", "median"]);

    // 1. Cold baseline open using a presigned-style URL (with secret query token).
    let url_a = format!(
        "http://127.0.0.1:{}/multi16_cog.tif?sig_token=SIG-TOKEN-ALPHA-999&X-Amz-Expires=900",
        srv.port
    );
    let mut sess1 = Session::default();
    let open1: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "register_source",
            "id": "cog1",
            "spec": {
                "location": url_a,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "fused_open": true,
                    "metadata_prefetch_bytes": 16384
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open1["ok"], true, "{open1}");
    let baseline_open_reqs = srv.drain();
    assert!(
        !baseline_open_reqs.is_empty(),
        "baseline cold open must issue at least 1 metadata HTTP GET"
    );
    let expected: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "measure_source",
            "source": "cog1",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": stats
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(expected["ok"], true, "{expected}");
    let expected_source_id = expected["result"]["source_id"].as_str().unwrap().to_owned();
    let _ = srv.drain();

    // 2. Export SKHD v1 header snapshot inline (base64) and to disk (.skhd).
    let exported_inline: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({"op": "export_header", "source": "cog1"}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(exported_inline["ok"], true, "{exported_inline}");
    assert_eq!(exported_inline["result"]["format"], "geotiff");
    let header_b64 = exported_inline["result"]["header_base64"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(
        !exported_inline["result"]["canonical_location"]
            .as_str()
            .unwrap()
            .contains("SIG-TOKEN-ALPHA"),
        "canonical location must strip query tokens: {exported_inline}"
    );
    use base64::Engine as _;
    let raw_skhd = base64::engine::general_purpose::STANDARD
        .decode(&header_b64)
        .unwrap();
    assert_eq!(&raw_skhd[..4], b"SKHD");
    assert!(
        !String::from_utf8_lossy(&raw_skhd).contains("SIG-TOKEN-ALPHA"),
        "SKHD blob must never contain query credentials"
    );

    let skhd_path = dir.path().join("multi16.skhd");
    let exported_file: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({"op": "export_header", "source": "cog1", "path": skhd_path}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(exported_file["ok"], true, "{exported_file}");
    assert_eq!(fs::read(&skhd_path).unwrap(), raw_skhd);
    let _ = srv.drain();

    // 3. Reopen cold with the SAME URL -> 0 HTTP requests + identical source_id!
    let mut sess_same = Session::default();
    let open_same: Value = serde_json::from_str(&request(
        &mut sess_same,
        &json!({
            "op": "register_source",
            "id": "cog_same",
            "spec": {
                "location": url_a,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "header_cache_base64": header_b64
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_same["ok"], true, "{open_same}");
    assert!(
        srv.drain().is_empty(),
        "header_cache open on same URL must make ZERO HTTP requests"
    );
    let actual_same: Value = serde_json::from_str(&request(
        &mut sess_same,
        &json!({
            "op": "measure_source",
            "source": "cog_same",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": stats
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual_same["ok"], true, "{actual_same}");
    assert_eq!(
        actual_same["result"]["source_id"].as_str().unwrap(),
        expected_source_id,
        "cached source_id must match cold source_id on identical URL"
    );
    assert_eq!(actual_same["result"]["bands"], expected["result"]["bands"]);
    let _ = srv.drain();

    // 4. Reopen cold in a fresh Session with a ROTATED presigned URL + inline header_cache_base64.
    let url_b = format!(
        "http://127.0.0.1:{}/multi16_cog.tif?sig_token=SIG-TOKEN-BETA-777&X-Amz-Expires=900",
        srv.port
    );
    let mut sess2 = Session::default();
    let open2: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "register_source",
            "id": "cog_cached",
            "spec": {
                "location": url_b,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "header_cache_base64": header_b64
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open2["ok"], true, "{open2}");
    let cached_open_reqs = srv.drain();
    assert!(
        cached_open_reqs.is_empty(),
        "header_cache open must make ZERO HTTP requests, got: {cached_open_reqs:?}"
    );

    let actual: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "measure_source",
            "source": "cog_cached",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": stats
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual["ok"], true, "{actual}");
    assert_eq!(actual["result"]["bands"], expected["result"]["bands"]);
    let query_reqs = srv.drain();
    assert!(
        query_reqs
            .iter()
            .filter(|r| r.method == "GET")
            .all(|r| r.if_match.as_deref() == Some("\"etag-v1\"")),
        "every payload GET must carry strong If-Match: {query_reqs:?}"
    );
    // Presigned query URLs verify via 1-byte conditional GET bytes=0-0 (safe for GET-only signatures).
    assert!(
        query_reqs
            .iter()
            .any(|r| r.method == "GET" && r.start == Some(0) && r.end == Some(0)),
        "presigned URL post-query verification must issue conditional GET bytes=0-0: {query_reqs:?}"
    );

    // 5. Reopen cold from disk path (.skhd) on plain URL -> 0 open HTTP requests + HEAD verify.
    let url_plain = format!("http://127.0.0.1:{}/multi16_cog.tif", srv.port);
    let mut sess3 = Session::default();
    let open3: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "cog_disk_cache",
            "spec": {
                "location": url_plain,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "header_cache_path": skhd_path
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open3["ok"], true, "{open3}");
    assert!(
        srv.drain().is_empty(),
        "disk header_cache_path open must make 0 HTTP requests"
    );
    let actual_disk: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "measure_source",
            "source": "cog_disk_cache",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": stats
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual_disk["ok"], true, "{actual_disk}");
    assert_eq!(actual_disk["result"]["bands"], expected["result"]["bands"]);
    let plain_reqs = srv.drain();
    assert_eq!(
        plain_reqs.iter().filter(|r| r.method == "HEAD").count(),
        1,
        "plain URL post-query verification must issue exactly 1 HEAD: {plain_reqs:?}"
    );

    // 5. Fail-closed checks: tampered blob, wrong path, mutually exclusive options, local export.
    let mut tampered = raw_skhd.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x80;
    let tampered_b64 = base64::engine::general_purpose::STANDARD.encode(&tampered);
    let bad_tamper: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "bad1",
            "spec": {
                "location": url_b,
                "http": {"allow_http": true, "header_cache_base64": tampered_b64}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(bad_tamper["ok"], false, "tampered SKHD must fail closed");
    assert!(srv.drain().is_empty());

    let bad_url: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "bad2",
            "spec": {
                "location": format!("http://127.0.0.1:{}/different_file.tif", srv.port),
                "http": {"allow_http": true, "header_cache_base64": header_b64}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(bad_url["ok"], false, "wrong URL must fail closed");
    assert!(srv.drain().is_empty());

    let bad_both: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "bad3",
            "spec": {
                "location": url_b,
                "http": {
                    "allow_http": true,
                    "header_cache_base64": header_b64,
                    "header_cache_path": skhd_path
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        bad_both["ok"], false,
        "setting both cache fields must fail closed"
    );

    let open_local: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({"op": "register_source", "id": "local_tif", "spec": {"location": cog_path}})
            .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open_local["ok"], true);
    let bad_local_export: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({"op": "export_header", "source": "local_tif"}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        bad_local_export["ok"], false,
        "local file must refuse header_cache export"
    );

    // 6. Remote object mutation (ETag changes on server): BOTH empty-intersection AND overlapping
    //    queries must fail closed!
    srv.set_etag("\"etag-v2\"");
    let mut sess4 = Session::default();
    let open4: Value = serde_json::from_str(&request(
        &mut sess4,
        &json!({
            "op": "register_source",
            "id": "stale_empty",
            "spec": {
                "location": url_b,
                "http": {"allow_http": true, "header_cache_base64": header_b64}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open4["ok"], true);
    let empty_stale: Value = serde_json::from_str(&request(
        &mut sess4,
        &json!({
            "op": "measure_source",
            "source": "stale_empty",
            "geometry": outside_poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        empty_stale["ok"], false,
        "stale cached header must fail closed even on empty intersection via post-query HEAD: {empty_stale}"
    );

    let open5: Value = serde_json::from_str(&request(
        &mut sess4,
        &json!({
            "op": "register_source",
            "id": "stale_hit",
            "spec": {
                "location": url_b,
                "http": {"allow_http": true, "header_cache_base64": header_b64}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open5["ok"], true);
    let hit_stale: Value = serde_json::from_str(&request(
        &mut sess4,
        &json!({
            "op": "measure_source",
            "source": "stale_hit",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        hit_stale["ok"], false,
        "stale cached header must fail closed with HTTP 412 on payload GET: {hit_stale}"
    );
}

#[test]
fn header_cache_zero_rtt_skv_with_directory_roundtrip_and_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let tif_path = dir.path().join("skv_src.tif");
    make_band_tiled_tiff(&tif_path, 1024, 1024, 1, 128);
    let cancel = AtomicBool::new(false);
    let local_tif = open_source(
        &serde_json::from_value(json!({"location": tif_path})).unwrap(),
        &cancel,
    )
    .unwrap();
    let skv_path = dir.path().join("skv_cached.skv");
    compile(
        local_tif.as_ref(),
        skv_path.to_str().unwrap(),
        &CompileOptions {
            chunk_edge: 64,
            summaries: true,
            codec: "deflate".into(),
            compression_level: 3,
            predictor: "byte_delta_v1".into(),
            ..Default::default()
        },
        &cancel,
    )
    .unwrap();

    let mut ring = Vec::with_capacity(65);
    for i in 0..64 {
        let th = (i as f64) * std::f64::consts::TAU / 64.0;
        ring.push(vec![512.0 + 380.0 * th.cos(), 512.0 + 380.0 * th.sin()]);
    }
    ring.push(ring[0].clone());
    let poly = json!({"type": "Polygon", "coordinates": [ring]});

    let srv = MockRangeServer::start(fs::read(&skv_path).unwrap(), false);
    let url = format!("http://127.0.0.1:{}/skv_cached.skv", srv.port);

    // 1. Baseline cold fused_open SKV query.
    let mut sess1 = Session::default();
    let open1: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "register_source",
            "id": "skv1",
            "spec": {
                "location": url,
                "format": "skv",
                "use_summaries": true,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "boundary_read_ahead": true,
                    "fused_open": true,
                    "max_concurrency": 8
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open1["ok"], true, "{open1}");
    let baseline_open_gets = srv
        .drain()
        .into_iter()
        .filter(|r| r.method == "GET")
        .count();
    assert_eq!(baseline_open_gets, 1, "fused_open SKV uses 1 bootstrap GET");

    let expected: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "measure_source",
            "source": "skv1",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(expected["ok"], true, "{expected}");
    let baseline_query_gets = srv
        .drain()
        .into_iter()
        .filter(|r| r.method == "GET")
        .count();
    let baseline_total_gets = baseline_open_gets + baseline_query_gets;

    // 2. Export SKHD v1 header snapshot WITH directory pages included.
    let exported: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({"op": "export_header", "source": "skv1", "include_directory": true}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(exported["ok"], true, "{exported}");
    assert_eq!(exported["result"]["format"], "skv");
    let header_b64 = exported["result"]["header_base64"]
        .as_str()
        .unwrap()
        .to_owned();
    let cached_prefix_bytes = exported["result"]["uncompressed_bytes"].as_u64().unwrap();
    assert!(
        cached_prefix_bytes > 16384,
        "SKV export with include_directory=true must include directory pages beyond 16 KiB bootstrap: {exported}"
    );
    let _ = srv.drain();

    // 3. Reopen cold in fresh Session using SKHD cache: 0 open HTTP requests + fewer query GETs!
    let mut sess2 = Session::default();
    let open2: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "register_source",
            "id": "skv_cached",
            "spec": {
                "location": format!("{url}?sig_token=ROTATED-TOKEN"),
                "format": "skv",
                "use_summaries": true,
                "http": {
                    "allow_http": true,
                    "cache_bytes": 8 << 20,
                    "boundary_read_ahead": true,
                    "max_concurrency": 8,
                    "header_cache_base64": header_b64
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open2["ok"], true, "{open2}");
    let cached_open_reqs = srv.drain();
    assert!(
        cached_open_reqs.is_empty(),
        "header_cache SKV open must issue 0 HTTP requests: {cached_open_reqs:?}"
    );

    let actual: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "measure_source",
            "source": "skv_cached",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "support", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual["ok"], true, "{actual}");
    assert_eq!(actual["result"]["bands"], expected["result"]["bands"]);
    let cached_query_reqs = srv.drain();
    let cached_gets: Vec<_> = cached_query_reqs
        .iter()
        .filter(|r| r.method == "GET")
        .collect();
    let payload_gets: Vec<_> = cached_gets
        .iter()
        .copied()
        .filter(|r| !(r.start == Some(0) && r.end == Some(0)))
        .collect();
    assert!(
        payload_gets.len() < baseline_total_gets,
        "cached SKV payload GETs ({}) must be strictly fewer than baseline open+query GETs ({baseline_total_gets})",
        payload_gets.len()
    );
    assert!(
        payload_gets
            .iter()
            .all(|r| r.start.unwrap_or(0) >= cached_prefix_bytes),
        "cached SKV query must never re-fetch bootstrap or cached directory bytes (< {cached_prefix_bytes}): {payload_gets:?}"
    );
    assert!(
        cached_gets
            .iter()
            .all(|r| r.if_match.as_deref() == Some("\"etag-v1\"")),
        "every SKV GET must carry strong If-Match: {cached_gets:?}"
    );
    // Presigned query URL uses conditional 1-byte GET bytes=0-0 for post-query verification.
    assert_eq!(
        cached_gets
            .iter()
            .filter(|r| r.start == Some(0) && r.end == Some(0))
            .count(),
        1,
        "first query after cached presigned SKV open must execute 1 conditional verify probe: {cached_query_reqs:?}"
    );

    // 4. Stale ETag must fail closed on cold cached SKV reopen.
    srv.set_etag("\"etag-v2\"");
    let mut sess3 = Session::default();
    let open3: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "skv_stale",
            "spec": {
                "location": url,
                "format": "skv",
                "use_summaries": true,
                "http": {
                    "allow_http": true,
                    "header_cache_base64": header_b64
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open3["ok"], true);
    let failed: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "measure_source",
            "source": "skv_stale",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        failed["ok"], false,
        "stale cached SKV header must fail closed: {failed}"
    );
}

#[test]
fn header_cache_with_assume_immutable_skips_trailing_head_and_still_fails_closed_on_412() {
    let dir = tempfile::tempdir().unwrap();
    let cog_path = dir.path().join("immutable_cog.tif");
    make_cog(&cog_path, 512, 512, 4, 128, false);
    let srv = MockRangeServer::start(fs::read(&cog_path).unwrap(), false);
    let cancel = AtomicBool::new(false);
    let url = format!("http://127.0.0.1:{}/immutable_cog.tif", srv.port);
    let poly = json!({
        "type": "Polygon",
        "coordinates": [[[60.5, 60.5], [220.25, 60.5], [220.25, 210.75], [60.5, 210.75], [60.5, 60.5]]]
    });

    // Baseline cold open + export header.
    let mut sess1 = Session::default();
    let open1: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "register_source",
            "id": "src",
            "spec": {
                "location": url,
                "http": {"allow_http": true, "fused_open": true, "metadata_prefetch_bytes": 16384}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open1["ok"], true, "{open1}");
    let expected: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({
            "op": "measure_source",
            "source": "src",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(expected["ok"], true, "{expected}");
    let exported: Value = serde_json::from_str(&request(
        &mut sess1,
        &json!({"op": "export_header", "source": "src"}).to_string(),
        &cancel,
    ))
    .unwrap();
    let header_b64 = exported["result"]["header_base64"]
        .as_str()
        .unwrap()
        .to_owned();
    let _ = srv.drain();

    // 1. Reopen cold with header_cache + assume_immutable: true -> 0 open reqs, 0 trailing HEAD!
    let mut sess2 = Session::default();
    let open2: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "register_source",
            "id": "imm",
            "spec": {
                "location": url,
                "http": {
                    "allow_http": true,
                    "header_cache_base64": header_b64,
                    "assume_immutable": true,
                    "max_concurrency": 8
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open2["ok"], true, "{open2}");
    assert!(
        srv.drain().is_empty(),
        "header_cache + assume_immutable open must issue 0 requests"
    );

    let actual: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "measure_source",
            "source": "imm",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum", "mean", "min", "max"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(actual["ok"], true, "{actual}");
    assert_eq!(actual["result"]["bands"], expected["result"]["bands"]);
    let query_reqs = srv.drain();
    assert_eq!(
        query_reqs.iter().filter(|r| r.method == "HEAD").count(),
        0,
        "assume_immutable=true must skip trailing HEAD: {query_reqs:?}"
    );
    assert!(
        !query_reqs.is_empty()
            && query_reqs
                .iter()
                .all(|r| r.method == "GET" && r.if_match.as_deref() == Some("\"etag-v1\"")),
        "every payload GET must still send strong If-Match: {query_reqs:?}"
    );

    // 2. Explicit verified transaction STILL physically verifies with HEAD even under assume_immutable.
    let begin_v: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({"op": "begin_verified_source_query", "source": "imm", "renew_budget": true})
            .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(begin_v["ok"], true, "{begin_v}");
    let end_v: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({"op": "end_verified_source_query", "source": "imm"}).to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(end_v["ok"], true, "{end_v}");
    let tx_reqs = srv.drain();
    assert_eq!(
        tx_reqs.iter().filter(|r| r.method == "HEAD").count(),
        1,
        "explicit verified transaction must still physically verify via HEAD: {tx_reqs:?}"
    );

    // 3. Invalid combinations fail closed: require_strong_etag=false or local path.
    let bad_weak: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "register_source",
            "id": "bad_weak",
            "spec": {
                "location": url,
                "http": {
                    "allow_http": true,
                    "header_cache_base64": header_b64,
                    "require_strong_etag": false,
                    "assume_immutable": true
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        bad_weak["ok"], false,
        "assume_immutable with weak ETag must fail closed"
    );

    let bad_local: Value = serde_json::from_str(&request(
        &mut sess2,
        &json!({
            "op": "register_source",
            "id": "bad_local",
            "spec": {
                "location": cog_path,
                "http": {"assume_immutable": true}
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        bad_local["ok"], false,
        "assume_immutable on local file must fail closed"
    );

    // 4. If remote object mutates despite assume_immutable=true, If-Match GET gets 412 and fails closed!
    srv.set_etag("\"etag-v2\"");
    let mut sess3 = Session::default();
    let open3: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "register_source",
            "id": "imm_stale",
            "spec": {
                "location": url,
                "http": {
                    "allow_http": true,
                    "header_cache_base64": header_b64,
                    "assume_immutable": true
                }
            }
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(open3["ok"], true);
    let stale_hit: Value = serde_json::from_str(&request(
        &mut sess3,
        &json!({
            "op": "measure_source",
            "source": "imm_stale",
            "geometry": poly,
            "crs": "EPSG:3857",
            "statistics": ["sum"]
        })
        .to_string(),
        &cancel,
    ))
    .unwrap();
    assert_eq!(
        stale_hit["ok"], false,
        "mutated remote object under assume_immutable must still fail closed on HTTP 412: {stale_hit}"
    );
}
