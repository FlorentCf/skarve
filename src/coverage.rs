//! Which pixels a zone covers, and how much of each.
//!
//! [`Zone::scan`] goes through a zone row by row. A pixel that an edge passes through gets the
//! area it shares with the zone, by Green's theorem. All others lie entirely inside or outside.
//! The work grows with the length of the outline, not with the area of the zone.
//!
//! Zones that are so small or thin that rounding would change their result go through the same
//! steps in exact arithmetic ([`crate::precise`]).
use crate::{
    longitudes::Longitudes,
    model::*,
    shape::{Shape, bounds, signed_area},
    shape_check::Checker,
};
use anyhow::{Result, bail, ensure};
use geo::Coord;
use serde::Serialize;
use serde_json::Value;
use std::{ops::Range, sync::atomic::AtomicBool, time::Instant};

#[derive(Debug, Clone, Serialize)]
pub struct Span {
    pub row: usize,
    pub start: usize,
    pub end: usize,
}
#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    pub fraction: f64,
}
/// The part of a raster that some pixels lie in: from one column and row to before another one,
/// `[x0, y0, x1, y1]`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds(pub [usize; 4]);

impl Bounds {
    pub const NOTHING: Self = Self([usize::MAX, usize::MAX, 0, 0]);

    pub fn is_empty(&self) -> bool {
        self.0[0] >= self.0[2]
    }

    /// Include pixels that are counted from this column and row.
    pub fn add(&mut self, spans: &[Span], cells: &[Cell], [x, y]: [usize; 2]) {
        let mut include = |row: usize, start: usize, end: usize| {
            let [x0, y0, x1, y1] = self.0;
            self.0 = [
                x0.min(x + start),
                y0.min(y + row),
                x1.max(x + end),
                y1.max(y + row + 1),
            ];
        };
        spans.iter().for_each(|s| include(s.row, s.start, s.end));
        cells.iter().for_each(|c| include(c.row, c.col, c.col + 1));
    }

    /// `[x, y, width, height]`, unless it is empty.
    pub fn window(&self) -> [usize; 4] {
        let [x0, y0, x1, y1] = self.0;
        [x0, y0, x1 - x0, y1 - y0]
    }
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub grid: Grid,
    pub grid_id: String,
    pub identity: String,
    pub spans: Vec<Span>,
    pub cells: Vec<Cell>,
    pub selected: f64,
    pub polygon_area: f64,
    pub intersecting: usize,
    pub strategy: String,
    pub validation_ms: f64,
    pub compilation_ms: f64,
}
impl Plan {
    pub fn bytes(&self) -> usize {
        self.spans.len() * std::mem::size_of::<Span>()
            + self.cells.len() * std::mem::size_of::<Cell>()
    }
    pub fn diagnostics(&self) -> Value {
        serde_json::json!({"identity":self.identity,"grid_id":self.grid_id,"strategy":self.strategy,"full_spans":self.spans.len(),"boundary_cells":self.cells.len(),"bytes":self.bytes(),"selected_cell_equivalents":self.selected,"polygon_cell_equivalents":self.polygon_area,"intersecting_cell_count":self.intersecting,"cache_hit":false})
    }
    pub fn debug_cells(&self) -> Result<Vec<Cell>> {
        ensure!(
            self.intersecting <= 100_000,
            "debug output limited to 100000 cells"
        );
        let mut cells = self.cells.clone();
        for s in &self.spans {
            for col in s.start..s.end {
                cells.push(Cell {
                    row: s.row,
                    col,
                    fraction: 1.,
                });
            }
        }
        cells.sort_by_key(|c| (c.row, c.col));
        Ok(cells)
    }
}

/// An edge of a zone, from its end with the smaller row to the other one. Two zones that share an
/// edge therefore round it the same way, and divide its pixels between them without a gap.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Edge {
    pub a: Coord<f64>,
    pub b: Coord<f64>,
    /// 1 if the zone lies to the left of the edge, -1 if it lies to the right.
    pub side: f64,
}

