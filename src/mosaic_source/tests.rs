use super::*;
use crate::{
    coverage::{Cell, Span, tests::Random},
    source::{NativeBatchSelection, RawScalarType, normalize_raw_sample, validate_window},
};
use std::sync::{Arc, atomic::AtomicUsize};

pub(crate) static LIVE: AtomicBool = AtomicBool::new(false);
pub(crate) const BYTES: usize = 64 << 20;
const CRS: &str = "EPSG:32631";

/// How a file gives its pixels.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Access {
    /// In tiles of so many columns and rows, with the samples of all bands next to each other or
    /// not.
    Tiles([usize; 2], bool),
    /// In windows with stored samples.
    Windows,
    /// In windows with values.
    Values,
}

/// What happened to a file.
#[derive(Default)]
pub(crate) struct Log {
    reads: AtomicUsize,
    checks: AtomicUsize,
    is_changed: AtomicBool,
    /// Whether it has a verified query.
    is_verified: AtomicBool,
    /// How many queries read many tiles at the moment.
    scans: AtomicUsize,
}

impl Log {
    /// How often it was read and checked since the last time.
    pub fn take(&self) -> [usize; 2] {
        [&self.reads, &self.checks].map(|count| count.swap(0, Ordering::Relaxed))
    }

    /// Whether checks of the file fail from now on.
    pub fn change(&self, is_changed: bool) {
        self.is_changed.store(is_changed, Ordering::Relaxed);
    }

    pub fn is_verified(&self) -> bool {
        self.is_verified.load(Ordering::Relaxed)
    }
}

pub(crate) struct Image {
    pub metadata: RasterMetadata,
    raw: RawRasterMetadata,
    access: Access,
    /// Numbers as they are stored in each band.
    samples: Vec<Vec<f64>>,
    masks: Vec<Option<Vec<u8>>>,
    log: Arc<Log>,
}

impl Image {
    /// A raster with one band, whose first pixel is at a column and row of a grid with pixels of
    /// one meter.
    pub fn new([x, y, width, height]: [i64; 4], access: Access) -> Self {
        Self::with_layers([x, y, width, height], access, &[(Layer { ..SHORT }, 1)])
    }

    /// The same with several bands.
    pub fn with_bands(area: [i64; 4], access: Access, count: usize) -> Self {
        Self::with_layers(area, access, &vec![(Layer { ..SHORT }, 1); count])
    }

    /// Bands have a layer and flags for their mask.
    fn with_layers(
        [x, y, width, height]: [i64; 4],
        access: Access,
        layers: &[(Layer, u32)],
    ) -> Self {
        let (columns, rows) = (width as usize, height as usize);
        let grid = Grid {
            width: columns,
            height: rows,
            transform: [500_000. + x as f64, 1., 0., 5_000_000. - y as f64, 0., -1.],
            crs: CRS.into(),
        };
        let block_size = match access {
            Access::Tiles([width, height], _) => (width, height),
            _ => (columns, 1),
        };
        let bands = layers.iter().map(|(layer, _)| BandMetadata {
            data_type: scalar_type_gdal_name(layer.scalar_type).into(),
            nodata: layer.nodata,
            scale: layer.scale,
            offset: layer.offset,
            unit: None,
            block_size,
        });
        let raw = layers
            .iter()
            .enumerate()
            .map(|(i, (layer, flags))| RawBandMetadata {
                scalar_type: layer.scalar_type,
                nodata_f64_bits: layer.nodata.map(f64::to_bits),
                scale_f64_bits: layer.scale.to_bits(),
                offset_f64_bits: layer.offset.to_bits(),
                unit: None,
                mask_flags: *flags,
                original_band_index: i,
                description: format!("band {i}"),
            });
        Self {
            samples: vec![vec![1.; columns * rows]; layers.len()],
            masks: vec![None; layers.len()],
            metadata: RasterMetadata {
                grid,
                bands: bands.collect(),
                source_id: format!("{x} {y}"),
            },
            raw: RawRasterMetadata {
                bands: raw.collect(),
                pixel_convention: "Area".into(),
                source_band_count: layers.len(),
                source_overview: None,
            },
            access,
            log: Arc::default(),
        }
    }

    /// Set the numbers from the place of the pixel.
    pub fn fill(mut self, number: impl Fn(usize) -> f64) -> Self {
        for samples in &mut self.samples {
            for (i, sample) in samples.iter_mut().enumerate() {
                *sample = number(i);
            }
        }
        self
    }

    pub fn log(&self) -> Arc<Log> {
        Arc::clone(&self.log)
    }

    /// The value of a pixel, unless it is missing.
    fn value(&self, band: usize, [x, y]: [usize; 2], nodata: &[f64]) -> Option<f64> {
        let pixel = y * self.metadata.grid.width + x;
        let (sample, layer) = (self.samples[band][pixel], Layer::of(&self.raw.bands[band]));
        let mask = self.masks[band].as_ref().map_or(255, |mask| mask[pixel]);
        let (value, valid) =
            normalize_raw_sample(sample, mask, layer.nodata, layer.scale, layer.offset);
        (valid && !nodata.contains(&sample)).then_some(value)
    }

    fn store(&self, band: usize, pixel: usize, to: &mut Vec<u8>) {
        let sample = self.samples[band][pixel];
        match self.raw.bands[band].scalar_type {
            RawScalarType::Byte => to.push(sample as u8),
            RawScalarType::Int16 => to.extend((sample as i16).to_le_bytes()),
            RawScalarType::Float32 => to.extend((sample as f32).to_le_bytes()),
            RawScalarType::Float64 => to.extend(sample.to_le_bytes()),
            other => panic!("{other:?} is not used here"),
        }
    }

