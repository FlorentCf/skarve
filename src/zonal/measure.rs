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
    coverage::{Bounds, Covered, Expected, Scratch, Zone},
    model::Sum,
    parallel,
    reducers::Reducers,
    shared_chunks::LARGE_CHUNK_BYTES,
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
    quantiles: 1 << 23,
};

/// Most entries for the pixels of one zone in one block.
const MAX_ENTRIES: usize = 1 << 28;
/// Memory for one value, if all values of a zone are kept, and if each has a weight.
const VALUE_BYTES: u64 = 8;
const WEIGHTED_VALUE_BYTES: u64 = 24;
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
        let weighted = [
            self.keeps_values && needs.weighs_in_recipe,
            needs.areas_by_value,
            needs.weights_by_value,
        ];
        let weighted = weighted.into_iter().filter(|&is_kept| is_kept).count() as u64;
        let mut bytes = weighted * WEIGHTED_VALUE_BYTES;
        if self.keeps_values && !needs.weighs_in_recipe {
            bytes += VALUE_BYTES;
        }
        parts * (size_of::<Option<State>>() + more) as u64 + values * bytes
    }

    /// Whether a zone crossing block boundaries should be split into per-block [`Divided`] jobs
    /// rather than scanned once as a `WHOLE` job.
    fn should_divide(
        &self,
        tiling: &Tiling,
        found: &super::survey::Found,
        order_len: usize,
        bands: usize,
    ) -> bool {
        let window = found.window();
        if !tiling.divides(window) {
            return false;
        }
        // Simple polygons (e.g. rectangles) scan per block cheaply; keeping them strictly
        // block-divided preserves exact tile locality and zero cross-worker tile overlap.
        if found.corners < 16 {
            return true;
        }
        // Remote queries stay strictly block-divided so concurrent workers do not fetch
        // overlapping border tiles across network range requests.
        if self.requests > 0 {
            return true;
        }
        // Keep few-zone multi-core queries block-divided so a single zone straddling blocks
        // can parallelize across cores.
        if self.workers > 1 && order_len < self.workers.saturating_mul(4) {
            return true;
        }
        // When multiple workers run concurrently, WHOLE zones crossing tile borders can touch up
        // to 4 tiles each; divide by block if a single tile's decoded footprint (including all
        // bands inside a pixel-interleaved chunk) exceeds KEPT_BYTES/4 so concurrent workers own
        // disjoint tiles and do not thrash the local tile cache.
        if self.workers > 1 {
            let source = self.query.source;
            let footprint = source
                .scan_chunks()
                .bytes
                .max(bands.saturating_mul(tiling.tile_bytes(source)));
            if footprint > KEPT_BYTES / 4 {
                return true;
            }
        }
        // Only keep compact zones (at most one block wide/tall, touching at most a 2x2 tile
        // corner) WHOLE when they comfortably fit within per-worker pixel and state budgets.
        let [bw, bh] = tiling.block();
        let w = window[2].saturating_sub(window[0]);
        let h = window[3].saturating_sub(window[1]);
        let tiles = tiling.tiles(window);
        if w > bw || h > bh || tiles > 4 {
            return true;
        }
        let workers = self.workers.max(1);
        let most_bytes = self.limits.worker.min(self.limits.workers / workers as u64);
        let most_entries = (self.limits.entries * self.threads.min(workers) / workers) as u64;
        let state_bytes = self
            .state_bytes(found.pixels(), tiles)
            .saturating_mul(bands as u64);
        found.pixels() > most_entries / 4 || state_bytes > most_bytes / 4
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
                if !self.should_divide(&blocks, found, rest.len(), at_once) {
                    return false;
                }
                let window = found.window();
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
                |worker, i| {
                    let task = &tasks[i];
                    worker.run(&jobs[task.jobs.clone()], task.group, task.split_block)
                },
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
    /// with its position in the list of all that are wanted. It may only look at the pixels and
    /// weights in a part of the tile.
    pub(super) fn read_tile(
        &self,
        tiling: &Tiling,
        (tile, part): (u64, Bounds),
        tight: bool,
        groups: &[Group],
        ready: &mut dyn FnMut() -> Result<()>,
        visit: &mut Visit<'_>,
    ) -> Result<()> {
        if groups.is_empty() {
            return Ok(());
        }
        let (window, view_shift) = tiling.read_window(tile, part, tight);
        let ground_part = if view_shift == [0, 0] {
            part.0
        } else {
            [0, 0, window[2], window[3]]
        };
        let mut read = |areas: Option<&TypedBandView<'_>>| {
            self.read_bands(
                tiling,
                (tile, part),
                tight,
                groups,
                ready,
                &mut |band, view, stored| {
                    let chosen = match self.query.weights {
                        Weighting::Area => areas,
                        _ => stored,
                    };
                    visit(band, view, Weights { chosen, areas })
                },
            )
        };
        let Some(ground) = &self.ground else {
            return read(None);
        };
        ground.with(window, ground_part, self.query.cancel, |areas| {
            read(Some(&TypedBandView::of(areas, None, window[2], window[3])))
        })
    }

    /// Read some bands of a tile, and the band with the weights if there is one.
    fn read_bands(
        &self,
        tiling: &Tiling,
        (tile, part): (u64, Bounds),
        tight: bool,
        groups: &[Group],
        ready: &mut dyn FnMut() -> Result<()>,
        visit: &mut dyn FnMut(usize, &TypedBandView<'_>, Option<&TypedBandView<'_>>) -> Result<()>,
    ) -> Result<()> {
        let query = self.query;
        for group in groups {
            ready()?;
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
                tile,
                part,
                tight,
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
    fn new(position: u32, zone: Arc<Zone>, blocks: usize) -> Self {
        Self {
            position,
            blocks: blocks as u32,
            expected: zone.expected,
            zone: Mutex::new(Some(zone)),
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
    /// True when another task also reads from the same spatial block, so local readers should
    /// decode full strips once into cache rather than issuing partial-then-full strip decodes.
    split_block: bool,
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
            if engine.should_divide(
                &tiling,
                &survey.found[zone as usize],
                order.len(),
                bands.len(),
            ) {
                divided.push(zone);
            } else {
                jobs.push(Job {
                    key,
                    zone,
                    block: WHOLE,
                });
            }
        }
        let zones = if divided.is_empty() {
            Vec::new()
        } else {
            let placed = parallel::map_with(
                engine.threads,
                divided.len(),
                engine.query.cancel,
                || Ok((Reader::new(engine)?, Scratch::default())),
                |(reader, scratch), i| {
                    let pos = divided[i] as usize;
                    let zone = if let Some(cached) = survey.placed.get(pos).and_then(Option::as_ref)
                    {
                        Arc::clone(cached)
                    } else {
                        reader.read_again(survey, pos)?;
                        let mut zone = std::mem::take(&mut reader.zone);
                        zone.shrink();
                        Arc::new(zone)
                    };
                    let blocks = tiling.blocks_of(&zone, scratch);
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
            zones
        };

        // Several tasks may need the same tile. If its chunks do not stay in memory until then, it
        // is better to divide the bands between tasks than the zones. For local queries, each band
        // group re-scans polygon coverage, so only split across bands when spatial work alone
        // cannot keep all workers busy.
        let source = engine.query.source;
        let chunks = source.scan_chunks();
        let shares_chunks = chunks.bytes > LARGE_CHUNK_BYTES;
        let together = if shares_chunks { SEPARATED } else { usize::MAX };
        let together = together.min(chunks.bands).clamp(1, bands.len());
        let most_groups = bands.len().div_ceil(together);
        let block_count = jobs
            .chunk_by(|a, b| tiling.block_of(a.key) == tiling.block_of(b.key))
            .count()
            .max(1);
        let keeps_all_bands = shares_chunks
            || bands.len() <= together
            || bands.len().saturating_mul(tiling.tile_bytes(source)) <= KEPT_BYTES;
        let groups = if engine.requests > 0 && most_groups > 1 {
            most_groups
        } else if engine.workers <= 1 || most_groups <= 1 {
            1
        } else {
            let spatial_units = if keeps_all_bands {
                block_count.max(jobs.len())
            } else {
                block_count
            };
            engine.workers.div_ceil(spatial_units).clamp(1, most_groups)
        };
        let size = most_groups.div_ceil(groups) * together;
        let groups: Vec<Range<usize>> = (bands.clone().step_by(size))
            .map(|first| first..(first + size).min(bands.end))
            .collect();
        let mut zones = zones;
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
        if self.engine.workers <= 1 && self.groups.len() <= 1 {
            return if jobs.is_empty() {
                Vec::new()
            } else {
                vec![Task {
                    jobs: 0..jobs.len(),
                    group: 0,
                    split_block: false,
                }]
            };
        }
        let is_local = self.engine.requests == 0;
        let bands = self.groups[0].len() as u64;
        let source = self.engine.query.source;
        let tile_decode = if is_local {
            (bands * self.tiling.tile_bytes(source) as u64).min(1 << 20)
        } else {
            0
        };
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
        let block = |job: &Job| self.tiling.block_of(job.key);
        let distinct_blocks = if is_local {
            let mut count = 0u64;
            let mut prev_block = None;
            for job in jobs {
                let b = block(job);
                if prev_block != Some(b) {
                    count += 1;
                    prev_block = Some(b);
                }
            }
            count
        } else {
            0
        };
        let per_group = jobs.iter().map(effort).sum::<u64>() + distinct_blocks * tile_decode;
        let total = per_group * self.groups.len() as u64;
        let wanted = (self.engine.threads * TASKS_PER_THREAD) as u64;
        let enough = if self.engine.requests > 0 && self.groups.len() > 1 {
            let spatial_tasks = self.engine.workers.div_ceil(self.groups.len()).max(1) as u64;
            (per_group / spatial_tasks).max(1 << 22)
        } else if is_local {
            (total / wanted).clamp(1 << 18, 1 << 24)
        } else {
            (total / wanted).clamp(1 << 20, 1 << 24)
        };
        let keep_blocks_whole = is_local && distinct_blocks >= (self.engine.workers * 2) as u64;
        let skew_cap = (total / (self.engine.workers.max(1) as u64 * 2)).max(enough);
        let has_whole_crossing = is_local
            && jobs.iter().any(|job| {
                job.block == WHOLE
                    && self
                        .tiling
                        .divides(self.survey.found[job.zone as usize].window())
            });
        let (mut tasks, mut first, mut sum) = (Vec::new(), 0, 0);
        for (i, job) in jobs.iter().enumerate() {
            sum += effort(job);
            let next = jobs.get(i + 1);
            let block_end = next.is_none_or(|next| block(next) != block(job));
            if block_end {
                sum += tile_decode;
            }
            let can_end =
                block_end || (self.keeps_chunks && (!keep_blocks_whole || sum >= skew_cap));
            if (sum >= enough && can_end) || next.is_none() {
                let range = first..i + 1;
                let multi_task = range.start > 0 || range.end < jobs.len();
                let split_block = is_local
                    && ((has_whole_crossing && multi_task)
                        || (range.start > 0
                            && block(&jobs[range.start - 1]) == block(&jobs[range.start]))
                        || (range.end < jobs.len()
                            && block(&jobs[range.end]) == block(&jobs[range.end - 1])));
                tasks.extend((0..self.groups.len()).map(|group| Task {
                    jobs: range.clone(),
                    group,
                    split_block,
                }));
                (first, sum) = (i + 1, 0);
            }
        }
        if !self.shares_chunks && (!is_local || tile_decode < (256 << 10)) {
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

/// True iff `(spans, cells)` covers every single pixel of a `tw × th` tile with fraction 1.0.
#[inline]
pub(super) fn covers_full_tile(
    spans: &[crate::coverage::Span],
    cells: &[crate::coverage::Cell],
    tw: usize,
    th: usize,
) -> bool {
    if !cells.is_empty() || spans.is_empty() {
        return false;
    }
    let covered: usize = spans.iter().map(|s| s.end - s.start).sum();
    covered == tw * th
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
    split_block: bool,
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

/// Per-thread cap for reusable `Worker` scratch (`Scratch`, `Covered`, `Pixels`, `states`).
/// Keeping moderate scratch buffers warm eliminates repeated `Vec` doubling and glibc
/// arena-trim (`brk` / `madvise(MADV_DONTNEED)`) minor page-fault swings across calls.
const WORKER_SCRATCH_MAX_BYTES: usize = 8 << 20;

#[derive(Default)]
struct WorkerScratch {
    scratch: Scratch,
    covered: Covered,
    pixels: Pixels,
    states: Vec<Option<State>>,
}

thread_local! {
    static TL_WORKER_SCRATCH: std::cell::RefCell<WorkerScratch> =
        std::cell::RefCell::new(WorkerScratch::default());
}

impl WorkerScratch {
    fn store(
        &mut self,
        scratch: Scratch,
        mut covered: Covered,
        mut pixels: Pixels,
        mut states: Vec<Option<State>>,
    ) {
        covered.spans.clear();
        covered.cells.clear();
        pixels.clear();
        states.clear();

        let mut budget = WORKER_SCRATCH_MAX_BYTES;
        let pixels_bytes = pixels.capacity_bytes();
        if pixels_bytes <= budget {
            self.pixels = pixels;
            budget -= pixels_bytes;
        }
        let covered_bytes = covered.spans.capacity() * std::mem::size_of::<crate::coverage::Span>()
            + covered.cells.capacity() * std::mem::size_of::<crate::coverage::Cell>();
        if covered_bytes <= budget {
            self.covered = covered;
            budget -= covered_bytes;
        }
        let states_bytes = states.capacity() * std::mem::size_of::<Option<State>>();
        if states_bytes <= budget {
            self.states = states;
            budget -= states_bytes;
        }
        let scratch_bytes = scratch.capacity_bytes();
        if scratch_bytes <= budget {
            self.scratch = scratch;
        }
    }
}

impl Drop for Worker<'_> {
    fn drop(&mut self) {
        let scratch = std::mem::take(&mut self.scratch);
        let covered = std::mem::take(&mut self.covered);
        let pixels = std::mem::take(&mut self.pixels);
        let states = std::mem::take(&mut self.states);

        let _ = TL_WORKER_SCRATCH.try_with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                slot.store(scratch, covered, pixels, states);
            }
        });
    }
}

impl<'a> Worker<'a> {
    fn new(batch: &'a Batch<'a>, workers: usize) -> Result<Self> {
        let reused = TL_WORKER_SCRATCH.with(|cell| std::mem::take(&mut *cell.borrow_mut()));
        Ok(Self {
            batch,
            workers,
            supply: Supply::new(batch.engine, workers),
            group: 0,
            split_block: false,
            reader: Reader::new(batch.engine)?,
            needs: batch.engine.needs.copy(),
            scratch: reused.scratch,
            covered: reused.covered,
            pixels: reused.pixels,
            open: Vec::new(),
            states: reused.states,
            bytes: 0,
            classes: Vec::new(),
            memory: Memory::default(),
        })
    }

    /// Work on jobs for one group of bands.
    fn run(&mut self, jobs: &[Job], group: usize, split_block: bool) -> Result<()> {
        self.group = group;
        self.split_block = split_block;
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
                if let Some(cached) = batch
                    .survey
                    .placed
                    .get(job.zone as usize)
                    .and_then(Option::as_deref)
                {
                    (cached, cached.window)
                } else {
                    self.reader.read_again(batch.survey, job.zone as usize)?;
                    (&self.reader.zone, self.reader.zone.window)
                }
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

        // Eligible queries on sources with stored leaf summaries (e.g. SKV) satisfy any full-tile
        // piece from the precomputed leaf summary without touching or prefetching raw tile data.
        let summary_provider = (needs.recipe.simple
            && !needs.any_areas()
            && !needs.any_weights()
            && !needs.extrema_coords
            && engine.query.nodata.is_empty())
        .then(|| engine.query.source.stored_summaries())
        .flatten()
        .filter(|provider| {
            let layout = provider.summary_layout();
            [layout.tile_edge, layout.tile_edge] == batch.tiling.tile && !layout.levels.is_empty()
        });
        let summary_nx = summary_provider.map_or(0, |p| p.summary_layout().levels[0].0);

        let mut is_full = if summary_provider.is_some() {
            Vec::with_capacity(pieces.len())
        } else {
            Vec::new()
        };
        let mut summary_nodes = Vec::new();
        struct TilePlan<'p> {
            pieces: &'p [Piece],
            offset: usize,
            part: Bounds,
            has_full: bool,
            has_partial: bool,
            summary_node: usize,
        }
        let mut tile_plans = Vec::new();
        let mut raw_tiles: Vec<(u64, Bounds)> = Vec::new();
        let mut offset = 0usize;
        for tile_pieces in pieces.chunk_by(|a, b| a.tile == b.tile) {
            let tile_key_val = tile_pieces[0].tile;
            let (tx, ty) = tile_at(tile_key_val);
            let tile_window = batch.tiling.window((tx, ty));
            if summary_provider.is_some() {
                let mut has_full = false;
                let mut partial_bounds = Bounds::NOTHING;
                for piece in tile_pieces {
                    let full = piece.cells[0] == piece.cells[1]
                        && piece.bounds.0 == [0, 0, tile_window[2], tile_window[3]]
                        && {
                            let (spans, cells) = self.pixels.of(piece);
                            covers_full_tile(spans, cells, tile_window[2], tile_window[3])
                        };
                    is_full.push(full);
                    if full {
                        has_full = true;
                    } else {
                        Pixels::merge_bounds(&mut partial_bounds, self.pixels.piece_bounds(piece));
                    }
                }
                let has_partial = !partial_bounds.is_empty();
                let summary_node = ty * summary_nx + tx;
                if has_full {
                    summary_nodes.push(summary_node);
                }
                if has_partial {
                    raw_tiles.push((tile_key_val, partial_bounds));
                }
                tile_plans.push(TilePlan {
                    pieces: tile_pieces,
                    offset,
                    part: partial_bounds,
                    has_full,
                    has_partial,
                    summary_node,
                });
            } else {
                let part = self.pixels.bounds(tile_pieces);
                raw_tiles.push((tile_key_val, part));
                tile_plans.push(TilePlan {
                    pieces: tile_pieces,
                    offset,
                    part,
                    has_full: false,
                    has_partial: true,
                    summary_node: 0,
                });
            }
            offset += tile_pieces.len();
        }

        if let Some(provider) = summary_provider
            && engine.requests > 0
            && !summary_nodes.is_empty()
        {
            for chunk in raster_bands.chunks(20) {
                provider.prefetch_summary_nodes(&summary_nodes, chunk, engine.query.cancel)?;
            }
        }

        let part_wanted = |i: usize| {
            let (tile, part) = raw_tiles[i / groups.len()];
            Wanted {
                window: batch.tiling.part(tile, part),
                bands: &groups[i % groups.len()].bands,
            }
        };
        let (mut next, parts) = (0, raw_tiles.len() * groups.len());
        let mut ready = || {
            next += 1;
            self.supply.get((next - 1..parts).map(part_wanted))
        };
        let mut states = &mut self.states[..];
        let mut summaries = Vec::new();
        for plan in &tile_plans {
            let (these, others) = states.split_at_mut(plan.pieces.len() * bands);
            states = others;
            let full_flags = if summary_provider.is_some() {
                Some(&is_full[plan.offset..plan.offset + plan.pieces.len()])
            } else {
                None
            };
            if plan.has_full
                && let Some(provider) = summary_provider
            {
                summaries.clear();
                for chunk in raster_bands.chunks(20) {
                    summaries.extend(provider.read_summary(
                        plan.summary_node,
                        chunk,
                        engine.query.cancel,
                    )?);
                }
                ensure!(
                    summaries.len() == bands,
                    "source returned incompatible summary band count"
                );
                let flags = full_flags.expect("summary flags set when has_full");
                for (&full, piece_states) in flags.iter().zip(these.chunks_mut(bands)) {
                    if !full {
                        continue;
                    }
                    for (slot, summary) in piece_states.iter_mut().zip(&summaries) {
                        let state = slot.as_mut().context("a state was used twice")?;
                        state.acc.merge_summary(
                            summary.sum,
                            summary.valid_count,
                            summary.min,
                            summary.max,
                        );
                    }
                }
            }
            if !plan.has_partial {
                continue;
            }
            let tile_key_val = plan.pieces[0].tile;
            let tile_window = batch.tiling.window(tile_at(tile_key_val));
            let tile_origin = [tile_window[0], tile_window[1]];
            let read_part = if self.split_block && engine.requests == 0 && engine.ground.is_none() {
                Bounds([plan.part.0[0], 0, plan.part.0[2], tile_window[3]])
            } else {
                plan.part
            };
            let (_, view_shift) = batch.tiling.read_window(tile_key_val, read_part, true);
            let place = (tile_key_val, read_part);
            let mut each = |band: usize, view: &TypedBandView<'_>, weights: Weights<'_>| {
                for (pi, (piece, piece_states)) in
                    plan.pieces.iter().zip(these.chunks_mut(bands)).enumerate()
                {
                    if full_flags.is_some_and(|flags| flags[pi]) {
                        continue;
                    }
                    let state = piece_states[band]
                        .as_mut()
                        .context("a state was used twice")?;
                    let (spans, cells) = self.pixels.of(piece);
                    let cancel = engine.query.cancel;
                    state.add(
                        needs,
                        view,
                        weights,
                        tile_origin,
                        view_shift,
                        spans,
                        cells,
                        memory,
                        cancel,
                    )?;
                }
                Ok(())
            };
            engine.read_tile(&batch.tiling, place, true, &groups, &mut ready, &mut each)?;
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

#[cfg(test)]
mod worker_scratch_tests {
    use super::*;

    #[test]
    fn worker_scratch_clears_and_enforces_byte_cap() {
        let mut slot = WorkerScratch::default();
        let mut covered = Covered::default();
        covered.spans.push(crate::coverage::Span {
            row: 0,
            start: 0,
            end: 4,
        });
        covered.cells.push(crate::coverage::Cell {
            row: 0,
            col: 4,
            fraction: 0.5,
        });
        let pixels = Pixels::from_parts(
            Vec::new(),
            vec![crate::coverage::Span {
                row: 0,
                start: 0,
                end: 4,
            }],
            Vec::new(),
        );
        let states: Vec<Option<State>> = (0..64).map(|_| None).collect();
        let states_ptr = states.as_ptr();
        slot.store(Scratch::default(), covered, pixels, states);

        assert!(slot.covered.spans.is_empty());
        assert!(slot.covered.cells.is_empty());
        assert_eq!(slot.pixels.len(), 0);
        assert!(slot.states.is_empty());
        assert_eq!(slot.states.as_ptr(), states_ptr);

        // Buffers exceeding WORKER_SCRATCH_MAX_BYTES are dropped instead of retained.
        let mut huge_slot = WorkerScratch::default();
        let huge_count = (WORKER_SCRATCH_MAX_BYTES / std::mem::size_of::<Option<State>>()) + 16;
        let huge_states: Vec<Option<State>> = Vec::with_capacity(huge_count);
        huge_slot.store(
            Scratch::default(),
            Covered::default(),
            Pixels::default(),
            huge_states,
        );
        assert_eq!(huge_slot.states.capacity(), 0);
    }
}