impl Edge {
    /// Column at which the edge passes a row between those of its ends.
    #[inline]
    pub fn at(&self, y: f64) -> f64 {
        self.a.x + (y - self.a.y) * (self.b.x - self.a.x) / (self.b.y - self.a.y)
    }
}

/// Memory for a zone with 3 million corners. No JSON request can hold more.
pub(crate) const ZONE_BYTES: usize = 1 << 30;

/// A zone on the pixel grid of a raster.
#[derive(Debug, Default)]
pub(crate) struct Zone {
    /// The outline in the CRS of the raster.
    pub world: Shape,
    /// The outline in pixels, counted from `origin`.
    pixels: Shape,
    pub origin: [i64; 2],
    /// All edges of rings that come near the raster, sorted by the row where they begin.
    pub edges: Vec<Edge>,
    /// The largest row that this edge or one before it reaches.
    pub reach: Vec<f64>,
    /// Area in pixels, including that outside the raster.
    pub area: f64,
    /// Columns and rows of the raster that the zone can touch: `[x0, y0, x1, y1]`.
    pub window: [usize; 4],
    /// How far rounding can have moved a corner, in pixels.
    blur: f64,
    /// How far the fractions of a pixel may be outside 0 to 1, because parts overlap slightly.
    slack: f64,
    /// What the fractions of all pixels must add up to.
    pub expected: Expected,
    /// Whether the zone is so small or thin that rounding would change its result.
    pub exact: bool,
}

/// What the fractions of all pixels of a zone must add up to.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Expected {
    /// Area in pixels, including that outside the raster.
    pub area: f64,
    least: f64,
    most: f64,
}

impl Expected {
    pub fn allows(&self, selected: f64) -> bool {
        (self.least..=self.most).contains(&selected)
    }

    pub fn check(&self, selected: f64) -> Result<()> {
        ensure!(
            self.allows(selected),
            "the pixels add up to {selected}, but the area is {}",
            self.area
        );
        Ok(())
    }
}

impl Zone {
    /// Read a zone, check that its area is clear, and place it on a grid.
    pub fn read(input: &Value, grid: &Grid, max_bytes: usize, cancel: &AtomicBool) -> Result<Self> {
        let mut zone = Self {
            world: Shape::from_value(input, cancel)?,
            ..Self::default()
        };
        let mut checker = Checker::default();
        let fits = |vertices: usize| {
            ensure!(
                Self::bytes(vertices) <= max_bytes,
                "zone memory budget exceeded: it has {vertices} corners"
            );
            Ok(())
        };
        fits(zone.vertices())?;
        if let Err(fault) = checker.check(&zone.world, cancel)? {
            bail!("invalid polygon: {fault}");
        }
        if let Some(longitudes) = Longitudes::of(grid) {
            longitudes.bring(&mut zone.world, &mut checker, cancel)?;
            fits(zone.vertices())?;
        }
        zone.place(grid, max_bytes, cancel)?;
        Ok(zone)
    }

