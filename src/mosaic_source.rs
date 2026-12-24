//! Multi-file virtual native-grid mosaic `WindowSource` (`MosaicSource`).
//!
//! Combines up to 4,096 phase-aligned native-grid raster shards (local or remote
//! GeoTIFFs, COGs, SKVs, or in-memory rasters) into a single virtual north-up
//! native grid without implicit resampling or coordinate reprojection.
use crate::{
    aggregate::{Acc, Options, Recipe},
    coverage::{Cell, Span},
    downloads::at_once,
    model::{Band, Grid, Raster, check_cancel},
    parallel::{self, Permits},
    source::{
        Ahead, BandMetadata, Chunks, Held, MAX_BANDS, NativeBatchReduction, NativeBatchSelection,
        NativeBatchTile, NativeTileReduction, NativeTileTask, RasterMetadata, RawBandMetadata,
        RawBandWindow, RawRasterMetadata, RawScalarType, RawWindow, ReadMetrics, SharedSource,
        Wanted, WindowSource, source_window_overhead,
    },
    typed_reduce::{TypedBandView, reduce_typed_tile_into, reduce_typed_tile_into_offset},
};
use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

/// Virtual physical tile edge exposed by [`MosaicSource`].
pub const MOSAIC_TILE_EDGE: usize = 256;
/// Maximum number of shards admitted in a single [`MosaicSource`].
pub const MAX_MOSAIC_SHARDS: usize = 4096;

const PIXEL_VECTOR_REL_TOL: f64 = 1e-12;
const PHASE_ALIGNMENT_TOL_PIXELS: f64 = 1e-7;
const MAX_VIRTUAL_DIMENSION: usize = 10_000_000;
const MAX_SPATIAL_BIN_ENTRIES: usize = 131_072;
const COMPOSITE_WAVE_CAP: usize = 16;

static ZERO_MASK_TILE: [u8; MOSAIC_TILE_EDGE * MOSAIC_TILE_EDGE] =
    [0u8; MOSAIC_TILE_EDGE * MOSAIC_TILE_EDGE];
static ZERO_SAMPLE_TILE: [u8; MOSAIC_TILE_EDGE * MOSAIC_TILE_EDGE * 8] =
    [0u8; MOSAIC_TILE_EDGE * MOSAIC_TILE_EDGE * 8];

/// Integer pixel placement `[x0, y0, x1, y1]` of one shard inside the virtual mosaic grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ShardPlacement {
    pub shard_index: usize,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}

impl ShardPlacement {
    #[inline]
    pub fn width(&self) -> usize {
        self.x1 - self.x0
    }

    #[inline]
    pub fn height(&self) -> usize {
        self.y1 - self.y0
    }

    #[inline]
    fn intersects(&self, wx0: usize, wy0: usize, wx1: usize, wy1: usize) -> bool {
        self.x0 < wx1 && self.x1 > wx0 && self.y0 < wy1 && self.y1 > wy0
    }

