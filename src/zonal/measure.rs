//! The second pass over the zones: find their pixels, read these, and compute the statistics.
use super::{
    ClassOfZone, Engine, TILE_BYTES, Weighting, lock,
    pixels::{Piece, Pixels},
    supply::Supply,
    survey::{Placed, Reader, Survey},
    tally::{Memory, Needs, State, Weights},
    tiling::{Tiling, tile_at, tile_key},
};
use crate::{
    coverage::{Covered, Expected, Scratch, Zone},
    large_chunks::LARGE_CHUNK_BYTES,
    model::Sum,
    parallel,
    reducers::Reducers,
    source::Wanted,
    typed_reduce::{SEPARATED, TypedBandView, are_far_apart, separate_bands},
};
use anyhow::{Context, Result, ensure};
use rayon::slice::ParallelSliceMut;
use std::{
    collections::BTreeMap,
    ops::Range,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
};

/// How much is taken on at the same time. Results do not depend on it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    /// Zones that are sorted together. If there are more, they take turns.
    pub zones: usize,
    /// Pixels in a block of tiles.
    pub block: u64,
    /// Corners of all divided zones. Each takes 48 bytes.
    pub corners: u64,
    /// Memory for the statistics of all divided zones.
    pub states: u64,
    /// Entries for covered pixels that a worker collects before it reads the tiles.
    pub entries: usize,
    /// Memory for the statistics of these zones, for one worker and for all of them.
    pub worker: u64,
    pub workers: u64,
    /// Bands for which the statistics of a zone are held.
    pub bands: usize,
    /// Pixels of a zone whose quantiles are computed from all values.
    pub quantiles: u64,
}

pub(super) const LIMITS: Limits = Limits {
    zones: 1 << 22,
    block: 1 << 22,
    corners: 1 << 22,
    states: 512 << 20,
    entries: 1 << 20,
    worker: 64 << 20,
    workers: 1 << 30,
    bands: 1024,
    quantiles: 1 << 22,
};

/// Most entries for the pixels of one zone in one block.
const MAX_ENTRIES: usize = 1 << 28;
/// Memory for one value, if all values of a zone are kept.
const VALUE_BYTES: u64 = 24;
/// Work is divided into about this many tasks.
const TASKS_PER_THREAD: usize = 16;
/// Chunks of a tile for which the cache of a source is large enough, also with several threads.
const KEPT_BYTES: usize = 4 << 20;
/// Without weights, bands are read together until they have this size.
const READ_BYTES: usize = 1 << 20;

/// Gets a band of a tile with its position in a list, and what the pixels weigh.
type Visit<'a> = dyn FnMut(usize, &TypedBandView<'_>, Weights<'_>) -> Result<()> + 'a;

/// Bands that are read together.
pub(super) struct Group {
    /// The positions of these bands in the list of all that are wanted.
    places: Range<usize>,
    /// In the raster. If the band with the weights is not one of those that are wanted, it is the
    /// last.
    pub bands: Vec<usize>,
    /// Position of the weights in `bands`.
    weights: Option<usize>,
}