    /// Compute everything that follows from `world`.
    pub fn place(&mut self, grid: &Grid, max_bytes: usize, cancel: &AtomicBool) -> Result<()> {
        check_cancel(cancel)?;
        let place = self.world.to_pixels(grid, &mut self.pixels)?;
        (self.origin, self.blur) = (place.origin, place.blur);
        self.edges.clear();
        self.reach.clear();
        (self.area, self.slack, self.exact) = (0., 0., false);
        self.expected = Expected::default();
        self.window = [0; 4];
        let Some((lo, hi)) = self.pixels.bounds() else {
            return Ok(());
        };

        // The corners of the raster, and those of all rings that come near it.
        let first = self.origin.map(|origin| -origin as f64);
        let last = [first[0] + grid.width as f64, first[1] + grid.height as f64];
        let mut near = None;
        self.edges.reserve(self.pixels.points.len());
        let (mut area, mut length) = (Sum::default(), 0.);
        for ring in &self.pixels.rings {
            let points = self.pixels.ring(ring);
            let signed = signed_area(points);
            let (lo, hi) = bounds(points.iter().copied());
            let is_near = hi.x >= first[0] - 1.
                && hi.y >= first[1] - 1.
                && lo.x <= last[0] + 1.
                && lo.y <= last[1] + 1.;
            if is_near {
                let (from, to) = near.unwrap_or((lo, hi));
                near = Some(bounds([from, to, lo, hi]));
            }
            if !ring.copy {
                area.add(if ring.hole {
                    -signed.abs()
                } else {
                    signed.abs()
                });
            }
            let zone_is_left = (signed > 0.) != ring.hole;
            for edge in points.windows(2) {
                let (a, b) = (edge[0], edge[1]);
                length += (b.x - a.x).abs() + (b.y - a.y).abs();
                if !is_near {
                    continue;
                }
                let down = a.y <= b.y;
                self.edges.push(Edge {
                    a: if down { a } else { b },
                    b: if down { b } else { a },
                    side: if zone_is_left == down { 1. } else { -1. },
                });
            }
        }
        self.area = area.value();
        ensure!(self.area.is_finite(), "nonfinite polygon area");
        // The order of equal edges must not depend on where a ring starts.
        self.edges.sort_unstable_by(|e, f| {
            (e.a.y.total_cmp(&f.a.y))
                .then_with(|| e.a.x.total_cmp(&f.a.x))
                .then_with(|| e.b.y.total_cmp(&f.b.y))
                .then_with(|| e.b.x.total_cmp(&f.b.x))
                .then_with(|| e.side.total_cmp(&f.side))
        });
        let mut reach = f64::NEG_INFINITY;
        self.reach.extend(self.edges.iter().map(|e| {
            reach = reach.max(e.b.y);
            reach
        }));

        // Rounding moves every edge by up to about one unit in the last place of the largest
        // coordinate. That must not change the area by more than a hundred millionth.
        let extent = hi.x.max(hi.y).max(-lo.x).max(-lo.y).max(1.);
        let rounding = 2. * f64::EPSILON * extent + place.moved;
        // A strip that is hardly wider than what its coordinates can tell apart would lose the
        // pixels whose part could be a rounding error.
        self.exact = self.area < (1e8 * rounding).max(1e4 * self.blur) * length;
        let wider = i64::from(self.exact);
        let clip = |v: f64, origin: i64, more: i64, size: usize| {
            (v as i64 + origin + more).clamp(0, size as i64) as usize
        };
        if let Some((from, to)) = near {
            self.window = [
                clip(from.x.floor(), self.origin[0], -wider, grid.width),
                clip(from.y.floor(), self.origin[1], -wider, grid.height),
                clip(to.x.ceil(), self.origin[0], wider, grid.width),
                clip(to.y.ceil(), self.origin[1], wider, grid.height),
            ];
        }
        let inside = lo.x >= first[0] && lo.y >= first[1] && hi.x <= last[0] && hi.y <= last[1];
        if self.exact {
            ensure!(
                self.vertices().saturating_mul(crate::precise::VERTEX_BYTES) <= max_bytes,
                "exact precision fallback memory budget exceeded"
            );
            self.area = crate::precise::area(grid, &self.world, cancel)?;
            ensure!(self.area > 0., "invalid polygon: it has no area");
        }
        // What `Checker` accepts, in pixels.
        self.slack =
            2. * crate::shape_check::NEGLIGIBLE * self.area + self.blur * (length + 8.) + 1e-9;
        let more = 1e-8 + self.area * 1e-10 + self.slack;
        // Pixels whose part of the zone could be a rounding error are left out.
        let less = more + 4. * self.blur * (length + self.edges.len() as f64);
        self.expected = Expected {
            area: self.area,
            least: if inside { self.area - less } else { 0. },
            most: self.area + more,
        };
        Ok(())
    }

    /// Free what only [`place`](Self::place) needs.
    pub fn shrink(&mut self) {
        self.pixels = Shape::default();
        if !self.exact {
            self.world = Shape::default();
        }
    }

    pub fn vertices(&self) -> usize {
        self.world.points.len()
    }

    /// Memory held by a zone with this many vertices, and needed to check and scan it.
    pub fn bytes(vertices: usize) -> usize {
        // World, pixels, edges, their reach, active edges and what they do in a row.
        let scan = 2 * 16 + 2 * std::mem::size_of::<Edge>() + 8 + 128;
        Checker::bytes(vertices).saturating_add(vertices.saturating_mul(scan))
    }

