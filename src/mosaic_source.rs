//! Many rasters on the same pixel grid that are read as if they were one.
//!
//! Where several files have a pixel, the first one counts in which it is not missing. Pixels are
//! never resampled, and files are only read where a query needs them.
use crate::{
    aggregate::{Acc, Options, Recipe},
    coverage::Bounds,
    downloads::{at_once, in_waves},
    memory_source::scalar_type_gdal_name,
    model::{Band, Grid, Raster, check_cancel},
    parallel::{self, Permits},
    shared_chunks::KEPT_CHUNKS_BYTES,
    source::{
        Ahead, BandMetadata, Chunks, Held, MAX_BANDS, NativeBatchReduction, NativeBatchTile,
        NativeTileReduction, NativeTileTask, RasterMetadata, RawBandMetadata, RawBandWindow,
        RawRasterMetadata, RawWindow, ReadMetrics, SharedSource, Wanted, WindowSource,
        source_window_overhead,
    },
    together::Together,
    typed_reduce::{
        TypedBandView, hiding, raster_views, reduce_typed_tile_into, reduce_typed_tile_into_offset,
    },
};
use anyhow::{Context, Result, ensure};
use canvas::{Canvas, Layer, VALUES, is_missing_some};
use places::Places;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ops::Range,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

mod canvas;
mod places;
#[cfg(test)]
mod tests;

pub use places::ShardPlacement;

/// Most files of a mosaic.
pub const MAX_MOSAIC_SHARDS: usize = 65_536;

/// Width and height of the tiles of a mosaic, unless those of all files lie on a common grid.
const TILE_EDGE: usize = 512;
/// How far the corners of a file can be from those of the common pixels, in pixels.
const ALIGNMENT_TOLERANCE: f64 = 1e-3;
/// Most pixels along a side, as for other rasters.
const MAX_SIDE: f64 = 10_000_000.;
/// Most bytes to download at a time.
const DOWNLOADED_BYTES: usize = 64 << 20;
/// Most tiles whose results wait until they are put together.
const MOST_RESULTS: usize = 256;
/// Most memory that a thread keeps to put the next tile together.
const KEPT_CANVAS_BYTES: usize = 16 << 20;

type Visitor<'a> = &'a mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>;

thread_local! {
    /// Memory for the tiles that a thread puts together, one after the other.
    static CANVAS: RefCell<Canvas> = RefCell::default();
}

/// One of the files.
struct File {
    source: Box<SharedSource>,
    /// Whether it was read since it was checked last.
    is_read: AtomicBool,
    /// Whether it was read in the verified query of the mosaic, which has not ended yet.
    is_verified: Mutex<bool>,
}

impl File {
    fn new(source: Box<SharedSource>) -> Self {
        Self {
            source,
            is_read: AtomicBool::new(false),
            is_verified: Mutex::default(),
        }
    }

    /// Check that the file did not change while it was read.
    fn check(&self) -> Result<()> {
        if self.is_read.swap(false, Ordering::AcqRel) {
            let checked = self.source.verify_immutable();
            checked.inspect_err(|_| self.is_read.store(true, Ordering::Release))?;
        }
        Ok(())
    }

    /// Whether none of its pixels can be missing in these bands.
    fn is_complete(&self, bands: &[usize]) -> bool {
        self.source.raw_metadata().is_some_and(|raw| {
            let mut bands = bands.iter().map(|&band| &raw.bands[band]);
            bands.all(|band| band.mask_flags == 1 && Layer::of(band).is_complete())
        })
    }
}

/// What one file has of a window.
struct Part {
    file: usize,
    /// `[x, y, width, height]` in the file.
    window: [usize; 4],
    /// Where that begins in the window of the mosaic.
    at: [usize; 2],
}

impl Part {
    /// `[x, y, width, height]` in the window of the mosaic.
    fn area(&self) -> [usize; 4] {
        [self.at[0], self.at[1], self.window[2], self.window[3]]
    }

    fn touches(&self, [x, y, width, height]: [usize; 4]) -> bool {
        let [own_x, own_y, own_width, own_height] = self.area();
        own_x < x + width && x < own_x + own_width && own_y < y + height && y < own_y + own_height
    }
}

/// What a query can use to read a window.
#[derive(Clone, Copy)]
struct Limits<'a> {
    bytes: usize,
    cancel: &'a AtomicBool,
}

/// Many rasters on the same pixel grid as one [`WindowSource`].
pub struct MosaicSource {
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    files: Vec<File>,
    places: Places,
    /// Columns and rows of a tile.
    tile: [usize; 2],
    chunks: Chunks,
    max_bands: [usize; 2],
    retained_bytes: usize,
    /// How many requests all files together send at the same time.
    requests: usize,
    /// For threads that wait for the servers of several files.
    waiting: Permits,
    /// During a verified query, whether it renews the budget of requests.
    verified: Mutex<Option<bool>>,
}

/// Tells the files of a mosaic when a query begins and ends that reads many tiles.
struct Scan<'a>(&'a MosaicSource);

impl<'a> Scan<'a> {
    fn new(mosaic: &'a MosaicSource) -> Self {
        mosaic.begin_scan();
        Self(mosaic)
    }
}

impl Drop for Scan<'_> {
    fn drop(&mut self) {
        self.0.end_scan();
    }
}

impl MosaicSource {
    /// Make a mosaic of 1 to [`MAX_MOSAIC_SHARDS`] rasters. The first ones come first where several
    /// have the same pixel.
    pub fn new(shards: Vec<Box<SharedSource>>) -> Result<Self> {
        Self::new_cancellable(shards, &AtomicBool::new(false))
    }

    pub fn new_cancellable(
        mut shards: Vec<Box<SharedSource>>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let requests = shards.iter().map(|shard| shard.requests_at_once()).max();
        let together = Together::new(shards.len(), requests.unwrap_or(0));
        shards.iter_mut().for_each(|shard| shard.join(&together));
        Self::of_joined(shards, &[], cancel)
    }