    #[inline]
    fn contains(&self, wx0: usize, wy0: usize, wx1: usize, wy1: usize) -> bool {
        self.x0 <= wx0 && wx1 <= self.x1 && self.y0 <= wy0 && wy1 <= self.y1
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BandCompatKey {
    scalar_type: RawScalarType,
    nodata_f64_bits: Option<u64>,
    scale_f64_bits: u64,
    offset_f64_bits: u64,
    unit: Option<String>,
}

fn extract_band_keys(shard: &dyn WindowSource, shard_idx: usize) -> Result<Vec<BandCompatKey>> {
    let meta = shard.metadata();
    if let Some(raw) = shard.raw_metadata() {
        ensure!(
            raw.bands.len() == meta.bands.len(),
            "mosaic shard {shard_idx} raw_metadata band count {} differs from metadata band count {}",
            raw.bands.len(),
            meta.bands.len()
        );
        return Ok(raw
            .bands
            .iter()
            .map(|b| BandCompatKey {
                scalar_type: b.scalar_type,
                nodata_f64_bits: b.nodata_f64_bits,
                scale_f64_bits: b.scale_f64_bits,
                offset_f64_bits: b.offset_f64_bits,
                unit: b.unit.clone(),
            })
            .collect());
    }
    meta.bands
        .iter()
        .map(|b| {
            Ok(BandCompatKey {
                scalar_type: RawScalarType::from_gdal_name(&b.data_type).with_context(|| {
                    format!(
                        "mosaic shard {shard_idx} has unsupported band data_type {:?}",
                        b.data_type
                    )
                })?,
                nodata_f64_bits: b.nodata.map(f64::to_bits),
                scale_f64_bits: b.scale.to_bits(),
                offset_f64_bits: b.offset.to_bits(),
                unit: b.unit.clone(),
            })
        })
        .collect()
}

enum WindowRouting {
    /// Zero shards overlap this virtual window (all-masked nodata gap, zero I/O).
    Empty,
    /// The highest-priority overlapping shard wholly contains this virtual window.
    Single(usize),
    /// Multiple shards (or a single partially covering shard + nodata gap) overlap in priority order.
    Composite(Vec<usize>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TaskPlan {
    Empty,
    SingleAligned {
        shard_idx: usize,
        shard_ty: usize,
        shard_tx: usize,
        sub_y: usize,
        sub_x: usize,
    },
    Composite,
}

/// Seamless multi-shard virtual native-grid [`WindowSource`].
pub struct MosaicSource {
    metadata: RasterMetadata,
    raw_metadata: Option<RawRasterMetadata>,
    shards: Vec<Box<SharedSource>>,
    placements: Vec<ShardPlacement>,
    bin_edge: usize,
    spatial_bins: HashMap<(usize, usize), Vec<u16>>,
    max_read_band_cap: usize,
    max_raw_read_band_cap: usize,
    retained_bytes: usize,
    /// How many requests all shards together send at the same time.
    requests: usize,
    /// For threads that wait for the servers of several shards.
    waiting: Permits,
}

impl MosaicSource {
    /// Construct a validated virtual native-grid [`MosaicSource`] from `1..=4096` compatible shards.
    pub fn new(shards: Vec<Box<SharedSource>>) -> Result<Self> {
        Self::new_cancellable(shards, &AtomicBool::new(false))
    }

    /// Cancellable constructor for [`MosaicSource`].
    pub fn new_cancellable(
        mut shards: Vec<Box<SharedSource>>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        ensure!(
            (1..=MAX_MOSAIC_SHARDS).contains(&shards.len()),
            "mosaic requires 1..={MAX_MOSAIC_SHARDS} shards"
        );
        let requests = shards.iter().map(|shard| shard.requests_at_once()).max();
        let requests = requests.unwrap_or(0);
        let permits = Arc::new(Permits::new(requests));
        for shard in &mut shards {
            shard.share_requests(&permits);
        }

        let ref_meta = shards[0].metadata().clone();
        ref_meta.grid.validate()?;
        let band_count = ref_meta.bands.len();
        ensure!(
            (1..=MAX_BANDS).contains(&band_count),
            "mosaic requires 1..={MAX_BANDS} bands"
        );
        let ref_keys = extract_band_keys(shards[0].as_ref(), 0)?;
        let dx0 = ref_meta.grid.transform[1];
        let dy0 = ref_meta.grid.transform[5];
        ensure!(
            ref_meta.grid.transform[2] == 0.0
                && ref_meta.grid.transform[4] == 0.0
                && dx0 > 0.0
                && dy0 < 0.0,
            "only north-up affine grids supported"
        );

        let all_have_raw = shards.iter().all(|s| s.raw_metadata().is_some());
        let ref_pixel_convention = shards[0].raw_metadata().map(|r| r.pixel_convention.clone());

        let mut min_x0 = f64::INFINITY;
        let mut max_y0 = f64::NEG_INFINITY;
        let mut max_read_band_cap = 64usize;
        let mut max_raw_read_band_cap = 64usize;
        let mut retained_bytes: usize = 65_536 + shards.len() * 128;

        for (i, shard) in shards.iter().enumerate() {
            check_cancel(cancel)?;
            let meta = shard.metadata();
            meta.grid.validate()?;
            ensure!(
                meta.grid.crs == ref_meta.grid.crs,
                "mosaic shard {i} CRS {:?} does not match shard 0 CRS {:?}; reprojection is not implicit",
                meta.grid.crs,
                ref_meta.grid.crs
            );
            ensure!(
                meta.bands.len() == band_count,
                "mosaic shard {i} band count {} does not match shard 0 band count {band_count}",
                meta.bands.len()
            );
            ensure!(
                meta.grid.transform[2] == 0.0
                    && meta.grid.transform[4] == 0.0
                    && meta.grid.transform[1] > 0.0
                    && meta.grid.transform[5] < 0.0,
                "only north-up affine grids supported"
            );
            ensure!(
                (meta.grid.transform[1] - dx0).abs() <= PIXEL_VECTOR_REL_TOL * dx0.abs()
                    && (meta.grid.transform[5] - dy0).abs() <= PIXEL_VECTOR_REL_TOL * dy0.abs(),
                "mosaic shard {i} pixel resolution ({}, {}) differs from shard 0 ({dx0}, {dy0}); resampling is not implicit",
                meta.grid.transform[1],
                meta.grid.transform[5]
            );

            let keys = extract_band_keys(shard.as_ref(), i)?;
            for (bi, (k, rk)) in keys.iter().zip(&ref_keys).enumerate() {
                ensure!(
                    k == rk,
                    "mosaic shard {i} band {bi} metadata (scalar_type/nodata/scale/offset/unit) differs from shard 0"
                );
            }
            if all_have_raw {
                let raw = shard.raw_metadata().expect("checked all_have_raw");
                ensure!(
                    Some(&raw.pixel_convention) == ref_pixel_convention.as_ref(),
                    "mosaic shard {i} pixel_convention {:?} differs from shard 0",
                    raw.pixel_convention
                );
            }

            min_x0 = min_x0.min(meta.grid.transform[0]);
            max_y0 = max_y0.max(meta.grid.transform[3]);
            max_read_band_cap = max_read_band_cap.min(shard.max_read_bands());
            max_raw_read_band_cap = max_raw_read_band_cap.min(shard.max_raw_read_bands());
            retained_bytes = retained_bytes.saturating_add(shard.retained_memory_bound());
        }

        ensure!(
            min_x0.is_finite() && max_y0.is_finite(),
            "nonfinite mosaic virtual origin"
        );
        max_read_band_cap = max_read_band_cap.clamp(20, 64);
        max_raw_read_band_cap = max_raw_read_band_cap.clamp(20, 64);

        let mut placements = Vec::with_capacity(shards.len());
        let mut global_width = 0usize;
        let mut global_height = 0usize;

        for (i, shard) in shards.iter().enumerate() {
            let g = &shard.metadata().grid;
            let fx = (g.transform[0] - min_x0) / dx0;
            let fy = (max_y0 - g.transform[3]) / (-dy0);
            if !fx.is_finite() || !fy.is_finite() {
                bail!(
                    "mosaic shards are not phase-aligned to a common native pixel grid; resampling is not implicit"
                );
            }
            let rx = fx.round();
            let ry = fy.round();
            if fx < -PHASE_ALIGNMENT_TOL_PIXELS
                || fy < -PHASE_ALIGNMENT_TOL_PIXELS
                || (fx - rx).abs() > PHASE_ALIGNMENT_TOL_PIXELS
                || (fy - ry).abs() > PHASE_ALIGNMENT_TOL_PIXELS
            {
                bail!(
                    "mosaic shards are not phase-aligned to a common native pixel grid; resampling is not implicit"
                );
            }
            ensure!(
                rx >= 0.0
                    && ry >= 0.0
                    && rx <= MAX_VIRTUAL_DIMENSION as f64
                    && ry <= MAX_VIRTUAL_DIMENSION as f64,
                "mosaic virtual grid dimension budget exceeded"
            );
            let x0 = rx as usize;
            let y0 = ry as usize;
            let x1 = x0
                .checked_add(g.width)
                .context("mosaic virtual grid width overflow")?;
            let y1 = y0
                .checked_add(g.height)
                .context("mosaic virtual grid height overflow")?;
            ensure!(
                x1 <= MAX_VIRTUAL_DIMENSION && y1 <= MAX_VIRTUAL_DIMENSION,
                "mosaic virtual grid dimension budget exceeded"
            );
            global_width = global_width.max(x1);
            global_height = global_height.max(y1);
            placements.push(ShardPlacement {
                shard_index: i,
                x0,
                y0,
                x1,
                y1,
            });
        }

        let virtual_grid = Grid {
            width: global_width,
            height: global_height,
            transform: [min_x0, dx0, 0.0, max_y0, 0.0, dy0],
            crs: ref_meta.grid.crs.clone(),
        };
        virtual_grid.validate()?;

        // Adaptive power-of-two spatial bin index (>= 256) bounded to <= 131,072 entries.
        let mut bin_edge = MOSAIC_TILE_EDGE;
        loop {
            let mut entries = 0usize;
            let mut overflow = false;
            for p in &placements {
                let bx0 = p.x0 / bin_edge;
                let bx1 = (p.x1 - 1) / bin_edge;
                let by0 = p.y0 / bin_edge;
                let by1 = (p.y1 - 1) / bin_edge;
                let count = (bx1 - bx0 + 1).saturating_mul(by1 - by0 + 1);
                entries = entries.saturating_add(count);
                if entries > MAX_SPATIAL_BIN_ENTRIES {
                    overflow = true;
                    break;
                }
            }
            if !overflow || bin_edge >= (1 << 24) {
                break;
            }
            bin_edge *= 2;
        }

        let mut spatial_bins: HashMap<(usize, usize), Vec<u16>> = HashMap::new();
        for p in &placements {
            check_cancel(cancel)?;
            let bx0 = p.x0 / bin_edge;
            let bx1 = (p.x1 - 1) / bin_edge;
            let by0 = p.y0 / bin_edge;
            let by1 = (p.y1 - 1) / bin_edge;
            for by in by0..=by1 {
                for bx in bx0..=bx1 {
                    spatial_bins
                        .entry((by, bx))
                        .or_default()
                        .push(p.shard_index as u16);
                }
            }
        }
        let bin_bytes = spatial_bins
            .values()
            .map(|v| v.capacity() * std::mem::size_of::<u16>() + 48)
            .sum::<usize>();
        retained_bytes = retained_bytes.saturating_add(bin_bytes);

        let bands: Vec<BandMetadata> = ref_meta
            .bands
            .iter()
            .map(|b| BandMetadata {
                data_type: b.data_type.clone(),
                nodata: b.nodata,
                scale: b.scale,
                offset: b.offset,
                unit: b.unit.clone(),
                block_size: (MOSAIC_TILE_EDGE, MOSAIC_TILE_EDGE),
            })
            .collect();

        let mut id_hasher = blake3::Hasher::new();
        id_hasher.update(b"skarve-mosaic-source-v1\0");
        id_hasher.update(&serde_json::to_vec(&virtual_grid)?);
        id_hasher.update(&serde_json::to_vec(&bands)?);
        for (p, shard) in placements.iter().zip(&shards) {
            id_hasher.update(&(p.x0 as u64).to_le_bytes());
            id_hasher.update(&(p.y0 as u64).to_le_bytes());
            id_hasher.update(&(p.x1 as u64).to_le_bytes());
            id_hasher.update(&(p.y1 as u64).to_le_bytes());
            id_hasher.update(shard.metadata().source_id.as_bytes());
            id_hasher.update(&[0u8]);
        }
        let source_id = format!("mosaic-blake3:{}", id_hasher.finalize().to_hex());

        let raw_metadata = if all_have_raw {
            let ref_raw = shards[0].raw_metadata().expect("checked all_have_raw");
            let raw_bands: Vec<RawBandMetadata> = ref_raw
                .bands
                .iter()
                .enumerate()
                .map(|(bi, rb)| RawBandMetadata {
                    scalar_type: rb.scalar_type,
                    nodata_f64_bits: rb.nodata_f64_bits,
                    scale_f64_bits: rb.scale_f64_bits,
                    offset_f64_bits: rb.offset_f64_bits,
                    unit: rb.unit.clone(),
                    mask_flags: 0,
                    original_band_index: bi,
                    description: rb.description.clone(),
                })
                .collect();
            Some(RawRasterMetadata {
                bands: raw_bands,
                pixel_convention: ref_raw.pixel_convention.clone(),
                source_band_count: band_count,
                source_overview: None,
            })
        } else {
            None
        };

        let metadata = RasterMetadata {
            grid: virtual_grid,
            bands,
            source_id,
        };

        Ok(Self {
            metadata,
            raw_metadata,
            shards,
            placements,
            bin_edge,
            spatial_bins,
            max_read_band_cap,
            max_raw_read_band_cap,
            retained_bytes,
            requests,
            waiting: Permits::new(requests),
        })
    }

    /// The shards that a window needs, in the order of their priority, and which window of each.
    fn parts_of(&self, [x, y, width, height]: [usize; 4]) -> Vec<(usize, [usize; 4])> {
        if width == 0 || height == 0 {
            return Vec::new();
        }
        let shards = match self.route_window(x, y, width, height) {
            WindowRouting::Empty => Vec::new(),
            WindowRouting::Single(shard) => vec![shard],
            WindowRouting::Composite(shards) => shards,
        };
        let part = |shard: usize| {
            let p = &self.placements[shard];
            let (x0, y0) = (x.max(p.x0), y.max(p.y0));
            let (x1, y1) = ((x + width).min(p.x1), (y + height).min(p.y1));
            (shard, [x0 - p.x0, y0 - p.y0, x1 - x0, y1 - y0])
        };
        shards.into_iter().map(part).collect()
    }

    /// Do something with each shard. If they are on servers, do it with several at the same time.
    fn each_shard(&self, work: impl Fn(&SharedSource) -> Result<()> + Sync) -> Result<()> {
        if self.requests < 2 {
            return self
                .shards
                .iter()
                .try_for_each(|shard| work(shard.as_ref()));
        }
        let never = AtomicBool::new(false);
        at_once(&self.waiting, self.shards.len(), &never, |i, _| {
            work(self.shards[i].as_ref())
        })?;
        Ok(())
    }

    pub fn shard_count(&self) -> usize {
        self.shards.len()
    }

    pub fn shard_placements(&self) -> &[ShardPlacement] {
        &self.placements
    }

    fn route_window(&self, wx0: usize, wy0: usize, width: usize, height: usize) -> WindowRouting {
        let wx1 = wx0 + width;
        let wy1 = wy0 + height;
        let bx0 = wx0 / self.bin_edge;
        let bx1 = (wx1 - 1) / self.bin_edge;
        let by0 = wy0 / self.bin_edge;
        let by1 = (wy1 - 1) / self.bin_edge;

        // Fast single-bin O(1) path (covers 100% of 256x256 virtual native tiles!).
        if bx0 == bx1 && by0 == by1 {
            let Some(candidates) = self.spatial_bins.get(&(by0, bx0)) else {
                return WindowRouting::Empty;
            };
            let mut active: Vec<usize> = Vec::new();
            for &raw_idx in candidates {
                let s = raw_idx as usize;
                let p = &self.placements[s];
                if !p.intersects(wx0, wy0, wx1, wy1) {
                    continue;
                }
                let full = p.contains(wx0, wy0, wx1, wy1);
                if active.is_empty() && full {
                    return WindowRouting::Single(s);
                }
                active.push(s);
                if full {
                    break;
                }
            }
            return if active.is_empty() {
                WindowRouting::Empty
            } else {
                WindowRouting::Composite(active)
            };
        }

        // Multi-bin window: scan small bin neighborhood or full placement list in priority order.
        let bin_span = (bx1 - bx0 + 1).saturating_mul(by1 - by0 + 1);
        if bin_span <= 16 {
            let mut candidates: Vec<u16> = Vec::new();
            for by in by0..=by1 {
                for bx in bx0..=bx1 {
                    if let Some(list) = self.spatial_bins.get(&(by, bx)) {
                        candidates.extend_from_slice(list);
                    }
                }
            }
            if candidates.is_empty() {
                return WindowRouting::Empty;
            }
            candidates.sort_unstable();
            candidates.dedup();
            let mut active: Vec<usize> = Vec::new();
            for raw_idx in candidates {
                let s = raw_idx as usize;
                let p = &self.placements[s];
                if !p.intersects(wx0, wy0, wx1, wy1) {
                    continue;
                }
                let full = p.contains(wx0, wy0, wx1, wy1);
                if active.is_empty() && full {
                    return WindowRouting::Single(s);
                }
                active.push(s);
                if full {
                    break;
                }
            }
            return if active.is_empty() {
                WindowRouting::Empty
            } else {
                WindowRouting::Composite(active)
            };
        }

        let mut active: Vec<usize> = Vec::new();
        for p in &self.placements {
            if !p.intersects(wx0, wy0, wx1, wy1) {
                continue;
            }
            let full = p.contains(wx0, wy0, wx1, wy1);
            if active.is_empty() && full {
                return WindowRouting::Single(p.shard_index);
            }
            active.push(p.shard_index);
            if full {
                break;
            }
        }
        if active.is_empty() {
            WindowRouting::Empty
        } else {
            WindowRouting::Composite(active)
        }
    }

    /// `scan` says whether the tiles of the shards are those of `scan_native_tile`.
    fn classify_virtual_tile(
        &self,
        scan: bool,
        x0: usize,
        y0: usize,
        tw: usize,
        th: usize,
    ) -> TaskPlan {
        match self.route_window(x0, y0, tw, th) {
            WindowRouting::Empty => TaskPlan::Empty,
            WindowRouting::Single(s) => {
                let p = &self.placements[s];
                let sx = x0 - p.x0;
                let sy = y0 - p.y0;
                let tiles = if scan {
                    self.shards[s].scan_tile_grid()
                } else {
                    self.shards[s].native_tile_grid()
                };
                if let Some((stw, sth)) = tiles {
                    if stw > 0 && sth > 0 {
                        let shard_tx = sx / stw;
                        let shard_ty = sy / sth;
                        if (sx + tw - 1) / stw == shard_tx && (sy + th - 1) / sth == shard_ty {
                            return TaskPlan::SingleAligned {
                                shard_idx: s,
                                shard_ty,
                                shard_tx,
                                sub_y: sy - shard_ty * sth,
                                sub_x: sx - shard_tx * stw,
                            };
                        }
                    }
                }
                TaskPlan::Composite
            }
            WindowRouting::Composite(_) => TaskPlan::Composite,
        }
    }

    fn mosaic_raw_output_bytes(
        raw_meta: &RawRasterMetadata,
        width: usize,
        height: usize,
        indices: &[usize],
    ) -> Result<usize> {
        let cells = width.checked_mul(height).context("window size overflow")?;
        let mut total = source_window_overhead(indices.len())
            .checked_add(cells) // `claimed` priority bitmap
            .context("raw window overhead overflow")?;
        for &bi in indices {
            let per_cell = raw_meta.bands[bi].scalar_type.byte_width() + 1;
            total = total
                .checked_add(
                    cells
                        .checked_mul(per_cell)
                        .context("raw window band byte overflow")?,
                )
                .context("raw window total byte overflow")?;
        }
        Ok(total)
    }

    fn mosaic_norm_output_bytes(width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        let cells = width.checked_mul(height).context("window size overflow")?;
        cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(9))
            .and_then(|n| n.checked_add(cells)) // `claimed` priority bitmap
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .context("normalized window buffer overflow")
    }

    fn shifted_window_grid(&self, x: usize, y: usize, width: usize, height: usize) -> Grid {
        let mut grid = self.metadata.grid.clone();
        grid.width = width;
        grid.height = height;
        grid.transform[0] += x as f64 * self.metadata.grid.transform[1];
        grid.transform[3] += y as f64 * self.metadata.grid.transform[5];
        grid
    }
}

#[inline]
fn all_mask_nonzero(mask: &[u8]) -> bool {
    !mask.contains(&0)
}

impl WindowSource for MosaicSource {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        self.raw_metadata.as_ref()
    }

    fn max_read_bands(&self) -> usize {
        self.max_read_band_cap
    }

    fn max_raw_read_bands(&self) -> usize {
        self.max_raw_read_band_cap
    }

    fn verify_immutable(&self) -> Result<()> {
        self.each_shard(|shard| shard.verify_immutable())
    }

    fn verify_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        for (shard, window) in self.parts_of(window) {
            self.shards[shard].verify_window(window, bands, cancel)?;
        }
        Ok(())
    }

    fn verify_before_query(&self) -> Result<()> {
        self.each_shard(|shard| shard.verify_before_query())
    }

    fn begin_query_budget(&self) -> Result<()> {
        for shard in &self.shards {
            shard.begin_query_budget()?;
        }
        Ok(())
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        self.each_shard(|shard| shard.begin_verified_query(renew))
    }

    fn end_verified_query(&self) -> Result<()> {
        self.each_shard(|shard| shard.end_verified_query())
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
        let bytes_of = |band: usize| {
            let raw = self.raw_metadata.as_ref();
            raw.map_or(8, |raw| raw.bands[band].scalar_type.byte_width())
        };
        let (mut all, mut enough_for) = (0usize, 0);
        let mut by_shard: BTreeMap<usize, Vec<Wanted<'_>>> = BTreeMap::new();
        for part in wanted {
            // Nobody knows yet how small they are.
            let per_pixel: usize = part.bands.iter().map(|&band| bytes_of(band)).sum();
            all = all.saturating_add(part.window[2] * part.window[3] * per_pixel);
            if enough_for > 0 && all > max_bytes {
                break;
            }
            enough_for += 1;
            for (shard, window) in self.parts_of(part.window) {
                if self.shards[shard].requests_at_once() > 0 {
                    let bands = part.bands;
                    by_shard
                        .entry(shard)
                        .or_default()
                        .push(Wanted { window, bands });
                }
            }
        }
        let by_shard: Vec<_> = by_shard.into_iter().collect();
        let downloads = at_once(&self.waiting, by_shard.len(), cancel, |i, _| {
            let (shard, mut wanted) = (&self.shards[by_shard[i].0], &by_shard[i].1[..]);
            let (mut bytes, mut held) = (0, Held::new());
            while !wanted.is_empty() {
                let ahead = shard.download(wanted, max_bytes, cancel)?;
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
            "tile_size": [MOSAIC_TILE_EDGE, MOSAIC_TILE_EDGE],
            "shard_count": self.shards.len(),
            "spatial_bin_edge": self.bin_edge,
            "lossless_raw_capable": self.raw_metadata.is_some(),
        })
    }

    fn diagnostics(&self) -> Value {
        json!({
            "kind": "virtual_mosaic",
            "reader": "skarve_mosaic_source",
            "shard_count": self.shards.len(),
            "adapter_retained_capacity_bytes": self.retained_memory_bound(),
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        self.retained_bytes
    }

    fn read_buffer_bound(&self, width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        ensure!(
            !indices.is_empty()
                && indices.len() <= self.max_read_band_cap
                && indices.iter().all(|&i| i < self.metadata.bands.len()),
            "band index out of range"
        );
        let own = Self::mosaic_norm_output_bytes(width, height, indices)?;
        let mut max_shard = 0usize;
        for (s, p) in self.shards.iter().zip(&self.placements) {
            let sw = width.min(p.width()).max(1);
            let sh = height.min(p.height()).max(1);
            max_shard = max_shard.max(s.read_buffer_bound(sw, sh, indices)?);
        }
        own.checked_add(max_shard)
            .context("mosaic read buffer bound overflow")
    }

    fn raw_read_buffer_bound(
        &self,
        width: usize,
        height: usize,
        indices: &[usize],
    ) -> Result<usize> {
        let Some(raw_meta) = &self.raw_metadata else {
            bail!("mosaic source does not support lossless typed reads");
        };
        ensure!(
            !indices.is_empty()
                && indices.len() <= self.max_raw_read_band_cap
                && indices.iter().all(|&i| i < raw_meta.bands.len()),
            "band index out of range"
        );
        let own = Self::mosaic_raw_output_bytes(raw_meta, width, height, indices)?;
        let mut max_shard = 0usize;
        for (s, p) in self.shards.iter().zip(&self.placements) {
            let sw = width.min(p.width()).max(1);
            let sh = height.min(p.height()).max(1);
            max_shard = max_shard.max(s.raw_read_buffer_bound(sw, sh, indices)?);
        }
        own.checked_add(max_shard)
            .context("mosaic raw read buffer bound overflow")
    }

    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        if windows.is_empty() || bands.is_empty() {
            return Ok(());
        }
        let mut per_shard: BTreeMap<usize, Vec<[usize; 4]>> = BTreeMap::new();
        for (shard, window) in windows.iter().flat_map(|&window| self.parts_of(window)) {
            per_shard.entry(shard).or_default().push(window);
        }
        for (s, shard_wins) in per_shard {
            check_cancel(cancel)?;
            self.shards[s].prepare_windows(&shard_wins, bands, max_bytes, cancel)?;
        }
        Ok(())
    }

    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        check_cancel(cancel)?;
        let Some(raw_meta) = &self.raw_metadata else {
            bail!("mosaic source does not support lossless typed reads");
        };
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|end| end <= self.metadata.grid.width)
                && y.checked_add(height)
                    .is_some_and(|end| end <= self.metadata.grid.height),
            "window lies outside raster"
        );
        ensure!(
            !indices.is_empty()
                && indices.len() <= self.max_raw_read_band_cap
                && indices.iter().all(|&i| i < raw_meta.bands.len()),
            "band index out of range"
        );

        let cells = width.checked_mul(height).context("window size overflow")?;
        let own_bytes = Self::mosaic_raw_output_bytes(raw_meta, width, height, indices)?;

        match self.route_window(x, y, width, height) {
            WindowRouting::Empty => {
                ensure!(own_bytes <= max_bytes, "raw window exceeds memory budget");
                let bands = indices
                    .iter()
                    .map(|&bi| {
                        let bw = raw_meta.bands[bi].scalar_type.byte_width();
                        RawBandWindow {
                            samples_le: vec![0u8; cells * bw],
                            mask: vec![0u8; cells],
                        }
                    })
                    .collect();
                Ok((
                    RawWindow {
                        width,
                        height,
                        bands,
                    },
                    ReadMetrics::default(),
                ))
            }
            WindowRouting::Single(s) => {
                let p = &self.placements[s];
                self.shards[s].read_raw_selected_window_cancellable(
                    x - p.x0,
                    y - p.y0,
                    width,
                    height,
                    indices,
                    max_bytes,
                    cancel,
                )
            }
            WindowRouting::Composite(active) => {
                ensure!(
                    self.raw_read_buffer_bound(width, height, indices)? <= max_bytes,
                    "raw window exceeds memory budget"
                );
                let sub_budget = max_bytes.saturating_sub(own_bytes);
                let mut out_bands: Vec<RawBandWindow> = indices
                    .iter()
                    .map(|&bi| {
                        let bw = raw_meta.bands[bi].scalar_type.byte_width();
                        RawBandWindow {
                            samples_le: vec![0u8; cells * bw],
                            mask: vec![0u8; cells],
                        }
                    })
                    .collect();
                let mut claimed = vec![false; cells];
                let mut claimed_count = 0usize;
                let mut total_metrics = ReadMetrics::default();
                let wx1 = x + width;
                let wy1 = y + height;

                for s in active {
                    if claimed_count == cells {
                        break;
                    }
                    check_cancel(cancel)?;
                    let p = &self.placements[s];
                    let ix0 = x.max(p.x0);
                    let iy0 = y.max(p.y0);
                    let ix1 = wx1.min(p.x1);
                    let iy1 = wy1.min(p.y1);
                    let iw = ix1 - ix0;
                    let ih = iy1 - iy0;

                    let mut has_unclaimed = false;
                    'probe: for r in 0..ih {
                        let row_base = (iy0 - y + r) * width + (ix0 - x);
                        for c in 0..iw {
                            if !claimed[row_base + c] {
                                has_unclaimed = true;
                                break 'probe;
                            }
                        }
                    }
                    if !has_unclaimed {
                        continue;
                    }

                    let (sub_win, m) = self.shards[s].read_raw_selected_window_cancellable(
                        ix0 - p.x0,
                        iy0 - p.y0,
                        iw,
                        ih,
                        indices,
                        sub_budget,
                        cancel,
                    )?;
                    total_metrics.read_decode_ms += m.read_decode_ms;
                    total_metrics.normalization_ms += m.normalization_ms;
                    total_metrics.raster_io_calls += m.raster_io_calls;
                    total_metrics.decoder_cache_flushes += m.decoder_cache_flushes;
                    total_metrics.decoder_cache_reused_chunks += m.decoder_cache_reused_chunks;

                    for r in 0..ih {
                        let dst_row_start = (iy0 - y + r) * width + (ix0 - x);
                        let dst_row_end = dst_row_start + iw;
                        let src_row_start = r * iw;
                        let all_free = claimed[dst_row_start..dst_row_end].iter().all(|&c| !c);
                        if all_free {
                            for (pos, &bi) in indices.iter().enumerate() {
                                let bw = raw_meta.bands[bi].scalar_type.byte_width();
                                out_bands[pos].samples_le[dst_row_start * bw..dst_row_end * bw]
                                    .copy_from_slice(
                                        &sub_win.bands[pos].samples_le
                                            [src_row_start * bw..(src_row_start + iw) * bw],
                                    );
                                out_bands[pos].mask[dst_row_start..dst_row_end].copy_from_slice(
                                    &sub_win.bands[pos].mask[src_row_start..src_row_start + iw],
                                );
                            }
                            claimed[dst_row_start..dst_row_end].fill(true);
                            claimed_count += iw;
                        } else {
                            for c in 0..iw {
                                let d_idx = dst_row_start + c;
                                if claimed[d_idx] {
                                    continue;
                                }
                                let s_idx = src_row_start + c;
                                for (pos, &bi) in indices.iter().enumerate() {
                                    let bw = raw_meta.bands[bi].scalar_type.byte_width();
                                    out_bands[pos].samples_le[d_idx * bw..(d_idx + 1) * bw]
                                        .copy_from_slice(
                                            &sub_win.bands[pos].samples_le
                                                [s_idx * bw..(s_idx + 1) * bw],
                                        );
                                    out_bands[pos].mask[d_idx] = sub_win.bands[pos].mask[s_idx];
                                }
                                claimed[d_idx] = true;
                                claimed_count += 1;
                            }
                        }
                    }
                }

                Ok((
                    RawWindow {
                        width,
                        height,
                        bands: out_bands,
                    },
                    total_metrics,
                ))
            }
        }
    }

    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        check_cancel(cancel)?;
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|end| end <= self.metadata.grid.width)
                && y.checked_add(height)
                    .is_some_and(|end| end <= self.metadata.grid.height),
            "window lies outside raster"
        );
        ensure!(
            !indices.is_empty()
                && indices.len() <= self.max_read_band_cap
                && indices.iter().all(|&i| i < self.metadata.bands.len()),
            "band index out of range"
        );

        let cells = width.checked_mul(height).context("window size overflow")?;
        let own_bytes = Self::mosaic_norm_output_bytes(width, height, indices)?;
        let expected_grid = self.shifted_window_grid(x, y, width, height);

        match self.route_window(x, y, width, height) {
            WindowRouting::Empty => {
                ensure!(
                    own_bytes <= max_bytes,
                    "window exceeds output memory budget"
                );
                let bands = indices
                    .iter()
                    .map(|&bi| Band {
                        values: vec![0.0; cells],
                        valid: vec![false; cells],
                        unit: self.metadata.bands[bi].unit.clone(),
                    })
                    .collect();
                Ok((
                    Raster {
                        grid: expected_grid,
                        bands,
                        source_id: self.metadata.source_id.clone(),
                    },
                    ReadMetrics::default(),
                ))
            }
            WindowRouting::Single(s) => {
                let p = &self.placements[s];
                let (mut raster, metrics) = self.shards[s].read_selected_window_cancellable(
                    x - p.x0,
                    y - p.y0,
                    width,
                    height,
                    indices,
                    max_bytes,
                    cancel,
                )?;
                raster.grid = expected_grid;
                raster.source_id = self.metadata.source_id.clone();
                Ok((raster, metrics))
            }
            WindowRouting::Composite(active) => {
                ensure!(
                    self.read_buffer_bound(width, height, indices)? <= max_bytes,
                    "window exceeds output memory budget"
                );
                let sub_budget = max_bytes.saturating_sub(own_bytes);
                let mut out_bands: Vec<Band> = indices
                    .iter()
                    .map(|&bi| Band {
                        values: vec![0.0; cells],
                        valid: vec![false; cells],
                        unit: self.metadata.bands[bi].unit.clone(),
                    })
                    .collect();
                let mut claimed = vec![false; cells];
                let mut claimed_count = 0usize;
                let mut total_metrics = ReadMetrics::default();
                let wx1 = x + width;
                let wy1 = y + height;

                for s in active {
                    if claimed_count == cells {
                        break;
                    }
                    check_cancel(cancel)?;
                    let p = &self.placements[s];
                    let ix0 = x.max(p.x0);
                    let iy0 = y.max(p.y0);
                    let ix1 = wx1.min(p.x1);
                    let iy1 = wy1.min(p.y1);
                    let iw = ix1 - ix0;
                    let ih = iy1 - iy0;

                    let mut has_unclaimed = false;
                    'probe: for r in 0..ih {
                        let row_base = (iy0 - y + r) * width + (ix0 - x);
                        for c in 0..iw {
                            if !claimed[row_base + c] {
                                has_unclaimed = true;
                                break 'probe;
                            }
                        }
                    }
                    if !has_unclaimed {
                        continue;
                    }

                    let (sub_raster, m) = self.shards[s].read_selected_window_cancellable(
                        ix0 - p.x0,
                        iy0 - p.y0,
                        iw,
                        ih,
                        indices,
                        sub_budget,
                        cancel,
                    )?;
                    total_metrics.read_decode_ms += m.read_decode_ms;
                    total_metrics.normalization_ms += m.normalization_ms;
                    total_metrics.raster_io_calls += m.raster_io_calls;
                    total_metrics.decoder_cache_flushes += m.decoder_cache_flushes;
                    total_metrics.decoder_cache_reused_chunks += m.decoder_cache_reused_chunks;

                    for r in 0..ih {
                        let dst_row_start = (iy0 - y + r) * width + (ix0 - x);
                        let dst_row_end = dst_row_start + iw;
                        let src_row_start = r * iw;
                        let all_free = claimed[dst_row_start..dst_row_end].iter().all(|&c| !c);
                        if all_free {
                            for pos in 0..indices.len() {
                                out_bands[pos].values[dst_row_start..dst_row_end].copy_from_slice(
                                    &sub_raster.bands[pos].values
                                        [src_row_start..src_row_start + iw],
                                );
                                out_bands[pos].valid[dst_row_start..dst_row_end].copy_from_slice(
                                    &sub_raster.bands[pos].valid[src_row_start..src_row_start + iw],
                                );
                            }
                            claimed[dst_row_start..dst_row_end].fill(true);
                            claimed_count += iw;
                        } else {
                            for c in 0..iw {
                                let d_idx = dst_row_start + c;
                                if claimed[d_idx] {
                                    continue;
                                }
                                let s_idx = src_row_start + c;
                                for pos in 0..indices.len() {
                                    out_bands[pos].values[d_idx] =
                                        sub_raster.bands[pos].values[s_idx];
                                    out_bands[pos].valid[d_idx] =
                                        sub_raster.bands[pos].valid[s_idx];
                                }
                                claimed[d_idx] = true;
                                claimed_count += 1;
                            }
                        }
                    }
                }

                Ok((
                    Raster {
                        grid: expected_grid,
                        bands: out_bands,
                        source_id: self.metadata.source_id.clone(),
                    },
                    total_metrics,
                ))
            }
        }
    }

    fn native_tile_grid(&self) -> Option<(usize, usize)> {
        self.raw_metadata
            .as_ref()
            .map(|_| (MOSAIC_TILE_EDGE, MOSAIC_TILE_EDGE))
    }

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.read_native_tile(false, tile_y, tile_x, bands, max_bytes, cancel, visitor)
    }

    fn scan_chunks(&self) -> Chunks {
        let chunks = self.shards.iter().map(|shard| shard.scan_chunks());
        let largest = |a: Chunks, b: Chunks| Chunks {
            bands: a.bands.max(b.bands),
            bytes: a.bytes.max(b.bytes),
        };
        chunks
            .reduce(largest)
            .unwrap_or(Chunks { bands: 1, bytes: 0 })
    }

    fn begin_scan(&self) {
        self.shards.iter().for_each(|shard| shard.begin_scan());
    }

    fn end_scan(&self) {
        self.shards.iter().for_each(|shard| shard.end_scan());
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        self.read_native_tile(true, tile_y, tile_x, bands, max_bytes, cancel, visitor)
    }

    fn reduce_native_tiles(
        &self,
        tasks: &[NativeTileTask],
        bands: &[usize],
        weight_band: Option<usize>,
        options: &Options,
        max_bytes: usize,
        cache_budget_bytes: usize,
        threads: usize,
        cancel: &AtomicBool,
    ) -> Result<Option<NativeTileReduction>> {
        check_cancel(cancel)?;
        let Some(raw_meta) = &self.raw_metadata else {
            return Ok(None);
        };
        ensure!(
            !bands.is_empty()
                && bands.len() <= self.max_raw_read_band_cap
                && bands.iter().all(|&b| b < raw_meta.bands.len())
                && weight_band.is_none_or(|wb| wb < raw_meta.bands.len()),
            "band index out of range"
        );

        let recipe = Recipe::new(options);
        if tasks.is_empty() {
            return Ok(Some(NativeTileReduction::empty(&recipe, bands.len())));
        }

        let mut read_bands = bands.to_vec();
        let weight_pos = if let Some(wb) = weight_band {
            if let Some(pos) = read_bands.iter().position(|&b| b == wb) {
                Some(pos)
            } else {
                ensure!(
                    read_bands.len() < self.max_raw_read_band_cap,
                    "weight band exceeds mosaic raw band group capability"
                );
                let pos = read_bands.len();
                read_bands.push(wb);
                Some(pos)
            }
        } else {
            None
        };

        let plans: Vec<TaskPlan> = tasks
            .iter()
            .map(|t| self.classify_virtual_tile(false, t.x, t.y, t.width, t.height))
            .collect();

        let mut accumulators: Vec<Acc> = bands.iter().map(|_| Acc::new(&recipe)).collect();
        let mut tiles_read = 0usize;
        let mut cache_hits = 0usize;
        let mut cache_misses = 0usize;
        let mut decoded_bytes = 0u64;
        let mut raster_io_calls = 0usize;
        let mut read_decode_ms = 0.0f64;
        let mut aggregation_ms = 0.0f64;
        let mut max_res = 0usize;

        let per_raw_tile = Self::mosaic_raw_output_bytes(
            raw_meta,
            MOSAIC_TILE_EDGE,
            MOSAIC_TILE_EDGE,
            &read_bands,
        )?
        .max(1);
        let wave_cap = (max_bytes / (per_raw_tile * 2).max(1)).clamp(1, COMPOSITE_WAVE_CAP);
        let acc_scratch = Acc::retained_bytes(options)
            .unwrap_or(16_384)
            .saturating_add(Acc::transient_bytes(options))
            .saturating_mul(bands.len().max(1))
            .max(4096);
        let max_workers = (max_bytes / acc_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);

        let mut cursor = 0usize;
        while cursor < tasks.len() {
            check_cancel(cancel)?;
            match plans[cursor] {
                TaskPlan::Empty => {
                    // Skip contiguous empty nodata-gap tasks with zero I/O and zero allocation!
                    cursor += 1;
                    while cursor < tasks.len() && plans[cursor] == TaskPlan::Empty {
                        cursor += 1;
                    }
                }
                TaskPlan::SingleAligned { shard_idx, .. } => {
                    let mut run_end = cursor + 1;
                    while run_end < tasks.len() {
                        if let TaskPlan::SingleAligned {
                            shard_idx: next_s, ..
                        } = plans[run_end]
                        {
                            if next_s == shard_idx {
                                run_end += 1;
                                continue;
                            }
                        }
                        break;
                    }

                    let p = &self.placements[shard_idx];
                    let sub_tasks: Vec<NativeTileTask> = (cursor..run_end)
                        .map(|idx| {
                            let t = &tasks[idx];
                            let TaskPlan::SingleAligned {
                                shard_ty,
                                shard_tx,
                                sub_y,
                                sub_x,
                                ..
                            } = plans[idx]
                            else {
                                unreachable!()
                            };
                            let spans = if sub_x == 0 && sub_y == 0 {
                                t.spans.clone()
                            } else {
                                t.spans
                                    .iter()
                                    .map(|s| Span {
                                        row: s.row + sub_y,
                                        start: s.start + sub_x,
                                        end: s.end + sub_x,
                                    })
                                    .collect()
                            };
                            let cells = if sub_x == 0 && sub_y == 0 {
                                t.cells.clone()
                            } else {
                                t.cells
                                    .iter()
                                    .map(|c| Cell {
                                        row: c.row + sub_y,
                                        col: c.col + sub_x,
                                        fraction: c.fraction,
                                    })
                                    .collect()
                            };
                            NativeTileTask {
                                tile_y: shard_ty,
                                tile_x: shard_tx,
                                x: t.x - p.x0,
                                y: t.y - p.y0,
                                width: t.width,
                                height: t.height,
                                spans,
                                cells,
                            }
                        })
                        .collect();

                    if let Some(sub_res) = self.shards[shard_idx].reduce_native_tiles(
                        &sub_tasks,
                        bands,
                        weight_band,
                        options,
                        max_bytes,
                        cache_budget_bytes,
                        threads,
                        cancel,
                    )? {
                        for (dst, src) in accumulators.iter_mut().zip(sub_res.accumulators) {
                            dst.merge_acc(src)?;
                        }
                        tiles_read += sub_res.tiles_read;
                        cache_hits += sub_res.cache_hits;
                        cache_misses += sub_res.cache_misses;
                        decoded_bytes += sub_res.decoded_bytes;
                        raster_io_calls += sub_res.raster_io_calls;
                        read_decode_ms += sub_res.read_decode_ms;
                        aggregation_ms += sub_res.aggregation_ms;
                        max_res = max_res.max(sub_res.max_tile_resident_bytes);
                        cursor = run_end;
                        continue;
                    }
                    // Shard declined `reduce_native_tiles`: fall through to composite wave below.
                    let wave_end = (cursor + wave_cap).min(run_end);
                    self.reduce_composite_task_wave(
                        &tasks[cursor..wave_end],
                        bands,
                        &read_bands,
                        weight_pos,
                        &recipe,
                        max_bytes,
                        effective_workers,
                        &mut accumulators,
                        &mut tiles_read,
                        &mut cache_misses,
                        &mut decoded_bytes,
                        &mut raster_io_calls,
                        &mut read_decode_ms,
                        &mut aggregation_ms,
                        &mut max_res,
                        cancel,
                    )?;
                    cursor = wave_end;
                }
                TaskPlan::Composite => {
                    let mut run_end = cursor + 1;
                    while run_end < tasks.len() && plans[run_end] == TaskPlan::Composite {
                        run_end += 1;
                    }
                    let wave_end = (cursor + wave_cap).min(run_end);
                    self.reduce_composite_task_wave(
                        &tasks[cursor..wave_end],
                        bands,
                        &read_bands,
                        weight_pos,
                        &recipe,
                        max_bytes,
                        effective_workers,
                        &mut accumulators,
                        &mut tiles_read,
                        &mut cache_misses,
                        &mut decoded_bytes,
                        &mut raster_io_calls,
                        &mut read_decode_ms,
                        &mut aggregation_ms,
                        &mut max_res,
                        cancel,
                    )?;
                    cursor = wave_end;
                }
            }
        }

        Ok(Some(NativeTileReduction {
            accumulators,
            tiles_read,
            cache_hits,
            cache_misses,
            decoded_bytes,
            raster_io_calls,
            read_decode_ms,
            aggregation_ms,
            max_tile_resident_bytes: max_res,
        }))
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
        let Some(raw_meta) = &self.raw_metadata else {
            return Ok(None);
        };
        if tiles.is_empty() || bands.is_empty() {
            return Ok(Some(NativeBatchReduction::default()));
        }
        ensure!(
            bands.len() <= self.max_raw_read_band_cap
                && bands.iter().all(|&b| b < raw_meta.bands.len()),
            "band index out of range"
        );

        let mut by_phys: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        let mut visits_per_band = 0u64;
        for (ti, tile) in tiles.iter().enumerate() {
            by_phys
                .entry((tile.phys_tile_y, tile.phys_tile_x))
                .or_default()
                .push(ti);
            for sel in &tile.selections {
                for s in sel.spans {
                    visits_per_band += (s.end - s.start) as u64;
                }
                visits_per_band += sel.cells.len() as u64;
            }
        }
        let groups: Vec<((usize, usize), Vec<usize>)> = by_phys.into_iter().collect();
        let gw = self.metadata.grid.width;
        let gh = self.metadata.grid.height;

        let mut plans = Vec::with_capacity(groups.len());
        let mut bounds = Vec::with_capacity(groups.len());
        for &((pty, ptx), _) in &groups {
            let x0 = ptx
                .checked_mul(MOSAIC_TILE_EDGE)
                .context("mosaic batch tile_x overflow")?;
            let y0 = pty
                .checked_mul(MOSAIC_TILE_EDGE)
                .context("mosaic batch tile_y overflow")?;
            ensure!(x0 < gw && y0 < gh, "mosaic batch tile out of bounds");
            let tw = MOSAIC_TILE_EDGE.min(gw - x0);
            let th = MOSAIC_TILE_EDGE.min(gh - y0);
            plans.push(self.classify_virtual_tile(false, x0, y0, tw, th));
            bounds.push((x0, y0, tw, th));
        }

        let per_raw_tile =
            Self::mosaic_raw_output_bytes(raw_meta, MOSAIC_TILE_EDGE, MOSAIC_TILE_EDGE, bands)?
                .max(1);
        let wave_cap = (max_bytes / (per_raw_tile * 2).max(1)).clamp(1, COMPOSITE_WAVE_CAP);
        let acc_scratch = Acc::retained_bytes(options)
            .unwrap_or(16_384)
            .saturating_add(Acc::transient_bytes(options))
            .max(4096);
        let max_workers = (max_bytes / acc_scratch).clamp(1, parallel::MAX_THREADS);
        let effective_workers = threads.min(max_workers).max(1);
        let recipe = Recipe::new(options);

        let mut total_io_calls = 0usize;
        let mut total_read_ms = 0.0f64;
        let mut total_red_ms = 0.0f64;

        let mut cursor = 0usize;
        while cursor < groups.len() {
            check_cancel(cancel)?;
            match plans[cursor] {
                TaskPlan::Empty => {
                    cursor += 1;
                    while cursor < groups.len() && plans[cursor] == TaskPlan::Empty {
                        cursor += 1;
                    }
                }
                TaskPlan::SingleAligned { shard_idx, .. } => {
                    let mut run_end = cursor + 1;
                    while run_end < groups.len() {
                        if let TaskPlan::SingleAligned {
                            shard_idx: next_s, ..
                        } = plans[run_end]
                        {
                            if next_s == shard_idx {
                                run_end += 1;
                                continue;
                            }
                        }
                        break;
                    }

                    let mut sub_tiles: Vec<NativeBatchTile<'_>> = Vec::new();
                    for gi in cursor..run_end {
                        let TaskPlan::SingleAligned {
                            shard_ty,
                            shard_tx,
                            sub_y,
                            sub_x,
                            ..
                        } = plans[gi]
                        else {
                            unreachable!()
                        };
                        for &wi in &groups[gi].1 {
                            let w = &tiles[wi];
                            let selections = w
                                .selections
                                .iter()
                                .map(|sel| NativeBatchSelection {
                                    zone: sel.zone,
                                    spans: sel.spans,
                                    cells: sel.cells,
                                })
                                .collect();
                            sub_tiles.push(NativeBatchTile {
                                phys_tile_y: shard_ty,
                                phys_tile_x: shard_tx,
                                local_y: sub_y + w.local_y,
                                local_x: sub_x + w.local_x,
                                width: w.width,
                                height: w.height,
                                selections,
                            });
                        }
                    }

                    if let Some(sub_res) = self.shards[shard_idx].reduce_native_batch_tiles(
                        &sub_tiles,
                        bands,
                        band_offset,
                        options,
                        max_bytes,
                        threads,
                        accumulators,
                        cancel,
                    )? {
                        total_io_calls += sub_res.raster_io_calls;
                        total_read_ms += sub_res.read_decode_ms;
                        total_red_ms += sub_res.reduction_ms;
                        cursor = run_end;
                        continue;
                    }

                    let wave_end = (cursor + wave_cap).min(run_end);
                    self.reduce_composite_batch_wave(
                        tiles,
                        &groups[cursor..wave_end],
                        &bounds[cursor..wave_end],
                        bands,
                        band_offset,
                        &recipe,
                        max_bytes,
                        effective_workers,
                        accumulators,
                        &mut total_io_calls,
                        &mut total_read_ms,
                        &mut total_red_ms,
                        cancel,
                    )?;
                    cursor = wave_end;
                }
                TaskPlan::Composite => {
                    let mut run_end = cursor + 1;
                    while run_end < groups.len() && plans[run_end] == TaskPlan::Composite {
                        run_end += 1;
                    }
                    let wave_end = (cursor + wave_cap).min(run_end);
                    self.reduce_composite_batch_wave(
                        tiles,
                        &groups[cursor..wave_end],
                        &bounds[cursor..wave_end],
                        bands,
                        band_offset,
                        &recipe,
                        max_bytes,
                        effective_workers,
                        accumulators,
                        &mut total_io_calls,
                        &mut total_read_ms,
                        &mut total_red_ms,
                        cancel,
                    )?;
                    cursor = wave_end;
                }
            }
        }

        Ok(Some(NativeBatchReduction {
            raster_io_calls: total_io_calls,
            read_decode_ms: total_read_ms,
            reduction_ms: total_red_ms,
            raw_band_cell_visits: visits_per_band.saturating_mul(bands.len() as u64),
        }))
    }
}