    /// Find the blocks of `size` pixels that the zone can touch. `each` gets the columns of one
    /// row of blocks after the other.
    pub fn blocks(
        &self,
        size: [usize; 2],
        scratch: &mut Scratch,
        mut each: impl FnMut(usize, Range<usize>),
    ) {
        let w = self.window;
        if w[0] >= w[2] || w[1] >= w[3] {
            return;
        }
        let all = w[0] / size[0]..(w[2] - 1) / size[0] + 1;
        let rows = w[1] / size[1]..(w[3] - 1) / size[1] + 1;
        if self.exact {
            let mut ranges: Vec<[f64; 2]> = (self.pixels.rings.iter())
                .filter_map(|ring| {
                    let (lo, hi) = bounds(self.pixels.ring(ring).iter().copied());
                    let column =
                        |x: f64| (x as i64 + self.origin[0]).clamp(w[0] as i64, w[2] as i64) as f64;
                    let (from, to) = (column(lo.x.floor() - 1.), column(hi.x.ceil() + 1.));
                    let size = size[0] as f64;
                    (from < to).then_some([(from / size).floor(), (to / size).ceil()])
                })
                .collect();
            join(&mut ranges);
            for row in rows {
                for range in &ranges {
                    each(row, range[0] as usize..range[1] as usize);
                }
            }
            return;
        }
        let x = |column: usize| (column as i64 - self.origin[0]) as f64;
        let y = |row: usize| (row as i64 - self.origin[1]) as f64;
        let (left, right) = (x(w[0]), x(w[2]));
        let mut next = self.reach.partition_point(|&reach| reach <= y(w[1]));
        scratch.active.clear();
        let mut ranges = Vec::new();
        for row in rows {
            let top = y((row * size[1]).max(w[1]));
            let bottom = y(((row + 1) * size[1]).min(w[3]));
            scratch.active.retain(|e| e.b.y > top);
            while let Some(edge) = self.edges.get(next).filter(|e| e.a.y < bottom) {
                if edge.b.y > top {
                    scratch.active.push(*edge);
                }
                next += 1;
            }
            scratch.cut_edges(top, bottom, left, right);
            // A block without edges lies inside the zone if its middle row does.
            ranges.clear();
            ranges.extend_from_slice(&scratch.touched);
            let (mut enclosed, mut start) = (scratch.enclosed, left);
            for &(x, side) in scratch.crossings.iter().chain([&(right, f64::INFINITY)]) {
                let was_inside = enclosed > 0.;
                enclosed -= side;
                if was_inside && enclosed <= 0. {
                    ranges.push([start, x]);
                } else if !was_inside && enclosed > 0. {
                    start = x;
                }
            }
            join(&mut ranges);
            let mut done = all.start;
            for &[from, to] in &ranges {
                // An edge at the border of a block can be rounded into the next one.
                let from = (from - 1e-6).floor().max(left) as i64 + self.origin[0];
                let to = (to + 1e-6).ceil().min(right) as i64 + self.origin[0];
                let columns = (from as usize / size[0]).max(done)..(to as usize).div_ceil(size[0]);
                if !columns.is_empty() {
                    done = columns.end;
                    each(row, columns);
                }
            }
        }
    }

    /// Whether a sum of fractions agrees with the area of the zone.
    pub fn allows(&self, selected: f64) -> bool {
        self.expected.allows(selected)
    }