    /// For rasters that have [joined](WindowSource::join) each other, and their names for messages.
    pub(crate) fn of_joined(
        sources: Vec<Box<SharedSource>>,
        names: &[String],
        cancel: &AtomicBool,
    ) -> Result<Self> {
        ensure!(
            (1..=MAX_MOSAIC_SHARDS).contains(&sources.len()),
            "a mosaic has 1 to {MAX_MOSAIC_SHARDS} files"
        );
        let name = |i: usize| match names.get(i) {
            Some(name) => format!("file {} of the mosaic ({name})", i + 1),
            None => format!("file {} of the mosaic", i + 1),
        };
        let first = sources[0].metadata();
        let count = first.bands.len();
        ensure!(
            (1..=MAX_BANDS).contains(&count),
            "a mosaic has 1 to {MAX_BANDS} bands"
        );
        let mut same_crs = vec![first.grid.crs.as_str()];
        for (i, source) in sources.iter().enumerate() {
            check_cancel(cancel)?;
            let meta = source.metadata();
            meta.grid.validate().with_context(|| name(i))?;
            let crs = meta.grid.crs.as_str();
            if !same_crs.contains(&crs) {
                ensure!(
                    crate::geotiff_crs::is_same(same_crs[0], crs).unwrap_or(false),
                    "{} has the CRS {crs:?}, but the first one has {:?}, and files are not \
                     reprojected",
                    name(i),
                    same_crs[0]
                );
                same_crs.push(crs);
            }
            ensure!(
                meta.bands.len() == count,
                "{} has {} bands, but the first one has {count}",
                name(i),
                meta.bands.len()
            );
            for (band, (own, other)) in meta.bands.iter().zip(&first.bands).enumerate() {
                ensure!(
                    own.unit == other.unit,
                    "band {} of {} has the unit {:?}, but that of the first one has {:?}",
                    band + 1,
                    name(i),
                    own.unit.as_deref().unwrap_or(""),
                    other.unit.as_deref().unwrap_or("")
                );
            }
        }
        let (grid, places) = common_grid(&sources, name)?;

        let layers = common_layers(&sources, count);
        let grids = sources.iter().zip(&places);
        let mut grids = grids.map(|(source, place)| (source.scan_tile_grid(), place));
        let tile = sources[0].scan_tile_grid();
        let tile = tile.filter(|&(width, height)| {
            let fits = |place: &ShardPlacement| place.x0 % width == 0 && place.y0 % height == 0;
            let is_same = |tile| tile == Some((width, height));
            width > 0 && height > 0 && grids.all(|(tile, place)| is_same(tile) && fits(place))
        });
        let tile = tile.map_or([TILE_EDGE; 2], |(width, height)| [width, height]);

        let bands: Vec<BandMetadata> = (layers.iter().zip(&first.bands))
            .map(|(layer, band)| BandMetadata {
                data_type: scalar_type_gdal_name(layer.scalar_type).to_owned(),
                nodata: layer.nodata,
                scale: layer.scale,
                offset: layer.offset,
                unit: band.unit.clone(),
                block_size: (tile[0], tile[1]),
            })
            .collect();
        let raw = sources[0].raw_metadata();
        let raw_bands = layers.iter().zip(&bands).enumerate();
        let raw_metadata = RawRasterMetadata {
            bands: raw_bands
                .map(|(i, (layer, band))| RawBandMetadata {
                    scalar_type: layer.scalar_type,
                    nodata_f64_bits: layer.nodata.map(f64::to_bits),
                    scale_f64_bits: layer.scale.to_bits(),
                    offset_f64_bits: layer.offset.to_bits(),
                    unit: band.unit.clone(),
                    mask_flags: 0,
                    original_band_index: i,
                    description: raw.map_or(String::new(), |raw| raw.bands[i].description.clone()),
                })
                .collect(),
            pixel_convention: raw.map_or("Area".into(), |raw| raw.pixel_convention.clone()),
            source_band_count: count,
            source_overview: None,
        };

        let mut identity = blake3::Hasher::new();
        // The number changes when the same files give another raster.
        identity.update(b"skarve-mosaic-source-v2\0");
        identity.update(&serde_json::to_vec(&grid)?);
        identity.update(&serde_json::to_vec(&bands)?);
        for (place, source) in places.iter().zip(&sources) {
            for side in [place.x0, place.y0, place.x1, place.y1] {
                identity.update(&(side as u64).to_le_bytes());
            }
            identity.update(source.metadata().source_id.as_bytes());
            identity.update(&[0]);
        }

        let most = |a: Chunks, b: Chunks| Chunks {
            bands: a.bands.max(b.bands),
            bytes: a.bytes.max(b.bytes),
        };
        let chunks = sources.iter().map(|source| source.scan_chunks());
        let chunks = chunks.reduce(most).expect("there is a file");
        let widest = layers.iter().map(|layer| layer.scalar_type.byte_width());
        let own_bytes = tile[0] * tile[1] * (widest.max().unwrap_or(8) + 1) * chunks.bands;
        let least = |most: fn(&SharedSource) -> usize| {
            let bands = sources.iter().map(|source| most(source.as_ref()));
            bands.min().unwrap_or(0).clamp(20, 64)
        };
        let retained = sources.iter().map(|source| source.retained_memory_bound());
        let places = Places::new(places);
        let requests = sources.iter().map(|source| source.requests_at_once());
        let requests = requests.max().unwrap_or(0);
        Ok(Self {
            retained_bytes: retained.sum::<usize>()
                + places.bytes()
                + sources.len() * size_of::<File>()
                + KEPT_CHUNKS_BYTES,
            max_bands: [
                least(|source| source.max_read_bands()),
                least(|source| source.max_raw_read_bands()),
            ],
            chunks: Chunks {
                bytes: chunks.bytes.max(own_bytes),
                ..chunks
            },
            metadata: RasterMetadata {
                source_id: format!("mosaic-blake3:{}", identity.finalize().to_hex()),
                grid,
                bands,
            },
            raw_metadata,
            files: sources.into_iter().map(File::new).collect(),
            places,
            tile,
            requests,
            waiting: Permits::new(requests),
            verified: Mutex::default(),
        })
    }

