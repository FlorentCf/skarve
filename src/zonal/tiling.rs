//! How a raster is divided for a query: into tiles, which are read as a whole, and into square
//! blocks of tiles, which one worker handles at a time.
use super::TILE_BYTES;
use crate::{
    coverage::{Bounds, Scratch, Zone},
    source::{RawScalarType, SharedSource, Wanted, read_checked_window},
    typed_reduce::{TypedBandView, raster_views},
};
use anyhow::Result;
use std::sync::atomic::AtomicBool;

/// A query over one place should still give all cores something to do.
const BLOCKS_PER_QUERY: u64 = 64;
/// Tiles of a source that has none of its own are about this high and wide.
const TILE_EDGE: usize = 512;

/// Position of a tile on a curve that visits every square block of 2, 4, 8, ... tiles as a whole.
pub(super) fn tile_key(x: usize, y: usize) -> u64 {
    fn spread(v: usize) -> u64 {
        let mut v = v as u64 & 0xffff_ffff;
        v = (v | v << 16) & 0x0000_ffff_0000_ffff;
        v = (v | v << 8) & 0x00ff_00ff_00ff_00ff;
        v = (v | v << 4) & 0x0f0f_0f0f_0f0f_0f0f;
        v = (v | v << 2) & 0x3333_3333_3333_3333;
        (v | v << 1) & 0x5555_5555_5555_5555
    }
    spread(x) | spread(y) << 1
}

/// Column and row of the tile at a position on the curve.
pub(super) fn tile_at(key: u64) -> (usize, usize) {
    fn gather(v: u64) -> usize {
        let mut v = v & 0x5555_5555_5555_5555;
        v = (v | v >> 1) & 0x3333_3333_3333_3333;
        v = (v | v >> 2) & 0x0f0f_0f0f_0f0f_0f0f;
        v = (v | v >> 4) & 0x00ff_00ff_00ff_00ff;
        v = (v | v >> 8) & 0x0000_ffff_0000_ffff;
        (v | v >> 16) as usize & 0xffff_ffff
    }
    (gather(key), gather(key >> 1))
}

/// The tiles and blocks of a raster.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Tiling {
    /// Columns and rows of the raster.
    size: [usize; 2],
    /// Columns and rows of a tile.
    pub tile: [usize; 2],
    /// A block is `1 << shift` tiles high and wide.
    pub shift: u32,
    /// Whether these are the tiles in which the source is stored.
    native: bool,
}

impl Tiling {
    pub fn new(source: &SharedSource) -> Self {
        let meta = source.metadata();
        let size = [meta.grid.width, meta.grid.height];
        let (tile, native) = match source.scan_tile_grid() {
            Some((width, height)) if width > 0 && height > 0 => ([width, height], true),
            _ => {
                let (width, height) = meta.bands.first().map_or((0, 0), |b| b.block_size);
                let several = |block: usize, size: usize| {
                    let block = block.clamp(1, size);
                    (block * (TILE_EDGE / block).max(1)).min(size)
                };
                ([several(width, size[0]), several(height, size[1])], false)
            }
        };
        Self {
            size,
            tile,
            shift: 0,
            native,
        }
    }

    pub fn from_grid_and_tile(size: [usize; 2], tile: [usize; 2]) -> Self {
        let tile = [
            tile[0].clamp(1, size[0].max(1)),
            tile[1].clamp(1, size[1].max(1)),
        ];
        Self {
            size,
            tile,
            shift: 0,
            native: false,
        }
    }

    pub fn for_source(mut self, source: &SharedSource) -> Self {
        self.native = source
            .scan_tile_grid()
            .is_some_and(|(w, h)| [w, h] == self.tile);
        self
    }

