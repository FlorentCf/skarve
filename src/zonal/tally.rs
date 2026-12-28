//! What is added up about a zone: the usual statistics, its area on the ground, and what the pixels
//! of each value weigh together.
use super::weigh::{ByValue, weigh};
use crate::{
    aggregate::{Acc, Recipe},
    coverage::{Cell, Span},
    model::{Sum, check_cancel},
    typed_reduce::{TypedBandView, read_row, reduce_typed_tile_into},
};
use anyhow::{Result, ensure};
use std::sync::{Arc, atomic::AtomicBool};

/// What to add up.
#[derive(Clone)]
pub(super) struct Needs {
    pub recipe: Arc<Recipe>,
    /// Whether the recipe has statistics that need weights.
    pub weighs_in_recipe: bool,
    /// The area on the ground.
    pub area: bool,
    /// The weights that the caller has chosen, and the values times their weight.
    pub weights: bool,
    pub weighted: bool,
    /// The area and the weight of each distinct value.
    pub areas_by_value: bool,
    pub weights_by_value: bool,
    /// Pixel-grid coordinates `(row, col)` of the minimum and maximum valid pixel.
    pub extrema_coords: bool,
    /// Most distinct values of a zone for the last two.
    pub most_values: usize,
}

impl Needs {
    /// The same, but with an own copy for a thread, so that the threads do not wait for each other
    /// to count its users.
    pub fn copy(&self) -> Self {
        Self {
            recipe: self.recipe.copy(),
            ..self.clone()
        }
    }

    /// Whether the areas of the pixels on the ground are needed.
    pub fn any_areas(&self) -> bool {
        self.area || self.areas_by_value
    }

    /// Whether the weights that the caller has chosen are needed.
    pub fn any_weights(&self) -> bool {
        self.weighs_in_recipe || self.weights || self.weights_by_value
    }
}

/// What the pixels of a tile weigh.
#[derive(Clone, Copy, Default)]
pub(super) struct Weights<'a> {
    /// The weights that the caller has chosen.
    pub chosen: Option<&'a TypedBandView<'a>>,
    /// Square meters on the ground.
    pub areas: Option<&'a TypedBandView<'a>>,
}

/// The weight of each value, sorted by value.
pub(super) type Values = Vec<(f64, Sum)>;

/// Memory that is used again for each tile.
#[derive(Default)]
pub(super) struct Memory {
    values: Values,
    by_value: ByValue,
    shifted_spans: Vec<Span>,
    shifted_cells: Vec<Cell>,
}

/// Global `(row, col)` grid coordinates of the minimum and maximum valid covered pixels.
/// Ties break deterministically by smallest `(row, col)`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extrema {
    pub min_val: f64,
    pub min_pos: (usize, usize),
    pub max_val: f64,
    pub max_pos: (usize, usize),
}

impl Default for Extrema {
    fn default() -> Self {
        Self {
            min_val: f64::INFINITY,
            min_pos: (usize::MAX, usize::MAX),
            max_val: f64::NEG_INFINITY,
            max_pos: (usize::MAX, usize::MAX),
        }
    }
}

impl Extrema {
    #[inline]
    fn observe(&mut self, value: f64, pos: (usize, usize)) {
        if value < self.min_val || (value == self.min_val && pos < self.min_pos) {
            self.min_val = value;
            self.min_pos = pos;
        }
        if value > self.max_val || (value == self.max_val && pos < self.max_pos) {
            self.max_val = value;
            self.max_pos = pos;
        }
    }

    fn merge(&mut self, other: Self) {
        if other.min_pos.0 != usize::MAX {
            self.observe(other.min_val, other.min_pos);
        }
        if other.max_pos.0 != usize::MAX {
            self.observe(other.max_val, other.max_pos);
        }
    }

    fn add(
        &mut self,
        view: &TypedBandView<'_>,
        tile_origin: [usize; 2],
        spans: &[Span],
        cells: &[Cell],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let [ox, oy] = tile_origin;
        let mut buf = [0.0f64; 256];
        for chunk in spans.chunks(64) {
            check_cancel(cancel)?;
            for span in chunk {
                let global_row = oy + span.row;
                for start in (span.start..span.end).step_by(buf.len()) {
                    let count = buf.len().min(span.end - start);
                    let slice = &mut buf[..count];
                    read_row(view, span.row, start, slice);
                    for (offset, &value) in slice.iter().enumerate() {
                        if !value.is_nan() {
                            self.observe(value, (global_row, ox + start + offset));
                        }
                    }
                }
            }
        }
        for chunk in cells.chunks(4096) {
            check_cancel(cancel)?;
            for cell in chunk {
                if cell.fraction <= 0.0 {
                    continue;
                }
                let (value, valid) = view.sample_normalized(cell.row, cell.col);
                if valid {
                    self.observe(value, (oy + cell.row, ox + cell.col));
                }
            }
        }
        Ok(())
    }
}

