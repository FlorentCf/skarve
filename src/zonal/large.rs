//! Quantiles of zones that have more values than fit in memory.
//!
//! They are found in a few passes over the tiles, see [`quantile_select`]. The first pass also
//! computes all other statistics.
use super::{
    Engine, lock,
    measure::Part,
    pixels::{Piece, Pixels},
    supply::MOST_PARTS,
    survey::{Reader, Survey},
    tally::{Memory, Needs, State, Weights},
    tiling::{Tiling, tile_at},
};
use crate::{
    aggregate::Recipe,
    coverage::{Cell, Covered, Scratch, Span},
    parallel,
    quantile_select::{self, Selection, Share, WAVE_BYTES},
    source::{Ahead, Wanted},
    typed_reduce::TypedBandView,
};
use anyhow::{Context, Result, ensure};
use std::sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
};

/// Most entries for the pixels of one zone. Each takes 24 bytes.
const MAX_ENTRIES: usize = 1 << 26;

/// The tiles of one zone, for some of the bands.
struct Tiles<'a> {
    engine: &'a Engine<'a>,
    tiling: Tiling,
    /// The pixels in each block of tiles, and where each tile is found in it.
    blocks: &'a [Pixels],
    tiles: &'a [(usize, usize)],
    /// Bands of the raster.
    bands: &'a [usize],
    /// For each tile and band everything but the quantiles, once it was read.
    states: Vec<Mutex<Option<State>>>,
    /// Without the quantiles.
    needs: Needs,
}

impl Tiles<'_> {
    fn piece(&self, tile: usize) -> (&Pixels, &Piece) {
        let (block, piece) = self.tiles[tile];
        (&self.blocks[block], &self.blocks[block].pieces[piece])
    }
}

impl quantile_select::Tiles for Tiles<'_> {
    fn len(&self) -> usize {
        self.tiles.len()
    }

    fn pixels(&self, tile: usize) -> (&[Span], &[Cell]) {
        let (pixels, piece) = self.piece(tile);
        pixels.of(piece)
    }

    fn download(&self, reads: &[(usize, Vec<usize>)]) -> Result<Ahead> {
        let (engine, query) = (self.engine, self.engine.query);
        if engine.requests == 0 {
            return Ok(Ahead::nothing_for(reads.len()));
        }
        let reads = &reads[..reads.len().min(MOST_PARTS)];
        let bands = |wanted: &Vec<usize>| {
            let bands = wanted.iter().map(|&i| self.bands[i]);
            bands.chain(engine.weights).collect::<Vec<usize>>()
        };
        let bands: Vec<Vec<usize>> = reads.iter().map(|(_, wanted)| bands(wanted)).collect();
        let window = |tile: usize| {
            let (pixels, piece) = self.piece(tile);
            let part = pixels.bounds(std::slice::from_ref(piece));
            self.tiling.part(piece.tile, part)
        };
        let parts: Vec<Wanted<'_>> = (reads.iter().zip(&bands))
            .map(|(&(tile, _), bands)| Wanted {
                window: window(tile),
                bands,
            })
            .collect();
        let ext = engine
            .external_weights
            .filter(|ew| ew.source.requests_at_once() > 0);
        let value_remote = query.source.requests_at_once() > 0;
        let budget = if value_remote && ext.is_some() {
            WAVE_BYTES / 2
        } else {
            WAVE_BYTES
        };
        let mut ahead = if value_remote {
            query.source.download(&parts, budget, query.cancel)?
        } else {
            Ahead::nothing_for(parts.len())
        };
        if let Some(ew) = ext {
            let weight_band = [ew.band];
            let mut mapped: Vec<(usize, [usize; 4])> = Vec::new();
            for (i, part) in parts.iter().take(ahead.enough_for.max(1)).enumerate() {
                if let Some((w_win, _, _)) = ew.overlap(part.window) {
                    mapped.push((i, w_win));
                }
            }
            if !mapped.is_empty() {
                let w_parts: Vec<Wanted<'_>> = mapped
                    .iter()
                    .map(|(_, win)| Wanted {
                        window: *win,
                        bands: &weight_band,
                    })
                    .collect();
                let w_ahead = ew.source.download(&w_parts, budget, query.cancel)?;
                if w_ahead.enough_for < mapped.len() {
                    ahead.enough_for = ahead.enough_for.min(mapped[w_ahead.enough_for].0).max(1);
                }
                ahead.bytes = ahead.bytes.saturating_add(w_ahead.bytes);
                ahead.held.extend(w_ahead.held);
            }
        }
        Ok(ahead)
    }

    fn read(
        &self,
        tile: usize,
        wanted: &[usize],
        visit: &mut dyn FnMut(usize, &TypedBandView<'_>) -> Result<()>,
    ) -> Result<()> {
        let (pixels, piece) = self.piece(tile);
        let (spans, cells) = pixels.of(piece);
        let tile_window = self.tiling.window(tile_at(piece.tile));
        let tile_origin = [tile_window[0], tile_window[1]];
        let bands: Vec<usize> = wanted.iter().map(|&i| self.bands[i]).collect();
        let groups = self.engine.groups(&self.tiling, &bands);
        let mut memory = Memory::default();
        let mut each = |i: usize, view: &TypedBandView<'_>, weights: Weights<'_>| {
            let mut state = lock(&self.states[tile * self.bands.len() + wanted[i]]);
            if state.is_none() {
                let state = state.insert(State::new(&self.needs));
                let cancel = self.engine.query.cancel;
                state.add(
                    &self.needs,
                    view,
                    weights,
                    tile_origin,
                    spans,
                    cells,
                    &mut memory,
                    cancel,
                )?;
            }
            drop(state);
            visit(i, view)
        };
        let place = (piece.tile, pixels.bounds(std::slice::from_ref(piece)));
        let ready = &mut || Ok(());
        (self.engine).read_tile(&self.tiling, place, &groups, ready, &mut each)
    }
}

