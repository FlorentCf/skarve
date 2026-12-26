//! The reader for TIFF files that does without GDAL finds the same as GDAL, in files of any kind.
use gdal::{
    Dataset, DriverManager, Metadata,
    config::{clear_thread_local_config_option, set_thread_local_config_option},
    raster::{Buffer, ColorInterpretation, RasterCreationOptions},
    spatial_ref::SpatialRef,
};
use raster_engine::{
    aggregate::Options,
    io::{open_source, open_source_with_gdal},
    source::{RawScalarType, SourceSpec, WindowSource},
    streaming::measure_cached_source,
    tile_cache::TileCache,
};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
};

/// Numbers that look random, but are the same in every run.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }

    fn pick<'a, T: ?Sized>(&mut self, values: &[&'a T]) -> &'a T {
        values[self.below(values.len())]
    }
}

/// Serves the files of a folder over HTTP.
struct Server {
    address: String,
    requests: Arc<AtomicUsize>,
}

impl Server {
    fn start(folder: &Path) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let requests = Arc::new(AtomicUsize::new(0));
        let (folder, count) = (folder.to_owned(), requests.clone());
        thread::spawn(move || {
            for connection in listener.incoming() {
                let (folder, count) = (folder.clone(), count.clone());
                thread::spawn(move || answer(connection.unwrap(), folder, &count));
            }
        });
        Self { address, requests }
    }
}

/// Answer all requests of a connection, for a whole file or a part of it.
fn answer(mut connection: TcpStream, folder: PathBuf, requests: &AtomicUsize) -> Option<()> {
    let mut lines = BufReader::new(connection.try_clone().ok()?).lines();
    loop {
        let request = lines.next()?.ok()?;
        let mut part = None;
        for line in lines.by_ref() {
            let line = line.ok()?.to_lowercase();
            if line.is_empty() {
                break;
            }
            if let Some(bytes) = line.strip_prefix("range: bytes=") {
                let (first, last) = bytes.split_once('-')?;
                part = Some((first.parse::<usize>().ok()?, last.parse::<usize>().ok()?));
            }
        }
        requests.fetch_add(1, Ordering::Relaxed);
        let name = request.split(' ').nth(1)?.trim_start_matches('/');
        let bytes = fs::read(folder.join(name)).ok()?;
        let (status, part, place) = match part {
            Some((first, last)) => {
                let last = last.min(bytes.len() - 1);
                let place = format!("Content-Range: bytes {first}-{last}/{}\r\n", bytes.len());
                ("206 Partial Content", &bytes[first..=last], place)
            }
            None => ("200 OK", &bytes[..], String::new()),
        };
        let mut reply = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{place}ETag: \"1\"\r\nAccept-Ranges: bytes\r\n\r\n",
            part.len()
        )
        .into_bytes();
        if !request.starts_with("HEAD") {
            reply.extend(part);
        }
        connection.write_all(&reply).ok()?;
    }
}

/// A raster to be written with GDAL.
struct Fixture {
    kind: RawScalarType,
    size: [usize; 2],
    bands: usize,
    options: Vec<String>,
    /// Largest number that can be stored.
    largest: f64,
    is_whole: bool,
    /// Whether some bands are never written.
    is_sparse: bool,
}

