//! The command `skarve zonal-stats`.

use serde_json::{Value, json};
use std::{
    env, fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    process::{Command, Stdio},
    thread,
};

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

const NORTH_WEST: [f64; 6] = [500_000.0, 10.0, 0.0, 6_000_000.0, 0.0, -10.0];
const NODATA: f64 = -9999.;

/// A folder with rasters and zones.
struct Folder(tempfile::TempDir);

impl Folder {
    /// `values.tif` with 1 to 78 in rows of 8, but no first pixel, `weights.tif` with two bands,
    /// `coarse.tif`, `lonlat.tif`, and the zones `alpha` and `outside`.
    fn new() -> Self {
        let folder = Self(tempfile::tempdir().unwrap());
        let pixels = || (0..64).map(|i| (i % 8, i / 8));
        let value = |(x, y)| {
            if (x, y) == (0, 0) {
                NODATA as f32
            } else {
                (y * 10 + x + 1) as f32
            }
        };
        let classes = pixels().map(|(x, y)| if (x + y) % 2 == 0 { 1. } else { 2. });
        let weights = pixels().map(|(x, _)| (1 + x % 3) as f32);
        let write = |name: &str, side, bands: &[Vec<f32>], transform, epsg| {
            write_geotiff(
                &folder.path(name),
                side,
                side,
                bands,
                transform,
                epsg,
                NODATA,
            );
        };
        write(
            "values.tif",
            8,
            &[pixels().map(value).collect()],
            NORTH_WEST,
            32631,
        );
        write(
            "weights.tif",
            8,
            &[classes.collect(), weights.collect()],
            NORTH_WEST,
            32631,
        );
        let large = [500_000.0, 20.0, 0.0, 6_000_000.0, 0.0, -20.0];
        write("coarse.tif", 4, &[vec![12.5; 16]], large, 32631);
        write(
            "lonlat.tif",
            4,
            &[vec![2.; 16]],
            [2.9, 0.1, 0., 54.3, 0., -0.1],
            4326,
        );
        folder.write("zones.geojson", &collection(Some(32631)).to_string());
        folder
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.0.path().join(name)
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.path(name), text).unwrap();
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_raster-engine"));
        command.args(args).current_dir(self.0.path());
        command
    }

    /// What the command prints as result and as warnings.
    fn run(&self, args: &[&str]) -> (String, String) {
        let output = self.command(args).output().unwrap();
        let errors = String::from_utf8(output.stderr).unwrap();
        assert!(output.status.success(), "{args:?}: {errors}");
        (String::from_utf8(output.stdout).unwrap(), errors)
    }

    fn lines(&self, args: &[&str]) -> Vec<String> {
        let (result, warnings) = self.run(args);
        assert_eq!(warnings, "", "{args:?}");
        result.lines().map(str::to_owned).collect()
    }

    fn error(&self, args: &[&str]) -> String {
        let output = self.command(args).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(output.stdout.is_empty());
        let error = String::from_utf8(output.stderr).unwrap();
        assert_eq!(error.lines().count(), 1, "{error}");
        error
    }
}

/// Two zones, of which only the first is on the raster.
fn collection(epsg: Option<u16>) -> Value {
    let mut collection = json!({"type": "FeatureCollection", "features": [
        {
            "type": "Feature",
            "properties": {"name": "alpha", "tag": "a,b"},
            "geometry": rect(500_000.0, 5_999_960.0, 500_040.0, 6_000_000.0)
        },
        {
            "type": "Feature",
            "properties": {"name": "outside", "tag": null},
            "geometry": rect(502_000.0, 5_998_000.0, 502_050.0, 5_998_050.0)
        },
    ]});
    if let Some(epsg) = epsg {
        let name = format!("urn:ogc:def:crs:EPSG::{epsg}");
        collection["crs"] = json!({"type": "name", "properties": {"name": name}});
    }
    collection
}

