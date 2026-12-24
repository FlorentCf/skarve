//! The pixels of zones, sorted by tile.
use super::tiling::{Tiling, tile_key};
use crate::{
    coverage::{Cell, Covered, Span},
    model::Sum,
};
use std::ops::Range;

/// Pixels of a zone in one tile. Rows and columns are counted from the corner of the tile.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    pub tile: u64,
    /// A number that the caller gives to the zone.
    pub owner: u32,
    spans: [u32; 2],
    cells: [u32; 2],
}

#[derive(Default)]
pub(super) struct Pixels {
    pub pieces: Vec<Piece>,
    spans: Vec<Span>,
    cells: Vec<Cell>,
    /// Entries in each tile, and later where the next one goes.
    counts: Vec<[u32; 2]>,
}

impl Pixels {
    /// Number of entries.
    pub fn len(&self) -> usize {
        self.spans.len() + self.cells.len()
    }

    pub fn clear(&mut self) {
        self.pieces.clear();
        self.spans.clear();
        self.cells.clear();
    }

    /// The whole and the partly covered pixels of a piece.
    pub fn of(&self, piece: &Piece) -> (&[Span], &[Cell]) {
        let [[a, b], [c, d]] = [piece.spans, piece.cells].map(|ends| ends.map(|i| i as usize));
        (&self.spans[a..b], &self.cells[c..d])
    }

    /// The part of a tile in which some pieces have pixels: from one column and row to before
    /// another one, `[x0, y0, x1, y1]`.
    pub fn bounds(&self, pieces: &[Piece]) -> [usize; 4] {
        let mut bounds = [usize::MAX, usize::MAX, 0, 0];
        let mut include = |row: usize, columns: Range<usize>| {
            let [x0, y0, x1, y1] = bounds;
            bounds = [
                x0.min(columns.start),
                y0.min(row),
                x1.max(columns.end),
                y1.max(row + 1),
            ];
        };
        for piece in pieces {
            let (spans, cells) = self.of(piece);
            spans.iter().for_each(|s| include(s.row, s.start..s.end));
            cells.iter().for_each(|c| include(c.row, c.col..c.col + 1));
        }
        bounds
    }

    /// Covered area of a piece. The steps are the same as for the area with data, so that the two
    /// are equal if no data is missing.
    pub fn area(&self, piece: &Piece) -> Sum {
        let (spans, cells) = self.of(piece);
        let mut area = Sum::default();
        let pixels: usize = spans.iter().map(|s| s.end - s.start).sum();
        if pixels > 0 {
            area.add(pixels as f64);
        }
        for cell in cells {
            area.add(cell.fraction);
        }
        area
    }

    /// Add the pixels that a zone has in `window`.
    pub fn add(&mut self, covered: &Covered, window: [usize; 4], tiling: &Tiling, owner: u32) {
        if covered.len() == 0 {
            return;
        }
        let [width, height] = tiling.tile;
        let (left, top) = (window[0] / width, window[1] / height);
        let (right, bottom) = ((window[2] - 1) / width, (window[3] - 1) / height);
        let Covered { spans, cells } = covered;
        let mut next = [self.spans.len() as u32, self.cells.len() as u32];
        if (left, top) == (right, bottom) {
            let (x, y) = (left * width, top * height);
            self.spans.extend(spans.iter().map(|s| Span {
                row: s.row - y,
                start: s.start - x,
                end: s.end - x,
            }));
            self.cells.extend(cells.iter().map(|c| Cell {
                row: c.row - y,
                col: c.col - x,
                fraction: c.fraction,
            }));
            self.pieces.push(Piece {
                tile: tile_key(left, top),
                owner,
                spans: [next[0], self.spans.len() as u32],
                cells: [next[1], self.cells.len() as u32],
            });
            return;
        }

        // Count the entries of each tile first, to know where each entry goes.
        let across = right - left + 1;
        let tile =
            |row: usize, column: usize| (row / height - top) * across + column / width - left;
        self.counts.clear();
        self.counts.resize(across * (bottom - top + 1), [0; 2]);
        for span in spans {
            let tiles = tile(span.row, span.start)..=tile(span.row, span.end - 1);
            for count in &mut self.counts[tiles] {
                count[0] += 1;
            }
        }
        for cell in cells {
            self.counts[tile(cell.row, cell.col)][1] += 1;
        }
        for (i, count) in self.counts.iter_mut().enumerate() {
            let end = [next[0] + count[0], next[1] + count[1]];
            if *count != [0; 2] {
                self.pieces.push(Piece {
                    tile: tile_key(left + i % across, top + i / across),
                    owner,
                    spans: [next[0], end[0]],
                    cells: [next[1], end[1]],
                });
            }
            *count = next;
            next = end;
        }
        let span = Span {
            row: 0,
            start: 0,
            end: 0,
        };
        let cell = Cell {
            row: 0,
            col: 0,
            fraction: 0.,
        };
        self.spans.resize(next[0] as usize, span);
        self.cells.resize(next[1] as usize, cell);
        for span in spans {
            let mut start = span.start;
            while start < span.end {
                let column = start / width;
                let end = span.end.min((column + 1) * width);
                let at = &mut self.counts[tile(span.row, start)][0];
                self.spans[*at as usize] = Span {
                    row: span.row % height,
                    start: start - column * width,
                    end: end - column * width,
                };
                *at += 1;
                start = end;
            }
        }
        for cell in cells {
            let at = &mut self.counts[tile(cell.row, cell.col)][1];
            self.cells[*at as usize] = Cell {
                row: cell.row % height,
                col: cell.col % width,
                fraction: cell.fraction,
            };
            *at += 1;
        }
    }
}