impl Engine<'_> {
    /// Most memory for the statistics of a zone for one band, while it is held as `parts` parts.
    fn state_bytes(&self, pixels: u64, parts: u64) -> u64 {
        let needs = &self.needs;
        let more = if needs.recipe.extended {
            size_of::<Reducers>()
        } else {
            0
        };
        // Equal values are combined now and then.
        let values = pixels.min(self.distinct.saturating_mul(4));
        let lists = [
            self.keeps_values,
            needs.areas_by_value,
            needs.weights_by_value,
        ];
        let lists = lists.into_iter().filter(|&is_kept| is_kept).count() as u64;
        parts * (size_of::<Option<State>>() + more) as u64 + lists * values * VALUE_BYTES
    }

    /// Compute the statistics of all zones of a survey.
    pub(super) fn measure(&self, survey: &Survey) -> Result<()> {
        let limits = &self.limits;
        let at_once = self.query.bands.len().min(limits.bands);
        let tiling = Tiling::new(self.query.source);
        let recipe = &self.needs.recipe;
        let selects = recipe.quantiles && !recipe.classes && self.distinct == u64::MAX;
        let mut order = Vec::with_capacity(survey.found.len());
        let (mut heavy, mut large, mut pixels) = (Vec::new(), Vec::new(), 0);
        let mut classes = Vec::new();
        for (position, found) in survey.found.iter().enumerate() {
            let area = match found.state {
                Placed::Invalid => continue,
                Placed::Empty => f64::NAN,
                Placed::Outside => 1.,
                Placed::Ready => {
                    let window = found.window();
                    let key = tile_key(window[0] / tiling.tile[0], window[1] / tiling.tile[1]);
                    let place = (key, position as u32);
                    let bytes = self.state_bytes(found.pixels(), tiling.tiles(window));
                    if selects && found.pixels() > limits.quantiles {
                        large.push(position);
                    } else if bytes.saturating_mul(at_once as u64) > limits.worker {
                        heavy.push(place);
                    } else {
                        pixels += found.pixels();
                        order.push(place);
                    }
                    continue;
                }
            };
            let nothing = self.query.bands.iter().map(|_| State::new(&self.needs));
            let index = survey.first + position;
            self.finish(index, area, 0, nothing, &mut classes)?;
        }
        self.keep(&mut classes)?;

        parallel::install(self.threads, || order.par_sort_unstable())?;
        let blocks = tiling.with_blocks_for(pixels, limits.block);
        let mut rest = &order[..];
        while !rest.is_empty() {
            // Divided zones stay in memory until their last block is done.
            let (mut corners, mut bytes) = (0, 0);
            let end = rest.iter().position(|&(_, position)| {
                let found = &survey.found[position as usize];
                let window = found.window();
                if !blocks.divides(window) {
                    return false;
                }
                corners += u64::from(found.corners);
                bytes += self.state_bytes(found.pixels(), blocks.tiles(window)) * at_once as u64;
                corners > limits.corners || bytes > limits.states
            });
            let (batch, later) = rest.split_at(end.map_or(rest.len(), |n| n.max(1)));
            self.measure_batch(survey, blocks, batch, at_once)?;
            rest = later;
        }
        for place in heavy {
            let found = &survey.found[place.1 as usize];
            let bytes = self.state_bytes(found.pixels(), tiling.tiles(found.window()));
            let at_once = (limits.states / bytes).clamp(1, at_once as u64) as usize;
            let blocks = tiling.with_blocks_for(found.pixels(), limits.block);
            self.measure_batch(survey, blocks, &[place], at_once)?;
        }
        for position in large {
            self.measure_large(survey, position, tiling)?;
        }
        Ok(())
    }

    fn measure_batch(
        &self,
        survey: &Survey,
        tiling: Tiling,
        order: &[(u64, u32)],
        bands_at_once: usize,
    ) -> Result<()> {
        let bands = self.query.bands.len();
        for first in (0..bands).step_by(bands_at_once) {
            let bands = first..(first + bands_at_once).min(bands);
            let (batch, jobs, tasks) = Batch::new(self, survey, tiling, order, bands)?;
            let workers = self.workers.min(tasks.len());
            parallel::map_with(
                workers,
                tasks.len(),
                self.query.cancel,
                || Worker::new(&batch, workers),
                |worker, i| worker.run(&jobs[tasks[i].jobs.clone()], tasks[i].group),
            )?;
        }
        Ok(())
    }

    /// Divide bands into groups that are read together.
    pub(super) fn groups(&self, tiling: &Tiling, bands: &[usize]) -> Vec<Group> {
        let source = self.query.source;
        let mut most = tiling.bands_at_once(source, TILE_BYTES / self.workers);
        if self.weights.is_some() {
            most = most.max(2) - 1;
        } else {
            // What was just decoded is still in the cache of the processor.
            let few = READ_BYTES / tiling.tile_bytes(source);
            most = most.min(few.max(source.scan_chunks().bands).max(1));
        }
        let group = |(i, wanted): (usize, &[usize])| {
            let mut bands = wanted.to_vec();
            let weights = self.weights.map(|band| {
                bands.iter().position(|&b| b == band).unwrap_or_else(|| {
                    bands.push(band);
                    bands.len() - 1
                })
            });
            Group {
                places: i * most..i * most + wanted.len(),
                bands,
                weights,
            }
        };
        bands.chunks(most).enumerate().map(group).collect()
    }

    /// Read some bands of a tile. `ready` is called before each group, and `visit` gets each band
    /// with its position in the list of all that are wanted. It may only look at the weights of the
    /// pixels that are wanted, from one column and row to before another one.
    pub(super) fn read_tile(
        &self,
        tiling: &Tiling,
        tile: u64,
        wanted: impl FnOnce() -> [usize; 4],
        groups: &[Group],
        ready: &mut dyn FnMut() -> Result<()>,
        visit: &mut Visit<'_>,
    ) -> Result<()> {
        if groups.is_empty() {
            return Ok(());
        }
        // Trigger download/read-ahead for the first group (and any external weights for this tile)
        // before reading the external weights raster or value bands.
        ready()?;
        let window = tiling.window(tile_at(tile));
        let mut run_with_weights =
            |areas: Option<&TypedBandView<'_>>, ext_weights: Option<&TypedBandView<'_>>| {
                self.read_bands(
                    tiling,
                    tile,
                    groups,
                    ready,
                    &mut |band, view, band_weights| {
                        let chosen = match self.query.weights {
                            Weighting::Area => areas,
                            Weighting::Source { .. } => ext_weights,
                            Weighting::Band(_) => band_weights,
                            Weighting::None => None,
                        };
                        visit(band, view, Weights { chosen, areas })
                    },
                )
            };
        let mut with_ext = |areas: Option<&TypedBandView<'_>>| {
            self.with_external_weights(window, |ext_w| run_with_weights(areas, ext_w))
        };
        let Some(ground) = &self.ground else {
            return with_ext(None);
        };
        ground.with(window, wanted(), self.query.cancel, |areas| {
            let areas = TypedBandView::of(areas, None, window[2], window[3]);
            with_ext(Some(&areas))
        })
    }

    /// Borrow a [`TypedBandView`] of the external weights raster aligned to `window`.
    fn with_external_weights(
        &self,
        window: [usize; 4],
        mut visit: impl FnMut(Option<&TypedBandView<'_>>) -> Result<()>,
    ) -> Result<()> {
        let Some(ew) = self.external_weights else {
            return visit(None);
        };
        let [_, _, vw, vh] = window;
        let cancel = self.query.cancel;
        let Some(([wx, wy, rw, rh], dx, dy)) = ew.overlap(window) else {
            let zeros = vec![0u8; vw * vh];
            let empty = TypedBandView {
                samples_le: &zeros,
                mask: Some(&zeros),
                width: vw,
                height: vh,
                scalar_type: crate::source::RawScalarType::Byte,
                pixel_stride_bytes: 1,
                band_offset_bytes: 0,
                nodata: None,
                scale: 1.0,
                offset: 0.0,
            };
            return visit(Some(&empty));
        };
        // Fast zero-copy path when the weights tile matches the value window exactly.
        if dx == 0 && dy == 0 && rw == vw && rh == vh {
            if let Some((wtw, wth)) = ew.source.scan_tile_grid()
                && wtw > 0
                && wth > 0
                && wx % wtw == 0
                && wy % wth == 0
                && rw == wtw.min(ew.size[0] - wx)
                && rh == wth.min(ew.size[1] - wy)
            {
                let (wtx, wty) = (wx / wtw, wy / wth);
                let mut inner = |views: &[TypedBandView<'_>]| {
                    ensure!(
                        views.len() == 1,
                        "weights source returned unexpected band count"
                    );
                    visit(Some(&views[0]))
                };
                if ew
                    .source
                    .scan_native_tile(wty, wtx, &[ew.band], TILE_BYTES, cancel, &mut inner)?
                    .is_some()
                {
                    return Ok(());
                }
            }
            let (raster, _) = ew.source.read_selected_window_cancellable(
                wx,
                wy,
                rw,
                rh,
                &[ew.band],
                TILE_BYTES,
                cancel,
            )?;
            let band = &raster.bands[0];
            let mask = band.valid.contains(&false).then_some(&band.valid[..]);
            let view = TypedBandView::of(&band.values, mask, vw, vh);
            return visit(Some(&view));
        }
        // Partial overlap: read the clipped sub-window and pad outside cells as invalid.
        let (raster, _) = ew.source.read_selected_window_cancellable(
            wx,
            wy,
            rw,
            rh,
            &[ew.band],
            TILE_BYTES,
            cancel,
        )?;
        let src = &raster.bands[0];
        let mut values = vec![0.0f64; vw * vh];
        let mut valid = vec![false; vw * vh];
        for row in 0..rh {
            let s0 = row * rw;
            let d0 = (dy + row) * vw + dx;
            values[d0..d0 + rw].copy_from_slice(&src.values[s0..s0 + rw]);
            valid[d0..d0 + rw].copy_from_slice(&src.valid[s0..s0 + rw]);
        }
        let view = TypedBandView::of(&values, Some(&valid), vw, vh);
        visit(Some(&view))
    }

    /// Read some bands of a tile, and the band with the weights if there is one.
    fn read_bands(
        &self,
        tiling: &Tiling,
        tile: u64,
        groups: &[Group],
        ready: &mut dyn FnMut() -> Result<()>,
        visit: &mut dyn FnMut(usize, &TypedBandView<'_>, Option<&TypedBandView<'_>>) -> Result<()>,
    ) -> Result<()> {
        let query = self.query;
        for (gi, group) in groups.iter().enumerate() {
            if gi > 0 {
                ready()?;
            }
            let mut each = |views: &[TypedBandView<'_>]| {
                ensure!(
                    views.len() == group.bands.len(),
                    "source returned the wrong number of bands"
                );
                let (first, weights) = (group.places.start, group.weights.map(|w| &views[w]));
                let views = &views[..group.places.len()];
                if !are_far_apart(views) {
                    let mut views = views.iter().enumerate();
                    return views.try_for_each(|(i, view)| visit(first + i, view, weights));
                }
                let mut buffer = Vec::new();
                for (part, views) in views.chunks(SEPARATED).enumerate() {
                    let first = first + part * SEPARATED;
                    for (i, view) in separate_bands(views, &mut buffer).iter().enumerate() {
                        visit(first + i, view, weights)?;
                    }
                }
                Ok(())
            };
            tiling.read(
                query.source,
                tile_at(tile),
                &group.bands,
                &query.nodata,
                query.cancel,
                &mut each,
            )?;
        }
        Ok(())
    }
}