/// What is known about a zone in some of its tiles, for one band.
pub(super) struct State {
    pub acc: Acc,
    /// Square meters on the ground with data.
    pub area: Sum,
    /// Sum of the weights, and of the values times their weight.
    pub weights: Sum,
    pub weighted: Sum,
    by_value: Option<Box<Lists>>,
    pub extrema: Option<Box<Extrema>>,
}

/// What only few queries need.
#[derive(Default)]
pub(super) struct Lists {
    pub areas: Values,
    pub weights: Values,
}

impl State {
    pub fn new(needs: &Needs) -> Self {
        let has_lists = needs.areas_by_value || needs.weights_by_value;
        Self {
            acc: Acc::new(&needs.recipe),
            area: Sum::default(),
            weights: Sum::default(),
            weighted: Sum::default(),
            by_value: has_lists.then(Box::default),
            extrema: needs.extrema_coords.then(Box::default),
        }
    }

    /// Add the pixels of a zone in one tile.
    ///
    /// `view_shift` is the `[col, row]` offset of `view`'s `(0, 0)` corner inside the tile (always
    /// `[0, 0]` for native tiles, and the tight sub-window origin for non-native tight reads).
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        needs: &Needs,
        view: &TypedBandView<'_>,
        weights: Weights<'_>,
        tile_origin: [usize; 2],
        view_shift: [usize; 2],
        spans: &[Span],
        cells: &[Cell],
        memory: &mut Memory,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let (spans, cells, view_origin) = if view_shift == [0, 0] {
            (spans, cells, tile_origin)
        } else {
            let [sx, sy] = view_shift;
            memory.shifted_spans.clear();
            memory.shifted_spans.extend(spans.iter().map(|s| Span {
                row: s.row - sy,
                start: s.start - sx,
                end: s.end - sx,
            }));
            memory.shifted_cells.clear();
            memory.shifted_cells.extend(cells.iter().map(|c| Cell {
                row: c.row - sy,
                col: c.col - sx,
                fraction: c.fraction,
            }));
            (
                memory.shifted_spans.as_slice(),
                memory.shifted_cells.as_slice(),
                [tile_origin[0] + sx, tile_origin[1] + sy],
            )
        };
        let in_recipe = weights.chosen.filter(|_| needs.weighs_in_recipe);
        reduce_typed_tile_into(&mut self.acc, view, spans, cells, in_recipe, cancel)?;
        if let Some(extrema) = &mut self.extrema {
            extrema.add(view, view_origin, spans, cells, cancel)?;
        }
        if let Some(chosen) = weights.chosen.filter(|_| needs.weights) {
            let sums = weigh(view, chosen, spans, cells, needs.weighted, cancel)?;
            self.weights.merge(sums.weights);
            self.weighted.merge(sums.values);
        }
        if let Some(areas) = weights.areas.filter(|_| needs.area) {
            let sums = weigh(view, areas, spans, cells, false, cancel)?;
            self.area.merge(sums.weights);
        }
        let Some(lists) = &mut self.by_value else {
            return Ok(());
        };
        for (needed, weights, all) in [
            (needs.areas_by_value, weights.areas, &mut lists.areas),
            (needs.weights_by_value, weights.chosen, &mut lists.weights),
        ] {
            let Some(weights) = weights.filter(|_| needed) else {
                continue;
            };
            let values = &mut memory.values;
            values.clear();
            (memory.by_value).weigh(view, weights, spans, cells, values, cancel)?;
            combine(values, needs)?;
            if all.is_empty() {
                all.extend_from_slice(values);
            } else {
                all.append(values);
                combine(all, needs)?;
            }
        }
        Ok(())
    }

    /// Add what is known from other tiles, which come later.
    pub fn merge(&mut self, needs: &Needs, other: Self) -> Result<()> {
        self.acc.merge_acc(other.acc)?;
        self.area.merge(other.area);
        self.weights.merge(other.weights);
        self.weighted.merge(other.weighted);
        if let (Some(extrema), Some(other_extrema)) = (&mut self.extrema, other.extrema) {
            extrema.merge(*other_extrema);
        }
        if let (Some(lists), Some(mut other)) = (&mut self.by_value, other.by_value) {
            for (all, other) in [
                (&mut lists.areas, &mut other.areas),
                (&mut lists.weights, &mut other.weights),
            ] {
                all.append(other);
                combine(all, needs)?;
            }
        }
        Ok(())
    }

    /// The area and the weight of each distinct value.
    pub fn take_lists(&mut self) -> Lists {
        self.by_value
            .take()
            .map_or_else(Lists::default, |lists| *lists)
    }
}

/// Sort by value, and put together what belongs to the same one.
fn combine(values: &mut Values, needs: &Needs) -> Result<()> {
    if !values.is_sorted_by(|a, b| a.0 < b.0) {
        values.sort_by(|a, b| a.0.total_cmp(&b.0));
        values.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1.merge(next.1);
            }
            same
        });
    }
    ensure!(
        values.len() <= needs.most_values,
        "a zone has more than {} different values, which is too much to add up the weight of each; \
         that is meant for rasters of classes",
        needs.most_values
    );
    Ok(())
}