    /// Pass a tile to a visitor. Pixels outside of the raster and of the `wanted` window get a
    /// value that nobody should use.
    fn visit_tile(
        &self,
        [tile_x, tile_y]: [usize; 2],
        bands: &[usize],
        wanted: [usize; 4],
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        let Access::Tiles([width, height], are_mixed) = self.access else {
            return Ok(None);
        };
        self.log.reads.fetch_add(1, Ordering::Relaxed);
        let grid = &self.metadata.grid;
        let (x, y) = (tile_x * width, tile_y * height);
        ensure!(x < grid.width && y < grid.height, "no such tile");
        // The last strip of a TIFF file has only the rows that are left.
        let is_strip = width >= grid.width;
        let height = if is_strip {
            height.min(grid.height - y)
        } else {
            height
        };
        let [left, top, columns, rows] = wanted;
        let is_there = |x: usize, y: usize| {
            (left..grid.width.min(left + columns)).contains(&x)
                && (top..grid.height.min(top + rows)).contains(&y)
        };
        let pixels = (y..y + height).flat_map(|y| (x..x + width).map(move |x| [x, y]));
        let pixels = pixels.map(|[x, y]| is_there(x, y).then_some(y * grid.width + x));
        let pixels: Vec<Option<usize>> = pixels.collect();
        let size = |band: usize| self.raw.bands[band].scalar_type.byte_width();
        let all: Vec<usize> = (0..self.samples.len()).collect();
        let store = |bands: &[usize]| {
            let mut bytes = Vec::new();
            for pixel in &pixels {
                for &band in bands {
                    match pixel {
                        Some(pixel) => self.store(band, *pixel, &mut bytes),
                        None => bytes.extend(vec![0x33; size(band)]),
                    }
                }
            }
            bytes
        };
        let stored: Vec<Vec<u8>> = if are_mixed {
            vec![store(&all)]
        } else {
            bands.iter().map(|&band| store(&[band])).collect()
        };
        let masks = bands.iter().map(|&band| {
            let mask = self.masks[band].as_ref()?;
            let mask = |pixel: &Option<usize>| pixel.map_or(255, |pixel| mask[pixel]);
            Some(pixels.iter().map(mask).collect())
        });
        let masks: Vec<Option<Vec<u8>>> = masks.collect();
        let views = bands.iter().enumerate().map(|(i, &band)| {
            let layer = Layer::of(&self.raw.bands[band]);
            let before = |band: usize| all[..band].iter().map(|&band| size(band)).sum();
            TypedBandView {
                samples_le: &stored[if are_mixed { 0 } else { i }],
                mask: masks[i].as_deref(),
                width,
                height,
                scalar_type: layer.scalar_type,
                pixel_stride_bytes: if are_mixed {
                    before(all.len())
                } else {
                    size(band)
                },
                band_offset_bytes: if are_mixed { before(band) } else { 0 },
                nodata: layer.nodata,
                scale: layer.scale,
                offset: layer.offset,
            }
        });
        visitor(&views.collect::<Vec<_>>())?;
        Ok(Some(ReadMetrics {
            raster_io_calls: 1,
            ..ReadMetrics::default()
        }))
    }
}

impl WindowSource for Image {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        (!matches!(self.access, Access::Values)).then_some(&self.raw)
    }

    fn verify_immutable(&self) -> Result<()> {
        self.log.checks.fetch_add(1, Ordering::Relaxed);
        ensure!(
            !self.log.is_changed.load(Ordering::Relaxed),
            "it has changed"
        );
        Ok(())
    }

    fn begin_verified_query(&self, _: bool) -> Result<()> {
        let is_verified = self.log.is_verified.swap(true, Ordering::Relaxed);
        ensure!(!is_verified, "it already has a verified query");
        self.verify_immutable()
    }

    fn end_verified_query(&self) -> Result<()> {
        let is_verified = self.log.is_verified.swap(false, Ordering::Relaxed);
        ensure!(is_verified, "it has no verified query");
        self.verify_immutable()
    }

    fn begin_scan(&self) {
        self.log.scans.fetch_add(1, Ordering::Relaxed);
    }

    fn end_scan(&self) {
        assert!(self.log.scans.fetch_sub(1, Ordering::Relaxed) > 0);
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        match self.access {
            Access::Tiles([width, height], _) => Some((width, height)),
            _ => None,
        }
    }

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        _: usize,
        _: &AtomicBool,
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        let everything = [0, 0, usize::MAX, usize::MAX];
        self.visit_tile([tile_x, tile_y], bands, everything, visitor)
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        Wanted { window, bands }: Wanted<'_>,
        nodata: &[f64],
        _: usize,
        _: &AtomicBool,
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        self.visit_tile(
            [tile_x, tile_y],
            bands,
            window,
            &mut hiding(nodata, visitor),
        )
    }

    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        bands: &[usize],
        _: usize,
        _: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        assert!(matches!(self.access, Access::Windows));
        self.log.reads.fetch_add(1, Ordering::Relaxed);
        let bands = bands.iter().map(|&band| {
            let (mut samples_le, mut mask) = (Vec::new(), Vec::new());
            for y in y..y + height {
                for pixel in (x..x + width).map(|x| y * self.metadata.grid.width + x) {
                    self.store(band, pixel, &mut samples_le);
                    mask.push(self.masks[band].as_ref().map_or(255, |mask| mask[pixel]));
                }
            }
            RawBandWindow { samples_le, mask }
        });
        let window = RawWindow {
            width,
            height,
            bands: bands.collect(),
        };
        Ok((window, ReadMetrics::default()))
    }

    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        bands: &[usize],
        _: usize,
        _: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        assert!(matches!(self.access, Access::Values));
        self.log.reads.fetch_add(1, Ordering::Relaxed);
        let bands = bands.iter().map(|&band| {
            let pixels = (y..y + height).flat_map(|y| (x..x + width).map(move |x| [x, y]));
            let values: Vec<_> = pixels.map(|pixel| self.value(band, pixel, &[])).collect();
            Band {
                valid: values.iter().map(Option::is_some).collect(),
                values: values
                    .into_iter()
                    .map(|value| value.unwrap_or(0.))
                    .collect(),
                unit: None,
            }
        });
        let raster = Raster {
            grid: self.metadata.grid.shifted_window(x, y, width, height),
            bands: bands.collect(),
            source_id: self.metadata.source_id.clone(),
        };
        Ok((raster, ReadMetrics::default()))
    }
}

const SHORT: Layer = Layer {
    scalar_type: RawScalarType::Int16,
    nodata: None,
    scale: 1.,
    offset: 0.,
};

fn mosaic(files: impl IntoIterator<Item = Image>) -> MosaicSource {
    MosaicSource::new(boxed(files)).unwrap()
}

pub(crate) fn boxed(files: impl IntoIterator<Item = Image>) -> Vec<Box<SharedSource>> {
    let files = files.into_iter();
    files
        .map(|file| Box::new(file) as Box<SharedSource>)
        .collect()
}