/// Marks a job for a zone that is not divided.
const WHOLE: u32 = u32::MAX;

/// Work on one zone, or on the part of it in one block.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Job {
    /// The first tile that the job can need.
    key: u64,
    /// Position in [`Survey::found`], or in [`Batch::zones`] if the zone is divided.
    zone: u32,
    /// How many blocks of the zone come before this one.
    block: u32,
}

/// Statistics of a zone in some of its tiles.
#[derive(Default)]
pub(super) struct Part {
    /// Covered area, with or without data.
    pub selected: Sum,
    /// One for each band, or none if there are no pixels.
    pub states: Vec<State>,
}

impl Part {
    /// Merge the parts of a zone, which must come in the order of their tiles.
    pub fn merge_into(self, total: &mut Option<Part>, needs: &Needs) -> Result<()> {
        let Some(total) = total else {
            *total = Some(self);
            return Ok(());
        };
        total.selected.merge(self.selected);
        for (state, next) in total.states.iter_mut().zip(self.states) {
            state.merge(needs, next)?;
        }
        Ok(())
    }
}

/// A zone that several workers share.
struct Divided {
    /// Position in [`Survey::found`].
    position: u32,
    blocks: u32,
    expected: Expected,
    /// Is dropped after the last block.
    zone: Mutex<Option<Arc<Zone>>>,
    /// One for each group of bands.
    merged: Vec<Mutex<Merged>>,
    /// Groups of bands that are not complete.
    left: AtomicUsize,
}

