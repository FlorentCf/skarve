//! Rasters whose bands follow each other, as if they were one raster.
//!
//! Each of them is read through a [view](MosaicSource::view). So they can be stored in different
//! tiles, and also have pixels of different sizes, if these consist of whole pixels of one grid.
use crate::{
    aggregate::{Acc, Options, Recipe},
    alignment::{Fit, have_same_pixels},
    downloads::{all_of, at_once},
    model::{Band, Grid, Raster, check_cancel},
    mosaic_source::{Canvases, MosaicSource, TILE_EDGE},
    parallel::Permits,
    source::{
        Ahead, Chunks, Counted, MAX_BANDS, NativeBatchReduction, NativeBatchTile,
        NativeTileReduction, NativeTileTask, RasterMetadata, RawBandWindow, RawRasterMetadata,
        RawWindow, ReadMetrics, SharedSource, Wanted, WindowSource, enough_for,
        source_window_overhead,
    },
    together::{Together, traffic},
    typed_reduce::TypedBandView,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    ops::RangeInclusive,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

#[cfg(test)]
mod tests;

/// Most rasters of a stack.
pub const MAX_STACK_SOURCES: usize = 4096;
/// Pixels of the tiles of a stack, unless all of its rasters have the same ones.
const TILE_PIXELS: RangeInclusive<usize> = 1 << 14..=1 << 20;

type Visitor<'a> = &'a mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>;

/// A raster, and where its pixels lie on the grid of a stack.
pub(crate) struct Placed {
    pub raster: Arc<SharedSource>,
    pub fits: Vec<Fit>,
    /// Whether the values that a query names as missing are also missing in this raster.
    pub takes_nodata: bool,
}

struct Member {
    raster: MosaicSource,
    takes_nodata: bool,
}

/// Bands that are read from one raster.
struct Share {
    member: usize,
    bands: Vec<usize>,
    /// Their places among all bands that are read.
    places: Vec<usize>,
}

/// Views of the bands of a [`Share`], and of those that came before it.
struct Views<'a> {
    places: &'a [usize],
    own: &'a [TypedBandView<'a>],
    before: Option<&'a Views<'a>>,
}

/// The bands of several rasters as those of one [`WindowSource`].
pub struct StackSource {
    metadata: RasterMetadata,
    raw_metadata: RawRasterMetadata,
    members: Vec<Member>,
    /// The raster of each band, and its band there.
    bands: Vec<[usize; 2]>,
    /// Columns and rows of a tile.
    tile: [usize; 2],
    chunks: Chunks,
    max_bands: [usize; 2],
    /// How many requests a raster can send at the same time.
    requests: usize,
    /// For threads that wait for the servers of several rasters.
    waiting: Permits,
}

impl StackSource {
    /// Stack 1 to [`MAX_STACK_SOURCES`] rasters that have the same pixels.
    pub fn new(rasters: Vec<Box<SharedSource>>) -> Result<Self> {
        Self::new_cancellable(rasters, &AtomicBool::new(false))
    }

    pub fn new_cancellable(
        mut rasters: Vec<Box<SharedSource>>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let requests = rasters.iter().map(|raster| raster.requests_at_once());
        let together = Together::new(rasters.len(), requests.max().unwrap_or(0));
        rasters.iter_mut().for_each(|raster| raster.join(&together));
        Self::of_joined(rasters.into_iter().map(Arc::from).collect(), &[], cancel)
    }

    /// For rasters that have [joined](WindowSource::join) each other, and their names for messages.
    pub(crate) fn of_joined(
        rasters: Vec<Arc<SharedSource>>,
        names: &[String],
        cancel: &AtomicBool,
    ) -> Result<Self> {
        let grid = rasters.first().context("a stack needs a raster")?;
        let grid = grid.metadata().grid.clone();
        for (i, raster) in rasters.iter().enumerate() {
            check_cancel(cancel)?;
            ensure!(
                have_same_pixels(&grid, &raster.metadata().grid),
                "raster {}{} does not have the same pixels as the first one, which a stack needs",
                i + 1,
                names
                    .get(i)
                    .map_or(String::new(), |name| format!(" ({name})"))
            );
        }
        let placed = |raster| Placed {
            raster,
            fits: vec![Fit::SAME],
            takes_nodata: true,
        };
        Self::on_grid(grid, rasters.into_iter().map(placed).collect())
    }