impl Engine<'_> {
    pub(super) fn measure_large(
        &self,
        survey: &Survey,
        position: usize,
        tiling: Tiling,
    ) -> Result<()> {
        let index = survey.first + position;
        let cancel = self.query.cancel;
        let mut reader = Reader::new(self)?;
        reader.read_again(survey, position)?;
        let mut zone = reader.zone;
        let tiling = tiling.with_blocks_for(survey.found[position].pixels(), self.limits.block);
        let blocks = tiling.blocks_of(&mut zone, &mut Scratch::default());
        zone.shrink();
        let entries = AtomicUsize::new(0);
        let blocks: Vec<Pixels> = parallel::map_with(
            self.threads,
            blocks.len(),
            cancel,
            || Ok((Scratch::default(), Covered::default())),
            |(scratch, covered), i| {
                covered.spans.clear();
                covered.cells.clear();
                let window = tiling.in_block(zone.window, tiling.block_at(blocks[i]));
                zone.scan(self.grid, window, scratch, covered, MAX_ENTRIES, cancel)?;
                let before = entries.fetch_add(covered.len(), Ordering::Relaxed);
                ensure!(
                    before + covered.len() <= MAX_ENTRIES,
                    "zone {index} has more than {MAX_ENTRIES} partly covered pixels, which is too \
                     much for a quantile"
                );
                let mut pixels = Pixels::default();
                pixels.add(covered, window, &tiling, 0);
                pixels.pieces.sort_unstable_by_key(|p| p.tile);
                Ok(pixels)
            },
        )?;
        let tiles: Vec<(usize, usize)> = (blocks.iter().enumerate())
            .flat_map(|(block, pixels)| (0..pixels.pieces.len()).map(move |piece| (block, piece)))
            .collect();
        if tiles.is_empty() {
            // The zone passes a corner of the raster without touching it.
            zone.expected
                .check(0.)
                .with_context(|| format!("zone {index}"))?;
            let nothing = self.query.bands.iter().map(|_| State::new(&self.needs));
            let mut classes = Vec::new();
            self.finish(index, zone.expected.area, 0, nothing, &mut classes)?;
            return self.keep(&mut classes);
        }

        let recipe = &self.needs.recipe;
        let options = &recipe.options;
        let probabilities = options.target_unweighted_probabilities();
        let bands = &self.query.bands;
        let share = Share::new(self.query.source, probabilities.len(), bands.len());
        let mut classes = Vec::new();
        for (group, wanted) in bands.chunks(share.bands).enumerate() {
            let states = tiles.len() * wanted.len();
            let mut source = Tiles {
                engine: self,
                tiling,
                blocks: &blocks,
                tiles: &tiles,
                bands: wanted,
                states: (0..states).map(|_| Mutex::default()).collect(),
                needs: Needs {
                    recipe: Recipe::new(&options.without_unweighted_quantiles()),
                    ..self.needs.clone()
                },
            };
            let survey = |_: &usize| Selection::survey(&probabilities, tiles.len(), share);
            let mut selections: Vec<Selection> = wanted.iter().map(survey).collect();
            quantile_select::run_parallel(&source, &mut selections, self.threads, cancel)?;

            let mut total = None;
            let states_of_tiles = std::mem::take(&mut source.states);
            let mut states = states_of_tiles.into_iter();
            for &(block, piece) in &tiles {
                let pixels = &blocks[block];
                let states = (states.by_ref().take(wanted.len())).map(|state| {
                    state
                        .into_inner()
                        .ok()
                        .flatten()
                        .context("a tile was skipped")
                });
                let part = Part {
                    selected: pixels.area(&pixels.pieces[piece]),
                    states: states.collect::<Result<_>>()?,
                };
                part.merge_into(&mut total, &source.needs)?;
            }
            let mut total = total.context("the zone has no pixels")?;
            (zone.expected.check(total.selected.value()))
                .with_context(|| format!("zone {index}"))?;
            for (state, selection) in total.states.iter_mut().zip(selections) {
                selection.finish(state.acc.add_unweighted_quantiles(recipe))?;
            }
            let states = total.states.into_iter();
            self.finish(
                index,
                zone.expected.area,
                group * share.bands,
                states,
                &mut classes,
            )?;
        }
        self.keep(&mut classes)
    }
}