#[derive(Default)]
struct Merged {
    total: Option<Part>,
    /// Blocks that `total` holds. They are merged in order.
    blocks: u32,
    /// Blocks that were done before an earlier one: their tiles in order.
    waiting: BTreeMap<u32, Vec<Part>>,
}

impl Divided {
    fn new(position: u32, zone: Zone, blocks: usize) -> Self {
        Self {
            position,
            blocks: blocks as u32,
            expected: zone.expected,
            zone: Mutex::new(Some(Arc::new(zone))),
            merged: Vec::new(),
            left: AtomicUsize::new(0),
        }
    }

    /// Prepare for so many groups of bands.
    fn divide_bands(&mut self, groups: usize) {
        self.merged.resize_with(groups, Mutex::default);
        self.left = AtomicUsize::new(groups);
    }

    /// Add the tiles of a block. Returns the whole zone when all blocks are there.
    fn add(
        &self,
        block: u32,
        group: usize,
        tiles: Vec<Part>,
        needs: &Needs,
    ) -> Result<Option<Part>> {
        let merged = &mut *lock(&self.merged[group]);
        merged.waiting.insert(block, tiles);
        while let Some(tiles) = merged.waiting.remove(&merged.blocks) {
            merged.blocks += 1;
            for tile in tiles {
                tile.merge_into(&mut merged.total, needs)?;
            }
        }
        if merged.blocks < self.blocks {
            return Ok(None);
        }
        if self.left.fetch_sub(1, Ordering::Relaxed) == 1 {
            *lock(&self.zone) = None;
        }
        Ok(Some(merged.total.take().unwrap_or_default()))
    }
}