    pub fn shard_count(&self) -> usize {
        self.files.len()
    }

    pub fn shard_placements(&self) -> &[ShardPlacement] {
        self.places.files()
    }

    /// Read something from a file. Before the first time in a query, it is checked whether the file
    /// is still the same.
    fn read<T>(&self, file: usize, work: impl FnOnce(&SharedSource) -> Result<T>) -> Result<T> {
        let File {
            source,
            is_read,
            is_verified,
        } = &self.files[file];
        if !is_read.load(Ordering::Acquire) {
            let mut is_verified = lock(is_verified);
            if !is_read.load(Ordering::Acquire) {
                match *lock(&self.verified) {
                    Some(renew) if !*is_verified => {
                        source.begin_verified_query(renew)?;
                        *is_verified = true;
                    }
                    _ => source.verify_before_query()?,
                }
                is_read.store(true, Ordering::Release);
            }
        }
        let result = work(source.as_ref());
        // Another query can have checked the file in the meantime.
        is_read.store(true, Ordering::Release);
        result
    }

    /// Do something with each of some files. If they are on servers, do it with several at the same
    /// time.
    fn for_each<'a>(
        &'a self,
        files: impl Iterator<Item = &'a File>,
        work: impl Fn(&File) -> Result<()> + Sync,
    ) -> Result<()> {
        if self.requests < 2 {
            return files.into_iter().try_for_each(work);
        }
        let (files, never): (Vec<&File>, _) = (files.collect(), AtomicBool::new(false));
        at_once(&self.waiting, files.len(), &never, |i, _| work(files[i]))?;
        Ok(())
    }

    /// The files that were read since they were checked last.
    fn read_files(&self) -> impl Iterator<Item = &File> {
        let files = self.files.iter();
        files.filter(|file| file.is_read.load(Ordering::Acquire))
    }

    /// Fails unless it is a window of the raster with some of its bands.
    fn admit(&self, [x, y, width, height]: [usize; 4], bands: &[usize], most: usize) -> Result<()> {
        let grid = &self.metadata.grid;
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width).is_some_and(|end| end <= grid.width)
                && y.checked_add(height).is_some_and(|end| end <= grid.height),
            "window lies outside raster"
        );
        ensure!(
            (1..=most).contains(&bands.len())
                && bands.iter().all(|&band| band < self.metadata.bands.len()),
            "band index out of range"
        );
        Ok(())
    }

    /// `[x, y, width, height]` of a tile.
    fn tile_window(&self, tile_x: usize, tile_y: usize) -> Result<[usize; 4]> {
        let grid = &self.metadata.grid;
        let first = |tile: usize, size: usize| tile.checked_mul(size).unwrap_or(usize::MAX);
        let (x, y) = (first(tile_x, self.tile[0]), first(tile_y, self.tile[1]));
        ensure!(
            x < grid.width && y < grid.height,
            "mosaic tile ({tile_y}, {tile_x}) out of bounds"
        );
        let (width, height) = (grid.width - x, grid.height - y);
        Ok([x, y, width.min(self.tile[0]), height.min(self.tile[1])])
    }

    /// What the files have of a window, in their order. Those behind a file that has all pixels are
    /// left out.
    fn parts_of(&self, Wanted { window, bands }: Wanted<'_>, nodata: &[f64]) -> Vec<Part> {
        let mut parts = Vec::new();
        for file in self.places.within(window) {
            let place = &self.places.files()[file];
            let Some([x, y, width, height]) = place.part_of(window) else {
                continue;
            };
            parts.push(Part {
                file,
                window: [x - place.x0, y - place.y0, width, height],
                at: [x - window[0], y - window[1]],
            });
            let is_whole = [width, height] == window[2..];
            if is_whole && nodata.is_empty() && self.files[file].is_complete(bands) {
                break;
            }
        }
        parts
    }

    /// What is certainly read of some windows, for each file. That ends with the first file that
    /// has the whole window, because pixels are often not missing.
    fn by_file<'a>(
        &self,
        wanted: impl Iterator<Item = Wanted<'a>>,
    ) -> BTreeMap<usize, Vec<Wanted<'a>>> {
        let mut files: BTreeMap<usize, Vec<Wanted<'a>>> = BTreeMap::new();
        for wanted in wanted {
            for part in self.parts_of(wanted, &[]) {
                let of_file = files.entry(part.file).or_default();
                let is_whole = part.window[2..] == wanted.window[2..];
                of_file.push(Wanted {
                    window: part.window,
                    ..wanted
                });
                if is_whole {
                    break;
                }
            }
        }
        files
    }

    /// Pass a window to a visitor. Only the pixels in the wanted part of it have to be right, and
    /// those with one of the stored values in `nodata` are missing.
    fn visit(
        &self,
        window: [usize; 4],
        wanted: Wanted<'_>,
        nodata: &[f64],
        limits: Limits<'_>,
        visitor: Visitor<'_>,
    ) -> Result<ReadMetrics> {
        let mut metrics = ReadMetrics::default();
        let (size, layers) = ([window[2], window[3]], || self.layers(wanted.bands));
        let area = wanted.window;
        let at = [area[0] - window[0], area[1] - window[1]];
        let area = [at[0], at[1], area[2], area[3]];
        let mut parts = self.parts_of(wanted, nodata);
        for part in &mut parts {
            part.at = [part.at[0] + at[0], part.at[1] + at[1]];
        }

        let mut canvas = CANVAS.take();
        let (mut painted, mut is_done) = (0, false);
        // Mostly it is a tile of one file.
        if let Some(part) = parts.first()
            && part.area() == area
            && let Some(([tile_x, tile_y], rows)) = self.tile_of(part, size, wanted.bands)
        {
            let mut visit = |views: &[TypedBandView<'_>]| {
                let views: Vec<_> = (views.iter())
                    .map(|view| rows_of(view, rows.clone()))
                    .collect();
                if parts.len() == 1 || !views.iter().any(|view| is_missing_some(view, area)) {
                    is_done = true;
                    return visitor(&views);
                }
                canvas.clear(size, area, layers());
                canvas.paint(&views, at, area, true);
                painted = 1;
                Ok(())
            };
            let Limits { bytes, cancel } = limits;
            let wanted = Wanted {
                window: part.window,
                ..wanted
            };
            let read = self.read(part.file, |source| {
                source.scan_native_tile(tile_y, tile_x, wanted, nodata, bytes, cancel, &mut visit)
            })?;
            metrics.add(read.unwrap_or_default());
        }
        if !is_done {
            if painted == 0 {
                canvas.clear(size, area, layers());
            }
            let bands = wanted.bands;
            for i in painted..parts.len() {
                self.paint(
                    &mut canvas,
                    &parts[..=i],
                    bands,
                    nodata,
                    limits,
                    &mut metrics,
                )?;
            }
            visitor(&canvas.views(area))?;
        }
        if canvas.bytes() <= KEPT_CANVAS_BYTES {
            CANVAS.set(canvas);
        }
        Ok(metrics)
    }

    /// How some bands of the mosaic are stored.
    fn layers(&self, bands: &[usize]) -> impl Iterator<Item = Layer> {
        bands
            .iter()
            .map(|&band| Layer::of(&self.raw_metadata.bands[band]))
    }

    /// If a part lies in one tile of its file, and this can be used as if it were a window of so
    /// many columns and rows, get its column and row, and the rows of the window in it.
    fn tile_of(
        &self,
        part: &Part,
        size: [usize; 2],
        bands: &[usize],
    ) -> Option<([usize; 2], Range<usize>)> {
        let source = &self.files[part.file].source;
        let raw = source.raw_metadata()?;
        let (width, height) = source.scan_tile_grid()?;
        let [x, y, columns, rows] = part.window;
        let (column, row) = (x / width, y / height);
        // Where the window begins in the file.
        let (left, top) = (x.checked_sub(part.at[0])?, y.checked_sub(part.at[1])?);
        let first = top.checked_sub(row * height)?;
        let fits =
            left == column * width && x + columns <= left + width && y + rows <= (row + 1) * height;
        let is_like = |(&band, layer): (&usize, Layer)| layer.is_like(&Layer::of(&raw.bands[band]));
        (fits && bands.iter().zip(self.layers(bands)).all(is_like))
            .then(|| ([column, row], first..height.min(first + size[1])))
    }

    /// Add what the last of some parts has and the others do not have.
    fn paint(
        &self,
        canvas: &mut Canvas,
        parts: &[Part],
        bands: &[usize],
        nodata: &[f64],
        Limits { bytes, cancel }: Limits<'_>,
        metrics: &mut ReadMetrics,
    ) -> Result<()> {
        let (part, others) = parts.split_last().expect("there is a part");
        let is_new = |area| !others.iter().any(|other| other.touches(area));
        let source = &self.files[part.file].source;
        let [x, y, width, height] = part.window;
        if let Some((tile_width, tile_height)) = source.scan_tile_grid() {
            let mut are_tiles = true;
            for row in y / tile_height..(y + height).div_ceil(tile_height) {
                for column in x / tile_width..(x + width).div_ceil(tile_width) {
                    let (tile_x, tile_y) = (column * tile_width, row * tile_height);
                    let (x0, y0) = (x.max(tile_x), y.max(tile_y));
                    let (x1, y1) = (tile_x + tile_width, tile_y + tile_height);
                    let (x1, y1) = (x1.min(x + width), y1.min(y + height));
                    let at = [part.at[0] + (x0 - x), part.at[1] + (y0 - y)];
                    let area = [at[0], at[1], x1 - x0, y1 - y0];
                    let is_new = is_new(area);
                    if !are_tiles || !is_new && !canvas.is_missing_some(area) {
                        continue;
                    }
                    let mut visit = |views: &[TypedBandView<'_>]| {
                        canvas.paint(views, [x0 - tile_x, y0 - tile_y], area, is_new);
                        Ok(())
                    };
                    let wanted = Wanted {
                        window: [x0, y0, x1 - x0, y1 - y0],
                        bands,
                    };
                    let read = self.read(part.file, |source| {
                        source.scan_native_tile(
                            row, column, wanted, nodata, bytes, cancel, &mut visit,
                        )
                    })?;
                    are_tiles = read.is_some();
                    metrics.add(read.unwrap_or_default());
                }
            }
            if are_tiles {
                return Ok(());
            }
        }

        // It cannot be read in tiles.
        let is_new = is_new(part.area());
        if !is_new && !canvas.is_missing_some(part.area()) {
            return Ok(());
        }
        let mut paint = |views: &[TypedBandView<'_>]| {
            canvas.paint(views, [0, 0], part.area(), is_new);
            Ok(())
        };
        if let Some(raw) = source.raw_metadata() {
            let (window, read) = self.read(part.file, |source| {
                source
                    .read_raw_selected_window_cancellable(x, y, width, height, bands, bytes, cancel)
            })?;
            metrics.add(read);
            let view = |(&band, data)| raw_view(&raw.bands[band], data, [width, height]);
            let views: Vec<_> = bands.iter().zip(&window.bands).map(view).collect();
            return hiding(nodata, &mut paint)(&views);
        }
        let (mut raster, read) = self.read(part.file, |source| {
            source.read_selected_window_cancellable(x, y, width, height, bands, bytes, cancel)
        })?;
        metrics.add(read);
        let views = raster_views(&mut raster, source.metadata(), bands, nodata)?;
        paint(&views)
    }

    /// Put a window of any size together.
    fn painted(
        &self,
        wanted: Wanted<'_>,
        layers: impl Iterator<Item = Layer>,
        limits: Limits<'_>,
    ) -> Result<(Canvas, ReadMetrics)> {
        let (mut canvas, mut metrics) = (Canvas::default(), ReadMetrics::default());
        let [_, _, width, height] = wanted.window;
        canvas.clear([width, height], [0, 0, width, height], layers);
        let parts = self.parts_of(wanted, &[]);
        let bands = wanted.bands;
        for i in 0..parts.len() {
            self.paint(&mut canvas, &parts[..=i], bands, &[], limits, &mut metrics)?;
        }
        Ok((canvas, metrics))
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Some rows of a tile. The last one can end with its last pixel, before the stride does.
fn rows_of<'a>(view: &TypedBandView<'a>, rows: Range<usize>) -> TypedBandView<'a> {
    fn part(of: &[u8], rows: Range<usize>, row_bytes: usize) -> &[u8] {
        &of[rows.start * row_bytes..of.len().min(rows.end * row_bytes)]
    }
    let row_bytes = view.width * view.pixel_stride_bytes;
    TypedBandView {
        samples_le: part(view.samples_le, rows.clone(), row_bytes),
        mask: view.mask.map(|mask| part(mask, rows.clone(), view.width)),
        height: rows.len(),
        ..*view
    }
}