fn fixture(random: &mut Random) -> Fixture {
    let kinds = [
        (RawScalarType::Byte, 255., 8),
        (RawScalarType::Int8, 127., 8),
        (RawScalarType::UInt16, 65535., 16),
        (RawScalarType::Int16, 32767., 16),
        (RawScalarType::UInt32, 4294967295., 32),
        (RawScalarType::Int32, 2147483647., 32),
        (RawScalarType::Float32, 1e30, 32),
        (RawScalarType::Float64, 1e300, 64),
    ];
    let (kind, mut largest, mut bits) = kinds[random.below(kinds.len())];
    let is_whole = largest < 1e10;
    let mut options = vec![];
    if random.one_in(3) {
        match kind {
            RawScalarType::Byte => bits = 1 + random.below(7),
            RawScalarType::UInt16 => bits = 9 + random.below(7),
            RawScalarType::Float32 => {
                bits = 16;
                largest = 60000.;
            }
            _ => {}
        }
        if is_whole && bits % 8 != 0 {
            largest = ((1u64 << bits) - 1) as f64;
        }
        if !matches!(bits, 8 | 32 | 64) || (bits == 16 && !is_whole) {
            options.push(format!("NBITS={bits}"));
        }
    }
    let size = [1 + random.below(90), 1 + random.below(90)];
    let bands = [1, 1, 2, 3, 4, 5][random.below(6)];
    let codec = random.pick(&["NONE", "LZW", "DEFLATE", "ZSTD", "PACKBITS"]);
    options.push(format!("COMPRESS={codec}"));
    if !["NONE", "PACKBITS"].contains(&codec) && matches!(bits, 8 | 16 | 32 | 64) {
        let predictor = 1 + random.below(if is_whole { 2 } else { 3 });
        options.push(format!("PREDICTOR={predictor}"));
    }
    if random.one_in(2) {
        options.push("TILED=YES".to_owned());
        options.push(format!("BLOCKXSIZE={}", 16 * (1 + random.below(6))));
        options.push(format!("BLOCKYSIZE={}", 16 * (1 + random.below(6))));
    } else {
        options.push(format!("BLOCKYSIZE={}", 1 + random.below(40)));
    }
    options.push(format!("INTERLEAVE={}", random.pick(&["BAND", "PIXEL"])));
    options.push(format!("ENDIANNESS={}", random.pick(&["LITTLE", "BIG"])));
    options.push(format!("BIGTIFF={}", random.pick(&["YES", "NO"])));
    if random.one_in(3) {
        options.push(format!("ALPHA={}", random.pick(&["YES", "NO"])));
    }
    if random.one_in(5) {
        options.push("PHOTOMETRIC=MINISBLACK".to_owned());
    }
    if random.one_in(4) {
        // Then GDAL writes everything else into another file.
        options.push(format!("PROFILE={}", random.pick(&["GeoTIFF", "BASELINE"])));
        if random.one_in(2) {
            options.push("TFW=YES".to_owned());
        }
    }
    // Otherwise GDAL writes more rows than necessary into the last strips, and then does not read
    // these strips to the end.
    let is_sparse = random.one_in(5);
    if is_sparse {
        options.push("SPARSE_OK=TRUE".to_owned());
    }
    Fixture {
        kind,
        size,
        bands,
        options,
        largest,
        is_whole,
        is_sparse,
    }
}