/// What a worker does without a break.
#[derive(Clone, Debug)]
struct Task {
    jobs: Range<usize>,
    /// Position in [`Batch::groups`].
    group: usize,
}

/// Zones that are measured together, for some of the bands.
struct Batch<'a> {
    engine: &'a Engine<'a>,
    survey: &'a Survey,
    tiling: Tiling,
    zones: Vec<Divided>,
    /// Positions in [`Query::bands`](super::Query::bands). A task computes one group.
    groups: Vec<Range<usize>>,
    /// Whether the chunks of a tile are so large that the source shares them between threads.
    shares_chunks: bool,
    /// Whether they stay in memory for the next task that needs them.
    keeps_chunks: bool,
}

impl<'a> Batch<'a> {
    fn new(
        engine: &'a Engine<'a>,
        survey: &'a Survey,
        tiling: Tiling,
        order: &[(u64, u32)],
        bands: Range<usize>,
    ) -> Result<(Self, Vec<Job>, Vec<Task>)> {
        let window = |position: u32| survey.found[position as usize].window();
        let mut jobs = Vec::with_capacity(order.len());
        let mut divided = Vec::new();
        for &(key, zone) in order {
            if tiling.divides(window(zone)) {
                divided.push(zone);
            } else {
                jobs.push(Job {
                    key,
                    zone,
                    block: WHOLE,
                });
            }
        }
        let placed = parallel::map_with(
            engine.threads,
            divided.len(),
            engine.query.cancel,
            || Ok((Reader::new(engine)?, Scratch::default())),
            |(reader, scratch), i| {
                reader.read_again(survey, divided[i] as usize)?;
                let mut zone = std::mem::take(&mut reader.zone);
                let blocks = tiling.blocks_of(&mut zone, scratch);
                zone.shrink();
                Ok((Divided::new(divided[i], zone, blocks.len()), blocks))
            },
        )?;
        let mut zones = Vec::with_capacity(placed.len());
        for (i, (zone, blocks)) in placed.into_iter().enumerate() {
            for (block, key) in blocks.into_iter().enumerate() {
                let bounds = tiling.in_block(window(zone.position), tiling.block_at(key));
                let [x, y] = [0, 1].map(|axis| bounds[axis] / tiling.tile[axis]);
                jobs.push(Job {
                    key: tile_key(x, y),
                    zone: i as u32,
                    block: block as u32,
                });
            }
            zones.push(zone);
        }
        parallel::install(engine.threads, || jobs.par_sort_unstable())?;

        // Several tasks may need the same tile. If its chunks do not stay in memory until then, it
        // is better to divide the bands between tasks than the zones.
        let source = engine.query.source;
        let chunks = source.scan_chunks();
        let shares_chunks = chunks.bytes > LARGE_CHUNK_BYTES;
        let together = if shares_chunks { SEPARATED } else { usize::MAX };
        let together = together.min(chunks.bands).clamp(1, bands.len());
        let most_groups = bands.len().div_ceil(together);
        let blocks = jobs.chunk_by(|a, b| tiling.block_of(a.key) == tiling.block_of(b.key));
        let wanted = (engine.threads * TASKS_PER_THREAD).div_ceil(blocks.count().max(1));
        let groups = wanted.clamp(1, most_groups);
        let size = most_groups.div_ceil(groups) * together;
        let groups: Vec<Range<usize>> = (bands.clone().step_by(size))
            .map(|first| first..(first + size).min(bands.end))
            .collect();
        zones
            .iter_mut()
            .for_each(|zone| zone.divide_bands(groups.len()));
        let batch = Self {
            engine,
            survey,
            tiling,
            zones,
            shares_chunks,
            keeps_chunks: shares_chunks
                || size == together
                || size * tiling.tile_bytes(source) <= KEPT_BYTES,
            groups,
        };
        // Zones that pass a corner of the raster without touching it.
        let mut classes = Vec::new();
        for zone in batch.zones.iter().filter(|zone| zone.blocks == 0) {
            let (nothing, classes) = (std::iter::empty(), &mut classes);
            batch.finish_zone(zone.position, zone.expected, 0., &bands, nothing, classes)?;
        }
        engine.keep(&mut classes)?;
        let tasks = batch.tasks(&jobs);
        Ok((batch, jobs, tasks))
    }