impl MosaicSource {
    /// `scan` says whether the caller checks the shards itself. See `scan_native_tile`.
    #[allow(clippy::too_many_arguments)]
    fn read_native_tile(
        &self,
        scan: bool,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        check_cancel(cancel)?;
        let Some(raw_meta) = &self.raw_metadata else {
            return Ok(None);
        };
        ensure!(
            !bands.is_empty()
                && bands.len() <= self.max_raw_read_band_cap
                && bands.iter().all(|&b| b < raw_meta.bands.len()),
            "band index out of range"
        );
        let gw = self.metadata.grid.width;
        let gh = self.metadata.grid.height;
        let x0 = tile_x
            .checked_mul(MOSAIC_TILE_EDGE)
            .context("mosaic tile_x overflow")?;
        let y0 = tile_y
            .checked_mul(MOSAIC_TILE_EDGE)
            .context("mosaic tile_y overflow")?;
        ensure!(
            x0 < gw && y0 < gh,
            "mosaic native tile ({tile_y}, {tile_x}) out of bounds"
        );
        let tw = MOSAIC_TILE_EDGE.min(gw - x0);
        let th = MOSAIC_TILE_EDGE.min(gh - y0);

        match self.classify_virtual_tile(scan, x0, y0, tw, th) {
            TaskPlan::Empty => {
                // Synthesize all-masked (mask = 0) zero-I/O static view with zero heap allocation!
                let cells = tw * th;
                let mask_slice = &ZERO_MASK_TILE[..cells];
                let views: Vec<TypedBandView<'_>> = bands
                    .iter()
                    .map(|&bi| {
                        let info = &raw_meta.bands[bi];
                        let bw = info.scalar_type.byte_width();
                        TypedBandView {
                            samples_le: &ZERO_SAMPLE_TILE[..cells * bw],
                            mask: Some(mask_slice),
                            width: tw,
                            height: th,
                            scalar_type: info.scalar_type,
                            pixel_stride_bytes: bw,
                            band_offset_bytes: 0,
                            nodata: info.nodata_f64_bits.map(f64::from_bits),
                            scale: f64::from_bits(info.scale_f64_bits),
                            offset: f64::from_bits(info.offset_f64_bits),
                        }
                    })
                    .collect();
                visitor(&views)?;
                return Ok(Some(ReadMetrics::default()));
            }
            TaskPlan::SingleAligned {
                shard_idx,
                shard_ty,
                shard_tx,
                sub_y,
                sub_x,
            } => {
                let mut delegated_ok = false;
                let mut visitor_result: Result<()> = Ok(());
                let shard = &self.shards[shard_idx];
                let mut each = |phys_views: &[TypedBandView<'_>]| -> Result<()> {
                    if sub_x == 0 && sub_y == 0 {
                        delegated_ok = true;
                        visitor_result = visitor(phys_views);
                        return Ok(());
                    }
                    let mut sub_views = Vec::with_capacity(phys_views.len());
                    for pv in phys_views {
                        let start_elem = sub_y * pv.width + sub_x;
                        let end_elem = (sub_y + th - 1) * pv.width + (sub_x + tw);
                        let byte_end = end_elem.saturating_mul(pv.pixel_stride_bytes);
                        if byte_end > pv.samples_le.len()
                            || pv.mask.is_some_and(|m| end_elem > m.len())
                        {
                            return Ok(());
                        }
                        sub_views.push(TypedBandView {
                            samples_le: &pv.samples_le
                                [start_elem * pv.pixel_stride_bytes..byte_end],
                            mask: pv.mask.map(|m| &m[start_elem..end_elem]),
                            width: pv.width,
                            height: th,
                            ..*pv
                        });
                    }
                    delegated_ok = true;
                    visitor_result = visitor(&sub_views);
                    Ok(())
                };
                let metrics = if scan {
                    shard.scan_native_tile(shard_ty, shard_tx, bands, max_bytes, cancel, &mut each)
                } else {
                    shard.visit_native_tile(shard_ty, shard_tx, bands, max_bytes, cancel, &mut each)
                }?;
                if let Some(m) = metrics {
                    if delegated_ok {
                        visitor_result?;
                        return Ok(Some(m));
                    }
                }
            }
            TaskPlan::Composite => {}
        }

        let (raw, metrics) =
            self.read_raw_selected_window_cancellable(x0, y0, tw, th, bands, max_bytes, cancel)?;
        let views: Vec<TypedBandView<'_>> = bands
            .iter()
            .zip(&raw.bands)
            .map(|(&bi, bw_win)| {
                let info = &raw_meta.bands[bi];
                let mask_slice = bw_win.mask.as_slice();
                TypedBandView {
                    samples_le: &bw_win.samples_le,
                    mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                    width: tw,
                    height: th,
                    scalar_type: info.scalar_type,
                    pixel_stride_bytes: info.scalar_type.byte_width(),
                    band_offset_bytes: 0,
                    nodata: info.nodata_f64_bits.map(f64::from_bits),
                    scale: f64::from_bits(info.scale_f64_bits),
                    offset: f64::from_bits(info.offset_f64_bits),
                }
            })
            .collect();
        visitor(&views)?;
        Ok(Some(metrics))
    }