fn write(path: &Path, fixture: &Fixture, random: &mut Random) -> gdal::errors::Result<()> {
    let driver = DriverManager::get_driver_by_name("GTiff")?;
    let options = RasterCreationOptions::from_iter(fixture.options.iter().map(String::as_str));
    let [width, height] = fixture.size;
    let (path, bands) = (path.to_str().unwrap(), fixture.bands);
    let mut dataset =
        match fixture.kind {
            RawScalarType::Byte => driver
                .create_with_band_type_with_options::<u8, _>(path, width, height, bands, &options),
            RawScalarType::Int8 => driver
                .create_with_band_type_with_options::<i8, _>(path, width, height, bands, &options),
            RawScalarType::UInt16 => driver
                .create_with_band_type_with_options::<u16, _>(path, width, height, bands, &options),
            RawScalarType::Int16 => driver
                .create_with_band_type_with_options::<i16, _>(path, width, height, bands, &options),
            RawScalarType::UInt32 => driver
                .create_with_band_type_with_options::<u32, _>(path, width, height, bands, &options),
            RawScalarType::Int32 => driver
                .create_with_band_type_with_options::<i32, _>(path, width, height, bands, &options),
            RawScalarType::Float32 => driver
                .create_with_band_type_with_options::<f32, _>(path, width, height, bands, &options),
            _ => driver
                .create_with_band_type_with_options::<f64, _>(path, width, height, bands, &options),
        }?;
    dataset.set_geo_transform(&[500_000., 10., 0., 6_000_000., 0., -20.])?;
    dataset.set_spatial_ref(&SpatialRef::from_epsg(32631)?)?;
    if random.one_in(5) {
        dataset.set_metadata_item("AREA_OR_POINT", "Point", "")?;
    }
    if random.one_in(2) && !fixture.options.iter().any(|option| option == "ALPHA=YES") {
        // This is a mask only if there are 2 or 4 bands.
        let mut last = dataset.rasterband(bands)?;
        last.set_color_interpretation(ColorInterpretation::AlphaBand)?;
    }
    let is_missing_marked = random.one_in(3);
    let missing = if fixture.is_whole { 1. } else { -100. };
    for i in 1..=bands {
        let mut band = dataset.rasterband(i)?;
        if is_missing_marked {
            band.set_no_data_value(Some(missing))?;
        }
        if random.one_in(3) {
            band.set_scale(0.5 * i as f64)?;
            band.set_offset(i as f64 - 2.)?;
        }
        if fixture.is_sparse && random.one_in(2) {
            continue;
        }
        let numbers = (0..width * height).map(|_| match random.below(6) {
            0 => missing,
            1 => fixture.largest,
            2 => 0.,
            _ => (random.below(1000) as f64 / if fixture.is_whole { 1. } else { 8. })
                .min(fixture.largest),
        });
        let mut numbers = Buffer::new((width, height), numbers.collect());
        band.write((0, 0), fixture.size.into(), &mut numbers)?;
    }
    if random.one_in(3) {
        let is_internal = random.pick(&["YES", "NO"]);
        set_thread_local_config_option("GDAL_TIFF_INTERNAL_MASK", is_internal)?;
        let mask = (0..width * height).map(|_| if random.one_in(4) { 0 } else { 255 });
        let mut mask = Buffer::new((width, height), mask.collect::<Vec<u8>>());
        let mut band = dataset.rasterband(1)?;
        band.create_mask_band(true)?;
        band.open_mask_band()?
            .write((0, 0), fixture.size.into(), &mut mask)?;
        clear_thread_local_config_option("GDAL_TIFF_INTERNAL_MASK")?;
    }
    if random.one_in(3) && width > 1 && height > 1 {
        dataset.build_overviews("NEAREST", &[2], &[])?;
    }
    dataset.flush_cache()?;
    Ok(())
}

/// The statistics of a zone for each band.
fn measure(source: &dyn WindowSource) -> Vec<Value> {
    let grid = &source.metadata().grid;
    let (width, height) = (grid.width as f64, grid.height as f64);
    let corners = [
        (0.1, 0.05),
        (0.95, 0.3),
        (0.7, 0.9),
        (0.2, 0.6),
        (0.1, 0.05),
    ];
    let corners = corners.map(|(x, y)| grid.pixel_to_world(x * width, y * height));
    let zone = json!({"type": "Polygon", "coordinates": [corners]});
    let names = ["sum", "support", "mean", "min", "max", "count", "median"];
    let options = Options {
        bands: (0..source.metadata().bands.len()).collect(),
        statistics: Some(names.map(str::to_owned).to_vec()),
        ..Options::default()
    };
    let cancel = AtomicBool::new(false);
    let mut cache = TileCache::default();
    let crs = grid.crs.clone();
    let result = measure_cached_source(source, &zone, &crs, &options, &cancel, &mut cache, 0.);
    result.unwrap()["bands"].as_array().unwrap().clone()
}

/// Whether two results are the same, apart from the last digit of numbers.
fn are_close(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            (a - b).abs() <= 1e-14 * a.abs().max(b.abs())
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| are_close(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(name, a)| are_close(a, &b[name]))
        }
        _ => a == b,
    }
}