#[test]
fn csv_has_the_properties_and_statistics_of_all_zones() {
    let folder = Folder::new();
    let statistics = "count,min,max,min_center_x,max_center_y";
    let args = [
        "zonal-stats",
        "zones.geojson",
        "values.tif",
        "--stats",
        statistics,
    ];
    let expected = [
        "name,tag,count,min,max,min_center_x,max_center_y",
        "alpha,\"a,b\",15,2,34,500015,5999965",
        "outside,,0,,,,",
    ];
    assert_eq!(
        folder.lines(&[&args[..], &["--include", "name,tag"]].concat()),
        expected
    );
    assert_eq!(
        folder.lines(&[&args[..], &["--include=all"]].concat()),
        expected
    );
    let without: Vec<&str> = vec![&expected[0][9..], &expected[1][12..], &expected[2][9..]];
    assert_eq!(folder.lines(&args), without);
    // The same zones, one in each line, from another program. These cannot name their CRS.
    let features = collection(None)["features"].take();
    let lines = features
        .as_array()
        .unwrap()
        .iter()
        .map(|zone| format!("{zone}\n"));
    let mut command =
        folder.command(&[&["zonal", "-"], &args[2..], &["--crs", "EPSG:32631"]].concat());
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input
        .write_all(lines.collect::<String>().as_bytes())
        .unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        without
    );
}

#[test]
fn weights_can_be_in_another_raster() {
    let folder = Folder::new();
    let args = [
        "zonal-stats",
        "zones.geojson",
        "values.tif",
        "--weights",
        "weights.tif",
        "--stats",
        "weighted_mean weighted_cv",
        "--include",
        "name",
    ];
    // Values 1 + x + 10 y, but not that at (0, 0), and weights 1, 2, 3 and 1.
    let pixels = (1..16).map(|i| ((i / 4 * 10 + i % 4 + 1) as f64, (1 + i % 4 % 3) as f64));
    let weights: f64 = pixels.clone().map(|(_, w)| w).sum();
    let mean = pixels.clone().map(|(v, w)| v * w).sum::<f64>() / weights;
    let variance = pixels.map(|(v, w)| w * (v - mean).powi(2)).sum::<f64>() / weights;
    let output = [&args[..], &["--weights-band", "2", "-o", "result.geojson"]].concat();
    assert!(folder.lines(&output).is_empty());
    let written = fs::read_to_string(folder.path("result.geojson")).unwrap();
    let written: Value = serde_json::from_str(&written).unwrap();
    let mut expected = collection(Some(32631));
    for i in 0..2 {
        expected["features"][i]["properties"]
            .as_object_mut()
            .unwrap()
            .remove("tag");
        for name in ["weighted_mean", "weighted_cv"] {
            let value = written["features"][i]["properties"][name].clone();
            expected["features"][i]["properties"][name] = value;
        }
    }
    assert_eq!(written, expected);
    let found = &written["features"][0]["properties"];
    assert!((found["weighted_mean"].as_f64().unwrap() - mean).abs() < 1e-12);
    assert!((found["weighted_cv"].as_f64().unwrap() - variance.sqrt() / mean).abs() < 1e-12);
    assert!(written["features"][1]["properties"]["weighted_mean"].is_null());

    let error = folder.error(&args);
    assert!(error.contains("has 2 bands"), "{error}");
    let error = folder.error(&[&args[..], &["--weights-band", "3"]].concat());
    assert!(
        error.contains("there is no band 3; the weights raster has 2 bands"),
        "{error}"
    );
}

#[test]
fn several_rasters_have_columns_of_their_own() {
    let folder = Folder::new();
    let args = [
        "zonal-stats",
        "zones.geojson",
        "values.tif",
        "weights.tif",
        "coarse.tif",
    ];
    let args = [&args[..], &["--stats", "mean"]].concat();
    let list = folder
        .lines(&[&args[..], &["--format", "json"]].concat())
        .concat();
    let rows: Vec<Value> = serde_json::from_str(&list).unwrap();
    let names: Vec<&String> = rows[0].as_object().unwrap().keys().collect();
    let expected = [
        "coarse_mean",
        "values_mean",
        "weights_band_1_mean",
        "weights_band_2_mean",
    ];
    assert_eq!(names, expected);
    assert_eq!(rows[0]["coarse_mean"], 12.5);
    assert_eq!(rows[0]["weights_band_1_mean"], 1.5);
    assert_eq!(rows.len(), 2);
    assert!(rows[1].as_object().unwrap().values().all(Value::is_null));
    let lines = folder.lines(&[&args[..], &["--format", "jsonl"]].concat());
    let lines = lines
        .iter()
        .map(|line| serde_json::from_str::<Value>(line).unwrap());
    assert_eq!(lines.collect::<Vec<_>>(), rows);

    let some = ["--bands", "1", "--names", "a,b,c"];
    assert_eq!(
        folder.lines(&[&args[..], &some].concat())[0],
        "a_mean,b_mean,c_mean"
    );
    let error = folder.error(&[&args[..], &["--names", "a,b"]].concat());
    assert!(error.contains("there are 2 names for 3 rasters"), "{error}");
    let error = folder.error(&["zonal-stats", "zones.geojson", "values.tif", "none.tif"]);
    assert!(
        error.contains("raster none: cannot open none.tif"),
        "{error}"
    );
}