fn raw_view<'a>(
    band: &RawBandMetadata,
    data: &'a RawBandWindow,
    [width, height]: [usize; 2],
) -> TypedBandView<'a> {
    let layer = Layer::of(band);
    TypedBandView {
        samples_le: &data.samples_le,
        mask: Some(&data.mask),
        width,
        height,
        scalar_type: layer.scalar_type,
        pixel_stride_bytes: layer.scalar_type.byte_width(),
        band_offset_bytes: 0,
        nodata: layer.nodata,
        scale: layer.scale,
        offset: layer.offset,
    }
}

/// How the bands of a mosaic are stored: like in its files if these agree, and else as values.
fn common_layers(sources: &[Box<SharedSource>], count: usize) -> Vec<Layer> {
    let Some(raw) = sources
        .iter()
        .map(|s| s.raw_metadata())
        .collect::<Option<Vec<_>>>()
    else {
        return vec![VALUES; count];
    };
    let layer = |band: usize| {
        let mut layers = raw.iter().map(|raw| Layer::of(&raw.bands[band]));
        let first = layers.next().expect("there is a file");
        let mut has_same_nodata = true;
        for layer in layers {
            if !layer.is_like(&first) {
                return VALUES;
            }
            has_same_nodata &= layer.has_same_nodata(&first);
        }
        Layer {
            // Otherwise the missing pixels are masked.
            nodata: first.nodata.filter(|_| has_same_nodata),
            ..first
        }
    };
    (0..count).map(layer).collect()
}