/// `ours` is of a file on this computer or of the same file on a server.
fn assert_same(ours: &dyn WindowSource, gdals: &dyn WindowSource, what: &str) {
    let cancel = AtomicBool::new(false);
    assert_eq!(
        ours.diagnostics()["reader"],
        "skarve_native_geotiff",
        "{what}"
    );
    assert_ne!(
        gdals.diagnostics()["reader"],
        "skarve_native_geotiff",
        "{what}"
    );
    let describe = |source: &dyn WindowSource| {
        let mut metadata = source.metadata().clone();
        if what.contains("COMPRESS=NONE") {
            // GDAL divides a long strip.
            metadata.source_id.clear();
            (metadata.bands.iter_mut()).for_each(|band| band.block_size = (0, 0));
        }
        if ours.registered_http_identity().is_some() {
            metadata.source_id.clear();
        }
        serde_json::to_string_pretty(&json!([metadata, source.raw_metadata()])).unwrap()
    };
    let (our_words, gdals_words) = (describe(ours), describe(gdals));
    let mut lines = our_words.lines().zip(gdals_words.lines());
    if let Some((ours, gdals)) = lines.find(|(ours, gdals)| ours != gdals) {
        panic!("{what}: {ours} instead of {gdals} in\n{our_words}");
    }
    let grid = &ours.metadata().grid;
    let (width, height) = (grid.width, grid.height);
    let bands: Vec<usize> = (0..ours.metadata().bands.len()).rev().collect();
    for [x, y, width, height] in [
        [0, 0, width, height],
        [
            width / 3,
            height / 2,
            width - width / 3,
            height - height / 2,
        ],
        [width - 1, 0, 1, 1],
    ] {
        let what = format!("{what}, window {:?}", [x, y, width, height]);
        let read = |source: &dyn WindowSource| {
            let limit = source.raw_read_buffer_bound_at(x, y, width, height, &bands);
            let limit = limit.unwrap();
            let (raw, _) = source
                .read_raw_selected_window_cancellable(x, y, width, height, &bands, limit, &cancel)
                .unwrap_or_else(|error| panic!("{what}: {error}"));
            let limit = source.read_buffer_bound(width, height, &bands).unwrap();
            let (read, _) = source
                .read_selected_window_cancellable(x, y, width, height, &bands, limit, &cancel)
                .unwrap_or_else(|error| panic!("{what}: {error}"));
            (raw.bands, read.bands)
        };
        let (ours, gdals) = (read(ours), read(gdals));
        for (band, (ours, gdals)) in ours.0.iter().zip(&gdals.0).enumerate() {
            let different = |a: &[u8], b: &[u8]| a.iter().zip(b).position(|(a, b)| a != b);
            let stored = different(&ours.samples_le, &gdals.samples_le);
            assert_eq!(stored, None, "{what}: stored numbers of {band} differ");
            let mask = different(&ours.mask, &gdals.mask);
            assert_eq!(mask, None, "{what}: masks of {band} differ");
        }
        for (band, (ours, gdals)) in ours.1.iter().zip(&gdals.1).enumerate() {
            assert!(
                ours.valid == gdals.valid && ours.values == gdals.values,
                "{what}: {band}"
            );
        }
    }
    for (ours, gdals) in measure(ours).iter().zip(&measure(gdals)) {
        assert!(are_close(ours, gdals), "{what}: {ours} instead of {gdals}");
    }
}

fn has_overview_of(path: &Path) -> bool {
    let dataset = Dataset::open(path).unwrap();
    dataset.rasterband(1).unwrap().overview_count().unwrap() > 0
}