fn failure(files: impl IntoIterator<Item = Image>) -> String {
    let mosaic = MosaicSource::new(boxed(files));
    mosaic.err().expect("they do not fit together").to_string()
}

pub(crate) type Pixels = Vec<Option<f64>>;

/// What a window should have: the first of the files counts in which a pixel is not missing.
fn expected(
    files: &[Image],
    grid: &Grid,
    [x, y, width, height]: [usize; 4],
    band: usize,
    nodata: &[f64],
) -> Pixels {
    let value = |[x, y]: [usize; 2]| {
        let mut files = files.iter();
        files.find_map(|file| {
            let own = &file.metadata.grid;
            let x = x.checked_sub((own.transform[0] - grid.transform[0]) as usize)?;
            let y = y.checked_sub((grid.transform[3] - own.transform[3]) as usize)?;
            let is_inside = x < own.width && y < own.height;
            is_inside
                .then(|| file.value(band, [x, y], nodata))
                .flatten()
        })
    };
    let pixels = (y..y + height).flat_map(|y| (x..x + width).map(move |x| [x, y]));
    pixels.map(value).collect()
}

fn pixels(view: &TypedBandView<'_>, [x, y, width, height]: [usize; 4]) -> Pixels {
    let last = (view.width * view.height - 1) * view.pixel_stride_bytes;
    let end = last + view.band_offset_bytes + view.scalar_type.byte_width();
    assert!(view.samples_le.len() >= end, "some pixels are not there");
    let places = (y..y + height).flat_map(|y| (x..x + width).map(move |x| (y, x)));
    let values = places.map(|(y, x)| view.sample_normalized(y, x));
    values
        .map(|(value, valid)| valid.then_some(value))
        .collect()
}

fn random_layer(random: &mut Random) -> Layer {
    let types = [
        RawScalarType::Byte,
        RawScalarType::Int16,
        RawScalarType::Float32,
        RawScalarType::Float64,
    ];
    Layer {
        scalar_type: types[random.int(0, 3) as usize],
        nodata: [None, Some(0.), Some(3.), Some(7.5), Some(f64::NAN)][random.int(0, 4) as usize],
        scale: random.pick(&[1., 1., 1., 0.5]),
        offset: random.pick(&[0., 0., 0., 100.]),
    }
}

pub(crate) fn random_files(random: &mut Random) -> Vec<Image> {
    let bands = random.int(1, 3) as usize;
    let layers: Vec<Layer> = (0..bands).map(|_| random_layer(random)).collect();
    // Files are mostly alike.
    let [same_layers, same_nodata, same_access, on_grid] =
        [2, 1, 1, 1].map(|most| random.int(0, most) > 0);
    let tile = [[8, 8], [16, 4], [64, 3], [5, 7]][random.int(0, 3) as usize];
    let mut access = || match random.int(0, 5) {
        0 => Access::Windows,
        1 => Access::Values,
        _ => Access::Tiles(tile, random.int(0, 1) > 0),
    };
    let common = access();
    let mut files = Vec::new();
    for _ in 0..random.int(1, 7) {
        let access = if same_access {
            common
        } else {
            match random.int(0, 5) {
                0 => Access::Windows,
                1 => Access::Values,
                2 => Access::Tiles([9, 11], false),
                _ => Access::Tiles(tile, random.int(0, 1) > 0),
            }
        };
        let own = layers.iter().map(|&layer| {
            let other = random_layer(random);
            let layer = if same_layers { layer } else { other };
            let nodata = if same_nodata {
                layer.nodata
            } else {
                other.nodata
            };
            (Layer { nodata, ..layer }, 0)
        });
        let mut own: Vec<(Layer, u32)> = own.collect();
        let [mut x, mut y] = [random.int(0, 60), random.int(0, 40)];
        if on_grid {
            x -= x % tile[0] as i64;
            y -= y % tile[1] as i64;
        }
        let area = [x, y, random.int(1, 50), random.int(1, 40)];
        let masked: Vec<bool> = own.iter().map(|_| random.int(0, 3) == 0).collect();
        for ((layer, flags), &masked) in own.iter_mut().zip(&masked) {
            *flags = u32::from(layer.nodata.is_none() && !masked);
        }
        let mut file = Image::with_layers(area, access, &own);
        // Sometimes all pixels of a file are missing in a large part of it.
        let empty_until = random.int(-1, 1) * random.int(0, area[2] * area[3]);
        for (band, samples) in file.samples.iter_mut().enumerate() {
            let is_float = !own[band].0.is_complete() && {
                let scalar_type = own[band].0.scalar_type;
                matches!(scalar_type, RawScalarType::Float32 | RawScalarType::Float64)
            };
            for (i, sample) in samples.iter_mut().enumerate() {
                *sample = random.int(0, 9) as f64;
                if is_float {
                    *sample = random.pick(&[*sample, *sample, 7.5, f64::NAN, f64::INFINITY]);
                }
                if let Some(nodata) = own[band].0.nodata
                    && (i as i64) < empty_until
                    && (is_float || nodata.fract() == 0.)
                {
                    *sample = nodata;
                }
            }
            if masked[band] {
                let mask = samples
                    .iter()
                    .map(|_| random.pick(&[0., 1., 255., 255.]) as u8);
                file.masks[band] = Some(mask.collect());
            }
        }
        files.push(file);
    }
    files
}

/// The same files again.
pub(crate) fn again(files: &[Image]) -> Vec<Image> {
    let copy = |file: &Image| Image {
        metadata: file.metadata.clone(),
        raw: file.raw.clone(),
        access: file.access,
        samples: file.samples.clone(),
        masks: file.masks.clone(),
        log: file.log(),
    };
    files.iter().map(copy).collect()
}

/// `[x, y, width, height]` of a part of something that has this size.
pub(crate) fn random_part(random: &mut Random, size: [usize; 2]) -> [usize; 4] {
    let mut until = |most: usize| random.int(0, most as i64) as usize;
    let [x, y] = size.map(|size| until(size - 1));
    [x, y, until(size[0] - x - 1) + 1, until(size[1] - y - 1) + 1]
}

fn random_spans(random: &mut Random, width: usize, height: usize) -> (Vec<Span>, Vec<Cell>) {
    let (mut spans, mut cells) = (Vec::new(), Vec::new());
    for row in 0..height {
        let start = random.int(0, width as i64 - 1) as usize;
        let end = random.int(start as i64, width as i64) as usize;
        if start < end {
            spans.push(Span { row, start, end });
        }
        if end < width {
            cells.push(Cell {
                row,
                col: end,
                fraction: 0.25,
            });
        }
    }
    (spans, cells)
}

