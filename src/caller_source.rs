//! Rasters that the calling program reads, such as files that another library can open, or arrays
//! that are computed when they are needed. Skarve asks for one block after the other.
use crate::{
    memory_source::{scalar_type_gdal_name, validate_memory_grid},
    model::{Grid, Raster, check_cancel},
    shared_chunks::{ChunkKey, LARGE_CHUNK_BYTES, MAX_CHUNK_BYTES, SharedChunks, part_rows},
    source::{
        BandMetadata, Chunks, MAX_BANDS, RasterMetadata, RawBandMetadata, RawBandWindow,
        RawRasterMetadata, RawScalarType, RawWindow, ReadMetrics, Wanted, WindowSource,
        nodata_as_stored, source_window_overhead,
    },
    typed_reduce::{TypedBandView, hiding},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    ffi::{CStr, c_char, c_void},
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Instant,
};

/// Small blocks are read together until they have about this many bytes.
const READ_BYTES: usize = 2 << 20;
/// How high and wide they get.
const READ_EDGE: usize = 512;
/// Space for the reason why a block cannot be read.
const REASON_BYTES: usize = 1024;

/// A part of a raster, and where the program writes its values. All values of the first row of the
/// first band come first, then those of the next row.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkarveBlock {
    /// First column and row, counted from 0.
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
    /// First band, counted from 0.
    pub band: usize,
    pub bands: usize,
    /// Memory for `bands * height * width` values of the type of these bands.
    pub values: *mut c_void,
    /// Memory for as many bytes, which are 0 for missing values. Only [`MASKED`] uses it.
    pub valid: *mut u8,
    /// Memory for the reason if the block cannot be read, as text that ends with a 0.
    pub reason: *mut c_char,
    pub reason_bytes: usize,
}

/// Reads a block. Returns [`FILLED`] or [`MASKED`]. Anything else means that it failed.
pub type ReadBlock = unsafe extern "C" fn(context: *mut c_void, block: *const SkarveBlock) -> i32;
/// `values` is filled.
pub const FILLED: i32 = 1;
/// `values` and `valid` are filled.
pub const MASKED: i32 = 2;

/// What the program says about its raster.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Description {
    width: usize,
    height: usize,
    transform: [f64; 6],
    crs: String,
    bands: Vec<BandDescription>,
    /// Columns, rows and bands of the blocks in which the raster is stored.
    #[serde(default = "no_blocks")]
    block: [usize; 3],
}

/// The program can read any part of the raster as well as any other.
fn no_blocks() -> [usize; 3] {
    [1, 1, 1]
}