#[test]
fn a_pattern_stands_for_the_parts_of_one_raster() {
    let folder = Folder::new();
    fs::create_dir(folder.path("parts")).unwrap();
    for (row, column) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let value = |i: usize| ((row * 4 + i / 4) * 10 + column * 4 + i % 4 + 1) as f32;
        let (x, y) = (
            500_000. + 40. * column as f64,
            6_000_000. - 40. * row as f64,
        );
        let path = folder.path(&format!("parts/{row}_{column}.tif"));
        let band = (0..16).map(value).collect();
        write_geotiff(
            &path,
            4,
            4,
            &[band],
            [x, 10., 0., y, 0., -10.],
            32631,
            NODATA,
        );
    }
    let zone = rect(500_005.0, 5_999_925.0, 500_075.0, 5_999_995.0);
    folder.write("zone.json", &zone.to_string());
    let args = [
        "--crs",
        "EPSG:32631",
        "--stats",
        "count,mean,max",
        "--nodata",
        "1",
    ];
    let run = |raster| folder.lines(&[&["zonal-stats", "zone.json", raster], &args[..]].concat());
    let parts = run("parts/*.tif");
    assert_eq!(parts[1].split(',').next(), Some("48.75"));
    assert_eq!(parts, run("values.tif"));
    let error = folder.error(&["zonal-stats", "zone.json", "parts/*.tiff"]);
    assert!(error.contains("parts/*.tiff"), "{error}");
}

#[test]
fn zones_are_only_moved_if_that_is_asked_for() {
    let folder = Folder::new();
    let args = [
        "zonal-stats",
        "zones.geojson",
        "lonlat.tif",
        "--stats",
        "min,max",
    ];
    let error = folder.error(&args);
    let text = "the zones are in EPSG:32631, but the raster is in EPSG:4326; pass --reproject";
    assert!(error.contains(text), "{error}");
    let moved = folder.lines(&[&args[..], &["--reproject"]].concat());
    assert_eq!(moved, ["min,max", "2,2", "2,2"]);
    // A file that says its CRS is right.
    let error = folder.error(&[&args[..], &["--crs", "EPSG:4326"]].concat());
    assert!(
        error.contains("the zones are in EPSG:32631, and not in EPSG:4326"),
        "{error}"
    );
    let same = folder.lines(&[&args[..], &["--reproject", "--crs", "EPSG:32631"]].concat());
    assert_eq!(same, moved);
    // Else it has longitudes and latitudes, unless the caller knows better.
    folder.write("zones.geojson", &collection(None).to_string());
    let args = [
        "zonal-stats",
        "zones.geojson",
        "values.tif",
        "--stats",
        "max",
    ];
    let error = folder.error(&args);
    assert!(error.contains("the zones are in EPSG:4326"), "{error}");
    let known = folder.lines(&[&args[..], &["--crs", "EPSG:32631"]].concat());
    assert_eq!(known, ["max", "34", "\"\""]);
}

#[test]
fn warnings_do_not_mix_with_the_result() {
    let folder = Folder::new();
    let args = [
        "zonal-stats",
        "zones.geojson",
        "values.tif",
        "--stats",
        "max",
    ];
    let (result, warnings) = folder.run(&[&args[..], &["--weights", "area"]].concat());
    assert_eq!(result, "max\n34\n\"\"\n");
    let expected = "Warning: no statistic uses the weights, as weighted_mean does\n";
    assert_eq!(warnings, expected);
}