    /// Add the pixels of `window` that the zone covers to `out`, row by row and from left to
    /// right. Fails before `out` holds more than `limit` entries.
    ///
    /// Splitting a window into several gives the same pixels.
    pub fn scan(
        &self,
        grid: &Grid,
        window: [usize; 4],
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let w = [
            window[0].max(self.window[0]),
            window[1].max(self.window[1]),
            window[2].min(self.window[2]),
            window[3].min(self.window[3]),
        ];
        if w[0] >= w[2] || w[1] >= w[3] {
            return Ok(());
        }
        let left = (w[0] as i64 - self.origin[0]) as f64;
        let right = (w[2] as i64 - self.origin[0]) as f64;
        let mut row = w[1];
        let first = (row as i64 - self.origin[1]) as f64;
        if self.exact {
            let end = (w[3] as i64 - self.origin[1]) as f64;
            crate::precise::check_work(&self.edges, [left, first, right, end])?;
            return crate::precise::scan(grid, &self.world, w, out, limit, cancel);
        }
        let mut next = self.reach.partition_point(|&reach| reach <= first);
        scratch.active.clear();
        while row < w[3] {
            check_cancel(cancel)?;
            let top = (row as i64 - self.origin[1]) as f64;
            scratch.active.retain(|e| e.b.y > top);
            while let Some(edge) = self.edges.get(next).filter(|e| e.a.y < top + 1.) {
                if edge.b.y > top {
                    scratch.active.push(*edge);
                }
                next += 1;
            }
            if scratch.active.is_empty() {
                // Rows between two parts of a zone, or rows after the last one.
                let Some(edge) = self.edges.get(next) else {
                    break;
                };
                row = (edge.a.y.floor() as i64 + self.origin[1]) as usize;
                continue;
            }
            scratch.cut_edges(top, top + 1., left, right);
            let slots = scratch.touched.iter().map(|t| t[1] - t[0]).sum::<f64>() as usize;
            ensure!(
                out.len() + slots + scratch.crossings.len() < limit,
                "coverage plan budget exceeded"
            );
            self.add_cells(row, scratch, &mut out.cells, cancel)?;
            self.add_spans(row, left, right, scratch, &mut out.spans);
            row += 1;
        }
        Ok(())
    }

    /// Add the pixels that edges pass through.
    fn add_cells(
        &self,
        row: usize,
        scratch: &mut Scratch,
        cells: &mut Vec<Cell>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let Scratch {
            touched,
            pieces,
            right_of,
            through,
            ..
        } = scratch;
        through.clear();
        let mut next = 0;
        for &[from, to] in touched.iter() {
            let mut x = from;
            while x < to {
                if x % 1024. == 0. {
                    check_cancel(cancel)?;
                }
                through.retain(|p| p.right > x);
                while let Some(piece) = pieces.get(next).filter(|p| p.left < x + 1.) {
                    if piece.right > x {
                        through.push(*piece);
                    }
                    next += 1;
                }
                let mut sum = right_of[next];
                for piece in through.iter() {
                    sum.add(piece.height * piece.left_part(x));
                }
                let fraction = sum.value();
                // The area that rounding the corners can have moved into this pixel, or out of it.
                let mut doubt = self.blur * (through.len() + 2) as f64;
                if fraction <= doubt || fraction >= 1. - doubt {
                    // Short edges move less. Otherwise a tiny zone would have no pixel at all.
                    let length: f64 = through.iter().map(|piece| piece.length(x)).sum();
                    doubt = doubt.min(3. * self.blur * length);
                }
                if fraction > doubt {
                    ensure!(
                        fraction <= 1. + self.slack,
                        "coverage arithmetic outside tolerance: {fraction}"
                    );
                    cells.push(Cell {
                        row,
                        col: (x as i64 + self.origin[0]) as usize,
                        fraction: if fraction < 1. - doubt { fraction } else { 1. },
                    });
                } else {
                    // This also refuses NaN.
                    ensure!(
                        fraction >= -doubt - self.slack,
                        "coverage arithmetic outside tolerance: {fraction}"
                    );
                }
                x += 1.;
            }
        }
        Ok(())
    }