    #[allow(clippy::too_many_arguments)]
    fn reduce_composite_task_wave(
        &self,
        wave_tasks: &[NativeTileTask],
        bands: &[usize],
        read_bands: &[usize],
        weight_pos: Option<usize>,
        recipe: &Arc<Recipe>,
        max_bytes: usize,
        effective_workers: usize,
        accumulators: &mut [Acc],
        tiles_read: &mut usize,
        cache_misses: &mut usize,
        decoded_bytes: &mut u64,
        raster_io_calls: &mut usize,
        read_decode_ms: &mut f64,
        aggregation_ms: &mut f64,
        max_res: &mut usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let raw_meta = self.raw_metadata.as_ref().expect("checked raw_metadata");
        if wave_tasks.len() >= 2 {
            let wins: Vec<[usize; 4]> = wave_tasks
                .iter()
                .map(|t| [t.x, t.y, t.width, t.height])
                .collect();
            self.prepare_windows(&wins, read_bands, max_bytes, cancel)?;
        }

        let mut raw_windows = Vec::with_capacity(wave_tasks.len());
        let per_window_budget =
            (max_bytes / wave_tasks.len().max(1)).max(Self::mosaic_raw_output_bytes(
                raw_meta,
                MOSAIC_TILE_EDGE,
                MOSAIC_TILE_EDGE,
                read_bands,
            )?);
        for task in wave_tasks {
            check_cancel(cancel)?;
            let (raw, m) = self.read_raw_selected_window_cancellable(
                task.x,
                task.y,
                task.width,
                task.height,
                read_bands,
                per_window_budget.min(max_bytes),
                cancel,
            )?;
            *read_decode_ms += m.read_decode_ms;
            *raster_io_calls += m.raster_io_calls;
            let bytes: usize = raw
                .bands
                .iter()
                .map(|rb| rb.samples_le.len() + rb.mask.len())
                .sum();
            *decoded_bytes += bytes as u64;
            *max_res = (*max_res).max(bytes);
            raw_windows.push(raw);
        }
        *tiles_read += wave_tasks.len();
        *cache_misses += wave_tasks.len();

        let partial = parallel::map_indexed(effective_workers, wave_tasks.len(), cancel, |wi| {
            let task = &wave_tasks[wi];
            let raw = &raw_windows[wi];
            let views: Vec<TypedBandView<'_>> = read_bands
                .iter()
                .zip(&raw.bands)
                .map(|(&bi, bw_win)| {
                    let info = &raw_meta.bands[bi];
                    let mask_slice = bw_win.mask.as_slice();
                    TypedBandView {
                        samples_le: &bw_win.samples_le,
                        mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                        width: task.width,
                        height: task.height,
                        scalar_type: info.scalar_type,
                        pixel_stride_bytes: info.scalar_type.byte_width(),
                        band_offset_bytes: 0,
                        nodata: info.nodata_f64_bits.map(f64::from_bits),
                        scale: f64::from_bits(info.scale_f64_bits),
                        offset: f64::from_bits(info.offset_f64_bits),
                    }
                })
                .collect();
            let weight_view = weight_pos.map(|p| &views[p]);
            let mut band_accs: Vec<Acc> = bands.iter().map(|_| Acc::new(recipe)).collect();
            let t1 = Instant::now();
            for (pos, view) in views.iter().take(bands.len()).enumerate() {
                reduce_typed_tile_into(
                    &mut band_accs[pos],
                    view,
                    &task.spans,
                    &task.cells,
                    weight_view,
                    cancel,
                )?;
            }
            let ams = t1.elapsed().as_secs_f64() * 1000.0;
            Ok((band_accs, ams))
        })?;

        for (band_accs, ams) in partial {
            for (dst, src) in accumulators.iter_mut().zip(band_accs) {
                dst.merge_acc(src)?;
            }
            *aggregation_ms += ams;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn reduce_composite_batch_wave(
        &self,
        tiles: &[NativeBatchTile<'_>],
        wave_groups: &[((usize, usize), Vec<usize>)],
        wave_bounds: &[(usize, usize, usize, usize)],
        bands: &[usize],
        band_offset: usize,
        recipe: &Arc<Recipe>,
        max_bytes: usize,
        effective_workers: usize,
        accumulators: &mut [Vec<Acc>],
        total_io_calls: &mut usize,
        total_read_ms: &mut f64,
        total_red_ms: &mut f64,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let raw_meta = self.raw_metadata.as_ref().expect("checked raw_metadata");
        if wave_bounds.len() >= 2 {
            let wins: Vec<[usize; 4]> = wave_bounds
                .iter()
                .map(|&(x, y, w, h)| [x, y, w, h])
                .collect();
            self.prepare_windows(&wins, bands, max_bytes, cancel)?;
        }

        let per_window_budget = (max_bytes / wave_bounds.len().max(1)).max(
            Self::mosaic_raw_output_bytes(raw_meta, MOSAIC_TILE_EDGE, MOSAIC_TILE_EDGE, bands)?,
        );
        let mut raw_windows = Vec::with_capacity(wave_bounds.len());
        for &(x0, y0, tw, th) in wave_bounds {
            check_cancel(cancel)?;
            let (raw, m) = self.read_raw_selected_window_cancellable(
                x0,
                y0,
                tw,
                th,
                bands,
                per_window_budget.min(max_bytes),
                cancel,
            )?;
            *total_read_ms += m.read_decode_ms;
            *total_io_calls += m.raster_io_calls;
            raw_windows.push(raw);
        }

        let total_jobs = wave_groups.len() * bands.len();
        let partial = parallel::map_indexed(effective_workers, total_jobs, cancel, |job| {
            let gi = job / bands.len();
            let bp = job % bands.len();
            let (_, ref win_indices) = wave_groups[gi];
            let (_, _, tw, th) = wave_bounds[gi];
            let raw_band = &raw_windows[gi].bands[bp];
            let info = &raw_meta.bands[bands[bp]];
            let mask_slice = raw_band.mask.as_slice();
            let view = TypedBandView {
                samples_le: &raw_band.samples_le,
                mask: (!all_mask_nonzero(mask_slice)).then_some(mask_slice),
                width: tw,
                height: th,
                scalar_type: info.scalar_type,
                pixel_stride_bytes: info.scalar_type.byte_width(),
                band_offset_bytes: 0,
                nodata: info.nodata_f64_bits.map(f64::from_bits),
                scale: f64::from_bits(info.scale_f64_bits),
                offset: f64::from_bits(info.offset_f64_bits),
            };

            let sel_cap: usize = win_indices
                .iter()
                .map(|&wi| tiles[wi].selections.len())
                .sum();
            let mut zone_accs: Vec<(usize, Acc)> = Vec::with_capacity(sel_cap);
            let t1 = Instant::now();
            for &wi in win_indices {
                let w = &tiles[wi];
                for sel in &w.selections {
                    let mut acc = Acc::new(recipe);
                    reduce_typed_tile_into_offset(
                        &mut acc, &view, sel.spans, sel.cells, w.local_y, w.local_x, None, cancel,
                    )?;
                    zone_accs.push((sel.zone, acc));
                }
            }
            let ams = t1.elapsed().as_secs_f64() * 1000.0;
            Ok((bp, zone_accs, ams))
        })?;

        for (bp, zone_accs, ams) in partial {
            for (zone, acc) in zone_accs {
                accumulators[zone][band_offset + bp].merge_acc(acc)?;
            }
            *total_red_ms += ams;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::validate_window;

    /// Minimal self-contained typed test shard implementing `WindowSource` so unit tests
    /// in `mosaic_source` have zero cross-module dependencies on `memory_source`.
    struct MockShard {
        metadata: RasterMetadata,
        raw_metadata: RawRasterMetadata,
        samples_f32: Vec<f32>,
        invalidated: Arc<AtomicBool>,
        io_counter: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl MockShard {
        fn new(
            width: usize,
            height: usize,
            x0_world: f64,
            y0_world: f64,
            dx: f64,
            dy: f64,
            crs: &str,
            nodata: Option<f64>,
            unit: Option<&str>,
            fill_fn: impl Fn(usize, usize) -> f32,
        ) -> Self {
            let grid = Grid {
                width,
                height,
                transform: [x0_world, dx, 0.0, y0_world, 0.0, dy],
                crs: crs.to_owned(),
            };
            let mut samples_f32 = Vec::with_capacity(width * height);
            for r in 0..height {
                for c in 0..width {
                    samples_f32.push(fill_fn(r, c));
                }
            }
            let unit_str = unit.map(str::to_owned);
            let metadata = RasterMetadata {
                grid,
                bands: vec![BandMetadata {
                    data_type: "Float32".into(),
                    nodata,
                    scale: 1.0,
                    offset: 0.0,
                    unit: unit_str.clone(),
                    block_size: (256, 256),
                }],
                source_id: format!("mock-{x0_world}-{y0_world}-{width}x{height}"),
            };
            let raw_metadata = RawRasterMetadata {
                bands: vec![RawBandMetadata {
                    scalar_type: RawScalarType::Float32,
                    nodata_f64_bits: nodata.map(f64::to_bits),
                    scale_f64_bits: 1.0f64.to_bits(),
                    offset_f64_bits: 0.0f64.to_bits(),
                    unit: unit_str,
                    mask_flags: if nodata.is_some() { 8 } else { 1 },
                    original_band_index: 0,
                    description: String::new(),
                }],
                pixel_convention: "Area".into(),
                source_band_count: 1,
                source_overview: None,
            };
            Self {
                metadata,
                raw_metadata,
                samples_f32,
                invalidated: Arc::new(AtomicBool::new(false)),
                io_counter: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            }
        }
    }

    impl WindowSource for MockShard {
        fn metadata(&self) -> &RasterMetadata {
            &self.metadata
        }

        fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
            Some(&self.raw_metadata)
        }

        fn verify_immutable(&self) -> Result<()> {
            ensure!(
                !self.invalidated.load(std::sync::atomic::Ordering::Acquire),
                "mock shard mutated since registration"
            );
            Ok(())
        }

        fn raw_read_buffer_bound(
            &self,
            width: usize,
            height: usize,
            indices: &[usize],
        ) -> Result<usize> {
            Ok(width * height * indices.len() * 5 + source_window_overhead(indices.len()))
        }

        fn read_raw_selected_window_cancellable(
            &self,
            x: usize,
            y: usize,
            width: usize,
            height: usize,
            indices: &[usize],
            max_bytes: usize,
            cancel: &AtomicBool,
        ) -> Result<(RawWindow, ReadMetrics)> {
            check_cancel(cancel)?;
            self.verify_immutable()?;
            ensure!(indices == [0], "mock shard has 1 band");
            ensure!(
                self.raw_read_buffer_bound(width, height, indices)? <= max_bytes,
                "budget exceeded"
            );
            self.io_counter
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let mut samples_le = Vec::with_capacity(width * height * 4);
            let mut mask = Vec::with_capacity(width * height);
            let nd = self.metadata.bands[0].nodata;
            for r in 0..height {
                for c in 0..width {
                    let v = self.samples_f32[(y + r) * self.metadata.grid.width + (x + c)];
                    samples_le.extend_from_slice(&v.to_le_bytes());
                    let is_nd = nd.is_some_and(|m| (v as f64) == m);
                    mask.push(if is_nd { 0 } else { 255 });
                }
            }
            Ok((
                RawWindow {
                    width,
                    height,
                    bands: vec![RawBandWindow { samples_le, mask }],
                },
                ReadMetrics {
                    raster_io_calls: 1,
                    ..ReadMetrics::default()
                },
            ))
        }

        fn read_selected_window_cancellable(
            &self,
            x: usize,
            y: usize,
            width: usize,
            height: usize,
            indices: &[usize],
            max_bytes: usize,
            cancel: &AtomicBool,
        ) -> Result<(Raster, ReadMetrics)> {
            let (raw, m) = self.read_raw_selected_window_cancellable(
                x, y, width, height, indices, max_bytes, cancel,
            )?;
            let raster = raw.normalize(
                &self.raw_metadata,
                &self.metadata,
                x,
                y,
                indices,
                max_bytes,
                cancel,
            )?;
            Ok((raster, m))
        }

        fn native_tile_grid(&self) -> Option<(usize, usize)> {
            Some((256, 256))
        }
    }

    #[test]
    fn sparse_mosaic_synthesizes_zero_io_gap_tiles_and_stitches_seams() {
        // Two 256x256 shards separated by a 256-pixel empty gap column:
        // Shard 0 at x=[0..256], y=[0..256] (world x=[100..356], y=[500..244])
        // Shard 1 at x=[512..768], y=[0..256] (world x=[612..868], y=[500..244])
        let s0 = MockShard::new(
            256,
            256,
            100.0,
            500.0,
            1.0,
            -1.0,
            "EPSG:3857",
            Some(-9999.0),
            Some("m"),
            |r, c| (r * 10 + c + 1) as f32,
        );
        let io0 = Arc::clone(&s0.io_counter);
        let s1 = MockShard::new(
            256,
            256,
            612.0,
            500.0,
            1.0,
            -1.0,
            "EPSG:3857",
            Some(-9999.0),
            Some("m"),
            |r, c| (1000 + r * 10 + c) as f32,
        );
        let io1 = Arc::clone(&s1.io_counter);

        let mosaic = MosaicSource::new(vec![Box::new(s0), Box::new(s1)]).unwrap();
        assert_eq!(mosaic.metadata().grid.width, 768);
        assert_eq!(mosaic.metadata().grid.height, 256);
        assert_eq!(
            mosaic.metadata().grid.transform,
            [100.0, 1.0, 0.0, 500.0, 0.0, -1.0]
        );

        let cancel = AtomicBool::new(false);
        // Visiting middle gap tile (tile_y=0, tile_x=1 => x=[256..512]) must perform ZERO shard I/O!
        let m_gap = mosaic
            .visit_native_tile(0, 1, &[0], 16 << 20, &cancel, &mut |views| {
                assert_eq!(views[0].sample_normalized(0, 0), (0.0, false));
                assert_eq!(views[0].sample_normalized(255, 255), (0.0, false));
                Ok(())
            })
            .unwrap()
            .unwrap();
        assert_eq!(m_gap.raster_io_calls, 0);
        assert_eq!(io0.load(std::sync::atomic::Ordering::Relaxed), 0);
        assert_eq!(io1.load(std::sync::atomic::Ordering::Relaxed), 0);

        // Reading normalized gap window also does zero I/O and passes `validate_window`.
        let (gap_ras, gap_m) = mosaic
            .read_selected_window_cancellable(260, 10, 50, 50, &[0], 16 << 20, &cancel)
            .unwrap();
        assert_eq!(gap_m.raster_io_calls, 0);
        assert!(gap_ras.bands[0].valid.iter().all(|&v| !v));
        validate_window(mosaic.metadata(), &gap_ras, [260, 10, 50, 50], &[0]).unwrap();

        // Cross-seam window spanning Shard 0 + Gap + Shard 1 (x = 200..560, width = 360).
        let (seam_ras, seam_m) = mosaic
            .read_selected_window_cancellable(200, 0, 360, 16, &[0], 16 << 20, &cancel)
            .unwrap();
        validate_window(mosaic.metadata(), &seam_ras, [200, 0, 360, 16], &[0]).unwrap();
        assert_eq!(seam_m.raster_io_calls, 2);
        // x=200 => col 0 in window => Shard 0 col 200 => value 201.0, valid=true
        assert!(seam_ras.bands[0].valid[0]);
        assert_eq!(seam_ras.bands[0].values[0], 201.0);
        // x=300 => col 100 in window => Gap => valid=false
        assert!(!seam_ras.bands[0].valid[100]);
        // x=512 => col 312 in window => Shard 1 col 0 => value 1000.0, valid=true
        assert!(seam_ras.bands[0].valid[312]);
        assert_eq!(seam_ras.bands[0].values[312], 1000.0);

        // Native tile reduction across all 3 virtual tiles (Shard 0, Gap, Shard 1): 1 vs 4 threads parity!
        let make_tasks = || {
            (0..3)
                .map(|tx| NativeTileTask {
                    tile_y: 0,
                    tile_x: tx,
                    x: tx * 256,
                    y: 0,
                    width: 256,
                    height: 256,
                    spans: vec![Span {
                        row: 0,
                        start: 0,
                        end: 256,
                    }],
                    cells: vec![Cell {
                        row: 1,
                        col: 5,
                        fraction: 0.5,
                    }],
                })
                .collect::<Vec<_>>()
        };
        let opts = Options::default();
        let r1 = mosaic
            .reduce_native_tiles(&make_tasks(), &[0], None, &opts, 32 << 20, 0, 1, &cancel)
            .unwrap()
            .unwrap();
        let r4 = mosaic
            .reduce_native_tiles(&make_tasks(), &[0], None, &opts, 32 << 20, 0, 4, &cancel)
            .unwrap()
            .unwrap();
        assert_eq!(r1.tiles_read, 2); // Gap tile skipped!
        let f1 = r1
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 513.0, 513.0, 514, None, &opts)
            .unwrap();
        let f4 = r4
            .accumulators
            .into_iter()
            .next()
            .unwrap()
            .finish(0, 513.0, 513.0, 514, None, &opts)
            .unwrap();
        assert_eq!(f1.fractional_sum.to_bits(), f4.fractional_sum.to_bits());
        assert_eq!(f1.valid_cell_count, 514); // 256+1 from Shard 0 + 0 from Gap + 256+1 from Shard 1
    }

    #[test]
    fn overlapping_1px_border_obeys_first_shard_wins_priority() {
        // Shard A covers x=[0..257] with value 10.0; Shard B covers x=[256..512] with value 90.0.
        // Column x=256 is covered by BOTH shards; first shard must win!
        let sa = MockShard::new(
            257,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 10.0,
        );
        let sb = MockShard::new(
            256,
            64,
            256.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 90.0,
        );
        let mosaic_ab = MosaicSource::new(vec![Box::new(sa), Box::new(sb)]).unwrap();
        let cancel = AtomicBool::new(false);
        let (win_ab, _) = mosaic_ab
            .read_selected_window_cancellable(255, 0, 3, 1, &[0], 1 << 20, &cancel)
            .unwrap();
        // x=255 -> 10.0 (Shard A), x=256 -> 10.0 (Shard A wins overlap!), x=257 -> 90.0 (Shard B)
        assert_eq!(win_ab.bands[0].values, vec![10.0, 10.0, 90.0]);

        // Reversed priority: [Shard B, Shard A] => Shard B (90.0) wins at x=256!
        let sb2 = MockShard::new(
            256,
            64,
            256.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 90.0,
        );
        let sa2 = MockShard::new(
            257,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 10.0,
        );
        let mosaic_ba = MosaicSource::new(vec![Box::new(sb2), Box::new(sa2)]).unwrap();
        let (win_ba, _) = mosaic_ba
            .read_selected_window_cancellable(255, 0, 3, 1, &[0], 1 << 20, &cancel)
            .unwrap();
        assert_eq!(win_ba.bands[0].values, vec![10.0, 90.0, 90.0]);
    }

    #[test]
    fn phase_misalignment_and_incompatible_shards_fail_closed() {
        assert!(MosaicSource::new(vec![]).is_err());

        // Half-pixel phase misalignment must fail with exact non-resampling message!
        let s0 = MockShard::new(
            64,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 1.0,
        );
        let s_half = MockShard::new(
            64,
            64,
            64.5,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 2.0,
        );
        let err = match MosaicSource::new(vec![Box::new(s0), Box::new(s_half)]) {
            Ok(_) => panic!("expected phase misalignment error"),
            Err(e) => e.to_string(),
        };
        assert_eq!(
            err,
            "mosaic shards are not phase-aligned to a common native pixel grid; resampling is not implicit"
        );

        // CRS mismatch fails closed.
        let a = MockShard::new(
            64,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 1.0,
        );
        let b_crs = MockShard::new(
            64,
            64,
            64.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:4326",
            None,
            None,
            |_, _| 1.0,
        );
        assert!(MosaicSource::new(vec![Box::new(a), Box::new(b_crs)]).is_err());

        // Band nodata mismatch fails closed.
        let a2 = MockShard::new(
            64,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            Some(-9999.0),
            None,
            |_, _| 1.0,
        );
        let b_nd = MockShard::new(
            64,
            64,
            64.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            Some(0.0),
            None,
            |_, _| 1.0,
        );
        assert!(MosaicSource::new(vec![Box::new(a2), Box::new(b_nd)]).is_err());

        // Shard immutability failure propagates through `MosaicSource`.
        let m0 = MockShard::new(
            64,
            64,
            0.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 1.0,
        );
        let m1 = MockShard::new(
            64,
            64,
            64.0,
            64.0,
            1.0,
            -1.0,
            "EPSG:3857",
            None,
            None,
            |_, _| 2.0,
        );
        let inv = Arc::clone(&m1.invalidated);
        let mos = MosaicSource::new(vec![Box::new(m0), Box::new(m1)]).unwrap();
        mos.verify_immutable().unwrap();
        inv.store(true, std::sync::atomic::Ordering::Release);
        assert!(mos.verify_immutable().is_err());
        assert!(mos.verify_before_query().is_err());
    }
}