#[test]
fn mistakes_are_found_before_the_work() {
    let folder = Folder::new();
    let run = |args: &[&str]| {
        folder.error(&[&["zonal-stats", "zones.geojson", "values.tif"], args].concat())
    };
    for (args, text) in [
        (&["--stats", "meen"][..], "unknown statistic \"meen\""),
        (
            &["--band", "1"],
            "there is no option --band; there are --stats, --bands",
        ),
        (&["--stats"], "--stats needs a value"),
        (&["--reproject=yes"], "--reproject has no value"),
        (&["--crs", "a", "--crs=b"], "--crs is there twice"),
        (&["--bands", "one"], "--bands cannot be \"one\""),
        (
            &["--bands", "2"],
            "there is no band 2; the raster has 1 band",
        ),
        (&["--nodata", "1,x"], "--nodata cannot be \"x\""),
        (
            &["--include", "nam"],
            "the zones have no column nam; there are name, tag",
        ),
        (&["--layer", "zones"], "GeoJSON has no layers"),
        (
            &["--weights-band", "1"],
            "--weights-band is for weights from another raster",
        ),
        (
            &["--weights", "none.tif"],
            "the weights raster: cannot open none.tif",
        ),
        (
            &["--format", "xml"],
            "--format can be csv, json, jsonl, ndjson, geojson",
        ),
        (
            &["-o", "result.xlsx"],
            "results cannot be written as \"xlsx\"",
        ),
        (&["-o", "none/result.csv"], "there is no folder none"),
        (&["--invalid", "maybe"], "unknown variant `maybe`"),
        (&["@none.json"], "cannot read none.json"),
    ] {
        let error = run(args);
        assert!(
            error.starts_with("Error: ") && error.contains(text),
            "{args:?}: {error}"
        );
    }
    assert!(
        folder
            .error(&["zonal-stats"])
            .contains("zonal-stats --help")
    );
    assert!(
        folder
            .error(&["zonal-stats", "zones.geojson"])
            .contains("there is no raster")
    );
    let (help, _) = folder.run(&["zonal-stats", "--help"]);
    assert!(help.contains("--weights-band"));
    assert_eq!(fs::read_dir(folder.0.path()).unwrap().count(), 5);
}

#[test]
fn a_specification_can_say_more_about_a_raster() {
    let folder = Folder::new();
    let spec = json!({"location": "weights.tif", "bands": [1]});
    folder.write("spec.json", &spec.to_string());
    let args = [
        "zonal-stats",
        "zones.geojson",
        "@spec.json",
        "--stats",
        "min,max",
    ];
    assert_eq!(folder.lines(&args), ["min,max", "1,3", ","]);
}

/// Send a file or a part of it, if the request has the signature of the right keys.
fn answer(mut stream: TcpStream, folder: &Path) -> std::io::Result<()> {
    let mut requests = BufReader::new(stream.try_clone()?).lines();
    while let Some(first) = requests.next() {
        let first = first?;
        let (mut range, mut is_signed) = (None, false);
        for line in requests.by_ref() {
            let line = line?;
            match line.split_once(": ") {
                Some(("range", value)) => range = value.strip_prefix("bytes=").map(str::to_owned),
                Some(("authorization", value)) => {
                    is_signed = value.contains(" Credential=SOMEBODY/")
                        && value.contains("/some-region-1/s3/aws4_request,");
                }
                Some(_) => {}
                None => break,
            }
        }
        let name = first.split(' ').nth(1).unwrap().rsplit('/').next();
        let file = fs::read(folder.join(name.unwrap()))?;
        let whole = file.len();
        let (status, part) = match range.as_deref().and_then(|range| range.split_once('-')) {
            _ if !is_signed => ("403 Forbidden", 0..0),
            Some((from, to)) => {
                let end = to.parse().map_or(whole, |last: usize| whole.min(last + 1));
                ("206 Partial Content", from.parse().unwrap()..end)
            }
            None => ("200 OK", 0..whole),
        };
        let (from, length) = (part.start, part.len());
        let last = part.end.saturating_sub(1);
        write!(
            stream,
            "HTTP/1.1 {status}\r\nETag: \"1\"\r\nContent-Length: {length}\r\n\
             Content-Range: bytes {from}-{last}/{whole}\r\n\r\n"
        )?;
        if !first.starts_with("HEAD") {
            stream.write_all(&file[part])?;
        }
    }
    Ok(())
}