/// The results of some selected pixels, from their values and weights.
fn reduced(selected: &[(Option<f64>, Option<f64>, f64)]) -> [f64; 5] {
    let mut result = [0., 0., 0., f64::INFINITY, f64::NEG_INFINITY];
    for &(value, weight, fraction) in selected {
        let Some(value) = value else { continue };
        result[0] += value * fraction;
        result[1] += fraction;
        result[2] += weight.map_or(0., |weight| value * fraction * weight);
        result[3] = result[3].min(value);
        result[4] = result[4].max(value);
    }
    result
}

fn found(acc: &Acc) -> [f64; 5] {
    let weighted = acc.weighted.value();
    [
        acc.sum.value(),
        acc.valid.value(),
        weighted,
        acc.min,
        acc.max,
    ]
}

/// Read some bands of a raster in every way, and compare that with the pixels that a window of a band
/// should have if some more values are missing. `file_of` says in which file a band is: only one of
/// them can be reduced with weights.
pub(crate) fn check_every_way(
    random: &mut Random,
    raster: &SharedSource,
    file_of: &dyn Fn(usize) -> usize,
    expected: &dyn Fn([usize; 4], usize, &[f64]) -> Pixels,
    case: &str,
) {
    let grid = raster.metadata().grid.clone();
    let count = raster.metadata().bands.len();
    // The first ones in some order, and each only once.
    let mut bands: Vec<usize> = (0..count).collect();
    for i in 1..count {
        bands.swap(i, random.int(0, i as i64) as usize);
    }
    bands.truncate(random.int(1, count as i64) as usize);
    let (across, down) = raster.native_tile_grid().unwrap();
    let case = format!("{case}, bands {bands:?}, tile {across} by {down}");

    for _ in 0..4 {
        let window = random_part(random, [grid.width, grid.height]);
        let [x, y, width, height] = window;
        let (values, _) = raster
            .read_selected_window_cancellable(x, y, width, height, &bands, BYTES, &LIVE)
            .unwrap();
        validate_window(raster.metadata(), &values, window, &bands).unwrap();
        let (raw, _) = raster
            .read_raw_selected_window_cancellable(x, y, width, height, &bands, BYTES, &LIVE)
            .unwrap();
        let raw_metadata = raster.raw_metadata().unwrap();
        let normalized = raw
            .normalize(raw_metadata, raster.metadata(), x, y, &bands, BYTES, &LIVE)
            .unwrap();
        for found in [values, normalized] {
            for (band, &index) in found.bands.iter().zip(&bands) {
                let pixels = band.values.iter().zip(&band.valid);
                let pixels: Pixels = pixels.map(|(&v, &valid)| valid.then_some(v)).collect();
                let expected = expected(window, index, &[]);
                assert_eq!(pixels, expected, "{case}, band {index} of {window:?}");
            }
        }
    }

    let mut tasks = Vec::new();
    let mut selected = vec![Vec::new(); bands.len()];
    let weight_band = random.int(0, count as i64 - 1) as usize;
    for tile_y in 0..grid.height.div_ceil(down) {
        for tile_x in 0..grid.width.div_ceil(across) {
            let (x, y) = (tile_x * across, tile_y * down);
            let (width, height) = (across.min(grid.width - x), down.min(grid.height - y));
            let window = [x, y, width, height];
            let mut visit = |views: &[TypedBandView<'_>]| {
                assert_eq!(views.len(), bands.len());
                for (view, &band) in views.iter().zip(&bands) {
                    let pixels = pixels(view, [0, 0, width, height]);
                    assert_eq!(pixels, expected(window, band, &[]), "{case}, {window:?}");
                }
                Ok(())
            };
            let read = raster.visit_native_tile(tile_y, tile_x, &bands, BYTES, &LIVE, &mut visit);
            assert!(read.unwrap().is_some());
            for nodata in [&[][..], &[2.], &[0., 7.5]] {
                let part = match random.int(0, 2) {
                    0 => [0, 0, width, height],
                    _ => random_part(random, [width, height]),
                };
                let window = [x + part[0], y + part[1], part[2], part[3]];
                let mut visit = |views: &[TypedBandView<'_>]| {
                    assert_eq!(views.len(), bands.len());
                    for (view, &band) in views.iter().zip(&bands) {
                        let expected = expected(window, band, nodata);
                        let pixels = pixels(view, part);
                        assert_eq!(pixels, expected, "{case}, {window:?} without {nodata:?}");
                    }
                    Ok(())
                };
                let (bands, live) = (&bands[..], &LIVE);
                let wanted = Wanted { window, bands };
                let read = raster
                    .scan_native_tile(tile_y, tile_x, wanted, nodata, BYTES, live, &mut visit);
                assert!(read.unwrap().is_some());
            }
            let (spans, cells) = random_spans(random, width, height);
            let weights = expected(window, weight_band, &[]);
            for (selected, &band) in selected.iter_mut().zip(&bands) {
                let values = expected(window, band, &[]);
                let whole = spans.iter().flat_map(|span| {
                    (span.start..span.end).map(|col| (span.row * width + col, 1.))
                });
                let parts = cells.iter().map(|c| (c.row * width + c.col, c.fraction));
                selected.extend(whole.chain(parts).map(|(i, fraction)| {
                    (
                        values[i],
                        weights[i].filter(|&weight| weight > 0.),
                        fraction,
                    )
                }));
            }
            tasks.push(NativeTileTask {
                tile_y,
                tile_x,
                x,
                y,
                width,
                height,
                spans,
                cells,
            });
        }
    }
    let options = Options {
        weight_band: Some(weight_band),
        ..Options::default()
    };
    let plain = Options::default();
    let has_weights = (bands.iter()).all(|&band| file_of(band) == file_of(weight_band));
    for threads in [1, 3] {
        for (weight_band, options) in [(Some(weight_band), &options), (None, &plain)] {
            let reduction = raster
                .reduce_native_tiles(
                    &tasks,
                    &bands,
                    weight_band,
                    options,
                    BYTES,
                    0,
                    threads,
                    &LIVE,
                )
                .unwrap();
            if weight_band.is_some() && !has_weights {
                assert!(reduction.is_none(), "{case}");
                continue;
            }
            let accumulators = reduction.unwrap().accumulators;
            assert_eq!(accumulators.len(), bands.len());
            for (acc, selected) in accumulators.iter().zip(&selected) {
                let mut expected = reduced(selected);
                if weight_band.is_none() {
                    expected[2] = 0.;
                }
                assert_eq!(found(acc), expected, "{case}");
            }
        }

        // The same as a batch with two zones, one of which has only the first tile. The results of
        // another query come before those of this one.
        let recipe = Recipe::new(&plain);
        let mut zones: Vec<Vec<Acc>> = (0..2)
            .map(|_| (0..=bands.len()).map(|_| Acc::new(&recipe)).collect())
            .collect();
        let tiles: Vec<NativeBatchTile<'_>> = tasks
            .iter()
            .enumerate()
            .map(|(i, task)| NativeBatchTile {
                phys_tile_y: task.tile_y,
                phys_tile_x: task.tile_x,
                local_y: 0,
                local_x: 0,
                width: task.width,
                height: task.height,
                selections: (0..if i == 0 { 2 } else { 1 })
                    .map(|zone| NativeBatchSelection {
                        zone,
                        spans: &task.spans,
                        cells: &task.cells,
                    })
                    .collect(),
            })
            .collect();
        raster
            .reduce_native_batch_tiles(&tiles, &bands, 1, &plain, BYTES, threads, &mut zones, &LIVE)
            .unwrap()
            .unwrap();
        let first = tasks[0].spans.iter().map(|span| span.end - span.start);
        let first = first.sum::<usize>() + tasks[0].cells.len();
        for (zone, count) in zones.iter().zip([usize::MAX, first]) {
            assert_eq!(found(&zone[0])[..2], [0., 0.], "{case}");
            for (acc, selected) in zone[1..].iter().zip(&selected) {
                let mut expected = reduced(&selected[..count.min(selected.len())]);
                expected[2] = 0.;
                assert_eq!(found(acc), expected, "{case}");
            }
        }
    }
}