fn one() -> f64 {
    1.0
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BandDescription {
    data_type: RawScalarType,
    nodata: Option<f64>,
    #[serde(default = "one")]
    scale: f64,
    #[serde(default)]
    offset: f64,
    unit: Option<String>,
    #[serde(default)]
    description: String,
}

pub struct CallerSource {
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    /// Columns, rows and bands that are read together.
    block: [usize; 3],
    /// The most memory for a block and its mask.
    block_bytes: usize,
    /// Rows of a tile. Large blocks are used in parts.
    rows: usize,
    blocks: SharedChunks,
    read: ReadBlock,
    context: *mut c_void,
}

// SAFETY: whoever makes a source promises that `read` can be called from any thread.
unsafe impl Send for CallerSource {}
unsafe impl Sync for CallerSource {}

/// Some bands of a block, and the mask behind them if there is one.
struct Block {
    bands: Range<usize>,
    data: Arc<Vec<u8>>,
}

impl CallerSource {
    /// # Safety
    /// Until the source is dropped, `read` must be a function that can be called with `context`
    /// from several threads at the same time, and that writes nothing but the memory of the block.
    pub unsafe fn new(
        description: Description,
        read: ReadBlock,
        context: *mut c_void,
    ) -> Result<Self> {
        ensure!(
            cfg!(target_endian = "little"),
            "big-endian computers are not supported"
        );
        static COUNT: AtomicU64 = AtomicU64::new(0);
        let grid = Grid {
            width: description.width,
            height: description.height,
            transform: description.transform,
            crs: description.crs,
        };
        validate_memory_grid(&grid, true)?;
        let bands = description.bands;
        ensure!(
            (1..=MAX_BANDS).contains(&bands.len()),
            "a raster has 1 to {MAX_BANDS} bands"
        );
        for band in &bands {
            ensure!(
                band.scale.is_finite() && band.offset.is_finite(),
                "scale and offset must be finite"
            );
        }
        let together = description.block[2].clamp(1, bands.len());
        ensure!(
            bands.chunks(together).all(|group| {
                let mut types = group.iter().map(|band| band.data_type);
                types.all(|t| t == group[0].data_type)
            }),
            "bands of the same block must have the same data type"
        );
        let widest = bands.iter().map(|band| band.data_type.byte_width()).max();
        let widest = widest.unwrap_or(8);
        let block = block_to_read(
            [grid.width, grid.height],
            description.block,
            together,
            widest,
        );
        let block_bytes = block.iter().product::<usize>() * (widest + 1);
        let rows = if block_bytes > LARGE_CHUNK_BYTES {
            part_rows(block[0], block[1], block[1] >= grid.height)
        } else {
            block[1]
        };
        let number = COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            metadata: RasterMetadata {
                bands: (bands.iter())
                    .map(|band| BandMetadata {
                        data_type: scalar_type_gdal_name(band.data_type).to_owned(),
                        nodata: band.nodata.map(|v| nodata_as_stored(v, band.data_type)),
                        scale: band.scale,
                        offset: band.offset,
                        unit: band.unit.clone(),
                        block_size: (block[0], block[1]),
                    })
                    .collect(),
                source_id: format!("caller:{number}"),
                grid,
            },
            raw_metadata: RawRasterMetadata {
                source_band_count: bands.len(),
                bands: (bands.into_iter().enumerate())
                    .map(|(index, band)| RawBandMetadata {
                        scalar_type: band.data_type,
                        nodata_f64_bits: band
                            .nodata
                            .map(|v| nodata_as_stored(v, band.data_type).to_bits()),
                        scale_f64_bits: band.scale.to_bits(),
                        offset_f64_bits: band.offset.to_bits(),
                        unit: band.unit,
                        mask_flags: 0,
                        original_band_index: index,
                        description: band.description,
                    })
                    .collect(),
                pixel_convention: "area".into(),
                source_overview: None,
            },
            block,
            block_bytes,
            rows,
            blocks: SharedChunks::default(),
            read,
            context,
        })
    }

    fn data_type(&self, band: usize) -> RawScalarType {
        self.raw_metadata.bands[band].scalar_type
    }

    /// First column and row of a block, and its size.
    fn window(&self, [column, row]: [usize; 2]) -> [usize; 4] {
        let grid = &self.metadata.grid;
        let (x, y) = (column * self.block[0], row * self.block[1]);
        let (width, height) = (self.block[0], self.block[1]);
        [x, y, width.min(grid.width - x), height.min(grid.height - y)]
    }

    /// Get the block at a column and row of blocks, for bands that are read together.
    fn block_at(
        &self,
        place: [usize; 2],
        bands: Range<usize>,
        cancel: &AtomicBool,
    ) -> Result<(Block, bool)> {
        let [x, y, width, height] = self.window(place);
        let values = bands.len() * height * width;
        let value_bytes = values * self.data_type(bands.start).byte_width();
        let key: ChunkKey = [
            bands.start * (MAX_BANDS + 1) + bands.len(),
            place[1],
            place[0],
        ];
        let read = || {
            check_cancel(cancel)?;
            let mut data = vec![0; value_bytes + values];
            let (numbers, valid) = data.split_at_mut(value_bytes);
            ensure!(
                numbers.as_ptr().align_offset(8) == 0,
                "the memory for a block is not aligned"
            );
            let mut reason = [0u8; REASON_BYTES];
            let block = SkarveBlock {
                x,
                y,
                width,
                height,
                band: bands.start,
                bands: bands.len(),
                values: numbers.as_mut_ptr().cast(),
                valid: valid.as_mut_ptr(),
                reason: reason.as_mut_ptr().cast(),
                reason_bytes: REASON_BYTES - 1,
            };
            // SAFETY: the caller of `new` promised that this works, and the memory is large enough.
            let answer = unsafe { (self.read)(self.context, &block) };
            check_cancel(cancel)?;
            match answer {
                MASKED if valid.contains(&0) => {}
                MASKED | FILLED => data.truncate(value_bytes),
                _ => {
                    let reason = CStr::from_bytes_until_nul(&reason).unwrap_or_default();
                    let reason = reason.to_string_lossy();
                    bail!("the raster cannot be read: {reason}")
                }
            }
            Ok(Arc::new(data))
        };
        // Blocks at the edge of the raster are smaller, but also used in parts.
        let (data, is_new) = if self.blocks.are_shared(self.block_bytes) {
            self.blocks.get(key, value_bytes + values, cancel, read)?
        } else {
            (read()?, true)
        };
        Ok((Block { bands, data }, is_new))
    }

    /// Get the blocks at one place that hold all of these bands. Returns how many were read.
    fn blocks_at(
        &self,
        place: [usize; 2],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<(Vec<Block>, usize)> {
        let mut blocks: Vec<Block> = Vec::new();
        let mut count = 0;
        for &band in bands {
            ensure!(band < self.metadata.bands.len(), "band index out of range");
            if blocks.iter().any(|block| block.bands.contains(&band)) {
                continue;
            }
            // Only the bands that are needed, but those between them as well.
            let group = band / self.block[2];
            let same = bands.iter().filter(|&&b| b / self.block[2] == group);
            let (first, last) = same.fold((band, band), |(a, b), &c| (a.min(c), b.max(c)));
            let (block, is_new) = self.block_at(place, first..last + 1, cancel)?;
            count += usize::from(is_new);
            blocks.push(block);
        }
        Ok((blocks, count))
    }

    /// Some rows of a band in the blocks at one place.
    fn view<'a>(
        &self,
        blocks: &'a [Block],
        band: usize,
        [width, height]: [usize; 2],
        rows: Range<usize>,
    ) -> Result<TypedBandView<'a>> {
        let block = blocks.iter().find(|block| block.bands.contains(&band));
        let block = block.context("a band was not read")?;
        let meta = &self.metadata.bands[band];
        let (data_type, pixels) = (self.data_type(band), width * height);
        let size = data_type.byte_width();
        let first = (band - block.bands.start) * pixels + rows.start * width;
        let part = first..first + rows.len() * width;
        let masks = block.bands.len() * pixels * size;
        let mask = (block.data.len() > masks).then(|| &block.data[masks..][part.clone()]);
        Ok(TypedBandView {
            samples_le: &block.data[part.start * size..part.end * size],
            mask: mask.filter(|mask| mask.contains(&0)),
            width,
            height: rows.len(),
            scalar_type: data_type,
            pixel_stride_bytes: size,
            band_offset_bytes: 0,
            nodata: meta.nodata,
            scale: meta.scale,
            offset: meta.offset,
        })
    }
}