    /// Add the pixels inside the zone that no edge passes through.
    fn add_spans(
        &self,
        row: usize,
        left: f64,
        right: f64,
        scratch: &mut Scratch,
        spans: &mut Vec<Span>,
    ) {
        let mut enclosed = scratch.enclosed;
        let mut start = left;
        let mut touched = scratch.touched.iter().peekable();
        let end = (right, f64::INFINITY);
        for &(x, side) in scratch.crossings.iter().chain([&end]) {
            let was_inside = enclosed > 0.;
            enclosed -= side;
            if was_inside == (enclosed > 0.) {
                continue;
            }
            if !was_inside {
                start = x;
                continue;
            }
            // Pixels whose center is between the edges. No edge touches any other part of them.
            let mut from = (start - 0.5).ceil().max(left);
            let to = (x - 0.5).ceil().min(right);
            while from < to {
                while touched.next_if(|t| t[1] <= from).is_some() {}
                let gap = touched.peek().map_or(to, |t| t[0].min(to));
                if from < gap {
                    spans.push(Span {
                        row,
                        start: (from as i64 + self.origin[0]) as usize,
                        end: (gap as i64 + self.origin[0]) as usize,
                    });
                }
                from = touched.peek().map_or(to, |t| t[1]).max(gap);
            }
        }
    }
}

/// Pixels that a zone covers: runs of whole pixels, and single pixels with their covered part.
#[derive(Clone, Debug, Default)]
pub(crate) struct Covered {
    pub spans: Vec<Span>,
    pub cells: Vec<Cell>,
}

impl Covered {
    pub fn len(&self) -> usize {
        self.spans.len() + self.cells.len()
    }

    /// Number of pixels.
    pub fn pixels(&self) -> usize {
        self.cells.len() + self.spans.iter().map(|s| s.end - s.start).sum::<usize>()
    }

    /// Covered area, and number of pixels.
    pub fn total(&self) -> (Sum, usize) {
        let (mut selected, mut pixels) = (Sum::default(), self.cells.len());
        for cell in &self.cells {
            selected.add(cell.fraction);
        }
        for span in &self.spans {
            selected.add((span.end - span.start) as f64);
            pixels += span.end - span.start;
        }
        (selected, pixels)
    }
}

/// The piece of an edge inside the current row.
#[derive(Clone, Copy, Debug)]
struct Piece {
    left: f64,
    right: f64,
    /// Height of the piece, negative if the zone lies to its right.
    height: f64,
}

impl Piece {
    /// Width and height together of its part in the pixel at column `x`, which it touches.
    fn length(&self, x: f64) -> f64 {
        let width = self.right.min(x + 1.) - self.left.max(x);
        let share = width / (self.right - self.left);
        width + self.height.abs() * if share.is_finite() { share } else { 1. }
    }

    /// The part of the pixel at column `x`, which this piece touches, that lies to its left.
    #[inline]
    fn left_part(&self, x: f64) -> f64 {
        let (a, b) = (self.left - x, self.right - x);
        if a >= 0. && b <= 1. {
            return (a + b) * 0.5;
        }
        let (from, to) = (a.max(0.), b.min(1.));
        ((from + to) * 0.5 * (to - from) + (b - to)) / (b - a)
    }
}

/// Memory that is reused from row to row and from zone to zone.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    /// Edges that touch the current row.
    active: Vec<Edge>,
    /// Their pieces inside the row, from left to right.
    pieces: Vec<Piece>,
    /// For each piece the height of it and all pieces after it.
    right_of: Vec<Sum>,
    /// Pieces that touch the current pixel.
    through: Vec<Piece>,
    /// Pixels that edges pass through: `[from, to)`, in order.
    touched: Vec<[f64; 2]>,
    /// Where edges pass the middle of the row, and on which side of them the zone lies.
    crossings: Vec<(f64, f64)>,
    /// How many parts are around the middle of the row at the left end of the window.
    enclosed: f64,
}

