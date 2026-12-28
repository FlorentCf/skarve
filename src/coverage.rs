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
        self.at_dd(y).to_f64()
    }

    /// Symmetric 106-bit interpolation from the nearer row endpoint so vertical reflections
    /// evaluate identical operands.
    #[inline]
    fn at_dd(&self, y: f64) -> Dd {
        let da = Dd::sub_f64(y, self.a.y);
        let db = Dd::sub_f64(self.b.y, y);
        let dy = Dd::sub_f64(self.b.y, self.a.y);
        match da.cmp(db) {
            std::cmp::Ordering::Less => {
                Dd::from(self.a.x) + (da * Dd::sub_f64(self.b.x, self.a.x)) / dy
            }
            std::cmp::Ordering::Greater => {
                Dd::from(self.b.x) + (db * Dd::sub_f64(self.a.x, self.b.x)) / dy
            }
            std::cmp::Ordering::Equal => (Dd::from(self.a.x) + Dd::from(self.b.x)).half(),
        }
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
    /// How far rounding can have moved a corner along columns and rows, in pixels.
    pub(crate) blur: [f64; 2],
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
        let (mut area, mut length, mut edge_blur) = (Sum::default(), 0., 0.);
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
                let (dx, dy) = ((b.x - a.x).abs(), (b.y - a.y).abs());
                length += dx + dy;
                edge_blur += self.blur[0] * dy + self.blur[1] * dx;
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

        // Rounding moves every edge in local pixel space by up to about one unit in the last place
        // of the largest local coordinate. That must not change the area by more than 1e-8.
        let extent = hi.x.max(hi.y).max(-lo.x).max(-lo.y).max(1.);
        let rounding = 2. * f64::EPSILON * extent * length;
        // A strip that is hardly wider than what its coordinates can tell apart would lose the
        // pixels whose part could be a rounding error.
        self.exact = self.area < (1e8 * rounding).max(1e4 * edge_blur);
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
        let max_blur = self.blur[0].max(self.blur[1]);
        self.slack =
            2. * crate::shape_check::NEGLIGIBLE * self.area + edge_blur + 8. * max_blur + 1e-9;
        let more = 1e-8 + self.area * 1e-10 + self.slack;
        // Pixels whose part of the zone could be a rounding error are left out.
        let less = more + 4. * (edge_blur + max_blur * self.edges.len() as f64);
        self.expected = Expected {
            area: self.area,
            least: if inside { self.area - less } else { 0. },
            most: self.area + more,
        };
        Ok(())
    }

    /// Free what only [`place`](Self::place) needs.
    pub fn shrink(&mut self) {
        if !self.exact {
            self.pixels = Shape::default();
            self.world = Shape::default();
        }
    }

    pub fn retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(&self.edges[..])
            + std::mem::size_of_val(&self.reach[..])
            + std::mem::size_of_val(&self.world.points[..])
            + std::mem::size_of_val(&self.world.rings[..])
            + std::mem::size_of_val(&self.pixels.points[..])
            + std::mem::size_of_val(&self.pixels.rings[..])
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
                let x_dd = Dd::from(x);
                let x1_dd = Dd::from(x + 1.);
                through.retain(|p| p.right > x_dd);
                while let Some(piece) = pieces.get(next).filter(|p| p.left < x1_dd) {
                    if piece.right > x_dd {
                        through.push(*piece);
                    }
                    next += 1;
                }
                let mut sum = right_of[next];
                for piece in through.iter() {
                    if piece.height.0 < 0. {
                        sum = sum + piece.height;
                    }
                }
                for piece in through.iter() {
                    let part = if piece.height.0 >= 0. {
                        piece.height * part_before(piece.left - x_dd, piece.right - x_dd)
                    } else {
                        (-piece.height) * part_before(x1_dd - piece.right, x1_dd - piece.left)
                    };
                    sum = sum + part;
                }
                let fraction = sum.to_f64();
                // The area that rounding the corners can have moved into this pixel, or out of it.
                let doubt = 3.
                    * if through.is_empty() {
                        self.blur[1]
                    } else {
                        let mut d = 0.;
                        for piece in through.iter() {
                            let (dx, dy) = piece.axes_in_pixel(x);
                            d += self.blur[0] * dy + self.blur[1] * dx;
                        }
                        d
                    };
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

/// Normalized 106-bit double-double (`hi + lo`, with `|lo| <= 0.5 ulp(hi)` and canonical `+0.0`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Dd(f64, f64);

impl Dd {
    const ZERO: Self = Self(0., 0.);
    const ONE: Self = Self(1., 0.);

    #[inline]
    fn norm(hi: f64, lo: f64) -> Self {
        let (s, e) = crate::rounding::two_sum(hi, lo);
        Self(s + 0., e + 0.)
    }

    #[inline]
    fn from(v: f64) -> Self {
        Self(v + 0., 0.)
    }

    #[inline]
    fn sub_f64(a: f64, b: f64) -> Self {
        Self::norm(a, -b)
    }

    #[inline]
    fn half(self) -> Self {
        Self(self.0 * 0.5 + 0., self.1 * 0.5 + 0.)
    }