    /// Stack rasters whose pixels consist of those of a grid.
    pub(crate) fn on_grid(grid: Grid, rasters: Vec<Placed>) -> Result<Self> {
        ensure!(
            (1..=MAX_STACK_SOURCES).contains(&rasters.len()),
            "a stack has 1 to {MAX_STACK_SOURCES} rasters"
        );
        let tile = common_tile(&grid, &rasters);
        let canvases = Arc::<Canvases>::default();
        let (mut members, mut bands) = (Vec::with_capacity(rasters.len()), Vec::new());
        let (mut metadata, mut raw_bands) = (Vec::new(), Vec::new());
        let mut identity = blake3::Hasher::new();
        // The number changes when the same rasters give another one.
        identity.update(b"skarve-stack-source-v2\0");
        identity.update(&serde_json::to_vec(&grid)?);
        for (i, placed) in rasters.into_iter().enumerate() {
            let (raster, fits) = (&placed.raster, &placed.fits);
            let raster = MosaicSource::view(raster, grid.clone(), tile, fits, &canvases)?;
            let own = &raster.metadata().bands;
            bands.extend((0..own.len()).map(|band| [i, band]));
            metadata.extend(own.iter().cloned());
            let raw = raster.raw_metadata().context("a view has raw metadata")?;
            raw_bands.extend(raw.bands.iter().cloned());
            identity.update(raster.metadata().source_id.as_bytes());
            identity.update(&[0]);
            members.push(Member {
                raster,
                takes_nodata: placed.takes_nodata,
            });
        }
        ensure!(
            (1..=MAX_BANDS).contains(&bands.len()),
            "a stack has 1 to {MAX_BANDS} bands"
        );
        for (i, band) in raw_bands.iter_mut().enumerate() {
            band.original_band_index = i;
        }
        // A raster is never asked for more bands than it has.
        let least = |most: fn(&MosaicSource) -> usize| {
            let few = members
                .iter()
                .map(|member| (&member.raster, most(&member.raster)));
            let few = few.filter(|(raster, most)| raster.metadata().bands.len() > *most);
            few.map(|(_, most)| most).min().unwrap_or(64)
        };
        let first = &members[0].raster;
        let pixel_convention = first.raw_metadata().map(|raw| raw.pixel_convention.clone());
        let chunks = members.iter().map(|member| member.raster.scan_chunks());
        let chunks = chunks.reduce(|a, b| Chunks {
            bands: a.bands.max(b.bands),
            bytes: a.bytes.max(b.bytes),
        });
        let requests = members
            .iter()
            .map(|member| member.raster.requests_at_once());
        let requests = requests.max().unwrap_or(0);
        Ok(Self {
            max_bands: [
                least(|raster| raster.max_read_bands()),
                least(|raster| raster.max_raw_read_bands()),
            ],
            chunks: chunks.context("a stack needs a raster")?,
            raw_metadata: RawRasterMetadata {
                source_band_count: bands.len(),
                bands: raw_bands,
                pixel_convention: pixel_convention.unwrap_or_default(),
                source_overview: None,
            },
            metadata: RasterMetadata {
                source_id: format!("stack-blake3:{}", identity.finalize().to_hex()),
                grid,
                bands: metadata,
            },
            members,
            bands,
            tile,
            requests,
            waiting: Permits::new(requests),
        })
    }

    /// Sort bands by the raster that has them.
    fn shares(&self, bands: &[usize]) -> Result<Vec<Share>> {
        let mut shares: Vec<Share> = Vec::new();
        for (place, &band) in bands.iter().enumerate() {
            let &[member, band] = self.bands.get(band).context("band index out of range")?;
            let position = shares.iter().position(|share| share.member == member);
            let share = position.unwrap_or_else(|| {
                shares.push(Share {
                    member,
                    bands: Vec::new(),
                    places: Vec::new(),
                });
                shares.len() - 1
            });
            shares[share].bands.push(band);
            shares[share].places.push(place);
        }
        Ok(shares)
    }