impl Scratch {
    /// Cut all active edges to the rows from `top` to `bottom`.
    fn cut_edges(&mut self, top: f64, bottom: f64, left: f64, right: f64) {
        self.pieces.clear();
        self.touched.clear();
        self.crossings.clear();
        self.enclosed = 0.;
        let middle = (top + bottom) * 0.5;
        let mut beyond = Sum::default();
        for edge in &self.active {
            let (u, from) = if edge.a.y >= top {
                (edge.a.x, edge.a.y)
            } else {
                (edge.at(top), top)
            };
            let (v, to) = if edge.b.y <= bottom {
                (edge.b.x, edge.b.y)
            } else {
                (edge.at(bottom), bottom)
            };
            let (lo, hi) = (u.min(v), u.max(v));
            let (first, end) = (lo.floor().max(left), hi.ceil().min(right));
            if first < end {
                self.touched.push([first, end]);
            }
            if edge.a.y <= middle && middle < edge.b.y {
                let x = edge.at(middle);
                if x <= left {
                    self.enclosed -= edge.side;
                } else if x < right {
                    self.crossings.push((x, edge.side));
                }
            }
            let height = (to - from) * edge.side;
            if height != 0. && hi > left {
                if lo >= right {
                    beyond.add(height);
                } else {
                    self.pieces.push(Piece {
                        left: lo,
                        right: hi,
                        height,
                    });
                }
            }
        }
        join(&mut self.touched);
        self.crossings
            .sort_unstable_by(|a, b| (a.0.total_cmp(&b.0)).then_with(|| a.1.total_cmp(&b.1)));
        self.right_of.clear();
        if self.touched.is_empty() {
            return;
        }
        self.pieces.sort_by(|a, b| a.left.total_cmp(&b.left));
        self.right_of.resize(self.pieces.len() + 1, beyond);
        for (i, piece) in self.pieces.iter().enumerate().rev() {
            let mut sum = self.right_of[i + 1];
            sum.add(piece.height);
            self.right_of[i] = sum;
        }
    }
}

/// Sort ranges and join those that touch.
fn join(ranges: &mut Vec<[f64; 2]>) {
    if ranges.len() < 2 {
        return;
    }
    ranges.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    ranges.dedup_by(|next, last| {
        let touches = next[0] <= last[1];
        if touches {
            last[1] = last[1].max(next[1]);
        }
        touches
    });
}

pub fn compile_polygon(
    grid: &Grid,
    input: &Value,
    crs: &str,
    strategy: &str,
    cancel: &AtomicBool,
) -> Result<Plan> {
    compile_with_budget(grid, input, crs, strategy, cancel, MAX_BYTES)
}

pub fn compile_with_budget(
    grid: &Grid,
    input: &Value,
    crs: &str,
    strategy: &str,
    cancel: &AtomicBool,
    max_bytes: usize,
) -> Result<Plan> {
    ensure!(
        matches!(strategy, "scanline" | "direct"),
        "unknown coverage strategy"
    );
    compile(grid, input, crs, strategy, cancel, [max_bytes; 2], true)
}

/// Like [`compile_with_budget`], but `plan_bytes` does not include the zone itself.
pub(crate) fn compile_for_source(
    grid: &Grid,
    input: &Value,
    crs: &str,
    cancel: &AtomicBool,
    plan_bytes: usize,
) -> Result<Plan> {
    let budget = [ZONE_BYTES, plan_bytes];
    compile(grid, input, crs, "scanline", cancel, budget, true)
}

pub(crate) fn compile_for_batch(
    grid: &Grid,
    input: &Value,
    crs: &str,
    cancel: &AtomicBool,
    max_bytes: usize,
) -> Result<Plan> {
    compile(grid, input, crs, "scanline", cancel, [max_bytes; 2], false)
}