/// `SKARVE_FUZZ=<first seed>,<rasters>` compares others.
#[test]
fn both_readers_find_the_same_in_any_file() {
    let chosen = std::env::var("SKARVE_FUZZ").unwrap_or("0,300".to_owned());
    let (first, count) = chosen.split_once(',').unwrap();
    let (first, count): (u64, u64) = (first.parse().unwrap(), count.parse().unwrap());
    let folder = tempfile::tempdir().unwrap();
    let server = Server::start(folder.path());
    let mut compared = 0;
    for seed in first..first + count {
        let mut random = Random(seed);
        let fixture = fixture(&mut random);
        let name = format!(
            "raster {seed} with {} bands of {:?}, {:?} and {:?}",
            fixture.bands, fixture.kind, fixture.size, fixture.options
        );
        let folder = tempfile::tempdir_in(&folder).unwrap();
        let path = folder.path().join("raster.tif");
        let address = {
            let folder = folder.path().file_name().unwrap().to_str().unwrap();
            format!("{}/{folder}/raster.tif", server.address)
        };
        if let Err(error) = write(&path, &fixture, &mut random) {
            panic!("{name}: {error}");
        }
        let has_overview = has_overview_of(&path);
        for overview in [None, Some(0)]
            .into_iter()
            .take(1 + usize::from(has_overview))
        {
            let spec = json!({"location": path, "overview": overview});
            let spec: SourceSpec = serde_json::from_value(spec).unwrap();
            let cancel = AtomicBool::new(false);
            let what = format!("{name}, overview {overview:?}");
            let mask = path.with_extension("tif.msk");
            if overview.is_some() && mask.exists() && !has_overview_of(&mask) {
                // Older versions of GDAL make no overviews of such a mask.
                let error = open_source(&spec, &cancel).err().unwrap().to_string();
                assert!(error.contains("this overview does not"), "{what}: {error}");
                continue;
            }
            let gdals = match open_source_with_gdal(&spec, &cancel) {
                Ok(source) => source,
                Err(error) => panic!("{what}: {error:#}"),
            };
            let ours = match open_source(&spec, &cancel) {
                Ok(source) => source,
                Err(error) => panic!("{what}: {error:#}"),
            };
            assert_same(ours.as_ref(), gdals.as_ref(), &what);
            compared += 1;
            // Of files on a server, only the TIFF file itself is read.
            let has_others = fs::read_dir(folder.path()).unwrap().count() > 1;
            if seed % 2 == 0 && !has_others {
                let http = json!({"allow_http": true});
                let spec = json!({"location": address, "overview": overview, "http": http});
                let spec: SourceSpec = serde_json::from_value(spec).unwrap();
                let ours = match open_source(&spec, &cancel) {
                    Ok(source) => source,
                    Err(error) => panic!("{what}, from a server: {error:#}"),
                };
                assert_same(
                    ours.as_ref(),
                    gdals.as_ref(),
                    &format!("{what}, from a server"),
                );
            }
        }
    }
    assert!(compared > count || count < 100);
}

/// A mask is read together with the pixels.
#[test]
fn a_masked_raster_on_a_server_takes_few_requests() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("raster.tif");
    let options = [
        "TILED=YES",
        "BLOCKXSIZE=64",
        "BLOCKYSIZE=64",
        "COMPRESS=DEFLATE",
    ];
    let mut fixture = Fixture {
        kind: RawScalarType::UInt16,
        size: [640, 640],
        bands: 1,
        options: options.map(str::to_owned).to_vec(),
        largest: 65535.,
        is_whole: true,
        is_sparse: false,
    };
    // Look for a file with an internal mask.
    for seed in 0.. {
        fs::remove_file(&path).ok();
        fs::remove_file(path.with_extension("tif.msk")).ok();
        fixture.is_sparse = false;
        write(&path, &fixture, &mut Random(seed)).unwrap();
        let dataset = Dataset::open(&path).unwrap();
        let flags = dataset.rasterband(1).unwrap().mask_flags().unwrap();
        if flags.is_per_dataset() && fs::read_dir(folder.path()).unwrap().count() == 1 {
            break;
        }
    }
    let server = Server::start(folder.path());
    let http = json!({"allow_http": true});
    let spec = json!({"location": format!("{}/raster.tif", server.address), "http": http});
    let spec: SourceSpec = serde_json::from_value(spec).unwrap();
    let source = open_source(&spec, &AtomicBool::new(false)).unwrap();
    let opened = server.requests.load(Ordering::Relaxed);
    let result = measure(source.as_ref());
    let requests = server.requests.load(Ordering::Relaxed) - opened;
    let spec: SourceSpec = serde_json::from_value(json!({"location": path})).unwrap();
    let local = open_source(&spec, &AtomicBool::new(false)).unwrap();
    assert_eq!(result, measure(local.as_ref()));
    assert!(requests <= 8, "{requests} requests for 100 tiles");
}