    fn of_share(&self, share: &Share) -> &MosaicSource {
        &self.members[share.member].raster
    }

    /// Do something with each raster. If they are on servers, do it with several at the same time.
    fn for_each(&self, work: impl Fn(&MosaicSource) -> Result<()> + Sync) -> Result<()> {
        if self.requests < 2 {
            return (self.members.iter()).try_for_each(|member| work(&member.raster));
        }
        let never = AtomicBool::new(false);
        at_once(&self.waiting, self.members.len(), &never, |i, _| {
            work(&self.members[i].raster)
        })?;
        Ok(())
    }

    /// Read some bands, those of one raster after the other, and put the results into the order in
    /// which they were asked for.
    fn read<T>(
        &self,
        bands: &[usize],
        metrics: &mut ReadMetrics,
        mut read: impl FnMut(&MosaicSource, &[usize]) -> Result<(Vec<T>, ReadMetrics)>,
    ) -> Result<Vec<T>> {
        let mut all: Vec<(usize, T)> = Vec::with_capacity(bands.len());
        for share in self.shares(bands)? {
            let (found, own) = read(self.of_share(&share), &share.bands)?;
            metrics.add(own);
            all.extend(share.places.into_iter().zip(found));
        }
        all.sort_unstable_by_key(|(place, _)| *place);
        Ok(all.into_iter().map(|(_, band)| band).collect())
    }

    /// What some bands need at most, if `of_one` says it for bands of one raster.
    fn bound(
        &self,
        bands: &[usize],
        of_one: impl Fn(&MosaicSource, &[usize]) -> Result<usize>,
    ) -> Result<usize> {
        let mut bytes = source_window_overhead(bands.len());
        for share in self.shares(bands)? {
            bytes = bytes.saturating_add(of_one(self.of_share(&share), &share.bands)?);
        }
        Ok(bytes)
    }
}

/// The tiles in which some rasters are read: if they have different ones, those of most bands.
fn common_tile(grid: &Grid, rasters: &[Placed]) -> [usize; 2] {
    let mut found: Vec<([usize; 2], usize)> = Vec::new();
    let mut all_have = true;
    for Placed { raster, fits, .. } in rasters {
        let tile = raster.scan_tile_grid().and_then(|(width, height)| {
            let &[fit] = &fits[..] else { return None };
            let tile = [width * fit.factor[0], height * fit.factor[1]];
            let lies_there =
                |side: usize| tile[side] > 0 && fit.first[side] % tile[side] as i64 == 0;
            (lies_there(0) && lies_there(1)).then_some(tile)
        });
        let Some(tile) = tile else {
            all_have = false;
            continue;
        };
        let bands = raster.metadata().bands.len();
        match found.iter_mut().find(|(other, _)| *other == tile) {
            Some((_, count)) => *count += bands,
            None => found.push((tile, bands)),
        }
    }
    let pixels = |[width, height]: [usize; 2]| width.min(grid.width) * height.min(grid.height);
    let is_unscaled = rasters
        .iter()
        .all(|placed| placed.fits.iter().all(|fit| fit.factor == [1; 2]));
    if let (true, [(tile, _)]) = (all_have, &found[..])
        && (is_unscaled || pixels(*tile) <= *TILE_PIXELS.end())
    {
        return *tile;
    }
    found.retain(|(tile, _)| TILE_PIXELS.contains(&pixels(*tile)));
    // The first one, if several have the same number of bands.
    let best = found
        .into_iter()
        .reduce(|best, next| if next.1 > best.1 { next } else { best });
    best.map_or([TILE_EDGE; 2], |(tile, _)| tile)
}