    /// Put neighbors together, until that is a sizable piece of work.
    fn tasks(&self, jobs: &[Job]) -> Vec<Task> {
        let bands = self.groups[0].len() as u64;
        let effort = |job: &Job| {
            let (window, corners) = if job.block == WHOLE {
                let found = &self.survey.found[job.zone as usize];
                (found.window(), found.corners)
            } else {
                let zone = &self.zones[job.zone as usize];
                let window = self.survey.found[zone.position as usize].window();
                (
                    self.tiling.in_block(window, self.tiling.block_of(job.key)),
                    0,
                )
            };
            let pixels = window[2].saturating_sub(window[0]) * window[3].saturating_sub(window[1]);
            4096 + 64 * u64::from(corners) + bands * pixels as u64
        };
        let total = jobs.iter().map(effort).sum::<u64>() * self.groups.len() as u64;
        let wanted = (self.engine.threads * TASKS_PER_THREAD) as u64;
        let enough = (total / wanted).clamp(1 << 20, 1 << 24);
        let block = |job: &Job| self.tiling.block_of(job.key);
        let (mut tasks, mut first, mut sum) = (Vec::new(), 0, 0);
        for (i, job) in jobs.iter().enumerate() {
            sum += effort(job);
            let next = jobs.get(i + 1);
            let can_end = self.keeps_chunks || next.is_none_or(|next| block(next) != block(job));
            if (sum >= enough && can_end) || next.is_none() {
                tasks.extend((0..self.groups.len()).map(|group| Task {
                    jobs: first..i + 1,
                    group,
                }));
                (first, sum) = (i + 1, 0);
            }
        }
        if !self.shares_chunks {
            return tasks;
        }
        // Start with different chunks, so that the workers do not wait for the same one.
        let place = |task: &Task| block(&jobs[task.jobs.start]);
        let places: Vec<&[Task]> = tasks.chunk_by(|a, b| place(a) == place(b)).collect();
        let mut mixed = Vec::with_capacity(tasks.len());
        for places in places.chunks(self.engine.threads) {
            let longest = places.iter().map(|tasks| tasks.len()).max().unwrap_or(0);
            for i in 0..longest {
                mixed.extend(places.iter().filter_map(|tasks| tasks.get(i)).cloned());
            }
        }
        mixed
    }

