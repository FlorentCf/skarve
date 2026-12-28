//! The pixels of zones, sorted by tile.
use super::tiling::{Tiling, tile_key};
use crate::{
    coverage::{Bounds, Cell, Covered, Span},
    model::Sum,
};

/// Pixels of a zone in one tile. Rows and columns are counted from the corner of the tile.
#[derive(Clone, Copy, Debug)]
pub(super) struct Piece {
    pub tile: u64,
    /// A number that the caller gives to the zone.
    pub owner: u32,
    pub spans: [u32; 2],
    pub cells: [u32; 2],
    pub bounds: Bounds,
    pub area: Sum,
}

#[derive(Default)]
pub(super) struct Pixels {
    pub pieces: Vec<Piece>,
    spans: Vec<Span>,
    cells: Vec<Cell>,
    /// Entries in each tile, and later where the next one goes.
    counts: Vec<[u32; 2]>,
    /// Per-tile pixel counts and cell area while scattering across multiple tiles.
    tile_span_pixels: Vec<usize>,
    tile_cell_area: Vec<Sum>,
    tile_bounds: Vec<Bounds>,
}

impl Pixels {
    pub fn from_parts(pieces: Vec<Piece>, spans: Vec<Span>, cells: Vec<Cell>) -> Self {
        Self {
            pieces,
            spans,
            cells,
            ..Self::default()
        }
    }

    pub fn spans_slice(&self) -> &[Span] {
        &self.spans
    }

    pub fn cells_slice(&self) -> &[Cell] {
        &self.cells
    }

    pub fn retained_bytes(&self) -> usize {
        self.pieces.len() * std::mem::size_of::<Piece>()
            + self.spans.len() * std::mem::size_of::<Span>()
            + self.cells.len() * std::mem::size_of::<Cell>()
    }

    /// Append all pieces, spans, and cells from `other`, shifting offsets cleanly.
    pub fn append_from(&mut self, other: &Pixels) -> anyhow::Result<()> {
        let span_off = u32::try_from(self.spans.len())
            .map_err(|_| anyhow::anyhow!("prepared zones span count exceeds u32::MAX"))?;
        let cell_off = u32::try_from(self.cells.len())
            .map_err(|_| anyhow::anyhow!("prepared zones cell count exceeds u32::MAX"))?;
        let new_spans = self
            .spans
            .len()
            .checked_add(other.spans.len())
            .filter(|&n| n <= u32::MAX as usize)
            .ok_or_else(|| anyhow::anyhow!("prepared zones span count exceeds u32::MAX"))?;
        let new_cells = self
            .cells
            .len()
            .checked_add(other.cells.len())
            .filter(|&n| n <= u32::MAX as usize)
            .ok_or_else(|| anyhow::anyhow!("prepared zones cell count exceeds u32::MAX"))?;
        self.spans.reserve(new_spans - self.spans.len());
        self.cells.reserve(new_cells - self.cells.len());
        self.pieces.reserve(other.pieces.len());
        self.spans.extend_from_slice(&other.spans);
        self.cells.extend_from_slice(&other.cells);
        self.pieces.extend(other.pieces.iter().map(|p| Piece {
            tile: p.tile,
            owner: p.owner,
            spans: [p.spans[0] + span_off, p.spans[1] + span_off],
            cells: [p.cells[0] + cell_off, p.cells[1] + cell_off],
            bounds: p.bounds,
            area: p.area,
        }));
        Ok(())
    }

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

    /// The part of a tile in which some pieces have pixels.
    pub fn bounds(&self, pieces: &[Piece]) -> Bounds {
        let mut out = Bounds::NOTHING;
        for piece in pieces {
            Self::merge_bounds(&mut out, piece.bounds);
        }
        out
    }

    #[inline]
    pub fn piece_bounds(&self, piece: &Piece) -> Bounds {
        piece.bounds
    }

    #[inline]
    pub fn merge_bounds(out: &mut Bounds, b: Bounds) {
        let b = b.0;
        if b[0] < b[2] {
            out.0 = [
                out.0[0].min(b[0]),
                out.0[1].min(b[1]),
                out.0[2].max(b[2]),
                out.0[3].max(b[3]),
            ];
        }
    }