#[test]
fn every_way_to_read_a_mosaic_gives_the_first_pixels_that_are_there() {
    let mut random = Random(16);
    for round in 0..120 {
        let files = random_files(&mut random);
        let mosaic = mosaic(again(&files));
        let grid = mosaic.metadata.grid.clone();
        let expected = |window: [usize; 4], band, nodata: &[f64]| {
            expected(&files, &grid, window, band, nodata)
        };
        let case = format!("round {round}");
        check_every_way(&mut random, &mosaic, &|_| 0, &expected, &case);
    }
}

pub(crate) const TILES: Access = Access::Tiles([8, 8], false);

/// Look at the tile at a column and row, and get the number of reads for it.
fn look(mosaic: &MosaicSource, tile: [usize; 2], check: impl Fn(&TypedBandView<'_>)) -> usize {
    let mut visit = |views: &[TypedBandView<'_>]| {
        check(&views[0]);
        Ok(())
    };
    let read = mosaic.visit_native_tile(tile[1], tile[0], &[0], BYTES, &LIVE, &mut visit);
    read.unwrap().unwrap().raster_io_calls
}

#[test]
fn files_are_only_read_where_they_are_needed() {
    // Two tiles, a gap of one tile, and one that lies below the first ones.
    let first = Image::new([0, 0, 16, 8], TILES).fill(|i| i as f64);
    let second = Image::new([24, 0, 8, 8], TILES).fill(|i| 200. + i as f64);
    let below = Image::new([0, 0, 32, 8], TILES).fill(|i| 1000. + i as f64);
    let logs = [first.log(), second.log(), below.log()];
    let reads = || logs.each_ref().map(|log| log.take()[0]);

    let files = [first, second, below];
    let two = mosaic(again(&files[..2]));
    assert_eq!(two.metadata().grid.transform[0], 500_000.);
    assert_eq!(
        [two.metadata().grid.width, two.metadata().grid.height],
        [32, 8]
    );
    assert_eq!(two.native_tile_grid(), Some((8, 8)));
    let gap = look(&two, [2, 0], |view| {
        assert_eq!(view.sample_normalized(0, 0), (0., false));
        assert_eq!(view.sample_normalized(7, 7), (0., false));
    });
    assert_eq!((gap, reads()), (0, [0, 0, 0]));
    let tile = look(&two, [1, 0], |view| {
        assert_eq!(view.sample_normalized(1, 2), (26., true));
        assert!(view.mask.is_none());
    });
    assert_eq!((tile, reads()), (1, [1, 0, 0]));
    let (raster, read) = two
        .read_selected_window_cancellable(15, 0, 10, 1, &[0], BYTES, &LIVE)
        .unwrap();
    assert_eq!((read.raster_io_calls, reads()), (2, [1, 1, 0]));
    let mut row = vec![0.; 10];
    (row[0], row[9]) = (15., 200.);
    assert_eq!(raster.bands[0].values, row);
    assert_eq!(
        raster.bands[0].valid.iter().filter(|&&valid| valid).count(),
        2
    );

    // The gap is filled from below, and nothing else.
    let three = mosaic(files);
    for (column, value) in [0., 8., 1016., 200.].into_iter().enumerate() {
        let read = look(&three, [column, 0], |view| {
            assert_eq!(view.sample_normalized(0, 0), (value, true));
        });
        assert_eq!(read, 1);
    }
    assert_eq!(reads(), [2, 1, 1]);
}

#[test]
fn missing_pixels_are_looked_up_in_the_next_file() {
    let layer = Layer {
        nodata: Some(-1.),
        ..SHORT
    };
    let image = |area, number: fn(usize) -> f64| {
        Image::with_layers(area, TILES, &[(layer, 0)]).fill(number)
    };
    // One pixel in the second tile is missing, and no other file has it either at first.
    let first = image([0, 0, 24, 8], |i| if i == 8 { -1. } else { i as f64 });
    let second = image([0, 0, 24, 8], |i| if i == 8 { -1. } else { 500. });
    let third = image([4, 0, 20, 8], |_| 700.);
    let logs = [first.log(), second.log(), third.log()];
    let mosaic = mosaic([first, second, third]);
    assert_eq!(mosaic.metadata().bands[0].nodata, Some(-1.));
    // The tiles of the third file do not begin at those of the others.
    assert_eq!(mosaic.native_tile_grid(), Some((TILE_EDGE, TILE_EDGE)));
    let (raster, _) = mosaic
        .read_selected_window_cancellable(0, 0, 24, 1, &[0], BYTES, &LIVE)
        .unwrap();
    let mut row: Vec<f64> = (0..24).map(f64::from).collect();
    row[8] = 700.;
    assert_eq!(raster.bands[0].values, row);
    // The third one has the pixel in its first tile.
    assert_eq!(logs.each_ref().map(|log| log.take()[0]), [3, 1, 1]);
}

#[test]
fn nodata_types_and_scales_can_differ() {
    let image = |x, layer: Layer, number: f64| {
        let nodata = layer.nodata.unwrap_or(number);
        Image::with_layers([x, 0, 8, 8], TILES, &[(layer, 0)])
            .fill(|i| if i % 8 == 0 { nodata } else { number })
    };
    let [a, b, c] = [Some(0.), Some(255.), None].map(|nodata| Layer { nodata, ..SHORT });
    let numbers = |mosaic: &MosaicSource| {
        let read = mosaic.read_selected_window_cancellable(0, 0, 16, 1, &[0], BYTES, &LIVE);
        let band = read.unwrap().0.bands.remove(0);
        let pixels = band.values.into_iter().zip(band.valid);
        [0, 1, 8, 9].map(|i| {
            pixels
                .clone()
                .nth(i)
                .filter(|pixel| pixel.1)
                .map(|pixel| pixel.0)
        })
    };
    // They are stored alike, and the missing pixels of both are masked.
    let two = mosaic([image(0, a, 255.), image(8, b, 0.)]);
    assert_eq!(numbers(&two), [None, Some(255.), None, Some(0.)]);
    let band = &two.metadata().bands[0];
    assert_eq!((band.data_type.as_str(), band.nodata), ("Int16", None));
    let two = mosaic([image(0, a, 9.), image(8, c, 0.)]);
    assert_eq!(numbers(&two), [None, Some(9.), Some(0.), Some(0.)]);

    // Otherwise they become values.
    let half = Layer {
        scalar_type: RawScalarType::Byte,
        scale: 0.5,
        offset: 10.,
        ..b
    };
    let two = mosaic([image(0, a, 9.), image(8, half, 3.)]);
    assert_eq!(numbers(&two), [None, Some(9.), None, Some(11.5)]);
    let band = &two.metadata().bands[0];
    assert_eq!((band.data_type.as_str(), band.nodata), ("Float64", None));
    assert_eq!((band.scale, band.offset), (1., 0.));
}

#[test]
fn files_that_do_not_fit_together_are_refused() {
    let image = |x, y| Image::new([x, y, 8, 8], TILES);
    assert_eq!(failure([]), "a mosaic has 1 to 65536 files");

    let mut shifted = image(8, 0);
    shifted.metadata.grid.transform[0] += 0.5;
    assert_eq!(
        failure([image(0, 0), shifted]),
        "the pixels of file 2 of the mosaic are shifted by 0.500 columns and 0.000 rows against \
         those of the first one, and files are not resampled"
    );
    let mut coarse = image(8, 0);
    (
        coarse.metadata.grid.transform[1],
        coarse.metadata.grid.transform[5],
    ) = (2., -3.);
    assert_eq!(
        failure([image(0, 0), coarse]),
        "the pixels of file 2 of the mosaic have a size of 2 by 3, but those of the first one 1 \
         by 1, and files are not resampled"
    );
    let mut far = image(8, 0);
    far.metadata.grid.transform[3] -= 1e7;
    assert_eq!(
        failure([image(0, 0), far]),
        "file 2 of the mosaic is too far away from others: a mosaic has at most 10000000 pixels \
         along a side"
    );
    let mut other = image(8, 0);
    other.metadata.grid.crs = "EPSG:32632".into();
    assert_eq!(
        failure([image(0, 0), image(0, 8), other]),
        "file 3 of the mosaic has the CRS \"EPSG:32632\", but the first one has \"EPSG:32631\", \
         and files are not reprojected"
    );
    let two = Image::with_layers([8, 0, 8, 8], TILES, &[(SHORT, 1), (SHORT, 1)]);
    assert_eq!(
        failure([image(0, 0), two]),
        "file 2 of the mosaic has 2 bands, but the first one has 1"
    );
    let mut feet = image(8, 0);
    feet.metadata.bands[0].unit = Some("ft".into());
    assert_eq!(
        failure([image(0, 0), feet]),
        "band 1 of file 2 of the mosaic has the unit \"ft\", but that of the first one has \"\""
    );
    // Names help to find it.
    let names = ["a.tif".into(), "b.tif".into()];
    let mut turned = image(8, 0);
    turned.metadata.grid.transform[2] = 0.1;
    let error = MosaicSource::of_joined(boxed([image(0, 0), turned]), &names, &LIVE);
    let error = format!("{:#}", error.err().unwrap());
    assert!(
        error.starts_with("file 2 of the mosaic (b.tif): "),
        "{error}"
    );

    // Coordinates are rounded in many files.
    let mut rounded = image(8, 0);
    rounded.metadata.grid.transform[0] += 0.0009;
    assert_eq!(mosaic([image(0, 0), rounded]).metadata().grid.width, 16);
}

#[test]
fn files_are_checked_when_they_were_read() {
    let images = [0, 8, 16].map(|x| Image::new([x, 0, 8, 8], TILES));
    let logs = images.each_ref().map(Image::log);
    let checks = || logs.each_ref().map(|log| log.take()[1]);
    let mosaic = mosaic(images);
    checks();
    let read = |x: usize| look_at(&mosaic, x);

    // Before the first read, and at the end.
    mosaic.verify_before_query().unwrap();
    assert_eq!(checks(), [0, 0, 0]);
    read(0).unwrap();
    read(0).unwrap();
    read(1).unwrap();
    assert_eq!(checks(), [1, 1, 0]);
    mosaic.verify_immutable().unwrap();
    assert_eq!(checks(), [1, 1, 0]);
    mosaic.verify_immutable().unwrap();
    assert_eq!(checks(), [0, 0, 0]);

    // Nobody cares about a file that is not read.
    logs[2].is_changed.store(true, Ordering::Relaxed);
    read(0).unwrap();
    mosaic.verify_immutable().unwrap();
    assert!(read(2).is_err());

    // Every query fails until it is the old file again.
    read(1).unwrap();
    logs[1].is_changed.store(true, Ordering::Relaxed);
    assert!(mosaic.verify_immutable().is_err());
    assert!(mosaic.verify_before_query().is_err());
    logs[1].is_changed.store(false, Ordering::Relaxed);
    mosaic.verify_before_query().unwrap();
    mosaic.verify_immutable().unwrap();
}

fn look_at(mosaic: &MosaicSource, tile_x: usize) -> Result<Option<ReadMetrics>> {
    mosaic.visit_native_tile(0, tile_x, &[0], BYTES, &LIVE, &mut |_: &[_]| Ok(()))
}

#[test]
fn a_verified_query_has_the_files_that_were_read() {
    let images = [0, 8, 16].map(|x| Image::new([x, 0, 8, 8], TILES));
    let logs = images.each_ref().map(Image::log);
    let checks = || logs.each_ref().map(|log| log.take()[1]);
    let mosaic = mosaic(images);
    assert!(mosaic.end_verified_query().is_err());
    checks();
    mosaic.begin_verified_query(false).unwrap();
    assert!(mosaic.begin_verified_query(false).is_err());
    assert_eq!(checks(), [0, 0, 0]);
    for _ in 0..2 {
        mosaic.verify_before_query().unwrap();
        look_at(&mosaic, 1).unwrap();
        mosaic.verify_immutable().unwrap();
        assert_eq!(checks(), [0, 2, 0]);
    }
    logs[0].change(true);
    mosaic.end_verified_query().unwrap();
    assert_eq!(checks(), [0, 1, 0]);

    // If one file has changed, the query also ends for the others.
    logs[0].change(false);
    mosaic.begin_verified_query(true).unwrap();
    (0..3).for_each(|x| drop(look_at(&mosaic, x).unwrap()));
    logs[1].change(true);
    assert!(mosaic.end_verified_query().is_err());
    assert!(!logs.iter().any(|log| log.is_verified()));
    assert!(mosaic.end_verified_query().is_err());
    logs[1].change(false);
    mosaic.begin_verified_query(true).unwrap();
    (0..3).for_each(|x| drop(look_at(&mosaic, x).unwrap()));
    mosaic.end_verified_query().unwrap();
}

#[test]
fn files_that_are_not_read_know_nothing_about_a_query() {
    let images = [0, 8, 16].map(|x| Image::new([x, 0, 8, 8], TILES));
    let logs = images.each_ref().map(Image::log);
    let scans = || (logs.each_ref()).map(|log| log.scans.load(Ordering::Relaxed));
    let mosaic = mosaic(images);
    look_at(&mosaic, 0).unwrap();
    mosaic.begin_scan();
    assert_eq!(scans(), [0; 3]);
    (0..2).for_each(|x| drop(look_at(&mosaic, x).unwrap()));
    mosaic.begin_scan();
    look_at(&mosaic, 0).unwrap();
    assert_eq!(scans(), [1, 1, 0]);
    mosaic.end_scan();
    assert_eq!(scans(), [1, 1, 0]);
    mosaic.end_scan();
    look_at(&mosaic, 2).unwrap();
    assert_eq!(scans(), [0; 3]);
}

/// A file on a server, which has to be downloaded as a whole.
pub(crate) struct Whole {
    pub image: Image,
    pub bytes: usize,
}

impl WindowSource for Whole {
    fn metadata(&self) -> &RasterMetadata {
        self.image.metadata()
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        self.image.raw_metadata()
    }

    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }

    fn read_selected_window_cancellable(
        &self,
        _: usize,
        _: usize,
        _: usize,
        _: usize,
        _: &[usize],
        _: usize,
        _: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        anyhow::bail!("nothing is read here")
    }

    fn requests_at_once(&self) -> usize {
        4
    }

    fn download(&self, wanted: &[Wanted<'_>], most: usize, _: &AtomicBool) -> Result<Ahead> {
        let size = |part: Wanted<'_>, counted: &mut Counted| self.bytes_to_download(part, counted);
        let (enough_for, bytes) = enough_for(wanted, most, size);
        Ok(Ahead {
            enough_for,
            bytes,
            held: Vec::new(),
        })
    }

    fn bytes_to_download(&self, _: Wanted<'_>, counted: &mut Counted) -> usize {
        if counted.add(self, [0; 3]) {
            self.bytes
        } else {
            0
        }
    }
}

#[test]
fn a_download_brings_no_more_than_it_is_allowed_to() {
    const FILE: usize = 1 << 20;
    let files = (0..40).map(|i| {
        let image = Image::new([8 * i, 0, 8, 8], TILES);
        Box::new(Whole { image, bytes: FILE }) as Box<SharedSource>
    });
    let mosaic = MosaicSource::new(files.collect()).unwrap();
    // Two pixels of each file, so that they are small although the files are not.
    let pixels = (0..80).map(|i| Wanted {
        window: [4 * i, 3, 1, 1],
        bands: &[0],
    });
    let pixels: Vec<Wanted<'_>> = pixels.collect();
    let download = |first: usize, most: usize| {
        let ahead = mosaic.download(&pixels[first..], most, &LIVE).unwrap();
        (ahead.enough_for, ahead.bytes)
    };
    assert_eq!(download(0, 10 * FILE), (20, 10 * FILE));
    assert_eq!(download(1, 10 * FILE - 1), (17, 9 * FILE));
    assert_eq!(download(0, 1), (2, FILE));
    assert_eq!(download(70, usize::MAX), (10, 5 * FILE));
}

#[test]
fn rasters_in_memory_are_files_too() {
    use crate::memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage};
    // They are not copied into tiles, so that the last row of a tile ends before the raster does.
    let number = |x: usize, y: usize| (y * 1000 + x) as u32;
    let raster = |x0: usize| -> Box<SharedSource> {
        let grid = Image::new([x0 as i64, 0, 300, 270], TILES).metadata.grid;
        let pixels = (0..270).flat_map(|y| (x0..x0 + 300).map(move |x| number(x, y)));
        let samples: Vec<u8> = pixels.flat_map(u32::to_le_bytes).collect();
        let samples = MemoryStorage::Owned(samples.into());
        let band = MemoryBandInput::new(RawScalarType::UInt32, samples);
        Box::new(MemoryRasterSource::new(grid, vec![band], false).unwrap())
    };
    for (files, tile) in [
        (vec![raster(0)], 256),
        (vec![raster(0), raster(300)], TILE_EDGE),
    ] {
        let mosaic = MosaicSource::new(files).unwrap();
        let (width, height) = (mosaic.metadata.grid.width, 270_usize);
        assert_eq!(mosaic.tile, [tile; 2]);
        for (tile_y, tile_x) in (0..height.div_ceil(tile))
            .flat_map(|row| (0..width.div_ceil(tile)).map(move |column| (row, column)))
        {
            let hidden = number(tile_x * tile + 3, tile_y * tile + 5) as f64;
            let mut visit = |views: &[TypedBandView<'_>]| {
                for y in tile_y * tile..height.min((tile_y + 1) * tile) {
                    for x in tile_x * tile..width.min((tile_x + 1) * tile) {
                        let value = number(x, y) as f64;
                        let (found, valid) =
                            views[0].sample_normalized(y - tile_y * tile, x - tile_x * tile);
                        assert_eq!(valid, value != hidden);
                        assert_eq!(found, if valid { value } else { 0. });
                    }
                }
                Ok(())
            };
            let wanted = Wanted {
                window: mosaic.tile_window(tile_x, tile_y).unwrap(),
                bands: &[0],
            };
            mosaic
                .scan_native_tile(tile_y, tile_x, wanted, &[hidden], BYTES, &LIVE, &mut visit)
                .unwrap();
        }
    }
}