/// The smallest grid that has all pixels of some files, and their places on it.
fn common_grid(
    sources: &[Box<SharedSource>],
    name: impl Fn(usize) -> String,
) -> Result<(Grid, Vec<ShardPlacement>)> {
    let grids = || sources.iter().map(|source| &source.metadata().grid);
    let first = &sources[0].metadata().grid;
    let (left, top) = grids().fold((f64::INFINITY, f64::NEG_INFINITY), |(left, top), grid| {
        (left.min(grid.transform[0]), top.max(grid.transform[3]))
    });
    let [_, across, _, _, _, down] = first.transform;
    let mut places = Vec::with_capacity(sources.len());
    for (i, grid) in grids().enumerate() {
        let [x, own_across, _, y, _, own_down] = grid.transform;
        // Its corners, in pixels of the mosaic.
        let begin = [(x - left) / across, (y - top) / down];
        let size = [
            grid.width as f64 * (own_across / across),
            grid.height as f64 * (own_down / down),
        ];
        let off = |value: f64| (value - value.round()).abs();
        let wrong_size =
            |size: f64, pixels: usize| (size - pixels as f64).abs() > ALIGNMENT_TOLERANCE;
        ensure!(
            !wrong_size(size[0], grid.width) && !wrong_size(size[1], grid.height),
            "the pixels of {} have a size of {own_across} by {}, but those of the first one {across} \
             by {}, and files are not resampled",
            name(i),
            own_down.abs(),
            down.abs()
        );
        // Compare with the first file, because the others have to fit to it.
        let shift = [
            (x - first.transform[0]) / across,
            (y - first.transform[3]) / down,
        ];
        let mut shifts = shift.into_iter().chain(begin).map(off);
        ensure!(
            shifts.all(|shift| shift <= ALIGNMENT_TOLERANCE),
            "the pixels of {} are shifted by {:.3} columns and {:.3} rows against those of the \
             first one, and files are not resampled",
            name(i),
            off(shift[0]),
            off(shift[1])
        );
        let [x0, y0] = begin.map(f64::round);
        ensure!(
            x0 + grid.width as f64 <= MAX_SIDE && y0 + grid.height as f64 <= MAX_SIDE,
            "{} is too far away from others: a mosaic has at most {MAX_SIDE} pixels along a side",
            name(i)
        );
        let (x0, y0) = (x0 as usize, y0 as usize);
        places.push(ShardPlacement {
            shard_index: i,
            x0,
            y0,
            x1: x0 + grid.width,
            y1: y0 + grid.height,
        });
    }
    let grid = Grid {
        width: places.iter().map(|place| place.x1).max().unwrap_or(0),
        height: places.iter().map(|place| place.y1).max().unwrap_or(0),
        transform: [left, across, 0., top, 0., down],
        crs: first.crs.clone(),
    };
    grid.validate()?;
    Ok((grid, places))
}

impl MosaicSource {
    /// Memory to put a window together with so many bytes for each pixel, and for what is decoded
    /// for it.
    fn buffers(
        &self,
        [width, height]: [usize; 2],
        bands: &[usize],
        per_pixel: usize,
    ) -> Result<usize> {
        let mut bytes = (width.checked_mul(height))
            .and_then(|pixels| pixels.checked_mul(per_pixel))
            .and_then(|bytes| bytes.checked_add(source_window_overhead(bands.len())))
            .context("source window allocation overflow")?;
        bytes = bytes.saturating_add(self.chunks.bytes);
        for (file, place) in self.files.iter().zip(self.places.files()) {
            // Most are read in tiles, one after the other, and these at once.
            if file.source.scan_tile_grid().is_none() {
                let (width, height) = (width.min(place.width()), height.min(place.height()));
                let file = file.source.read_buffer_bound(width, height, bands)?;
                bytes = bytes.max(file.saturating_add(per_pixel * width * height));
            }
        }
        Ok(bytes)
    }