/// Read bands of several rasters and pass all of them on. This is done for one raster inside of the
/// other, because a view exists only while its raster is read.
fn visit_all(
    shares: &[Share],
    before: Option<&Views<'_>>,
    read: &dyn Fn(&Share, Visitor<'_>) -> Result<ReadMetrics>,
    metrics: &mut ReadMetrics,
    visitor: Visitor<'_>,
) -> Result<()> {
    let Some((share, others)) = shares.split_first() else {
        let (mut all, mut next) = (Vec::new(), before);
        while let Some(views) = next {
            all.extend(views.places.iter().copied().zip(views.own.iter().copied()));
            next = views.before;
        }
        all.sort_unstable_by_key(|(place, _)| *place);
        let all: Vec<TypedBandView<'_>> = all.into_iter().map(|(_, view)| view).collect();
        return visitor(&all);
    };
    let mut inner = |own: &[TypedBandView<'_>]| {
        ensure!(
            own.len() == share.places.len(),
            "source returned the wrong number of bands"
        );
        let views = Views {
            places: &share.places,
            own,
            before,
        };
        visit_all(others, Some(&views), read, metrics, visitor)
    };
    let own = read(share, &mut inner)?;
    metrics.add(own);
    Ok(())
}

impl WindowSource for StackSource {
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

    fn verify_immutable(&self) -> Result<()> {
        self.for_each(WindowSource::verify_immutable)
    }

    fn verify_before_query(&self) -> Result<()> {
        self.for_each(WindowSource::verify_before_query)
    }

    fn begin_query_budget(&self) -> Result<()> {
        self.for_each(WindowSource::begin_query_budget)
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        let started: Vec<AtomicBool> = (0..self.members.len())
            .map(|_| AtomicBool::new(false))
            .collect();
        let failure = Mutex::new(None);
        let start = |i: usize| {
            match self.members[i].raster.begin_verified_query(renew) {
                Ok(()) => started[i].store(true, Ordering::Release),
                Err(error) => {
                    failure
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .get_or_insert(error);
                }
            }
            Ok(())
        };
        if self.requests < 2 {
            for i in 0..self.members.len() {
                start(i)?;
                if failure
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .is_some()
                {
                    break;
                }
            }
        } else {
            let never = AtomicBool::new(false);
            at_once(&self.waiting, self.members.len(), &never, |i, _| start(i))?;
        }
        if let Some(error) = failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
            for (member, did_start) in self.members.iter().zip(&started) {
                if did_start.load(Ordering::Acquire) {
                    let _ = member.raster.end_verified_query();
                }
            }
            return Err(error);
        }
        Ok(())
    }

    fn end_verified_query(&self) -> Result<()> {
        // The query ends for every member, even if one of them has changed.
        let failure = Mutex::new(None);
        self.for_each(|raster| {
            if let Err(error) = raster.end_verified_query() {
                failure
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get_or_insert(error);
            }
            Ok(())
        })?;
        let failure = failure.into_inner().unwrap_or_else(PoisonError::into_inner);
        failure.map_or(Ok(()), Err)
    }

    fn verify_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let shares = self.shares(bands)?;
        let verify = |share: &Share| {
            self.of_share(share)
                .verify_window(window, &share.bands, cancel)
        };
        shares.iter().try_for_each(verify)
    }

    fn scan_chunks(&self) -> Chunks {
        self.chunks
    }

    fn begin_scan(&self) {
        self.members
            .iter()
            .for_each(|member| member.raster.begin_scan());
    }

    fn end_scan(&self) {
        self.members
            .iter()
            .for_each(|member| member.raster.end_scan());
    }

    fn join(&mut self, others: &Together) {
        for member in &mut self.members {
            member.raster.join(others);
        }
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
        let size = |part: Wanted<'_>, counted: &mut Counted| self.bytes_to_download(part, counted);
        let (enough_for, _) = enough_for(wanted, max_bytes, size);
        let mut parts = Vec::with_capacity(enough_for);
        for part in &wanted[..enough_for] {
            parts.push((part.window, self.shares(part.bands)?));
        }
        let mut members: BTreeMap<usize, Vec<Wanted<'_>>> = BTreeMap::new();
        for (window, shares) in &parts {
            for share in shares {
                if self.of_share(share).requests_at_once() > 0 {
                    let (window, bands) = (*window, &share.bands[..]);
                    let of_member = members.entry(share.member).or_default();
                    of_member.push(Wanted { window, bands });
                }
            }
        }
        let members: Vec<(usize, Vec<Wanted<'_>>)> = members.into_iter().collect();
        let downloads = at_once(&self.waiting, members.len(), cancel, |i, _| {
            let (member, wanted) = &members[i];
            let raster = &self.members[*member].raster;
            all_of(wanted, |wanted| raster.download(wanted, max_bytes, cancel))
        })?;
        Ok(Ahead::of_all(enough_for, downloads))
    }

    fn bytes_to_download(&self, part: Wanted<'_>, counted: &mut Counted) -> usize {
        // Bands that do not exist fail when they are read.
        let shares = self.shares(part.bands).unwrap_or_default();
        let sizes = shares.iter().map(|share| {
            let (window, bands) = (part.window, &share.bands[..]);
            let raster = self.of_share(share);
            raster.bytes_to_download(Wanted { window, bands }, counted)
        });
        sizes.fold(0, usize::saturating_add)
    }

    fn prepare_windows(
        &self,
        windows: &[[usize; 4]],
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        for share in self.shares(bands)? {
            let raster = self.of_share(&share);
            raster.prepare_windows(windows, &share.bands, max_bytes, cancel)?;
        }
        Ok(())
    }

    fn access_layout(&self) -> Value {
        let bands = self
            .members
            .iter()
            .map(|member| member.raster.metadata().bands.len());
        json!({
            "kind": "stack",
            "members": self.members.len(),
            "member_band_counts": bands.collect::<Vec<_>>(),
            "tiled": true,
            "tile_size": self.tile,
            "lossless_raw_capable": true,
        })
    }

    fn diagnostics(&self) -> Value {
        let rasters = self
            .members
            .iter()
            .map(|member| &member.raster as &SharedSource);
        json!({
            "kind": "stack",
            "members": self.members.len(),
            "bands": self.bands.len(),
            "remote": traffic(rasters),
            "adapter_retained_capacity_bytes": self.retained_memory_bound(),
            "decoder_cache_flushes": 0,
            "decoder_cache_reused_chunks": 0,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        let members = self.members.iter();
        let members = members.map(|member| member.raster.retained_memory_bound());
        members.sum::<usize>() + self.bands.len() * size_of::<[usize; 2]>()
    }

    fn read_buffer_bound(&self, width: usize, height: usize, bands: &[usize]) -> Result<usize> {
        self.bound(bands, |raster, bands| {
            raster.read_buffer_bound(width, height, bands)
        })
    }

    fn raw_read_buffer_bound(&self, width: usize, height: usize, bands: &[usize]) -> Result<usize> {
        self.bound(bands, |raster, bands| {
            raster.raw_read_buffer_bound(width, height, bands)
        })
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
        ensure!(
            (1..=self.max_bands[1]).contains(&bands.len()),
            "band index out of range"
        );
        let mut metrics = ReadMetrics::default();
        let mut left = max_bytes;
        let bands = self.read(bands, &mut metrics, |raster, bands| {
            let (window, metrics) = raster
                .read_raw_selected_window_cancellable(x, y, width, height, bands, left, cancel)?;
            let bytes = |band: &RawBandWindow| band.samples_le.len() + band.mask.len();
            left = left.saturating_sub(window.bands.iter().map(bytes).sum());
            Ok((window.bands, metrics))
        })?;
        let window = RawWindow {
            width,
            height,
            bands,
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
        ensure!(
            (1..=self.max_bands[0]).contains(&bands.len()),
            "band index out of range"
        );
        let mut metrics = ReadMetrics::default();
        let mut left = max_bytes;
        let bands = self.read(bands, &mut metrics, |raster, bands| {
            let (window, metrics) = raster
                .read_selected_window_cancellable(x, y, width, height, bands, left, cancel)?;
            let bytes = |band: &Band| band.values.len() * 9;
            left = left.saturating_sub(window.bands.iter().map(bytes).sum());
            Ok((window.bands, metrics))
        })?;
        let raster = Raster {
            grid: self.metadata.grid.shifted_window(x, y, width, height),
            bands,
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
        let mut metrics = ReadMetrics::default();
        let read = |share: &Share, visitor: Visitor<'_>| {
            let raster = self.of_share(share);
            let read = raster.visit_native_tile(
                tile_y,
                tile_x,
                &share.bands,
                max_bytes,
                cancel,
                visitor,
            )?;
            read.context("a view has no tiles")
        };
        visit_all(&self.shares(bands)?, None, &read, &mut metrics, visitor)?;
        Ok(Some(metrics))
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        Wanted { window, bands }: Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: Visitor<'_>,
    ) -> Result<Option<ReadMetrics>> {
        let mut metrics = ReadMetrics::default();
        let read = |share: &Share, visitor: Visitor<'_>| {
            let member = &self.members[share.member];
            let nodata = if member.takes_nodata { nodata } else { &[] };
            let bands = &share.bands[..];
            let wanted = Wanted { window, bands };
            let read = (member.raster)
                .scan_native_tile(tile_y, tile_x, wanted, nodata, max_bytes, cancel, visitor)?;
            read.context("a view has no tiles")
        };
        visit_all(&self.shares(bands)?, None, &read, &mut metrics, visitor)?;
        Ok(Some(metrics))
    }

    /// This needs bands and weights from the same raster.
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
        let weights = weight_band.map(|band| self.bands.get(band).context("no such weight band"));
        let weights = weights.transpose()?;
        let shares = self.shares(bands)?;
        if shares
            .iter()
            .any(|share| weights.is_some_and(|&[member, _]| member != share.member))
        {
            return Ok(None);
        }
        let recipe = Recipe::new(options);
        let mut all = NativeTileReduction::empty(&recipe, bands.len());
        for share in shares {
            let found = self.of_share(&share).reduce_native_tiles(
                tasks,
                &share.bands,
                weights.map(|&[_, band]| band),
                options,
                max_bytes,
                cache_budget_bytes,
                threads,
                cancel,
            )?;
            let found = found.context("a view has no tiles")?;
            for (place, acc) in share.places.into_iter().zip(found.accumulators) {
                all.accumulators[place] = acc;
            }
            all.tiles_read += found.tiles_read;
            all.cache_hits += found.cache_hits;
            all.cache_misses += found.cache_misses;
            all.decoded_bytes += found.decoded_bytes;
            all.raster_io_calls += found.raster_io_calls;
            all.read_decode_ms += found.read_decode_ms;
            all.aggregation_ms += found.aggregation_ms;
            all.max_tile_resident_bytes = all
                .max_tile_resident_bytes
                .max(found.max_tile_resident_bytes);
        }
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
        let places: Option<Vec<[usize; 2]>> = bands
            .iter()
            .map(|&band| self.bands.get(band).copied())
            .collect();
        let places = places.context("band index out of range")?;
        let (mut all, mut first) = (NativeBatchReduction::default(), band_offset);
        for own in places.chunk_by(|a, b| a[0] == b[0]) {
            let own_bands: Vec<usize> = own.iter().map(|&[_, band]| band).collect();
            let found = (self.members[own[0][0]].raster).reduce_native_batch_tiles(
                tiles,
                &own_bands,
                first,
                options,
                max_bytes,
                threads,
                accumulators,
                cancel,
            )?;
            let found = found.context("a view has no tiles")?;
            all.raster_io_calls += found.raster_io_calls;
            all.read_decode_ms += found.read_decode_ms;
            all.reduction_ms += found.reduction_ms;
            all.raw_band_cell_visits += found.raw_band_cell_visits;
            first += own.len();
        }
        Ok(Some(all))
    }
}