#[test]
fn thousands_of_files_are_one_raster() {
    // 100 columns of 80 files, and the first ones are at the bottom.
    let files = (0..8000).map(|i| {
        let (x, y) = (i % 100 * 8, (79 - i / 100) * 8);
        Image::new([x, y, 8, 8], TILES).fill(|_| i as f64)
    });
    let mosaic = mosaic(files);
    assert_eq!(mosaic.shard_count(), 8000);
    assert_eq!(mosaic.tile, [8, 8]);
    let (raster, read) = mosaic
        .read_selected_window_cancellable(4, 636, 100, 4, &[0], BYTES, &LIVE)
        .unwrap();
    assert_eq!(read.raster_io_calls, 13);
    assert_eq!(raster.bands[0].values[..5], [0., 0., 0., 0., 1.]);
    assert_eq!(raster.bands[0].values[399], 12.);
    mosaic.verify_immutable().unwrap();
}

/// One or two places of a file on a grid.
pub(crate) fn random_fits(random: &mut Random) -> Vec<Fit> {
    let count = random.int(1, 2);
    let fit = |_| Fit {
        first: [random.int(-90, 140), random.int(-60, 100)],
        factor: [random.int(1, 5) as usize, random.int(1, 5) as usize],
    };
    (0..count).map(fit).collect()
}