    /// Do some work for each of some windows, and `keep` the results in their order.
    fn for_each_window<T: Send>(
        &self,
        wanted: &[Wanted<'_>],
        [workers, results]: [usize; 2],
        cancel: &AtomicBool,
        work: impl Fn(usize) -> Result<T> + Sync,
        mut keep: impl FnMut(T) -> Result<()>,
    ) -> Result<()> {
        let _scan = Scan::new(self);
        let mut run = |windows: Range<usize>| -> Result<()> {
            for first in windows.clone().step_by(results) {
                let count = results.min(windows.end - first);
                let done = parallel::map_indexed(workers, count, cancel, |i| work(first + i))?;
                done.into_iter().try_for_each(&mut keep)?;
            }
            Ok(())
        };
        if self.requests == 0 {
            return run(0..wanted.len());
        }
        let download = |first: usize| self.download(&wanted[first..], DOWNLOADED_BYTES, cancel);
        in_waves(wanted.len(), download, |windows, _downloads| run(windows))
    }

    /// How many threads can put tiles together, and how many results they can have, if that should
    /// not use much more than `max_bytes`.
    fn workers(
        &self,
        threads: usize,
        bands: &[usize],
        accumulators: usize,
        options: &Options,
        max_bytes: usize,
    ) -> Result<[usize; 2]> {
        let result = (Acc::retained_bytes(options)?).saturating_mul(accumulators);
        let widths = self
            .layers(bands)
            .map(|layer| layer.scalar_type.byte_width() + 1);
        let tile = self.tile[0] * self.tile[1] * widths.sum::<usize>();
        let worker = tile
            .saturating_add(result)
            .saturating_add(Acc::transient_bytes(options));
        let workers = (max_bytes / worker.max(1)).clamp(1, threads.clamp(1, parallel::MAX_THREADS));
        let results = (max_bytes / result.max(1)).clamp(4 * workers, MOST_RESULTS.max(4 * workers));
        Ok([workers, results])
    }
}

impl WindowSource for MosaicSource {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        Some(&self.raw_metadata)
    }

    fn max_read_bands(&self) -> usize {
        self.max_bands[0]
    }

    fn max_raw_read_bands(&self) -> usize {
        self.max_bands[1]
    }

    /// Check the files that were read. The others can change, because nobody has seen them.
    fn verify_immutable(&self) -> Result<()> {
        self.for_each(self.read_files(), File::check)
    }

    /// The files are checked when they are [read](MosaicSource::read), except for those whose last
    /// query has failed.
    fn verify_before_query(&self) -> Result<()> {
        self.for_each(self.read_files(), |file| file.source.verify_before_query())
    }