    /// Check the area that was found for a zone, and write its values for some bands. There are no
    /// states if it has no pixels.
    fn finish_zone(
        &self,
        position: u32,
        expected: Expected,
        selected: f64,
        bands: &Range<usize>,
        states: impl Iterator<Item = State>,
        classes: &mut Vec<ClassOfZone>,
    ) -> Result<()> {
        let index = self.survey.first + position as usize;
        expected
            .check(selected)
            .with_context(|| format!("zone {index}"))?;
        let engine = self.engine;
        let mut states = states.peekable();
        if states.peek().is_some() {
            return engine.finish(index, expected.area, bands.start, states, classes);
        }
        let nothing = bands.clone().map(|_| State::new(&engine.needs));
        engine.finish(index, expected.area, bands.start, nothing, classes)
    }
}

/// A job whose pixels were found, but not read yet.
struct Open {
    job: Job,
    expected: Expected,
    /// Its first piece, which takes in the others.
    first: Option<usize>,
    selected: Sum,
    /// Only if the zone is divided.
    tiles: Vec<Part>,
}

struct Worker<'a> {
    batch: &'a Batch<'a>,
    /// How many there are.
    workers: usize,
    supply: Supply<'a>,
    group: usize,
    reader: Reader<'a>,
    /// An own copy.
    needs: Needs,
    scratch: Scratch,
    covered: Covered,
    /// The pixels of all open jobs, by their position in `open`.
    pixels: Pixels,
    open: Vec<Open>,
    /// For each piece one state per band.
    states: Vec<Option<State>>,
    /// Memory that `states` can need.
    bytes: u64,
    classes: Vec<ClassOfZone>,
    memory: Memory,
}

impl<'a> Worker<'a> {
    fn new(batch: &'a Batch<'a>, workers: usize) -> Result<Self> {
        Ok(Self {
            batch,
            workers,
            supply: Supply::new(batch.engine, workers),
            group: 0,
            reader: Reader::new(batch.engine)?,
            needs: batch.engine.needs.copy(),
            scratch: Scratch::default(),
            covered: Covered::default(),
            pixels: Pixels::default(),
            open: Vec::new(),
            states: Vec::new(),
            bytes: 0,
            classes: Vec::new(),
            memory: Memory::default(),
        })
    }

    /// Work on jobs for one group of bands.
    fn run(&mut self, jobs: &[Job], group: usize) -> Result<()> {
        self.group = group;
        let batch = self.batch;
        let bands = batch.groups[group].len() as u64;
        let (engine, tiling) = (batch.engine, &batch.tiling);
        let limits = &engine.limits;
        let most_bytes = limits.worker.min(limits.workers / self.workers as u64);
        // More workers than threads have to share their memory.
        let most_entries = limits.entries * engine.threads.min(self.workers) / self.workers;
        self.supply.begin()?;
        for &job in jobs {
            self.covered.spans.clear();
            self.covered.cells.clear();
            let shared;
            let (zone, window) = if job.block == WHOLE {
                self.reader.read_again(batch.survey, job.zone as usize)?;
                (&self.reader.zone, self.reader.zone.window)
            } else {
                shared = lock(&batch.zones[job.zone as usize].zone).clone();
                let zone = shared.as_deref().context("a zone was dropped too early")?;
                (zone, tiling.in_block(zone.window, tiling.block_of(job.key)))
            };
            zone.scan(
                engine.grid,
                window,
                &mut self.scratch,
                &mut self.covered,
                MAX_ENTRIES,
                engine.query.cancel,
            )?;
            let before = self.pixels.pieces.len();
            let open = self.open.len() as u32;
            self.pixels.add(&self.covered, window, tiling, open);
            self.open.push(Open {
                job,
                expected: zone.expected,
                first: None,
                selected: Sum::default(),
                tiles: Vec::new(),
            });
            let pieces = (self.pixels.pieces.len() - before) as u64;
            let bytes = engine.state_bytes(self.covered.pixels() as u64, pieces);
            self.bytes += bytes * bands;
            if self.pixels.len() >= most_entries || self.bytes >= most_bytes {
                self.flush()?;
            }
        }
        self.flush()?;
        self.supply.end();
        engine.keep(&mut self.classes)
    }