    /// Choose the size of the blocks for zones whose windows have this many pixels in total. A
    /// block has up to `most` pixels, or one tile.
    ///
    /// Results do not depend on it, because tiles are always merged in the same order.
    pub fn with_blocks_for(mut self, pixels: u64, most: u64) -> Self {
        let wanted = (pixels / BLOCKS_PER_QUERY).min(most);
        self.shift = 0;
        while self.shift < 32 {
            let next = self.shift + 1;
            let [width, height] = [0, 1].map(|i| (self.tile[i] << next).min(self.size[i]) as u64);
            let whole = (self.tile[0] << self.shift) >= self.size[0]
                && (self.tile[1] << self.shift) >= self.size[1];
            if whole || width * height > wanted {
                break;
            }
            self.shift = next;
        }
        self
    }

    /// Columns and rows of a block.
    pub fn block(&self) -> [usize; 2] {
        self.tile.map(|edge| edge << self.shift)
    }

    /// Column and row of the block at a position on the curve through all blocks.
    pub fn block_at(&self, key: u64) -> [usize; 2] {
        tile_at(key).into()
    }

    /// Column and row of the block that holds a tile.
    pub fn block_of(&self, tile: u64) -> [usize; 2] {
        self.block_at(tile >> (2 * self.shift))
    }

    /// Whether a window reaches over more than one block.
    pub fn divides(&self, [x0, y0, x1, y1]: [usize; 4]) -> bool {
        let [width, height] = self.block();
        x0 / width != (x1 - 1) / width || y0 / height != (y1 - 1) / height
    }

    /// Number of tiles in a window.
    pub fn tiles(&self, [x0, y0, x1, y1]: [usize; 4]) -> u64 {
        let [width, height] = self.tile;
        let across = (x1 - 1) / width - x0 / width + 1;
        (across * ((y1 - 1) / height - y0 / height + 1)) as u64
    }

    /// The blocks that a zone can touch, in the order of the curve.
    pub fn blocks_of(&self, zone: &Zone, scratch: &mut Scratch) -> Vec<u64> {
        let mut blocks = Vec::new();
        zone.blocks(self.block(), scratch, |row, columns| {
            blocks.extend(columns.map(|column| tile_key(column, row)));
        });
        blocks.sort_unstable();
        blocks
    }

    /// The part `[x0, y0, x1, y1]` of a window that lies in the block at a column and row of
    /// blocks.
    pub fn in_block(&self, window: [usize; 4], [bx, by]: [usize; 2]) -> [usize; 4] {
        let [width, height] = self.block();
        [
            window[0].max(bx * width),
            window[1].max(by * height),
            window[2].min((bx + 1) * width),
            window[3].min((by + 1) * height),
        ]
    }

    /// Bytes of a tile of one band.
    pub fn tile_bytes(&self, source: &SharedSource) -> usize {
        let bands = &source.metadata().bands;
        let bytes = |name| RawScalarType::from_gdal_name(name).map_or(8, |t| t.byte_width());
        let widest = bands.iter().map(|b| bytes(&b.data_type)).max();
        self.tile[0] * self.tile[1] * widest.unwrap_or(8)
    }

    /// How many bands [`read`](Self::read) can take, if it should not use much more than `bytes`.
    pub fn bands_at_once(&self, source: &SharedSource, bytes: usize) -> usize {
        let (bands, size) = if self.native {
            let chunks = source.scan_chunks();
            (chunks.bands, chunks.bytes)
        } else {
            (1, self.tile[0] * self.tile[1] * 9)
        };
        let most = (bytes / size.max(1)).clamp(1, source.max_read_bands());
        most.saturating_mul(bands)
    }

    /// Raster window `[x, y, width, height]` and tile-relative `[col, row]` origin of the views
    /// produced by [`Self::read`] when `tight` is set.
    pub fn read_window(&self, tile: u64, part: Bounds, tight: bool) -> ([usize; 4], [usize; 2]) {
        let (tx, ty) = tile_at(tile);
        if self.native || !tight || part.is_empty() {
            return (self.window((tx, ty)), [0, 0]);
        }
        let [x, y, width, height] = part.window();
        (
            [tx * self.tile[0] + x, ty * self.tile[1] + y, width, height],
            [x, y],
        )
    }