    #[inline]
    fn scale_sign(self, sign: f64) -> Self {
        if sign < 0. { -self } else { self }
    }

    #[inline]
    fn to_f64(self) -> f64 {
        self.0
    }

    #[inline]
    fn cmp(self, other: Self) -> std::cmp::Ordering {
        (self.0.total_cmp(&other.0)).then_with(|| self.1.total_cmp(&other.1))
    }

    #[inline]
    fn max(self, other: Self) -> Self {
        if self.cmp(other).is_ge() { self } else { other }
    }

    #[inline]
    fn min(self, other: Self) -> Self {
        if self.cmp(other).is_le() { self } else { other }
    }

    #[inline]
    fn floor(self) -> f64 {
        let f = self.0.floor();
        if f == self.0 && self.1 < 0. {
            f - 1.
        } else {
            f
        }
    }

    #[inline]
    fn ceil(self) -> f64 {
        let c = self.0.ceil();
        if c == self.0 && self.1 > 0. {
            c + 1.
        } else {
            c
        }
    }
}

impl PartialOrd for Dd {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(*other))
    }
}

impl std::ops::Neg for Dd {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(-self.0 + 0., -self.1 + 0.)
    }
}

impl std::ops::Add for Dd {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        let (s, e) = crate::rounding::two_sum(self.0, rhs.0);
        let (t, f) = crate::rounding::two_sum(self.1, rhs.1);
        let (hi, m) = crate::rounding::two_sum(s, e + t);
        Self::norm(hi, m + f)
    }
}

impl std::ops::Sub for Dd {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        self + (-rhs)
    }
}

#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    #[cfg(any(target_arch = "aarch64", target_feature = "fma"))]
    let err = a.mul_add(b, -p);
    #[cfg(not(any(target_arch = "aarch64", target_feature = "fma")))]
    let err = {
        const SPLIT: f64 = 134_217_729.0;
        let ca = a * SPLIT;
        let cb = b * SPLIT;
        let a_hi = ca - (ca - a);
        let a_lo = a - a_hi;
        let b_hi = cb - (cb - b);
        let b_lo = b - b_hi;
        ((a_hi * b_hi - p) + a_hi * b_lo + a_lo * b_hi) + a_lo * b_lo
    };
    (p, err)
}

impl std::ops::Mul for Dd {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let (p, e) = two_prod(self.0, rhs.0);
        Self::norm(p, e + (self.0 * rhs.1 + self.1 * rhs.0))
    }
}

impl std::ops::Div for Dd {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        let q1 = self.0 / rhs.0;
        let r = self - Self::from(q1) * rhs;
        let q2 = r.0 / rhs.0;
        let r = r - Self::from(q2) * rhs;
        let q3 = r.0 / rhs.0;
        let (s, e) = crate::rounding::two_sum(q1, q2);
        Self::norm(s, e + q3)
    }
}

/// Average fraction of `[0, 1]` lying before a segment spanning `[a, b]` (`a <= b`).
#[inline]
fn part_before(a: Dd, b: Dd) -> Dd {
    if a >= Dd::ZERO && b <= Dd::ONE {
        return (a + b).half();
    }
    let from = a.max(Dd::ZERO);
    let to = b.min(Dd::ONE);
    let span = b - a;
    if span.0 == 0. {
        return from;
    }
    (((from + to).half() * (to - from)) + (b - to)) / span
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
    left: Dd,
    right: Dd,
    /// Height of the piece, negative if the zone lies to its right.
    height: Dd,
}

impl Piece {
    /// Horizontal and vertical spans `(dx, dy)` of this piece inside pixel column `x`.
    #[inline]
    fn axes_in_pixel(&self, x: f64) -> (f64, f64) {
        let (left, right) = (self.left.to_f64(), self.right.to_f64());
        let width = (right.min(x + 1.) - left.max(x)).max(0.);
        let span = right - left;
        let share = if span > 0. {
            (width / span).min(1.)
        } else {
            1.
        };
        (width, self.height.to_f64().abs() * share)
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
    right_of: Vec<Dd>,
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
        let left_dd = Dd::from(left);
        let right_dd = Dd::from(right);
        let mut beyond = Dd::ZERO;
        for edge in &self.active {
            let (u, from) = if edge.a.y >= top {
                (Dd::from(edge.a.x), edge.a.y)
            } else {
                (edge.at_dd(top), top)
            };
            let (v, to) = if edge.b.y <= bottom {
                (Dd::from(edge.b.x), edge.b.y)
            } else {
                (edge.at_dd(bottom), bottom)
            };
            let (lo, hi) = if u.cmp(v).is_le() { (u, v) } else { (v, u) };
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
            let height = Dd::sub_f64(to, from).scale_sign(edge.side);
            if height.0 != 0. && hi > left_dd {
                if lo >= right_dd {
                    beyond = beyond + height;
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
        self.pieces.sort_by(|a, b| a.left.cmp(b.left));
        self.right_of.resize(self.pieces.len() + 1, beyond);
        for (i, piece) in self.pieces.iter().enumerate().rev() {
            self.right_of[i] = self.right_of[i + 1] + piece.height;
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
            if fraction > zone.blur[0].max(zone.blur[1]) * 4. {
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