fn compile(
    grid: &Grid,
    input: &Value,
    crs: &str,
    strategy: &str,
    cancel: &AtomicBool,
    [zone_bytes, plan_bytes]: [usize; 2],
    identify: bool,
) -> Result<Plan> {
    let begin = Instant::now();
    check_cancel(cancel)?;
    grid.validate_planar()?;
    ensure!(
        crs == grid.crs,
        "query CRS must exactly match source CRS; reprojection is not implicit"
    );
    let zone = Zone::read(input, grid, zone_bytes, cancel)?;
    let (grid_id, identity) = if identify {
        let grid_id = grid.identity();
        let mut hash = blake3::Hasher::new();
        hash.update(grid_id.as_bytes());
        hash.update(b"native_grid_planar:v2");
        hash.update(zone.world.digest().as_bytes());
        (grid_id, hash.finalize().to_hex().to_string())
    } else {
        Default::default()
    };
    let validation_ms = begin.elapsed().as_secs_f64() * 1000.;
    let compile_start = Instant::now();
    let mut covered = Covered::default();
    // A list may be twice as large as needed.
    let limit = plan_bytes / (2 * std::mem::size_of::<Cell>());
    if strategy == "direct" && !zone.exact {
        clip_every_pixel(&zone, &mut covered, limit, cancel)?;
    } else {
        let scratch = &mut Scratch::default();
        zone.scan(grid, zone.window, scratch, &mut covered, limit, cancel)?;
    }
    let (selected, intersecting) = covered.total();
    let selected = selected.value();
    ensure!(
        zone.allows(selected),
        "coverage exceeds polygon area: {selected} of {}",
        zone.area
    );
    Ok(Plan {
        grid: grid.clone(),
        grid_id,
        identity,
        spans: covered.spans,
        cells: covered.cells,
        selected,
        polygon_area: zone.area,
        intersecting,
        strategy: if zone.exact {
            "exact_rational_small_support".to_owned()
        } else {
            strategy.to_owned()
        },
        validation_ms,
        compilation_ms: compile_start.elapsed().as_secs_f64() * 1000.,
    })
}

/// The independent method behind the `direct` strategy, for comparison: clip all rings to each
/// pixel in turn (Sutherland and Hodgman, 1974).
fn clip_every_pixel(
    zone: &Zone,
    out: &mut Covered,
    limit: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let [x0, y0, x1, y1] = zone.window;
    ensure!(
        (x1 - x0)
            .checked_mul(y1 - y0)
            .is_some_and(|n| n <= limit.min(MAX_ENTRIES)),
        "direct coverage cell budget exceeded"
    );
    ensure!(
        (y1 - y0).saturating_mul(zone.vertices()) <= 500_000_000,
        "geometry work budget exceeded"
    );
    let pixels = &zone.pixels;
    for row in y0..y1 {
        let y = (row as i64 - zone.origin[1]) as f64;
        let mut strips = Vec::new();
        for ring in &pixels.rings {
            check_cancel(cancel)?;
            let strip = clip(&clip(pixels.ring(ring), 1, y, true), 1, y + 1., false);
            if !strip.is_empty() {
                strips.push((strip, if ring.hole { -1. } else { 1. }));
            }
        }
        for col in x0..x1 {
            check_cancel(cancel)?;
            let x = (col as i64 - zone.origin[0]) as f64;
            let mut sum = Sum::default();
            for (strip, sign) in &strips {
                let mut cell = clip(&clip(strip, 0, x, true), 0, x + 1., false);
                cell.extend(cell.first().copied());
                sum.add(sign * signed_area(&cell).abs());
            }
            let fraction = sum.value();
            ensure!(
                fraction >= -zone.slack && fraction <= 1. + zone.slack,
                "coverage arithmetic outside tolerance: {fraction}"
            );
            if fraction > zone.blur * 4. {
                out.cells.push(Cell {
                    row,
                    col,
                    fraction: fraction.min(1.),
                });
            }
        }
    }
    Ok(())
}

/// The part of a ring on one side of a line. The result is not closed.
pub(crate) fn clip(
    ring: &[Coord<f64>],
    axis: usize,
    bound: f64,
    keep_greater: bool,
) -> Vec<Coord<f64>> {
    let Some(&last) = ring.last() else {
        return Vec::new();
    };
    let coord = |p: Coord<f64>| if axis == 0 { p.x } else { p.y };
    let inside = |p: Coord<f64>| {
        if keep_greater {
            coord(p) >= bound
        } else {
            coord(p) <= bound
        }
    };
    let mut out = Vec::with_capacity(ring.len() + 2);
    let mut a = last;
    for &b in ring {
        if inside(a) != inside(b) {
            let t = (bound - coord(a)) / (coord(b) - coord(a));
            let mut p = Coord {
                x: a.x + t * (b.x - a.x),
                y: a.y + t * (b.y - a.y),
            };
            if axis == 0 {
                p.x = bound
            } else {
                p.y = bound
            };
            out.push(p);
        }
        if inside(b) {
            out.push(b)
        }
        a = b;
    }
    out
}

#[cfg(test)]
pub(crate) mod tests;