/// A file on another grid: the first of its places counts in which a pixel is not missing.
pub(crate) fn expected_in_view(
    file: &Image,
    fits: &[Fit],
    [x, y, width, height]: [usize; 4],
    band: usize,
    nodata: &[f64],
) -> Pixels {
    let size = [file.metadata.grid.width, file.metadata.grid.height];
    let value = |place: [usize; 2]| {
        fits.iter().find_map(|fit| {
            let [x, y] = [0, 1].map(|side| {
                let pixel =
                    (place[side] as i64 - fit.first[side]).div_euclid(fit.factor[side] as i64);
                usize::try_from(pixel)
                    .ok()
                    .filter(|&pixel| pixel < size[side])
            });
            file.value(band, [x?, y?], nodata)
        })
    };
    let places = (y..y + height).flat_map(|y| (x..x + width).map(move |x| [x, y]));
    places.map(value).collect()
}

fn view(source: &Arc<SharedSource>, grid: &Grid, tile: [usize; 2], fits: &[Fit]) -> MosaicSource {
    MosaicSource::view(source, grid.clone(), tile, fits, &Arc::default()).unwrap()
}

#[test]
fn a_view_shows_a_file_on_another_grid() {
    let mut random = Random(17);
    let touched = AtomicUsize::new(0);
    for round in 0..400 {
        let file = random_files(&mut random).swap_remove(0);
        let grid = Grid {
            width: random.int(1, 130) as usize,
            height: random.int(1, 90) as usize,
            ..file.metadata.grid.clone()
        };
        let fits = random_fits(&mut random);
        let tile = [random.int(3, 70) as usize, random.int(3, 40) as usize];
        let source: Arc<SharedSource> = Arc::new(again(std::slice::from_ref(&file)).remove(0));
        let view = view(&source, &grid, tile, &fits);
        assert_eq!(view.metadata().grid, grid);
        let expected = |window: [usize; 4], band, nodata: &[f64]| {
            let expected = expected_in_view(&file, &fits, window, band, nodata);
            let is_there = expected.iter().any(Option::is_some);
            touched.fetch_add(usize::from(is_there), Ordering::Relaxed);
            expected
        };
        let case = format!("round {round}, {fits:?} of {:?}", file.access);
        check_every_way(&mut random, &view, &|_| 0, &expected, &case);
    }
    let touched = touched.into_inner();
    assert!(touched > 1000, "{touched}");
}