#[test]
fn files_can_be_in_buckets() {
    let folder = Folder::new();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let files = folder.0.path().to_owned();
    // It ends with the tests.
    thread::spawn(move || {
        for stream in listener.incoming() {
            let files = files.clone();
            thread::spawn(move || answer(stream.unwrap(), &files));
        }
    });
    let args = |place: &str| {
        let [zones, raster] = ["zones.geojson", "values.tif"].map(|name| format!("{place}{name}"));
        ["zonal-stats", &zones, &raster, "--stats", "count,max"].map(str::to_owned)
    };
    let run = |place, keys: &[(&str, &str)]| {
        let mut command = folder.command(&[]);
        // Whoever runs this can have keys.
        for (name, _) in env::vars_os() {
            if name.to_string_lossy().starts_with("AWS_") {
                command.env_remove(name);
            }
        }
        for name in ["HOME", "USERPROFILE"] {
            command.env(name, folder.0.path());
        }
        command.env("AWS_EC2_METADATA_DISABLED", "true");
        let command = command.args(args(place)).envs(keys.iter().copied());
        command.output().unwrap()
    };
    let expected = run("", &[]).stdout;
    assert_eq!(expected, b"count,max\n15,34\n0,\n");
    let mut keys = vec![
        ("AWS_ENDPOINT_URL", &*address),
        ("AWS_REGION", "some-region-1"),
    ];
    let refused = run("s3://bucket/some folder/", &keys);
    let reason = String::from_utf8(refused.stderr).unwrap();
    assert!(
        reason.contains("HTTP 403") && reason.contains("without keys"),
        "{reason}"
    );
    keys.push(("AWS_ACCESS_KEY_ID", "SOMEBODY"));
    keys.push(("AWS_SECRET_ACCESS_KEY", "secret"));
    let found = run("s3://bucket/some folder/", &keys);
    let warnings = String::from_utf8(found.stderr).unwrap();
    assert_eq!((found.stdout, &*warnings), (expected, ""));
}

#[test]
fn zones_can_be_in_parquet_files() {
    let folder = Folder::new();
    let files: [(&str, &[u8]); 2] = [
        ("zones.parquet", include_bytes!("support/zones.parquet")),
        ("newer.geoparquet", include_bytes!("support/newer.parquet")),
    ];
    for (name, bytes) in files {
        fs::write(folder.path(name), bytes).unwrap();
        let include = |names| {
            let args = ["zonal-stats", name, "values.tif", "--stats=count,max"];
            folder.lines(&[&args[..], &["--include", names]].concat())
        };
        let expected = r#"id,name,names,tags,real,single,price,is_new,day,time,count,max
7,"a, b","{""primary"":""x"",""rank"":1}","[""u"",null,""v""]",0.1,0.1,1.50,true,2024-02-29,2024-02-29T01:02:03Z,15,34
8,,,[],,10000000000.0,,,,,0,
-9,Zürich,"{""primary"":null,""rank"":3}",,2.5,,-0.05,false,1969-12-31,1969-12-31T23:59:59.500Z,17,71"#;
        assert_eq!(include("all"), expected.lines().collect::<Vec<_>>());
        let expected = [
            "names.rank,day,count,max",
            "1,2024-02-29,15,34",
            ",,0,",
            "3,1969-12-31,17,71",
        ];
        assert_eq!(include("names.rank,day"), expected);
    }
}