    /// Raster window that should be prefetched for a subsequent [`Self::read`] with the same `tight`.
    pub fn prefetch_window(&self, tile: u64, part: Bounds, tight: bool) -> [usize; 4] {
        if self.native || tight {
            self.part(tile, part)
        } else {
            self.window(tile_at(tile))
        }
    }

    /// Read one tile and pass the wanted bands to `visit`. Only the pixels in a part of the tile
    /// have to be right, and those with one of the values in `nodata` are missing.
    ///
    /// When `tight` is `true` and the tiling is not native to `source`, reads only the tight `part`
    /// sub-window returned by [`Self::read_window`].
    #[allow(clippy::too_many_arguments)]
    pub fn read(
        &self,
        source: &SharedSource,
        tile: u64,
        part: Bounds,
        tight: bool,
        bands: &[usize],
        nodata: &[f64],
        cancel: &AtomicBool,
        visit: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<()> {
        let (tx, ty) = tile_at(tile);
        let window = self.part(tile, part);
        let wanted = Wanted { window, bands };
        if self.native
            && source
                .scan_native_tile(ty, tx, wanted, nodata, TILE_BYTES, cancel, visit)?
                .is_some()
        {
            return Ok(());
        }
        let (window, _) = self.read_window(tile, part, tight);
        if !self.native
            && source
                .scan_native_window(
                    Wanted { window, bands },
                    TILE_BYTES,
                    cancel,
                    &mut crate::typed_reduce::hiding(nodata, visit),
                )?
                .is_some()
        {
            return Ok(());
        }
        let (mut raster, _) =
            read_checked_window(source, Wanted { window, bands }, TILE_BYTES, cancel)?;
        visit(&raster_views(
            &mut raster,
            source.metadata(),
            bands,
            nodata,
        )?)
    }

    /// Column, row, width and height of what is read if a part of a tile is needed.
    pub fn part(&self, tile: u64, part: Bounds) -> [usize; 4] {
        let (tx, ty) = tile_at(tile);
        if part.is_empty() {
            return self.window((tx, ty));
        }
        let [x, y, width, height] = part.window();
        [tx * self.tile[0] + x, ty * self.tile[1] + y, width, height]
    }

    /// Column, row, width and height of a tile.
    pub fn window(&self, (tx, ty): (usize, usize)) -> [usize; 4] {
        let (x, y) = (tx * self.tile[0], ty * self.tile[1]);
        [
            x,
            y,
            self.tile[0].min(self.size[0] - x),
            self.tile[1].min(self.size[1] - y),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_follow_square_blocks() {
        let order: Vec<_> = (0..8).map(tile_at).collect();
        assert_eq!(
            order,
            [
                (0, 0),
                (1, 0),
                (0, 1),
                (1, 1),
                (2, 0),
                (3, 0),
                (2, 1),
                (3, 1)
            ]
        );
        for (x, y) in [
            (0, 0),
            (1, 2),
            (77, 1025),
            (9_999_999, 12),
            (3, 4_294_967_295),
        ] {
            let key = tile_key(x, y);
            assert_eq!(tile_at(key), (x, y));
            for shift in 0..12 {
                assert_eq!(key >> (2 * shift), tile_key(x >> shift, y >> shift));
            }
        }
    }

    #[test]
    fn blocks_fit_the_work() {
        let tiling = |size: [usize; 2], tile: [usize; 2], pixels| {
            Tiling {
                size,
                tile,
                shift: 0,
                native: true,
            }
            .with_blocks_for(pixels, 1 << 22)
            .block()
        };
        // A small query is divided into single tiles, a large one into blocks of 4 million pixels.
        assert_eq!(tiling([60_000; 2], [256; 2], 1_000_000), [256; 2]);
        assert_eq!(tiling([60_000; 2], [256; 2], u64::MAX), [2048; 2]);
        assert_eq!(tiling([60_000; 2], [4096; 2], u64::MAX), [4096; 2]);
        // Strips: whole rows.
        assert_eq!(tiling([60_000, 9_000], [60_000, 1], u64::MAX)[1], 64);
        // Never much larger than the raster.
        assert_eq!(tiling([300, 300], [256; 2], u64::MAX), [512; 2]);
    }
}
