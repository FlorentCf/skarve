//! The second pass over the zones: find their pixels, read these, and compute the statistics.
use super::{
    Class, Engine, TILE_BYTES, lock,
    pixels::Pixels,
    survey::{Reader, State, Survey},
    tiling::{Tiling, tile_at, tile_key},
};
use crate::{
    aggregate::{Acc, Recipe},
    coverage::{Covered, Expected, Scratch, Zone},
    model::Sum,
    parallel,
    reducers::Reducers,
    typed_reduce::{TypedBandView, reduce_typed_tile_into},
};
use anyhow::{Context, Result, ensure};
use rayon::slice::ParallelSliceMut;
use std::{
    collections::BTreeMap,
    ops::Range,
    sync::{Arc, Mutex},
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

/// Gets a band of a tile with its position in a list, and the weights if there are any.
type Visit<'a> =
    dyn FnMut(usize, &TypedBandView<'_>, Option<&TypedBandView<'_>>) -> Result<()> + 'a;

impl Engine<'_> {
    /// Most memory for the statistics of a zone for one band, while it is held as `parts` parts.
    fn state_bytes(&self, pixels: u64, parts: u64) -> u64 {
        let more = if self.recipe.extended {
            size_of::<Reducers>()
        } else {
            0
        };
        // Equal values are combined now and then.
        let values = if self.keeps_values {
            pixels.min(self.distinct.saturating_mul(4))
        } else {
            0
        };
        parts * (size_of::<Option<Acc>>() + more) as u64 + values * VALUE_BYTES
    }

    /// Compute the statistics of all zones of a survey.
    pub(super) fn measure(&self, survey: &Survey) -> Result<()> {
        let limits = &self.limits;
        let at_once = self.query.bands.len().min(limits.bands);
        let tiling = Tiling::new(self.query.source);
        let selects = self.recipe.quantiles && !self.recipe.classes && self.distinct == u64::MAX;
        let mut order = Vec::with_capacity(survey.found.len());
        let (mut heavy, mut large, mut pixels) = (Vec::new(), Vec::new(), 0);
        for (position, found) in survey.found.iter().enumerate() {
            let area = match found.state {
                State::Invalid => continue,
                State::Empty => f64::NAN,
                State::Outside => 1.,
                State::Ready => {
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
            let nothing = self.query.bands.iter().map(|_| Acc::new(&self.recipe));
            let index = survey.first + position;
            self.finish(index, area, 0, nothing, &mut Vec::new())?;
        }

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
            let (batch, jobs) = Batch::new(self, survey, tiling, order, bands)?;
            let tasks = batch.tasks(&jobs);
            parallel::map_with(
                self.threads,
                tasks.len(),
                self.query.cancel,
                || Worker::new(&batch),
                |worker, task| worker.run(&jobs[tasks[task].clone()]),
            )?;
        }
        Ok(())
    }

    /// Read some bands of a tile. `visit` gets each with its position in `bands`.
    pub(super) fn read_tile(
        &self,
        tiling: &Tiling,
        tile: u64,
        bands: &[usize],
        visit: &mut Visit<'_>,
    ) -> Result<()> {
        let query = self.query;
        let most = query.source.max_read_bands().max(2) - usize::from(self.weights.is_some());
        for (group, wanted) in bands.chunks(most).enumerate() {
            let mut read = wanted.to_vec();
            let weights = self.weights.map(|w| {
                read.iter().position(|&b| b == w).unwrap_or_else(|| {
                    read.push(w);
                    read.len() - 1
                })
            });
            let source = query.source;
            let mut each = |views: &[TypedBandView<'_>]| {
                ensure!(
                    views.len() == read.len(),
                    "source returned the wrong number of bands"
                );
                let weights = weights.map(|w| &views[w]);
                for (i, view) in views[..wanted.len()].iter().enumerate() {
                    visit(group * most + i, view, weights)?;
                }
                Ok(())
            };
            tiling.read(
                source,
                tile_at(tile),
                &read,
                TILE_BYTES,
                query.cancel,
                &mut each,
            )?;
        }
        Ok(())
    }

    /// Tell a remote source which tiles are needed next, so that it can fetch them together.
    pub(super) fn prepare(
        &self,
        tiling: &Tiling,
        tiles: impl Iterator<Item = u64>,
        bands: &[usize],
    ) -> Result<()> {
        let query = self.query;
        if query.source.registered_http_identity().is_none() {
            return Ok(());
        }
        let mut bands = bands.to_vec();
        bands.extend(self.weights);
        let windows: Vec<[usize; 4]> = tiles.map(|tile| tiling.window(tile_at(tile))).collect();
        (query.source).prepare_windows(&windows, &bands, TILE_BYTES, query.cancel)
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
pub(super) struct Part {
    /// Covered area, with or without data.
    pub selected: Sum,
    /// One for each band.
    pub states: Vec<Acc>,
}

impl Part {
    /// Merge the parts of a zone, which must come in the order of their tiles.
    pub fn merge_into(self, total: &mut Option<Part>) -> Result<()> {
        let Some(total) = total else {
            *total = Some(self);
            return Ok(());
        };
        total.selected.merge(self.selected);
        for (state, next) in total.states.iter_mut().zip(self.states) {
            state.merge_acc(next)?;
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
    merged: Mutex<Merged>,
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
            merged: Mutex::default(),
        }
    }

    /// Add the tiles of a block. Returns `true` when all blocks are there.
    fn add(&self, block: u32, tiles: Vec<Part>) -> Result<bool> {
        let merged = &mut *lock(&self.merged);
        merged.waiting.insert(block, tiles);
        while let Some(tiles) = merged.waiting.remove(&merged.blocks) {
            merged.blocks += 1;
            for tile in tiles {
                tile.merge_into(&mut merged.total)?;
            }
        }
        Ok(merged.blocks == self.blocks)
    }
}

/// Zones that are measured together, for some of the bands.
struct Batch<'a> {
    engine: &'a Engine<'a>,
    survey: &'a Survey,
    tiling: Tiling,
    zones: Vec<Divided>,
    /// Positions in [`Query::bands`](super::Query::bands).
    bands: Range<usize>,
}

impl<'a> Batch<'a> {
    fn new(
        engine: &'a Engine<'a>,
        survey: &'a Survey,
        tiling: Tiling,
        order: &[(u64, u32)],
        bands: Range<usize>,
    ) -> Result<(Self, Vec<Job>)> {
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
        let batch = Self {
            engine,
            survey,
            tiling,
            zones,
            bands,
        };
        // Zones that pass a corner of the raster without touching it.
        for zone in batch.zones.iter().filter(|zone| zone.blocks == 0) {
            let (nothing, classes) = (std::iter::empty(), &mut Vec::new());
            batch.finish_zone(zone.position, zone.expected, 0., nothing, classes)?;
        }
        Ok((batch, jobs))
    }

    /// Group neighbors, until each group is a sizable piece of work.
    fn tasks(&self, jobs: &[Job]) -> Vec<Range<usize>> {
        let bands = self.bands.len() as u64;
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
        let total: u64 = jobs.iter().map(effort).sum();
        let enough = (total / (self.engine.threads as u64 * 16)).clamp(1 << 20, 1 << 24);
        let (mut tasks, mut first, mut sum) = (Vec::new(), 0, 0);
        for (i, job) in jobs.iter().enumerate() {
            sum += effort(job);
            if sum >= enough || i + 1 == jobs.len() {
                tasks.push(first..i + 1);
                (first, sum) = (i + 1, 0);
            }
        }
        tasks
    }

    fn finish_block(&self, job: Job, tiles: Vec<Part>, classes: &mut Vec<Class>) -> Result<()> {
        let zone = &self.zones[job.zone as usize];
        if !zone.add(job.block, tiles)? {
            return Ok(());
        }
        *lock(&zone.zone) = None;
        let total = lock(&zone.merged).total.take();
        let selected = total.as_ref().map_or(0., |t| t.selected.value());
        let states = total.into_iter().flat_map(|t| t.states);
        self.finish_zone(zone.position, zone.expected, selected, states, classes)
    }

    /// Check the area that was found for a zone, and write its values. There are no states if it
    /// has no pixels.
    fn finish_zone(
        &self,
        position: u32,
        expected: Expected,
        selected: f64,
        states: impl Iterator<Item = Acc>,
        classes: &mut Vec<Class>,
    ) -> Result<()> {
        let index = self.survey.first + position as usize;
        expected
            .check(selected)
            .with_context(|| format!("zone {index}"))?;
        let (engine, band) = (self.engine, self.bands.start);
        let mut states = states.peekable();
        if states.peek().is_some() {
            return engine.finish(index, expected.area, band, states, classes);
        }
        let nothing = self.bands.clone().map(|_| Acc::new(&engine.recipe));
        engine.finish(index, expected.area, band, nothing, classes)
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
    reader: Reader<'a>,
    /// An own copy, so that the workers do not wait for each other to count its users.
    recipe: Arc<Recipe>,
    scratch: Scratch,
    covered: Covered,
    /// The pixels of all open jobs, by their position in `open`.
    pixels: Pixels,
    open: Vec<Open>,
    /// For each piece one state per band.
    states: Vec<Option<Acc>>,
    /// Memory that `states` can need.
    bytes: u64,
    classes: Vec<Class>,
}

impl<'a> Worker<'a> {
    fn new(batch: &'a Batch<'a>) -> Result<Self> {
        Ok(Self {
            batch,
            reader: Reader::new(batch.engine)?,
            recipe: batch.engine.recipe.copy(),
            scratch: Scratch::default(),
            covered: Covered::default(),
            pixels: Pixels::default(),
            open: Vec::new(),
            states: Vec::new(),
            bytes: 0,
            classes: Vec::new(),
        })
    }

    fn run(&mut self, jobs: &[Job]) -> Result<()> {
        let batch = self.batch;
        let (engine, tiling) = (batch.engine, &batch.tiling);
        let limits = &engine.limits;
        let most_bytes = limits.worker.min(limits.workers / engine.threads as u64);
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
            self.bytes += bytes * batch.bands.len() as u64;
            if self.pixels.len() >= limits.entries || self.bytes >= most_bytes {
                self.flush()?;
            }
        }
        self.flush()?;
        engine.keep(&mut self.classes)
    }

    /// Read the tiles of all open jobs, and complete these.
    fn flush(&mut self) -> Result<()> {
        let batch = self.batch;
        let engine = batch.engine;
        let bands = batch.bands.len();
        let raster_bands = &engine.query.bands[batch.bands.clone()];
        let recipe = &self.recipe;
        self.pixels
            .pieces
            .sort_unstable_by_key(|p| (p.tile, p.owner));
        let pieces = &self.pixels.pieces[..];
        self.states.clear();
        (self.states).resize_with(pieces.len() * bands, || Some(Acc::new(recipe)));
        let tiles = || pieces.chunk_by(|a, b| a.tile == b.tile);
        engine.prepare(&batch.tiling, tiles().map(|t| t[0].tile), raster_bands)?;
        let mut states = &mut self.states[..];
        for pieces in tiles() {
            let (these, others) = states.split_at_mut(pieces.len() * bands);
            states = others;
            let mut each =
                |band: usize, view: &TypedBandView<'_>, weights: Option<&TypedBandView<'_>>| {
                    for (piece, states) in pieces.iter().zip(these.chunks_mut(bands)) {
                        let state = states[band].as_mut().context("a state was used twice")?;
                        let (spans, cells) = self.pixels.of(piece);
                        reduce_typed_tile_into(
                            state,
                            view,
                            spans,
                            cells,
                            weights,
                            engine.query.cancel,
                        )?;
                    }
                    Ok(())
                };
            engine.read_tile(&batch.tiling, pieces[0].tile, raster_bands, &mut each)?;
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
                    total.merge_acc(next)?;
                }
            } else {
                open.first = Some(i);
                open.selected = selected;
            }
        }
        for open in self.open.drain(..) {
            if open.job.block != WHOLE {
                batch.finish_block(open.job, open.tiles, &mut self.classes)?;
                continue;
            }
            let states = open.first.map(|first| {
                let states = self.states[first * bands..][..bands].iter_mut();
                states.filter_map(Option::take)
            });
            batch.finish_zone(
                open.job.zone,
                open.expected,
                open.selected.value(),
                states.into_iter().flatten(),
                &mut self.classes,
            )?;
        }
        self.pixels.clear();
        self.bytes = 0;
        Ok(())
    }
}