/// All values of fields that GDAL has, in a GeoPackage.
#[cfg(feature = "gdal")]
#[test]
fn zones_can_be_in_any_vector_format() {
    use gdal::{
        DriverManager,
        spatial_ref::SpatialRef,
        vector::{Geometry, LayerAccess, LayerOptions, OGRFieldType},
    };
    let folder = Folder::new();
    let driver = DriverManager::get_driver_by_name("GPKG").unwrap();
    let mut dataset = driver
        .create_vector_only(folder.path("zones.gpkg"))
        .unwrap();
    // GDAL reads this one, and the engine itself the other.
    let driver = DriverManager::get_driver_by_name("MapInfo File").unwrap();
    let mut other = driver.create_vector_only(folder.path("zones.tab")).unwrap();
    let crs = SpatialRef::from_epsg(32631).unwrap();
    for name in ["areas", "others"] {
        let layer = dataset.create_layer(LayerOptions {
            name,
            srs: Some(&crs),
            ty: gdal_sys::OGRwkbGeometryType::wkbUnknown,
            options: None,
        });
        let layer = layer.unwrap();
        layer
            .create_defn_fields(&[
                ("name", OGRFieldType::OFTString),
                ("number", OGRFieldType::OFTInteger),
                ("large", OGRFieldType::OFTInteger64),
                ("real", OGRFieldType::OFTReal),
                ("day", OGRFieldType::OFTDate),
                ("time", OGRFieldType::OFTDateTime),
            ])
            .unwrap();
        let zone = rect(500_000.0, 5_999_960.0, 500_040.0, 6_000_000.0).to_string();
        for fill in [true, false] {
            let mut feature = gdal::vector::Feature::new(layer.defn()).unwrap();
            if fill {
                feature
                    .set_geometry(Geometry::from_geojson(&zone).unwrap())
                    .unwrap();
                for (i, text) in [
                    name,
                    "-5",
                    "12345678901",
                    "0.1",
                    "2024-02-29",
                    "2024-02-29T01:02:03Z",
                ]
                .iter()
                .enumerate()
                {
                    feature.set_field_string(i, text).unwrap();
                }
            }
            feature.create(&layer).unwrap();
        }
    }
    {
        let layer = other.create_layer(LayerOptions {
            name: "zones",
            srs: Some(&crs),
            ty: gdal_sys::OGRwkbGeometryType::wkbUnknown,
            options: Some(&["BOUNDS=0,0,1000000,10000000"]),
        });
        let layer = layer.unwrap();
        layer
            .create_defn_fields(&[
                ("name", OGRFieldType::OFTString),
                ("day", OGRFieldType::OFTDate),
            ])
            .unwrap();
        let mut feature = gdal::vector::Feature::new(layer.defn()).unwrap();
        let zone = rect(500_000.0, 5_999_960.0, 500_040.0, 6_000_000.0).to_string();
        feature
            .set_geometry(Geometry::from_geojson(&zone).unwrap())
            .unwrap();
        feature.set_field_string(0, "a").unwrap();
        feature.set_field_string(1, "2024-02-29").unwrap();
        feature.create(&layer).unwrap();
    }
    other.close().unwrap();
    dataset.close().unwrap();
    let args = [
        "zonal-stats",
        "zones.gpkg",
        "values.tif",
        "--stats",
        "max",
        "--include",
        "all",
    ];
    let expected = |name: &str| {
        let values = "-5,12345678901,0.1,2024-02-29,2024-02-29T01:02:03Z,34";
        let names = "name,number,large,real,day,time,max".to_owned();
        [names, format!("{name},{values}"), ",,,,,,".to_owned()]
    };
    let (result, warning) = folder.run(&args);
    assert_eq!(result.lines().collect::<Vec<_>>(), expected("areas"));
    let first =
        "the zones are those of the first layer, areas. `layer` can choose another one: others";
    assert_eq!(warning, format!("Warning: {first}\n"));
    let other = [&args[..], &["--layer", "others"]].concat();
    assert_eq!(folder.lines(&other), expected("others"));
    let other = [&["zonal-stats", "zones.tab"], &args[2..]].concat();
    assert_eq!(folder.lines(&other), ["name,day,max", "a,2024-02-29,34"]);
    let error = folder.error(&[&args[..], &["--layer", "more"]].concat());
    assert!(
        error.contains("there is no layer more; there are areas, others"),
        "{error}"
    );
    let some = [
        "zonal-stats",
        "zones.gpkg",
        "values.tif",
        "--stats=max",
        "--layer=areas",
        "--include",
    ];
    assert_eq!(
        folder.lines(&[&some[..], &["real,name"]].concat())[1],
        "0.1,areas,34"
    );
    let error = folder.error(&[&some[..], &["reel"]].concat());
    assert!(
        error.contains("no column reel; there are name, number"),
        "{error}"
    );
    let result = folder
        .lines(&[&some[..5], &["--format", "geojson"]].concat())
        .concat();
    let result: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(result["crs"], collection(Some(32631))["crs"]);
    assert_eq!(result["features"][0]["geometry"]["type"], "Polygon");
    assert_eq!(result["features"][1]["geometry"], Value::Null);
}
