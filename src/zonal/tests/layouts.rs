//! The same pixels must give the same results, however they are stored in files.
use super::*;
use crate::io::open_shared_source;
use flate2::write::ZlibEncoder;
use std::{fs, io::Write, ops::Range, path::Path};

const WIDTH: usize = 180;
const HEIGHT: usize = 150;
/// World coordinates of the upper left corner. Pixels are 1 m wide and high.
const CORNER: [f64; 2] = [500_000., 6_000_000.];

/// Whole numbers, so that sums do not depend on the order of the tiles.
fn value(band: usize, col: usize, row: usize) -> f32 {
    if (col + 3 * row + band) % 17 == 0 {
        return NODATA as f32;
    }
    ((7 * col + 13 * row + 31 * band) % 251) as f32
}

#[derive(Clone, Copy, Debug)]
struct Layout {
    bands: usize,
    /// Width and height of the tiles. Tiles that are as wide as the raster are written as strips.
    chunk: [usize; 2],
    /// Whether the values of a pixel follow each other, instead of those of a band.
    by_pixel: bool,
    deflate: bool,
}

fn deflate(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

/// Write some columns of the raster as a GeoTIFF.
fn write_tiff(path: &Path, columns: Range<usize>, layout: Layout) {
    let (width, count) = (columns.len(), layout.bands);
    let [chunk_width, chunk_height] = layout.chunk;
    let strips = chunk_width == width;
    let planes = if layout.by_pixel { 1 } else { count };
    let mut file = b"II*\0\0\0\0\0".to_vec();
    let (mut offsets, mut sizes) = (Vec::new(), Vec::new());
    for plane in 0..planes {
        let bands = if layout.by_pixel {
            0..count
        } else {
            plane..plane + 1
        };
        for y in (0..HEIGHT).step_by(chunk_height) {
            for x in (0..width).step_by(chunk_width) {
                let end = if strips { HEIGHT } else { usize::MAX };
                let mut chunk = Vec::new();
                for row in y..(y + chunk_height).min(end) {
                    for col in x..x + chunk_width {
                        for band in bands.clone() {
                            let inside = row < HEIGHT && col < width;
                            let value = if inside {
                                value(band, columns.start + col, row)
                            } else {
                                1e6
                            };
                            chunk.extend(value.to_le_bytes());
                        }
                    }
                }
                if layout.deflate {
                    chunk = deflate(&chunk);
                }
                offsets.push(file.len() as u32);
                sizes.push(chunk.len() as u32);
                file.extend(chunk);
            }
        }
    }
    let long = |values: &[u32]| {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        (4_u16, values.len(), bytes)
    };
    let short = |values: &[u16]| {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        (3_u16, values.len(), bytes)
    };
    let double = |values: &[f64]| {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        (12_u16, values.len(), bytes)
    };
    let nodata = format!("{NODATA}\0");
    let mut tags = vec![
        (256, long(&[width as u32])),
        (257, long(&[HEIGHT as u32])),
        (258, short(&vec![32; count])),
        (259, short(&[if layout.deflate { 8 } else { 1 }])),
        (262, short(&[1])),
        (277, short(&[count as u16])),
        (284, short(&[if layout.by_pixel { 1 } else { 2 }])),
        (339, short(&vec![3; count])),
        (33550, double(&[1., 1., 0.])),
        (
            33922,
            double(&[0., 0., 0., CORNER[0] + columns.start as f64, CORNER[1], 0.]),
        ),
        (
            34735,
            short(&[1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 32631]),
        ),
        (42113, (2, nodata.len(), nodata.into_bytes())),
    ];
    if strips {
        tags.push((273, long(&offsets)));
        tags.push((278, long(&[chunk_height as u32])));
        tags.push((279, long(&sizes)));
    } else {
        tags.push((322, long(&[chunk_width as u32])));
        tags.push((323, long(&[chunk_height as u32])));
        tags.push((324, long(&offsets)));
        tags.push((325, long(&sizes)));
    }
    tags.sort_by_key(|tag| tag.0);
    let mut directory = (tags.len() as u16).to_le_bytes().to_vec();
    for (tag, (kind, count, mut bytes)) in tags {
        if bytes.len() > 4 {
            file.resize(file.len().next_multiple_of(2), 0);
            let place = file.len() as u32;
            file.extend(bytes);
            bytes = place.to_le_bytes().to_vec();
        }
        bytes.resize(4, 0);
        directory.extend(u16::to_le_bytes(tag));
        directory.extend(kind.to_le_bytes());
        directory.extend((count as u32).to_le_bytes());
        directory.extend(bytes);
    }
    file.resize(file.len().next_multiple_of(2), 0);
    let place = file.len() as u32;
    file[4..8].copy_from_slice(&place.to_le_bytes());
    file.extend(directory);
    file.extend([0; 4]);
    fs::write(path, file).unwrap();
}

/// Write the raster as a Zarr array with chunks of so many bands, rows and columns.
fn write_zarr(folder: &Path, bands: usize, chunk: [usize; 3], compress: bool) {
    fs::create_dir(folder).unwrap();
    let compressor = json!({"id": "zlib", "level": 1});
    let array = json!({
        "zarr_format": 2, "shape": [bands, HEIGHT, WIDTH], "chunks": chunk, "dtype": "<f4",
        "fill_value": NODATA, "order": "C", "filters": null,
        "compressor": if compress { compressor } else { Value::Null },
    });
    let transform = format!("{} 1 0 {} 0 -1", CORNER[0], CORNER[1]);
    let attributes = json!({
        "_ARRAY_DIMENSIONS": ["band", "y", "x"], "GeoTransform": transform
    });
    fs::write(folder.join(".zarray"), array.to_string()).unwrap();
    fs::write(folder.join(".zattrs"), attributes.to_string()).unwrap();
    for (i, band) in (0..bands).step_by(chunk[0]).enumerate() {
        for (j, row) in (0..HEIGHT).step_by(chunk[1]).enumerate() {
            for (k, col) in (0..WIDTH).step_by(chunk[2]).enumerate() {
                let rows = (band..band + chunk[0])
                    .flat_map(|b| (row..row + chunk[1]).map(move |r| (b, r)));
                let cells = rows.flat_map(|(b, r)| (col..col + chunk[2]).map(move |c| (b, r, c)));
                let values = cells.map(|(b, r, c)| {
                    let inside = b < bands && r < HEIGHT && c < WIDTH;
                    if inside { value(b, c, r) } else { 1e6 }
                });
                let mut bytes: Vec<u8> = values.flat_map(f32::to_le_bytes).collect();
                if compress {
                    bytes = deflate(&bytes);
                }
                fs::write(folder.join(format!("{i}.{j}.{k}")), bytes).unwrap();
            }
        }
    }
}

/// Corners lie on eighths of a pixel, so that all areas are exact.
fn zones(count: usize) -> Vec<Value> {
    let mut r = Random(5);
    let mut corner = |size: i64| {
        let mut place = |edge: usize| r.int(-80, 8 * edge as i64) as f64 / 8.;
        let (x, y) = (CORNER[0] + place(WIDTH), CORNER[1] - place(HEIGHT));
        (x, y, r.int(1, size) as f64 / 8.)
    };
    let zone = |i: usize| {
        let (x, y, size) = corner(if i % 4 == 0 { 1200 } else { 100 });
        if i % 2 == 0 {
            return square(x, y, size);
        }
        let ring = json!([[x, y], [x + size, y], [x, y + size], [x, y]]);
        json!({"type": "Polygon", "coordinates": [ring]})
    };
    (0..count).map(zone).collect()
}

/// Run a query over files, and compare the results with those of the same raster in memory.
fn compare(
    bands: usize,
    zones: usize,
    statistics: &[&str],
    weights: Option<usize>,
    sources: Vec<(String, Value)>,
) {
    let cancel = AtomicBool::new(false);
    let zones = self::zones(zones);
    let grid = Grid {
        width: WIDTH,
        height: HEIGHT,
        transform: [CORNER[0], 1., 0., CORNER[1], 0., -1.],
        crs: "EPSG:32631".into(),
    };
    let mut memory = Source::new(grid, &vec![RawScalarType::Float32; bands], Some((16, 16)));
    for band in &mut memory.metadata.bands {
        (band.scale, band.offset) = (1., 0.);
    }
    let memory = memory.fill(|band, i| value(band, i % WIDTH, i / WIDTH).into());

    let run = |source: &SharedSource, threads| {
        let query = Query {
            source,
            zones: &zones,
            crs: "EPSG:32631",
            reproject: false,
            bands: (0..bands).rev().collect(),
            weights: weights.map_or(Weighting::None, Weighting::Band),
            nodata: Vec::new(),
            statistics: parse(statistics),
            invalid: Invalid::Error,
            threads: Some(threads),
            cancel: &cancel,
        };
        bits(&run(&query).unwrap())
    };
    let expected = run(&memory, 1);
    assert!(expected[1].iter().any(|&sum| f64::from_bits(sum) > 1e5));
    for (name, spec) in sources {
        let spec = serde_json::from_value(spec).unwrap();
        let source = open_shared_source(&spec, &cancel).unwrap();
        assert_eq!(source.metadata().bands.len(), bands, "{name}");
        for threads in [1, 4] {
            let found = run(&*source, threads);
            assert!(found == expected, "{name}, {threads} threads");
        }
    }
}

fn tiff(folder: &Path, layout: Layout) -> (String, Value) {
    let name = format!("{layout:?}");
    let path = folder.join(name.replace([' ', ':', '{', '}'], ""));
    let path = path.with_extension("tif");
    write_tiff(&path, 0..WIDTH, layout);
    (name, json!({"location": path}))
}

fn zarr(folder: &Path, bands: usize, chunk: [usize; 3], compress: bool) -> (String, Value) {
    let name = format!("Zarr {chunk:?} {compress}");
    let path = folder.join(&name);
    write_zarr(&path, bands, chunk, compress);
    let spec = json!({"location": path, "format": "zarr", "crs": "EPSG:32631"});
    (name, spec)
}

#[test]
fn results_do_not_depend_on_the_layout_of_a_file() {
    let (folder, bands) = (tempfile::tempdir().unwrap(), 5);
    let folder = folder.path();
    let mut sources = Vec::new();
    for (by_pixel, deflate) in [(false, false), (false, true), (true, false), (true, true)] {
        for chunk in [
            [16, 16],
            [WIDTH, 1],
            [WIDTH, HEIGHT],
            [WIDTH, 64],
            [128, 144],
        ] {
            let layout = Layout {
                bands,
                chunk,
                by_pixel,
                deflate,
            };
            sources.push(tiff(folder, layout));
        }
    }
    for compress in [false, true] {
        for chunk in [
            [1, 16, 16],
            [5, HEIGHT, WIDTH],
            [2, 100, 120],
            [1, HEIGHT, WIDTH],
        ] {
            sources.push(zarr(folder, bands, chunk, compress));
        }
        let parts = [0..100, 100..WIDTH].map(|columns| {
            let path = folder.join(format!("{}{compress}.tif", columns.start));
            let layout = Layout {
                bands,
                chunk: [columns.len(), HEIGHT],
                by_pixel: true,
                deflate: compress,
            };
            write_tiff(&path, columns, layout);
            path
        });
        let spec = json!({"location": "", "locations": parts, "format": "mosaic"});
        sources.push((format!("mosaic {compress}"), spec));
    }
    let statistics = ["count", "sum", "min", "max", "median", "weighted_sum"];
    compare(bands, 40, &statistics, Some(1), sources);
}

/// As a time series has, for example.
#[test]
fn a_file_can_have_many_bands() {
    let (folder, bands) = (tempfile::tempdir().unwrap(), 150);
    let folder = folder.path();
    let mut sources = vec![zarr(folder, bands, [40, 64, 90], true)];
    for by_pixel in [false, true] {
        let layout = Layout {
            bands,
            chunk: [64, 64],
            by_pixel,
            deflate: true,
        };
        sources.push(tiff(folder, layout));
    }
    compare(bands, 16, &["count", "sum"], None, sources);
}