    fn verify_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        for part in self.parts_of(Wanted { window, bands }, &[]) {
            self.read(part.file, |source| {
                source.verify_window(part.window, bands, cancel)
            })?;
        }
        Ok(())
    }

    fn begin_query_budget(&self) -> Result<()> {
        let mut files = self.files.iter();
        files.try_for_each(|file| file.source.begin_query_budget())
    }

    /// Files take part in the verified query when they are read.
    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        self.verify_immutable()?;
        let mut verified = lock(&self.verified);
        ensure!(verified.is_none(), "source already has a verified query");
        *verified = Some(renew);
        Ok(())
    }

    fn end_verified_query(&self) -> Result<()> {
        let verified = lock(&self.verified).take();
        ensure!(verified.is_some(), "source has no verified query");
        self.for_each(self.files.iter(), |file| {
            file.is_read.store(false, Ordering::Release);
            if std::mem::take(&mut *lock(&file.is_verified)) {
                file.source.end_verified_query()?;
            }
            Ok(())
        })
    }

    fn requests_at_once(&self) -> usize {
        self.requests
    }

    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        if self.requests == 0 {
            return Ok(Ahead::nothing_for(wanted.len()));
        }
        let (mut all, mut enough_for) = (0usize, 0);
        for part in wanted {
            // Nobody knows yet how small they are.
            let widths = self
                .layers(part.bands)
                .map(|layer| layer.scalar_type.byte_width());
            let bytes = part.window[2] * part.window[3] * widths.sum::<usize>();
            all = all.saturating_add(bytes);
            if enough_for > 0 && all > max_bytes {
                break;
            }
            enough_for += 1;
        }
        let files = self.by_file(wanted[..enough_for].iter().copied());
        let files: Vec<(usize, Vec<Wanted<'_>>)> = files
            .into_iter()
            .filter(|(file, _)| self.files[*file].source.requests_at_once() > 0)
            .collect();
        let downloads = at_once(&self.waiting, files.len(), cancel, |i, _| {
            let (file, wanted) = &files[i];
            let (mut wanted, mut bytes, mut held) = (&wanted[..], 0, Held::new());
            while !wanted.is_empty() {
                let ahead =
                    self.read(*file, |source| source.download(wanted, max_bytes, cancel))?;
                bytes += ahead.bytes;
                held.extend(ahead.held);
                wanted = &wanted[ahead.enough_for.clamp(1, wanted.len())..];
            }
            Ok((bytes, held))
        })?;
        Ok(Ahead {
            enough_for,
            bytes: downloads.iter().map(|(bytes, _)| bytes).sum(),
            held: downloads.into_iter().flat_map(|(_, held)| held).collect(),
        })
    }

    fn access_layout(&self) -> Value {
        json!({
            "reader": "skarve_mosaic_source",
            "tiled": true,
            "tile_size": self.tile,
            "shard_count": self.files.len(),
            "lossless_raw_capable": true,
        })
    }

    fn diagnostics(&self) -> Value {
        const COUNTED: [&str; 7] = [
            "requests",
            "head_requests",
            "get_requests",
            "failed_requests",
            "retries",
            "received_bytes",
            "accepted_bytes",
        ];
        let mut remote = Value::Null;
        if self.requests > 0 {
            let mut counts = [0; COUNTED.len()];
            for file in &self.files {
                let of_file = &file.source.diagnostics()["remote"];
                for (count, name) in counts.iter_mut().zip(COUNTED) {
                    *count += of_file[name].as_u64().unwrap_or(0);
                }
            }
            remote = COUNTED
                .into_iter()
                .zip(counts)
                .map(|(name, count)| (name.to_owned(), json!(count)))
                .collect();
        }
        json!({
            "kind": "virtual_mosaic",
            "reader": "skarve_mosaic_source",
            "shard_count": self.files.len(),
            "remote": remote,
            "adapter_retained_capacity_bytes": self.retained_bytes,
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        self.retained_bytes
    }

    fn read_buffer_bound(&self, width: usize, height: usize, bands: &[usize]) -> Result<usize> {
        // The values with their mask are there twice for one band at a time.
        self.buffers([width, height], bands, (bands.len() + 1) * 9)
    }

    fn raw_read_buffer_bound(&self, width: usize, height: usize, bands: &[usize]) -> Result<usize> {
        ensure!(
            bands.iter().all(|&band| band < self.metadata.bands.len()),
            "band index out of range"
        );
        let widths = self
            .layers(bands)
            .map(|layer| layer.scalar_type.byte_width() + 1);
        self.buffers([width, height], bands, widths.sum())
    }

    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if self.requests == 0 || bands.is_empty() {
            return Ok(());
        }
        let wanted = windows.iter().map(|&window| Wanted { window, bands });
        for (file, wanted) in self.by_file(wanted) {
            check_cancel(cancel)?;
            let windows: Vec<[usize; 4]> = wanted.iter().map(|part| part.window).collect();
            self.read(file, |source| {
                source.prepare_windows(&windows, bands, max_bytes, cancel)
            })?;
        }
        Ok(())
    }

    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        check_cancel(cancel)?;
        let window = [x, y, width, height];
        self.admit(window, bands, self.max_bands[1])?;
        ensure!(
            self.raw_read_buffer_bound(width, height, bands)? <= max_bytes,
            "raw window exceeds memory budget"
        );
        let limits = Limits {
            bytes: max_bytes,
            cancel,
        };
        let wanted = Wanted { window, bands };
        let (canvas, metrics) = self.painted(wanted, self.layers(bands), limits)?;
        let bands = canvas.into_bands();
        let bands = bands
            .map(|(samples_le, mask)| RawBandWindow { samples_le, mask })
            .collect();
        Ok((
            RawWindow {
                width,
                height,
                bands,
            },
            metrics,
        ))
    }

    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        check_cancel(cancel)?;
        let window = [x, y, width, height];
        self.admit(window, bands, self.max_bands[0])?;
        ensure!(
            self.read_buffer_bound(width, height, bands)? <= max_bytes,
            "window exceeds output memory budget"
        );
        let limits = Limits {
            bytes: max_bytes,
            cancel,
        };
        let layers = bands.iter().map(|_| VALUES);
        let (canvas, metrics) = self.painted(Wanted { window, bands }, layers, limits)?;
        let band = |((samples, mask), &band): ((Vec<u8>, Vec<u8>), &usize)| {
            let pixels = samples.as_chunks::<8>().0.iter().zip(&mask);
            let pixels = pixels.map(|(&value, &mask)| {
                let value = f64::from_le_bytes(value);
                let is_there = mask != 0 && value.is_finite();
                (if is_there { value } else { 0. }, is_there)
            });
            let (values, valid) = pixels.unzip();
            Band {
                values,
                valid,
                unit: self.metadata.bands[band].unit.clone(),
            }
        };
        let raster = Raster {
            grid: self.metadata.grid.shifted_window(x, y, width, height),
            bands: canvas.into_bands().zip(bands).map(band).collect(),
            source_id: self.metadata.source_id.clone(),
        };
        Ok((raster, metrics))
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.tile[0], self.tile[1]))
    }

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        let window = self.tile_window(tile_x, tile_y)?;
        let wanted = Wanted { window, bands };
        self.scan_native_tile(tile_y, tile_x, wanted, &[], max_bytes, cancel, visitor)
    }

    fn scan_chunks(&self) -> Chunks {
        self.chunks
    }

    fn begin_scan(&self) {
        self.files.iter().for_each(|file| file.source.begin_scan());
    }

    fn end_scan(&self) {
        self.files.iter().for_each(|file| file.source.end_scan());
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        check_cancel(cancel)?;
        let window = self.tile_window(tile_x, tile_y)?;
        self.admit(wanted.window, wanted.bands, self.max_bands[1])?;
        let ends = |[x, y, width, height]: [usize; 4]| [x, y, x + width, y + height];
        let ([x0, y0, x1, y1], [tile_x0, tile_y0, tile_x1, tile_y1]) =
            (ends(wanted.window), ends(window));
        ensure!(
            tile_x0 <= x0 && tile_y0 <= y0 && x1 <= tile_x1 && y1 <= tile_y1,
            "the wanted pixels are not in the tile"
        );
        let limits = Limits {
            bytes: max_bytes,
            cancel,
        };
        self.visit(window, wanted, nodata, limits, visitor)
            .map(Some)
    }

    fn reduce_native_tiles(
        &self,
        tasks: &[NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &Options,
        max_bytes: usize,
        _cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<NativeTileReduction>> {
        check_cancel(cancel)?;
        let mut read_bands = bands.to_vec();
        let weights = weight_band.map(|band| {
            let place = bands.iter().position(|&other| other == band);
            place.unwrap_or_else(|| {
                read_bands.push(band);
                bands.len()
            })
        });
        let mut jobs = Vec::with_capacity(tasks.len());
        for task in tasks {
            let mut pixels = Bounds::NOTHING;
            pixels.add(&task.spans, &task.cells, [task.x, task.y]);
            if !pixels.is_empty() {
                let window = [task.x, task.y, task.width, task.height];
                self.admit(window, &read_bands, self.max_bands[1])?;
                jobs.push((task, window, pixels.window()));
            }
        }
        let wanted: Vec<Wanted<'_>> = (jobs.iter())
            .map(|&(_, _, window)| Wanted {
                window,
                bands: &read_bands,
            })
            .collect();
        let recipe = Recipe::new(options);
        let workers = self.workers(threads, &read_bands, bands.len(), options, max_bytes)?;
        let limits = Limits {
            bytes: max_bytes,
            cancel,
        };
        let work = |i: usize| {
            let (task, window, pixels) = jobs[i];
            if self.places.within(pixels).is_empty() {
                return Ok(None);
            }
            let started = Instant::now();
            let mut found: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
            let (mut bytes, mut reducing) = (0, 0.);
            let metrics = self.visit(window, wanted[i], &[], limits, &mut |views| {
                let started = Instant::now();
                let weights = weights.map(|place| &views[place]);
                for (found, view) in found.iter_mut().zip(views) {
                    reduce_typed_tile_into(found, view, &task.spans, &task.cells, weights, cancel)?;
                }
                let widths = views.iter().map(|view| view.scalar_type.byte_width());
                bytes = pixels[2] * pixels[3] * widths.sum::<usize>();
                reducing = started.elapsed().as_secs_f64() * 1000.;
                Ok(())
            })?;
            let reading = started.elapsed().as_secs_f64() * 1000. - reducing;
            Ok(Some((found, metrics, bytes, [reading, reducing])))
        };
        let mut all = NativeTileReduction::empty(&recipe, bands.len());
        self.for_each_window(&wanted, workers, cancel, work, |tile| {
            let Some((found, metrics, bytes, [reading, reducing])) = tile else {
                return Ok(());
            };
            for (all, found) in all.accumulators.iter_mut().zip(found) {
                all.merge_acc(found)?;
            }
            all.tiles_read += 1;
            all.cache_misses += 1;
            all.decoded_bytes += bytes as u64;
            all.raster_io_calls += metrics.raster_io_calls;
            all.read_decode_ms += reading;
            all.aggregation_ms += reducing;
            all.max_tile_resident_bytes = all.max_tile_resident_bytes.max(bytes);
            Ok(())
        })?;
        Ok(Some(all))
    }

    fn reduce_native_batch_tiles(
        &self,
        tiles: &[NativeBatchTile<'_>],
        bands: &[usize],
        band_offset: usize,
        options: &Options,
        max_bytes: usize,
        threads: usize,
        accumulators: &mut [Vec<Acc>],
        cancel: &AtomicBool,
    ) -> Result<Option<NativeBatchReduction>> {
        check_cancel(cancel)?;
        let mut all = NativeBatchReduction::default();
        if tiles.is_empty() || bands.is_empty() {
            return Ok(Some(all));
        }
        // Parts of the same tile are read together.
        type Group<'a, 'b> = (Vec<&'a NativeBatchTile<'b>>, [usize; 4], Bounds);
        let mut groups: BTreeMap<(usize, usize), Group<'_, '_>> = BTreeMap::new();
        for tile in tiles {
            let window = self.tile_window(tile.phys_tile_x, tile.phys_tile_y)?;
            let (group, _, pixels) = groups
                .entry((tile.phys_tile_y, tile.phys_tile_x))
                .or_insert_with(|| (Vec::new(), window, Bounds::NOTHING));
            group.push(tile);
            for zone in &tile.selections {
                let place = [window[0] + tile.local_x, window[1] + tile.local_y];
                pixels.add(zone.spans, zone.cells, place);
                let pixels = zone.spans.iter().map(|span| span.end - span.start);
                let pixels = pixels.sum::<usize>() + zone.cells.len();
                all.raw_band_cell_visits += pixels as u64 * bands.len() as u64;
            }
        }
        let groups = groups.into_values().filter(|group| !group.2.is_empty());
        let groups: Vec<Group<'_, '_>> = groups.collect();
        let wanted: Vec<Wanted<'_>> = (groups.iter())
            .map(|(_, _, pixels)| Wanted {
                window: pixels.window(),
                bands,
            })
            .collect();
        for wanted in &wanted {
            self.admit(wanted.window, bands, self.max_bands[1])?;
        }
        let zones = |(group, ..): &Group<'_, '_>| {
            let zones = group.iter().map(|tile| tile.selections.len());
            zones.sum::<usize>()
        };
        let most = groups.iter().map(zones).max().unwrap_or(1) * bands.len();
        let workers = self.workers(threads, bands, most, options, max_bytes)?;
        let (recipe, limits) = (
            Recipe::new(options),
            Limits {
                bytes: max_bytes,
                cancel,
            },
        );
        let work = |i: usize| {
            let (mut found, mut reducing) = (Vec::new(), 0.);
            if self.places.within(wanted[i].window).is_empty() {
                return Ok((found, ReadMetrics::default(), [0.; 2]));
            }
            let (group, window, _) = &groups[i];
            let started = Instant::now();
            let metrics = self.visit(*window, wanted[i], &[], limits, &mut |views| {
                let started = Instant::now();
                for (band, view) in views.iter().enumerate() {
                    for tile in group {
                        let at = [tile.local_y, tile.local_x];
                        for zone in &tile.selections {
                            let (mut acc, spans) = (Acc::new(&recipe), zone.spans);
                            reduce_typed_tile_into_offset(
                                &mut acc, view, spans, zone.cells, at[0], at[1], None, cancel,
                            )?;
                            found.push((zone.zone, band, acc));
                        }
                    }
                }
                reducing = started.elapsed().as_secs_f64() * 1000.;
                Ok(())
            })?;
            let reading = started.elapsed().as_secs_f64() * 1000. - reducing;
            Ok((found, metrics, [reading, reducing]))
        };
        self.for_each_window(&wanted, workers, cancel, work, |tile| {
            let (found, metrics, [reading, reducing]) = tile;
            for (zone, band, acc) in found {
                accumulators[zone][band_offset + band].merge_acc(acc)?;
            }
            all.raster_io_calls += metrics.raster_io_calls;
            all.read_decode_ms += reading;
            all.reduction_ms += reducing;
            Ok(())
        })?;
        Ok(Some(all))
    }
}