    /// Covered area of a piece. The steps are the same as for the area with data, so that the two
    /// are equal if no data is missing.
    #[inline]
    pub fn area(&self, piece: &Piece) -> Sum {
        piece.area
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
            let mut b = [usize::MAX, usize::MAX, 0, 0];
            let mut span_pixels = 0usize;
            self.spans.reserve(spans.len());
            for s in spans {
                let row = s.row - y;
                let start = s.start - x;
                let end = s.end - x;
                b[0] = b[0].min(start);
                b[1] = b[1].min(row);
                b[2] = b[2].max(end);
                b[3] = b[3].max(row + 1);
                span_pixels += end - start;
                self.spans.push(Span { row, start, end });
            }
            let mut area = Sum::default();
            if span_pixels > 0 {
                area.add(span_pixels as f64);
            }
            self.cells.reserve(cells.len());
            for c in cells {
                let row = c.row - y;
                let col = c.col - x;
                b[0] = b[0].min(col);
                b[1] = b[1].min(row);
                b[2] = b[2].max(col + 1);
                b[3] = b[3].max(row + 1);
                area.add(c.fraction);
                self.cells.push(Cell {
                    row,
                    col,
                    fraction: c.fraction,
                });
            }
            self.pieces.push(Piece {
                tile: tile_key(left, top),
                owner,
                spans: [next[0], self.spans.len() as u32],
                cells: [next[1], self.cells.len() as u32],
                bounds: Bounds(b),
                area,
            });
            return;
        }

        // Count the entries of each tile first, to know where each entry goes.
        let across = right - left + 1;
        let tile =
            |row: usize, column: usize| (row / height - top) * across + column / width - left;
        let num_tiles = across * (bottom - top + 1);
        self.counts.clear();
        self.counts.resize(num_tiles, [0; 2]);
        self.tile_span_pixels.clear();
        self.tile_span_pixels.resize(num_tiles, 0);
        self.tile_cell_area.clear();
        self.tile_cell_area.resize(num_tiles, Sum::default());
        self.tile_bounds.clear();
        self.tile_bounds.resize(num_tiles, Bounds::NOTHING);

        for span in spans {
            let mut start = span.start;
            let local_row = span.row % height;
            while start < span.end {
                let column = start / width;
                let end = span.end.min((column + 1) * width);
                let idx = tile(span.row, start);
                self.counts[idx][0] += 1;
                let lstart = start - column * width;
                let lend = end - column * width;
                self.tile_span_pixels[idx] += lend - lstart;
                let b = &mut self.tile_bounds[idx].0;
                b[0] = b[0].min(lstart);
                b[1] = b[1].min(local_row);
                b[2] = b[2].max(lend);
                b[3] = b[3].max(local_row + 1);
                start = end;
            }
        }
        for cell in cells {
            let idx = tile(cell.row, cell.col);
            self.counts[idx][1] += 1;
            let lrow = cell.row % height;
            let lcol = cell.col % width;
            let b = &mut self.tile_bounds[idx].0;
            b[0] = b[0].min(lcol);
            b[1] = b[1].min(lrow);
            b[2] = b[2].max(lcol + 1);
            b[3] = b[3].max(lrow + 1);
        }
        let first_piece = self.pieces.len();
        for (i, count) in self.counts.iter_mut().enumerate() {
            let end = [next[0] + count[0], next[1] + count[1]];
            if *count != [0; 2] {
                let mut area = Sum::default();
                if self.tile_span_pixels[i] > 0 {
                    area.add(self.tile_span_pixels[i] as f64);
                }
                self.tile_cell_area[i] = area;
                self.pieces.push(Piece {
                    tile: tile_key(left + i % across, top + i / across),
                    owner,
                    spans: [next[0], end[0]],
                    cells: [next[1], end[1]],
                    bounds: self.tile_bounds[i],
                    area,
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
            let idx = tile(cell.row, cell.col);
            let at = &mut self.counts[idx][1];
            self.cells[*at as usize] = Cell {
                row: cell.row % height,
                col: cell.col % width,
                fraction: cell.fraction,
            };
            self.tile_cell_area[idx].add(cell.fraction);
            *at += 1;
        }
        // Write finalized exact areas back into the emitted pieces.
        for piece in &mut self.pieces[first_piece..] {
            let (tx, ty) = super::tiling::tile_at(piece.tile);
            let idx = (ty - top) * across + (tx - left);
            piece.area = self.tile_cell_area[idx];
        }
    }
}