#[test]
fn a_view_passes_the_tiles_of_the_file_on() {
    let layers = [(SHORT, 1), (SHORT, 1)];
    let file = Image::with_layers([0, 0, 20, 20], Access::Tiles([8, 8], true), &layers);
    let source: Arc<SharedSource> = Arc::new(file);
    let grid = source.metadata().grid.clone();
    let stride = |fit: Fit, tile: [usize; 2]| {
        let view = view(&source, &grid, tile, &[fit]);
        let mut stride = 0;
        look(&view, [1, 1], |_| {});
        let wanted = Wanted {
            window: [8, 8, 8, 8],
            bands: &[1],
        };
        let visit = &mut |views: &[TypedBandView<'_>]| {
            stride = views[0].pixel_stride_bytes;
            Ok(())
        };
        view.scan_native_tile(1, 1, wanted, &[], BYTES, &LIVE, visit)
            .unwrap();
        stride
    };
    // Both bands are next to each other in the file, but not in what is put together from it.
    let itself = Fit {
        first: [0, 0],
        factor: [1, 1],
    };
    assert_eq!(stride(itself, [8, 8]), 4);
    let shifted = Fit {
        first: [1, 0],
        ..itself
    };
    assert_eq!(stride(shifted, [8, 8]), 2);
    let larger = Fit {
        factor: [2, 1],
        ..itself
    };
    assert_eq!(stride(larger, [8, 8]), 2);
}