/// Columns, rows and bands to read together: whole blocks if possible, and several small ones.
fn block_to_read(
    [width, height]: [usize; 2],
    stored: [usize; 3],
    bands: usize,
    bytes: usize,
) -> [usize; 3] {
    let wanted = (READ_BYTES / (bands * bytes)).max(1);
    let several = |block: usize, size: usize, wanted: usize| {
        let block = block.clamp(1, size);
        (block * (wanted / block).max(1)).min(size)
    };
    let columns = several(stored[0], width, wanted.isqrt().min(READ_EDGE));
    let rows = several(stored[1], height, (wanted / columns).min(READ_EDGE));
    // One value takes one more byte for the mask.
    let most = MAX_CHUNK_BYTES / (bytes + 1);
    let columns = columns.min(most);
    let rows = rows.min((most / columns).max(1));
    [columns, rows, bands.min((most / columns / rows).max(1))]
}

impl WindowSource for CallerSource {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        Some(&self.raw_metadata)
    }

    /// The program is responsible for that.
    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }

    fn max_read_bands(&self) -> usize {
        64
    }

    fn scan_chunks(&self) -> Chunks {
        Chunks {
            bands: self.block[2],
            bytes: self.block_bytes,
        }
    }

    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        Some((self.block[0], self.rows))
    }

    fn begin_scan(&self) {
        self.blocks.begin_query();
    }

    fn end_scan(&self) {
        self.blocks.end_query();
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        wanted: Wanted<'_>,
        nodata: &[f64],
        _max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let bands = wanted.bands;
        let grid = &self.metadata.grid;
        let y = tile_y * self.rows;
        ensure!(
            tile_x * self.block[0] < grid.width && y < grid.height,
            "a tile lies outside of the raster"
        );
        let started = Instant::now();
        let place = [tile_x, y / self.block[1]];
        let (blocks, count) = self.blocks_at(place, bands, cancel)?;
        let read_decode_ms = started.elapsed().as_secs_f64() * 1e3;
        let [_, top, width, height] = self.window(place);
        let rows = y - top..(y - top + self.rows).min(height);
        let views = bands
            .iter()
            .map(|&band| self.view(&blocks, band, [width, height], rows.clone()))
            .collect::<Result<Vec<_>>>()?;
        hiding(nodata, visitor)(&views)?;
        Ok(Some(ReadMetrics {
            read_decode_ms,
            raster_io_calls: count,
            ..Default::default()
        }))
    }

    fn raw_read_buffer_bound(&self, w: usize, h: usize, bands: &[usize]) -> Result<usize> {
        let values = w.checked_mul(h).context("window size overflow")?;
        // The blocks at one place, and the window.
        let groups: BTreeSet<_> = bands.iter().map(|band| band / self.block[2]).collect();
        let mut total = source_window_overhead(bands.len()) + groups.len() * self.block_bytes;
        for &band in bands {
            ensure!(band < self.metadata.bands.len(), "band index out of range");
            let bytes = values.checked_mul(self.data_type(band).byte_width() + 1);
            total = bytes
                .and_then(|n| n.checked_add(total))
                .context("window size overflow")?;
        }
        Ok(total)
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
        let grid = &self.metadata.grid;
        let fits = |start: usize, count: usize, size: usize| {
            count > 0 && start.checked_add(count).is_some_and(|end| end <= size)
        };
        ensure!(
            fits(x, width, grid.width) && fits(y, height, grid.height),
            "a window lies outside of the raster"
        );
        ensure!(
            self.raw_read_buffer_bound(width, height, bands)? <= max_bytes,
            "a window needs more memory than allowed"
        );
        let started = Instant::now();
        let mut found: Vec<RawBandWindow> = bands
            .iter()
            .map(|&band| RawBandWindow {
                samples_le: vec![0; width * height * self.data_type(band).byte_width()],
                mask: vec![255; width * height],
            })
            .collect();
        let mut raster_io_calls = 0;
        for row in y / self.block[1]..=(y + height - 1) / self.block[1] {
            for column in x / self.block[0]..=(x + width - 1) / self.block[0] {
                let place = [column, row];
                let (blocks, count) = self.blocks_at(place, bands, cancel)?;
                raster_io_calls += count;
                let [left, top, columns, rows] = self.window(place);
                let (from, to) = (x.max(left), (x + width).min(left + columns));
                for (&band, found) in bands.iter().zip(&mut found) {
                    let view = self.view(&blocks, band, [columns, rows], 0..rows)?;
                    let size = view.pixel_stride_bytes;
                    for y_here in y.max(top)..(y + height).min(top + rows) {
                        let source = (y_here - top) * columns + from - left;
                        let source = source..source + to - from;
                        let target = (y_here - y) * width + from - x;
                        let target = target..target + to - from;
                        found.samples_le[target.start * size..target.end * size].copy_from_slice(
                            &view.samples_le[source.start * size..][..source.len() * size],
                        );
                        if let Some(mask) = view.mask {
                            found.mask[target].copy_from_slice(&mask[source]);
                        }
                    }
                }
            }
        }
        let window = RawWindow {
            width,
            height,
            bands: found,
        };
        let metrics = ReadMetrics {
            read_decode_ms: started.elapsed().as_secs_f64() * 1e3,
            raster_io_calls,
            ..Default::default()
        };
        Ok((window, metrics))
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
        let (raw, metrics) = self
            .read_raw_selected_window_cancellable(x, y, width, height, bands, max_bytes, cancel)?;
        let meta = (&self.raw_metadata, &self.metadata);
        let raster = raw.normalize(meta.0, meta.1, x, y, bands, max_bytes, cancel)?;
        Ok((raster, metrics))
    }

    fn access_layout(&self) -> Value {
        json!({
            "reader": "caller",
            "tiled": true,
            "tile_size": [self.block[0], self.block[1]],
        })
    }

    fn diagnostics(&self) -> Value {
        json!({ "kind": "caller", "reader": "caller" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// A program that has a raster in which every value says where it is.
    struct Program {
        types: Vec<RawScalarType>,
        /// Says for a band, column and row whether there is a value.
        is_there: fn(usize, usize, usize) -> bool,
        /// Blocks that were asked for: first column and row, width, height, first band, bands.
        asked: Mutex<Vec<[usize; 6]>>,
        /// Fail with this reason after so many blocks.
        failure: Option<(usize, &'static [u8])>,
    }

    fn number(band: usize, column: usize, row: usize) -> f64 {
        ((band * 41 + column * 3 + row * 7) % 101) as f64
    }

    unsafe extern "C" fn read(context: *mut c_void, block: *const SkarveBlock) -> i32 {
        let (program, block) = unsafe { (&*context.cast::<Program>(), &*block) };
        let mut asked = program.asked.lock().unwrap();
        if let Some((count, reason)) = program.failure
            && asked.len() == count
        {
            assert!(reason.len() <= block.reason_bytes);
            unsafe {
                block
                    .reason
                    .cast::<u8>()
                    .copy_from(reason.as_ptr(), reason.len())
            };
            return 0;
        }
        asked.push([
            block.x,
            block.y,
            block.width,
            block.height,
            block.band,
            block.bands,
        ]);
        let (mut i, mut all) = (0, true);
        for band in block.band..block.band + block.bands {
            for row in block.y..block.y + block.height {
                for column in block.x..block.x + block.width {
                    let value = number(band, column, row);
                    let to = block.values;
                    unsafe {
                        match program.types[band] {
                            RawScalarType::Byte => to.cast::<u8>().add(i).write(value as u8),
                            RawScalarType::Int8 => to.cast::<i8>().add(i).write(value as i8),
                            RawScalarType::UInt16 => to.cast::<u16>().add(i).write(value as u16),
                            RawScalarType::Int16 => to.cast::<i16>().add(i).write(value as i16),
                            RawScalarType::UInt32 => to.cast::<u32>().add(i).write(value as u32),
                            RawScalarType::Int32 => to.cast::<i32>().add(i).write(value as i32),
                            RawScalarType::Float32 => to.cast::<f32>().add(i).write(value as f32),
                            RawScalarType::Float64 => to.cast::<f64>().add(i).write(value),
                        }
                        let is_there = (program.is_there)(band, column, row);
                        block.valid.add(i).write(is_there.into());
                        all &= is_there;
                    }
                    i += 1;
                }
            }
        }
        if all { FILLED } else { MASKED }
    }

    impl Program {
        fn new(types: &[RawScalarType]) -> Self {
            Self {
                types: types.to_vec(),
                is_there: |_, _, _| true,
                asked: Mutex::default(),
                failure: None,
            }
        }

        /// The raster, with a scale of 2 and an offset of 1. The value 5 marks missing pixels.
        fn open(&self, [width, height]: [usize; 2], block: [usize; 3]) -> CallerSource {
            let bands: Vec<_> = (self.types.iter())
                .map(|kind| json!({"data_type": kind, "nodata": 5, "scale": 2, "offset": 1}))
                .collect();
            let description = json!({
                "width": width, "height": height, "transform": [0, 1, 0, 0, 0, -1],
                "crs": "LOCAL", "bands": bands, "block": block,
            });
            let description = serde_json::from_value(description).unwrap();
            let context = std::ptr::from_ref(self).cast_mut().cast();
            unsafe { CallerSource::new(description, read, context) }.unwrap()
        }

        fn asked(&self) -> Vec<[usize; 6]> {
            std::mem::take(&mut self.asked.lock().unwrap())
        }

        fn expected(&self, band: usize, column: usize, row: usize) -> Option<f64> {
            let value = number(band, column, row);
            ((self.is_there)(band, column, row) && value != 5.0).then_some(value * 2.0 + 1.0)
        }
    }

    const LIVE: AtomicBool = AtomicBool::new(false);

    const SIZE: [usize; 2] = [641, 377];

    #[test]
    fn tiles_and_windows_have_the_values_of_the_program() {
        use RawScalarType::*;
        let kinds = [Byte, Int8, UInt16, Int16, UInt32, Int32, Float32, Float64];
        let masks: [fn(usize, usize, usize) -> bool; 3] = [
            |_, _, _| true,
            |_, column, row| (column / 9 + row / 7) % 3 > 0,
            |band, column, row| band != 1 && column + row != 40,
        ];
        let mut cases = vec![(vec![Byte, Float32, Int16], [32, 32, 1], masks[1])];
        for (kind, mask) in kinds.into_iter().zip(masks.into_iter().cycle()) {
            cases.push((vec![kind; 5], [16, 16, 1], mask));
        }
        for block in [[600, 1, 1], [97, 50, 5], [640, 300, 3], [1, 1, 1]] {
            cases.extend(masks.map(|mask| (vec![Float64; 5], block, mask)));
        }
        let mut in_parts = 0;
        for (types, block, is_there) in cases {
            let program = Program {
                is_there,
                ..Program::new(&types)
            };
            let source = program.open(SIZE, block);
            in_parts += usize::from(source.rows < source.block[1]);
            let bands: Vec<usize> = (0..types.len()).rev().step_by(2).collect();
            check_tiles(&program, &source, &bands);
            check_windows(&program, &source, &bands);
        }
        assert!(in_parts > 0);
    }

    fn scan(
        source: &CallerSource,
        [x, y]: [usize; 2],
        bands: &[usize],
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        let grid = &source.metadata().grid;
        let window = [0, 0, grid.width, grid.height];
        let wanted = Wanted { window, bands };
        source.scan_native_tile(y, x, wanted, &[], usize::MAX, cancel, visitor)
    }

    fn check_tiles(program: &Program, source: &CallerSource, bands: &[usize]) {
        let (width, height) = source.scan_tile_grid().unwrap();
        source.begin_scan();
        for y in 0..SIZE[1].div_ceil(height) {
            for x in 0..SIZE[0].div_ceil(width) {
                let mut visit = |views: &[TypedBandView<'_>]| {
                    assert_eq!(views.len(), bands.len());
                    for (view, &band) in views.iter().zip(bands) {
                        assert_eq!(view.width, width.min(SIZE[0] - x * width));
                        assert_eq!(view.height, height.min(SIZE[1] - y * height));
                        for row in 0..view.height {
                            for column in 0..view.width {
                                let (value, is_there) = view.sample_normalized(row, column);
                                let place = [x * width + column, y * height + row];
                                let expected = program.expected(band, place[0], place[1]);
                                assert_eq!(is_there.then_some(value), expected, "{band} {place:?}");
                            }
                        }
                    }
                    Ok(())
                };
                let read = scan(source, [x, y], bands, &LIVE, &mut visit);
                assert!(read.unwrap().is_some());
            }
        }
        source.end_scan();

        // Each block was asked for once, with the bands that are needed and those between them.
        let together = source.block[2];
        let groups = bands.chunk_by(|a, b| a / together == b / together);
        let wanted = groups.map(|group| group[0].abs_diff(group[group.len() - 1]) + 1);
        let asked = program.asked();
        let values: usize = asked.iter().map(|b| b[2] * b[3] * b[5]).sum();
        assert_eq!(values, SIZE[0] * SIZE[1] * wanted.sum::<usize>());
    }

    fn check_windows(program: &Program, source: &CallerSource, bands: &[usize]) {
        for [x, y, width, height] in [[0, 0, 641, 377], [640, 376, 1, 1], [90, 45, 300, 111]] {
            let bound = source.raw_read_buffer_bound(width, height, bands).unwrap();
            let read = |bytes| {
                source.read_selected_window_cancellable(x, y, width, height, bands, bytes, &LIVE)
            };
            assert!(read(bound - 1).is_err());
            let (raster, _) = read(bound * 20).unwrap();
            for (found, &band) in raster.bands.iter().zip(bands) {
                for at in 0..width * height {
                    let expected = program.expected(band, x + at % width, y + at / width);
                    assert_eq!(found.valid[at].then(|| found.values[at]), expected);
                }
            }
        }
        for [x, y, width, height] in [
            [641, 0, 1, 1],
            [0, 377, 1, 1],
            [600, 0, 42, 1],
            [0, 0, 0, 5],
        ] {
            let read = source.read_raw_selected_window_cancellable(
                x,
                y,
                width,
                height,
                bands,
                usize::MAX,
                &LIVE,
            );
            assert!(read.is_err());
        }
    }

    #[test]
    fn blocks_are_neither_too_small_nor_too_large() {
        for size in [[1, 1], [7, 100_000], [30_000, 20_000], [1_000_000, 3]] {
            for stored in [
                [1, 1, 1],
                [256, 256, 1],
                [30_000, 1, 3],
                [30_000, 20_000, 64],
                [100, 7, 8],
            ] {
                for bytes in [1, 2, 8] {
                    let bands = stored[2];
                    let [columns, rows, together] = block_to_read(size, stored, bands, bytes);
                    let what = format!("{size:?} {stored:?} {bytes}: {columns} {rows} {together}");
                    assert!((1..=size[0]).contains(&columns), "{what}");
                    assert!((1..=size[1]).contains(&rows), "{what}");
                    assert!((1..=bands).contains(&together), "{what}");
                    let total = columns * rows * together;
                    assert!(total * (bytes + 1) <= MAX_CHUNK_BYTES, "{what}");
                    // Whole blocks, unless they are too large.
                    let whole = [size[0].min(stored[0]), size[1].min(stored[1])];
                    if whole[0] * whole[1] * bands * (bytes + 1) <= MAX_CHUNK_BYTES {
                        assert!(columns == size[0] || columns % stored[0] == 0, "{what}");
                        assert!(rows == size[1] || rows % stored[1] == 0, "{what}");
                        assert_eq!(together, bands, "{what}");
                    }
                    // Small ones are read together, but not too many.
                    if columns < size[0] && rows < size[1] {
                        let edge = READ_EDGE / 2;
                        assert!(
                            total * bytes >= READ_BYTES / 4 || columns.min(rows) >= edge,
                            "{what}"
                        );
                    }
                    let stored = stored[0].min(size[0]) * stored[1].min(size[1]);
                    assert!(
                        total * bytes <= (stored * bands * bytes).max(READ_BYTES),
                        "{what}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_reason_of_a_failure_is_told() {
        static LONG: [u8; REASON_BYTES - 1] = [b'x'; REASON_BYTES - 1];
        for reason in [&b"no such file"[..], b"", "b\u{e2}d".as_bytes(), &LONG] {
            let program = Program {
                failure: Some((2, reason)),
                ..Program::new(&[RawScalarType::Int16])
            };
            let source = program.open([4000, 4000], [512, 512, 1]);
            source.begin_scan();
            let read = |x| scan(&source, [x, 0], &[0], &LIVE, &mut |_: &[_]| Ok(()));
            assert!(read(0).is_ok() && read(1).is_ok());
            let expected = format!(
                "the raster cannot be read: {}",
                std::str::from_utf8(reason).unwrap()
            );
            assert_eq!(read(2).err().unwrap().to_string(), expected);
            source.end_scan();
        }
        // Nothing is asked for after the query was stopped.
        let program = Program::new(&[RawScalarType::Int16]);
        let source = program.open([4000, 4000], [512, 512, 1]);
        let stopped = AtomicBool::new(true);
        let read = scan(&source, [0, 0], &[0], &stopped, &mut |_: &[_]| Ok(()));
        assert!(read.is_err() && program.asked().is_empty());
    }

    #[test]
    fn descriptions_that_make_no_sense_are_refused() {
        let program = Program::new(&[RawScalarType::Byte]);
        let good = json!({
            "width": 10, "height": 10, "transform": [0, 1, 0, 0, 0, -1], "crs": "LOCAL",
            "bands": [{"data_type": "byte"}, {"data_type": "byte"}],
        });
        let open = |change: Value| {
            let mut description = good.clone();
            for (key, value) in change.as_object().unwrap() {
                description[key] = value.clone();
            }
            let description = serde_json::from_value(description)?;
            let context = std::ptr::from_ref(&program).cast_mut().cast();
            unsafe { CallerSource::new(description, read, context) }
        };
        assert!(open(json!({})).is_ok());
        for bad in [
            json!({"width": 0}),
            json!({"transform": [0, 0, 0, 0, 0, -1]}),
            json!({"transform": [0, 1, 0, 0, 0]}),
            json!({"crs": ""}),
            json!({"bands": []}),
            json!({"bands": [{"data_type": "complex"}]}),
            json!({"bands": [{"data_type": "byte", "scale": null}]}),
            json!({"block": [16, 16, 2], "bands": [{"data_type": "byte"}, {"data_type": "int16"}]}),
            json!({"colour": 1}),
        ] {
            assert!(open(bad.clone()).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_program_can_give_its_raster_through_the_c_interface() {
        let program = Program::new(&[RawScalarType::Float32]);
        let context = std::ptr::from_ref(&program).cast_mut().cast();
        let description = json!({
            "width": 100, "height": 50, "transform": [0, 1, 0, 0, 0, -1], "crs": "LOCAL",
            "bands": [{"data_type": "float32"}],
        });
        let text = |value: &str| std::ffi::CString::new(value).unwrap();
        let [id, description] = [text("mine"), text(&description.to_string())];
        let answer = |json: *mut c_char| {
            let answer = unsafe { CStr::from_ptr(json) }.to_str().unwrap();
            let answer: Value = serde_json::from_str(answer).unwrap();
            unsafe { crate::re_free_string(json) };
            answer
        };
        let handle = crate::re_new();
        let register = |id, description, read| {
            answer(unsafe { crate::re_register_reader(handle, id, description, read, context) })
        };
        let none = std::ptr::null();
        for bad in [
            register(none, description.as_ptr(), Some(read)),
            register(id.as_ptr(), none, Some(read)),
            register(id.as_ptr(), description.as_ptr(), None),
            register(id.as_ptr(), id.as_ptr(), Some(read)),
        ] {
            assert_eq!(bad["ok"], false, "{bad}");
        }
        let good = register(id.as_ptr(), description.as_ptr(), Some(read));
        assert_eq!(good["ok"], true, "{good}");
        let again = register(id.as_ptr(), description.as_ptr(), Some(read));
        assert_eq!(again["ok"], false, "{again}");

        let ring = [[10, -20], [20, -20], [20, -10], [10, -10], [10, -20]];
        let query = text(
            &json!({
                "op": "measure_source", "source": "mine", "crs": "LOCAL", "statistics": ["sum"],
                "geometry": {"type": "Polygon", "coordinates": [ring]},
            })
            .to_string(),
        );
        let answer = answer(unsafe { crate::re_call(handle, query.as_ptr()) });
        let expected: f64 = (10..20)
            .flat_map(|row| (10..20).map(move |column| number(0, column, row)))
            .sum();
        assert_eq!(
            answer["result"]["bands"][0]["fractional_sum"], expected,
            "{answer}"
        );
        unsafe { crate::re_drop(handle) };
    }
}