    /// Read the tiles of all open jobs, and complete these.
    fn flush(&mut self) -> Result<()> {
        let batch = self.batch;
        let engine = batch.engine;
        let group = &batch.groups[self.group];
        let (bands, raster_bands) = (group.len(), &engine.query.bands[group.clone()]);
        let (needs, memory) = (&self.needs, &mut self.memory);
        self.pixels
            .pieces
            .sort_unstable_by_key(|p| (p.tile, p.owner));
        let pieces = &self.pixels.pieces[..];
        self.states.clear();
        (self.states).resize_with(pieces.len() * bands, || Some(State::new(needs)));
        let groups = engine.groups(&batch.tiling, raster_bands);
        // What is read, in this order: each group of each tile.
        let tiles: Vec<&[Piece]> = pieces.chunk_by(|a, b| a.tile == b.tile).collect();
        let part = |i: usize| Wanted {
            window: batch
                .tiling
                .window(tile_at(tiles[i / groups.len()][0].tile)),
            bands: &groups[i % groups.len()].bands,
        };
        let (mut next, parts) = (0, tiles.len() * groups.len());
        let mut ready = || {
            next += 1;
            self.supply.get((next - 1..parts).map(part))
        };
        let mut states = &mut self.states[..];
        for &pieces in &tiles {
            let (these, others) = states.split_at_mut(pieces.len() * bands);
            states = others;
            let tile = pieces[0].tile;
            let tile_window = batch.tiling.window(tile_at(tile));
            let tile_origin = [tile_window[0], tile_window[1]];
            let mut each = |band: usize, view: &TypedBandView<'_>, weights: Weights<'_>| {
                for (piece, states) in pieces.iter().zip(these.chunks_mut(bands)) {
                    let state = states[band].as_mut().context("a state was used twice")?;
                    let (spans, cells) = self.pixels.of(piece);
                    let cancel = engine.query.cancel;
                    state.add(
                        needs,
                        view,
                        weights,
                        tile_origin,
                        spans,
                        cells,
                        memory,
                        cancel,
                    )?;
                }
                Ok(())
            };
            let wanted = || self.pixels.bounds(pieces);
            engine.read_tile(&batch.tiling, tile, wanted, &groups, &mut ready, &mut each)?;
        }

        for (i, piece) in pieces.iter().enumerate() {
            let selected = self.pixels.area(piece);
            let open = &mut self.open[piece.owner as usize];
            if open.job.block != WHOLE {
                let states = self.states[i * bands..][..bands].iter_mut();
                open.tiles.push(Part {
                    selected,
                    states: states.filter_map(Option::take).collect(),
                });
            } else if let Some(first) = open.first {
                open.selected.merge(selected);
                for band in 0..bands {
                    let next = self.states[i * bands + band].take();
                    let total = self.states[first * bands + band].as_mut();
                    let (total, next) = total.zip(next).context("a state was used twice")?;
                    total.merge(needs, next)?;
                }
            } else {
                open.first = Some(i);
                open.selected = selected;
            }
        }
        for open in self.open.drain(..) {
            let (expected, classes) = (open.expected, &mut self.classes);
            if open.job.block != WHOLE {
                let zone = &batch.zones[open.job.zone as usize];
                if let Some(whole) = zone.add(open.job.block, self.group, open.tiles, needs)? {
                    let (selected, states) = (whole.selected.value(), whole.states.into_iter());
                    batch.finish_zone(zone.position, expected, selected, group, states, classes)?;
                }
                continue;
            }
            let states = open.first.map(|first| {
                let states = self.states[first * bands..][..bands].iter_mut();
                states.filter_map(Option::take)
            });
            let (selected, states) = (open.selected.value(), states.into_iter().flatten());
            batch.finish_zone(open.job.zone, expected, selected, group, states, classes)?;
        }
        self.pixels.clear();
        self.bytes = 0;
        Ok(())
    }
}
