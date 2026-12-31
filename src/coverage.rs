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
    shape::{LocalBlur, Shape, bounds, fast_ceil, fast_floor, signed_area},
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
    /// Precomputed 106-bit `(b.x - a.x) / (b.y - a.y)`, odd under both horizontal and vertical
    /// reflections (zero for horizontal or vertical edges).
    slope: Dd,
}

impl Edge {
    #[inline(always)]
    fn new_mode<const FMA: bool>(a: Coord<f64>, b: Coord<f64>, side: f64) -> Self {
        let slope = if a.x == b.x || a.y == b.y || fast_floor(a.y * 2.) == fast_floor(b.y * 2.) {
            Dd::ZERO
        } else {
            Dd::sub_f64(b.x, a.x).div_mode::<FMA>(Dd::sub_f64(b.y, a.y))
        };
        Self { a, b, side, slope }
    }

    /// Column at which the edge passes a row between those of its ends.
    #[inline]
    pub fn at(&self, y: f64) -> f64 {
        if self.a.x == self.b.x {
            return self.a.x;
        }
        self.at_dd_mode::<false>(y).to_f64()
    }

    /// Symmetric 106-bit interpolation from the nearer row endpoint so vertical and horizontal
    /// reflections evaluate identical operands.
    #[inline(always)]
    fn at_dd_mode<const FMA: bool>(&self, y: f64) -> Dd {
        if self.a.x == self.b.x || y == self.a.y {
            return Dd::from(self.a.x);
        }
        if y == self.b.y {
            return Dd::from(self.b.x);
        }
        let da = Dd::sub_f64(y, self.a.y);
        let db = Dd::sub_f64(self.b.y, y);
        let slope = if self.slope.0 != 0. {
            self.slope
        } else {
            Dd::sub_f64(self.b.x, self.a.x).div_mode::<FMA>(Dd::sub_f64(self.b.y, self.a.y))
        };
        match da.cmp(db) {
            std::cmp::Ordering::Less => da.mul_mode::<FMA>(slope).add_f64(self.a.x),
            std::cmp::Ordering::Greater => (-db.mul_mode::<FMA>(slope)).add_f64(self.b.x),
            std::cmp::Ordering::Equal => (Dd::from(self.a.x) + Dd::from(self.b.x)).half(),
        }
    }
}

/// Memory for a zone with 3 million corners. No JSON request can hold more.
pub(crate) const ZONE_BYTES: usize = 1 << 30;

/// Compact vertical edge for O(N) row-bucketed orthogonal scanning.
#[derive(Clone, Copy, Debug)]
struct OrthoVert {
    x: f64,
    y0: f64,
    y1: f64,
    side: f64,
}

/// O(N) row-bucketed (CSR) representation of an axis-aligned polygon clipped to `window`,
/// bypassing 56-byte `Edge` construction and `O(N log N)` edge sorting in [`Zone::place_for_scan`].
#[derive(Debug, Default)]
struct OrthoBuckets {
    window: [usize; 4],
    v_starts: Vec<u32>,
    verts: Vec<OrthoVert>,
    h_starts: Vec<u32>,
    horiz: Vec<[u16; 2]>,
    /// Populated only when `!local_blur.is_uniform()`, parallel to `horiz`.
    horiz_y: Vec<f64>,
}

impl OrthoBuckets {
    fn retained_bytes(&self) -> usize {
        std::mem::size_of_val(&self.v_starts[..])
            + std::mem::size_of_val(&self.verts[..])
            + std::mem::size_of_val(&self.h_starts[..])
            + std::mem::size_of_val(&self.horiz[..])
            + std::mem::size_of_val(&self.horiz_y[..])
    }
}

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
    /// Upper bound on how far rounding can have moved a corner along columns and rows, in pixels.
    pub(crate) blur: [f64; 2],
    /// Coordinate-local rounding blur model for pixel-level doubt.
    local_blur: LocalBlur,
    /// How far the fractions of a pixel may be outside 0 to 1, because parts overlap slightly.
    slack: f64,
    /// What the fractions of all pixels must add up to.
    pub expected: Expected,
    /// Whether the zone is so small or thin that rounding would change its result.
    pub exact: bool,
    /// When the zone is a single non-exact axis-aligned rectangle `[x0, y0, x1, y1]` in local
    /// pixel coordinates, enables exact analytical scanning with zero scanline overhead.
    rect: Option<[f64; 4]>,
    /// True when every near edge is strictly horizontal or vertical in pixel space.
    all_orthogonal: bool,
    /// Optional O(N) CSR row-bucketed orthogonal edges (populated by `place_for_scan`).
    ortho: Option<OrthoBuckets>,
    /// Reusable scratch buffer holding per-ring `(is_near, zone_is_left)` during `place_with_edges`.
    ring_meta: Vec<(bool, bool)>,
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
    pub fn parts(self) -> [f64; 3] {
        [self.area, self.least, self.most]
    }

    pub fn from_parts(parts: [f64; 3]) -> Result<Self> {
        ensure!(
            parts.iter().all(|v| v.is_finite()) && parts[0] >= 0. && parts[1] <= parts[2],
            "invalid expected coverage range"
        );
        Ok(Self {
            area: parts[0],
            least: parts[1],
            most: parts[2],
        })
    }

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

    #[inline(always)]
    fn local_blur_at(&self, local_x: f64, local_y: f64) -> [f64; 2] {
        match self.local_blur {
            LocalBlur::None => [0., 0.],
            LocalBlur::Aligned([bx, by]) => [bx.at_local(local_x), by.at_local(local_y)],
            LocalBlur::Rotated(rot) => rot.at_local(local_x, local_y),
        }
    }

    /// Compute everything that follows from `world`, always populating sorted `edges` (required
    /// by [`crate::hierarchy::EdgeBox`]).
    pub fn place(&mut self, grid: &Grid, max_bytes: usize, cancel: &AtomicBool) -> Result<()> {
        self.place_with_edges(grid, max_bytes, true, cancel)
    }

    /// Like [`Self::place`], for callers that only invoke [`Self::scan`] and [`Self::blocks`]
    /// (never [`crate::hierarchy::EdgeBox`]), allowing rectangles and axis-aligned polygons to
    /// bypass 56-byte `Edge` construction and `O(N log N)` edge sorting via O(N) row buckets.
    pub fn place_for_scan(
        &mut self,
        grid: &Grid,
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.place_with_edges(grid, max_bytes, false, cancel)
    }

    fn place_with_edges(
        &mut self,
        grid: &Grid,
        max_bytes: usize,
        keep_edges: bool,
        cancel: &AtomicBool,
    ) -> Result<()> {
        check_cancel(cancel)?;
        let place = self.world.to_pixels(grid, &mut self.pixels)?;
        (self.origin, self.blur, self.local_blur) = (place.origin, place.blur, place.local_blur);
        self.edges.clear();
        self.reach.clear();
        // Keep any existing OrthoBuckets allocation on `self.ortho` for reuse below, clearing its
        // logical contents first.
        let mut reused_ortho = self.ortho.take();
        (self.area, self.slack, self.exact) = (0., 0., false);
        self.rect = None;
        self.all_orthogonal = false;
        self.expected = Expected::default();
        self.window = [0; 4];
        if self.pixels.points.is_empty() {
            return Ok(());
        }

        // The corners of the raster, and those of all rings that come near it.
        let first = self.origin.map(|origin| -origin as f64);
        let last = [first[0] + grid.width as f64, first[1] + grid.height as f64];
        let (mut lo_all_x, mut lo_all_y) = (f64::INFINITY, f64::INFINITY);
        let (mut hi_all_x, mut hi_all_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let (mut near_lo_x, mut near_lo_y) = (f64::INFINITY, f64::INFINITY);
        let (mut near_hi_x, mut near_hi_y) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        let mut has_near = false;
        let (mut area, mut length, mut edge_blur) = (Sum::default(), 0., 0.);
        let mut all_orthogonal = true;
        let mut near_edge_count = 0usize;
        self.ring_meta.clear();
        self.ring_meta.reserve(self.pixels.rings.len());

        // Single fused pass over every ring: computes exact signed area, per-ring and global
        // bounds, perimeter length, rounding edge_blur, and orthogonality in one sweep.
        for ring in &self.pixels.rings {
            let points = self.pixels.ring(ring);
            let Some(&p0) = points.first() else {
                self.ring_meta.push((false, false));
                continue;
            };
            let (mut r_lo_x, mut r_lo_y) = (p0.x, p0.y);
            let (mut r_hi_x, mut r_hi_y) = (p0.x, p0.y);
            let mut ring_sum = Sum::default();
            let mut ring_ortho = true;
            for pair in points.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                r_lo_x = r_lo_x.min(b.x);
                r_lo_y = r_lo_y.min(b.y);
                r_hi_x = r_hi_x.max(b.x);
                r_hi_y = r_hi_y.max(b.y);
                let (ax, ay) = (a.x - p0.x, a.y - p0.y);
                let (bx, by) = (b.x - p0.x, b.y - p0.y);
                ring_sum.add(ax * by - bx * ay);
                let (dx, dy) = ((b.x - a.x).abs(), (b.y - a.y).abs());
                length += dx + dy;
                edge_blur += self.blur[0] * dy + self.blur[1] * dx;
                if a.x != b.x && a.y != b.y {
                    ring_ortho = false;
                }
            }
            lo_all_x = lo_all_x.min(r_lo_x);
            lo_all_y = lo_all_y.min(r_lo_y);
            hi_all_x = hi_all_x.max(r_hi_x);
            hi_all_y = hi_all_y.max(r_hi_y);
            let signed = ring_sum.value() * 0.5;
            if !ring.copy {
                area.add(if ring.hole {
                    -signed.abs()
                } else {
                    signed.abs()
                });
            }
            let is_near = r_hi_x >= first[0] - 1.
                && r_hi_y >= first[1] - 1.
                && r_lo_x <= last[0] + 1.
                && r_lo_y <= last[1] + 1.;
            if is_near {
                has_near = true;
                near_lo_x = near_lo_x.min(r_lo_x);
                near_lo_y = near_lo_y.min(r_lo_y);
                near_hi_x = near_hi_x.max(r_hi_x);
                near_hi_y = near_hi_y.max(r_hi_y);
                all_orthogonal &= ring_ortho;
                near_edge_count += points.len().saturating_sub(1);
            }
            let zone_is_left = (signed > 0.) != ring.hole;
            self.ring_meta.push((is_near, zone_is_left));
        }

        let lo = Coord {
            x: lo_all_x,
            y: lo_all_y,
        };
        let hi = Coord {
            x: hi_all_x,
            y: hi_all_y,
        };
        self.all_orthogonal = all_orthogonal && near_edge_count > 0;
        self.area = area.value();
        ensure!(self.area.is_finite(), "nonfinite polygon area");

        // Rounding moves every edge in local pixel space by up to about one unit in the last place
        // of the largest local coordinate. That must not change the area by more than 1e-8.
        let extent = hi.x.max(hi.y).max(-lo.x).max(-lo.y).max(1.);
        let rounding = 2. * f64::EPSILON * extent * length;
        // A strip that is hardly wider than what its coordinates can tell apart would lose the
        // pixels whose part could be a rounding error.
        self.exact = self.area < (1e8 * rounding).max(1e4 * edge_blur);
        if !self.exact
            && self.area > 0.
            && self.pixels.rings.len() == 1
            && !self.pixels.rings[0].hole
            && !self.pixels.rings[0].copy
            && lo.x < hi.x
            && lo.y < hi.y
        {
            let pts = self.pixels.ring(&self.pixels.rings[0]);
            if pts.len() == 5 && pts[0] == pts[4] {
                let h0 = pts[0].y == pts[1].y;
                let alternating = (pts[1].x == pts[2].x) == h0
                    && (pts[2].y == pts[3].y) == h0
                    && (pts[3].x == pts[4].x) == h0;
                let on_bounds = alternating
                    && pts.windows(2).all(|e| {
                        (e[0].x == e[1].x && (e[0].x == lo.x || e[0].x == hi.x))
                            || (e[0].y == e[1].y && (e[0].y == lo.y || e[0].y == hi.y))
                    });
                if on_bounds {
                    self.rect = Some([lo.x, lo.y, hi.x, hi.y]);
                }
            }
        }
        let wider = i64::from(self.exact);
        let clip = |v: f64, origin: i64, more: i64, size: usize| {
            (v as i64 + origin + more).clamp(0, size as i64) as usize
        };
        if has_near {
            self.window = [
                clip(fast_floor(near_lo_x), self.origin[0], -wider, grid.width),
                clip(fast_floor(near_lo_y), self.origin[1], -wider, grid.height),
                clip(fast_ceil(near_hi_x), self.origin[0], wider, grid.width),
                clip(fast_ceil(near_hi_y), self.origin[1], wider, grid.height),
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
        let less = more + 4. * (edge_blur + max_blur * near_edge_count as f64);
        self.expected = Expected {
            area: self.area,
            least: if inside { self.area - less } else { 0. },
            most: self.area + more,
        };

        let w = self.window;
        let non_empty_window = w[0] < w[2] && w[1] < w[3];
        if !keep_edges && !self.exact && (!non_empty_window || self.rect.is_some()) {
            // Outside the raster or exact rectangle: neither `scan` nor `blocks` reads `edges`.
            return Ok(());
        }

        const MAX_ORTHO_CSR_WIDTH: usize = 512;
        const MAX_ORTHO_CSR_HEIGHT: usize = 4096;
        if !keep_edges
            && !self.exact
            && self.rect.is_none()
            && self.all_orthogonal
            && non_empty_window
            && w[2] - w[0] <= MAX_ORTHO_CSR_WIDTH
            && w[3] - w[1] <= MAX_ORTHO_CSR_HEIGHT
        {
            let mut buckets = reused_ortho.take().unwrap_or_default();
            self.fill_ortho_buckets(&mut buckets);
            self.ortho = Some(buckets);
            return Ok(());
        }

        if near_edge_count > 0 {
            self.edges.reserve(near_edge_count);
            #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
            if std::arch::is_x86_feature_detected!("fma") {
                // SAFETY: FMA support was verified at runtime above.
                unsafe { self.build_edges_fma() };
            } else {
                self.build_edges_loop::<false>();
            }
            #[cfg(not(all(target_arch = "x86_64", not(target_feature = "fma"))))]
            self.build_edges_loop::<false>();
            // The order of equal edges must not depend on where a ring starts.
            self.edges.sort_unstable_by(|e, f| {
                use std::cmp::Ordering;
                if e.a.y < f.a.y {
                    Ordering::Less
                } else if e.a.y > f.a.y {
                    Ordering::Greater
                } else if e.a.x < f.a.x {
                    Ordering::Less
                } else if e.a.x > f.a.x {
                    Ordering::Greater
                } else if e.b.y < f.b.y {
                    Ordering::Less
                } else if e.b.y > f.b.y {
                    Ordering::Greater
                } else if e.b.x < f.b.x {
                    Ordering::Less
                } else if e.b.x > f.b.x {
                    Ordering::Greater
                } else {
                    e.side.total_cmp(&f.side)
                }
            });
            let mut reach = f64::NEG_INFINITY;
            self.reach.extend(self.edges.iter().map(|e| {
                reach = reach.max(e.b.y);
                reach
            }));
        }
        Ok(())
    }

    #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
    #[target_feature(enable = "fma")]
    unsafe fn build_edges_fma(&mut self) {
        self.build_edges_loop::<true>();
    }

    #[inline(always)]
    fn build_edges_loop<const FMA: bool>(&mut self) {
        for (ring, &(is_near, zone_is_left)) in self.pixels.rings.iter().zip(&self.ring_meta) {
            if !is_near {
                continue;
            }
            for edge in self.pixels.ring(ring).windows(2) {
                let (a, b) = (edge[0], edge[1]);
                let down = a.y <= b.y;
                self.edges.push(Edge::new_mode::<FMA>(
                    if down { a } else { b },
                    if down { b } else { a },
                    if zone_is_left == down { 1. } else { -1. },
                ));
            }
        }
    }

    /// Bucket axis-aligned near edges into O(N) CSR row lists clipped to `self.window`.
    fn fill_ortho_buckets(&self, out: &mut OrthoBuckets) {
        let w = self.window;
        let height = w[3] - w[1];
        let left = (w[0] as i64 - self.origin[0]) as f64;
        let right = (w[2] as i64 - self.origin[0]) as f64;
        let first_y = (w[1] as i64 - self.origin[1]) as f64;
        let last_y = (w[3] as i64 - self.origin[1]) as f64;
        let track_hy = !self.local_blur.is_uniform();

        out.window = w;
        out.v_starts.clear();
        out.v_starts.resize(height + 1, 0);
        out.h_starts.clear();
        out.h_starts.resize(height + 1, 0);

        // Pass 1: count vertical and horizontal edges per starting pixel row.
        for (ring, &(is_near, _)) in self.pixels.rings.iter().zip(&self.ring_meta) {
            if !is_near {
                continue;
            }
            for edge in self.pixels.ring(ring).windows(2) {
                let (a, b) = (edge[0], edge[1]);
                if a.y == b.y {
                    if a.y <= first_y || a.y >= last_y {
                        continue;
                    }
                    let ry = fast_floor(a.y);
                    if a.y == ry {
                        continue;
                    }
                    let (lo_x, hi_x) = if a.x <= b.x { (a.x, b.x) } else { (b.x, a.x) };
                    let fx = fast_floor(lo_x).max(left);
                    let ex = fast_ceil(hi_x).min(right);
                    if fx < ex {
                        let r = (ry as i64 + self.origin[1] - w[1] as i64) as usize;
                        out.h_starts[r + 1] += 1;
                    }
                } else {
                    let (y0, y1) = if a.y <= b.y { (a.y, b.y) } else { (b.y, a.y) };
                    if y1 <= first_y || y0 >= last_y {
                        continue;
                    }
                    let r0 = if y0 <= first_y {
                        0
                    } else {
                        (fast_floor(y0) as i64 + self.origin[1] - w[1] as i64) as usize
                    };
                    out.v_starts[r0 + 1] += 1;
                }
            }
        }

        // Exclusive prefix sums.
        for r in 0..height {
            out.v_starts[r + 1] += out.v_starts[r];
            out.h_starts[r + 1] += out.h_starts[r];
        }
        let total_v = out.v_starts[height] as usize;
        let total_h = out.h_starts[height] as usize;

        out.verts.clear();
        out.verts.resize(
            total_v,
            OrthoVert {
                x: 0.,
                y0: 0.,
                y1: 0.,
                side: 0.,
            },
        );
        out.horiz.clear();
        out.horiz.resize(total_h, [0, 0]);
        out.horiz_y.clear();
        if track_hy {
            out.horiz_y.resize(total_h, 0.);
        }

        // Scatter cursor per row (stack-backed for the common `height <= 64` case).
        let mut stack_v = [0u32; 64];
        let mut stack_h = [0u32; 64];
        let mut heap_v = Vec::new();
        let mut heap_h = Vec::new();
        let (v_cur, h_cur): (&mut [u32], &mut [u32]) = if height <= 64 {
            stack_v[..height].copy_from_slice(&out.v_starts[..height]);
            stack_h[..height].copy_from_slice(&out.h_starts[..height]);
            (&mut stack_v[..height], &mut stack_h[..height])
        } else {
            heap_v.extend_from_slice(&out.v_starts[..height]);
            heap_h.extend_from_slice(&out.h_starts[..height]);
            (&mut heap_v[..], &mut heap_h[..])
        };

        // Pass 2: scatter edges directly into their row buckets in O(N).
        for (ring, &(is_near, zone_is_left)) in self.pixels.rings.iter().zip(&self.ring_meta) {
            if !is_near {
                continue;
            }
            for edge in self.pixels.ring(ring).windows(2) {
                let (a, b) = (edge[0], edge[1]);
                if a.y == b.y {
                    if a.y <= first_y || a.y >= last_y {
                        continue;
                    }
                    let ry = fast_floor(a.y);
                    if a.y == ry {
                        continue;
                    }
                    let (lo_x, hi_x) = if a.x <= b.x { (a.x, b.x) } else { (b.x, a.x) };
                    let fx = fast_floor(lo_x).max(left);
                    let ex = fast_ceil(hi_x).min(right);
                    if fx < ex {
                        let r = (ry as i64 + self.origin[1] - w[1] as i64) as usize;
                        let dst = h_cur[r] as usize;
                        h_cur[r] += 1;
                        out.horiz[dst] = [(fx - left) as u16, (ex - left) as u16];
                        if track_hy {
                            out.horiz_y[dst] = a.y;
                        }
                    }
                } else {
                    let down = a.y <= b.y;
                    let (y0, y1) = if down { (a.y, b.y) } else { (b.y, a.y) };
                    if y1 <= first_y || y0 >= last_y {
                        continue;
                    }
                    let r0 = if y0 <= first_y {
                        0
                    } else {
                        (fast_floor(y0) as i64 + self.origin[1] - w[1] as i64) as usize
                    };
                    let dst = v_cur[r0] as usize;
                    v_cur[r0] += 1;
                    out.verts[dst] = OrthoVert {
                        x: a.x,
                        y0,
                        y1,
                        side: if zone_is_left == down { 1. } else { -1. },
                    };
                }
            }
        }
    }

    /// Free what only [`place`](Self::place) needs.
    pub fn shrink(&mut self) {
        if !self.exact {
            self.pixels = Shape::default();
            self.world = Shape::default();
            self.ring_meta = Vec::new();
        }
    }

    /// Move out the placed scan data (equivalent to `std::mem::take(self)` followed by
    /// [`shrink`](Self::shrink)), preserving `world`, `pixels`, and `ring_meta` heap capacities
    /// on `self` when `!self.exact`.
    pub fn take_placed(&mut self) -> Self {
        if self.exact {
            return std::mem::take(self);
        }
        let placed = Self {
            world: Shape::default(),
            pixels: Shape::default(),
            origin: self.origin,
            edges: std::mem::take(&mut self.edges),
            reach: std::mem::take(&mut self.reach),
            area: self.area,
            window: self.window,
            blur: self.blur,
            local_blur: self.local_blur,
            slack: self.slack,
            expected: self.expected,
            exact: false,
            rect: self.rect,
            all_orthogonal: self.all_orthogonal,
            ortho: self.ortho.take(),
            ring_meta: Vec::new(),
        };
        self.world.clear();
        self.pixels.clear();
        self.ring_meta.clear();
        self.origin = [0; 2];
        self.area = 0.;
        self.window = [0; 4];
        self.blur = [0.; 2];
        self.local_blur = LocalBlur::None;
        self.slack = 0.;
        self.expected = Expected::default();
        self.rect = None;
        self.all_orthogonal = false;
        placed
    }

    pub fn retained_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(&self.edges[..])
            + std::mem::size_of_val(&self.reach[..])
            + self.ortho.as_ref().map_or(0, OrthoBuckets::retained_bytes)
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
        if self.rect.is_some() || (all.len() == 1 && rows.len() == 1) {
            for row in rows {
                each(row, all.clone());
            }
            return;
        }
        if let Some(ortho) = &self.ortho {
            let x_of = |column: usize| (column as i64 - self.origin[0]) as f64;
            let y_of = |row: usize| (row as i64 - self.origin[1]) as f64;
            let (left, right) = (x_of(w[0]), x_of(w[2]));
            scratch.active_verts.clear();
            let mut ranges = Vec::new();
            for row in rows {
                let r_start = (row * size[1]).max(w[1]) - ortho.window[1];
                let r_end = ((row + 1) * size[1]).min(w[3]) - ortho.window[1];
                ranges.clear();
                for r in r_start..r_end {
                    let row_top = y_of(r + ortho.window[1]);
                    let before = scratch.active_verts.len();
                    scratch.active_verts.retain(|v| v.y1 > row_top);
                    let removed = scratch.active_verts.len() != before;
                    let v_from = ortho.v_starts[r] as usize;
                    let v_to = ortho.v_starts[r + 1] as usize;
                    let mut added = false;
                    for &v in &ortho.verts[v_from..v_to] {
                        if v.y1 > row_top {
                            scratch.active_verts.push(v);
                            added = true;
                        }
                    }
                    let h_from = ortho.h_starts[r] as usize;
                    let h_to = ortho.h_starts[r + 1] as usize;
                    for &[hc0, hc1] in &ortho.horiz[h_from..h_to] {
                        ranges.push([left + f64::from(hc0), left + f64::from(hc1)]);
                    }
                    if r == r_start || removed || added {
                        let middle = row_top + 0.5;
                        scratch.crossings.clear();
                        let mut enclosed = 0.0_f64;
                        for v in &scratch.active_verts {
                            let fx = fast_floor(v.x).max(left);
                            let ex = fast_ceil(v.x).min(right);
                            if fx < ex {
                                ranges.push([fx, ex]);
                            }
                            if v.y0 <= middle && middle < v.y1 {
                                if v.x <= left {
                                    enclosed -= v.side;
                                } else if v.x < right {
                                    scratch.crossings.push((v.x, v.side));
                                }
                            }
                        }
                        scratch.crossings.sort_unstable_by(|a, b| {
                            a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
                        });
                        let mut start = left;
                        for &(x, side) in scratch.crossings.iter().chain([&(right, f64::INFINITY)])
                        {
                            let was_inside = enclosed > 0.;
                            enclosed -= side;
                            if was_inside && enclosed <= 0. {
                                ranges.push([start, x]);
                            } else if !was_inside && enclosed > 0. {
                                start = x;
                            }
                        }
                    }
                }
                join(&mut ranges);
                let mut done = all.start;
                for &[from, to] in &ranges {
                    let from = (fast_floor(from - 1e-6).max(left)) as i64 + self.origin[0];
                    let to = (fast_ceil(to + 1e-6).min(right)) as i64 + self.origin[0];
                    let columns =
                        (from as usize / size[0]).max(done)..(to as usize).div_ceil(size[0]);
                    if !columns.is_empty() {
                        done = columns.end;
                        each(row, columns);
                    }
                }
            }
            return;
        }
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
            scratch.active.retain(|e| e.edge.b.y > top);
            while let Some(edge) = self.edges.get(next).filter(|e| e.a.y < bottom) {
                if edge.b.y > top {
                    scratch.active.push(ActiveEdge::new(*edge));
                }
                next += 1;
            }
            scratch.cut_edges_mode::<false>(top, bottom, left, right, false);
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
                let from = fast_floor(from - 1e-6).max(left) as i64 + self.origin[0];
                let to = fast_ceil(to + 1e-6).min(right) as i64 + self.origin[0];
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
        let first = (w[1] as i64 - self.origin[1]) as f64;
        if self.exact {
            let end = (w[3] as i64 - self.origin[1]) as f64;
            crate::precise::check_work(&self.edges, [left, first, right, end])?;
            return crate::precise::scan(grid, &self.world, w, out, limit, cancel);
        }
        if let Some(rect) = self.rect {
            return self.scan_rect(rect, w, left, right, out, limit, cancel);
        }
        if let Some(ortho) = &self.ortho {
            #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
            if std::arch::is_x86_feature_detected!("fma") {
                // SAFETY: FMA support was verified at runtime above.
                return unsafe {
                    self.scan_ortho_csr_fma(
                        ortho, w, left, right, first, scratch, out, limit, cancel,
                    )
                };
            }
            return self.scan_ortho_csr_loop::<false>(
                ortho, w, left, right, first, scratch, out, limit, cancel,
            );
        }
        const MAX_ORTHO_WIDTH: usize = 512;
        if self.all_orthogonal && w[2] - w[0] <= MAX_ORTHO_WIDTH {
            #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
            if std::arch::is_x86_feature_detected!("fma") {
                // SAFETY: FMA support was verified at runtime above.
                return unsafe {
                    self.scan_orthogonal_fma(w, left, right, first, scratch, out, limit, cancel)
                };
            }
            return self
                .scan_orthogonal_loop::<false>(w, left, right, first, scratch, out, limit, cancel);
        }
        #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
        if std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: FMA support was verified at runtime above.
            return unsafe { self.scan_fma(w, left, right, first, scratch, out, limit, cancel) };
        }
        self.scan_loop::<false>(w, left, right, first, scratch, out, limit, cancel)
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn apply_ortho_vert<const FMA: bool>(
        &self,
        v: OrthoVert,
        top: f64,
        bottom: f64,
        middle: f64,
        left: f64,
        right: f64,
        has_blur: bool,
        uniform: bool,
        cols: &mut [OrthoCol],
        enclosed: &mut f64,
        beyond_h: &mut Dd,
    ) {
        let x = v.x;
        let from = v.y0.max(top);
        let to = v.y1.min(bottom);
        let height = Dd::sub_f64(to, from).scale_sign(v.side);
        let crosses_mid = v.y0 <= middle && middle < v.y1;
        if x <= left {
            if crosses_mid {
                *enclosed -= v.side;
            }
        } else if x >= right {
            if height.0 != 0. {
                *beyond_h = beyond_h.add_fast(height);
            }
        } else {
            let c_f = fast_floor(x);
            let c = (c_f - left) as usize;
            let col = &mut cols[c];
            if x == c_f {
                if crosses_mid {
                    col.mid_border += v.side;
                }
                if height.0 != 0. {
                    col.border_h = col.border_h.add_fast(height);
                }
            } else {
                if crosses_mid {
                    col.mid_in += v.side;
                }
                if height.0 != 0. {
                    col.has_vert = true;
                    col.in_h = col.in_h.add_fast(height);
                    let unit = height.1 == 0. && height.0.abs() == 1.;
                    let contrib = if height.0 >= 0. {
                        let part = Dd::from(x).add_f64(-c_f);
                        if unit {
                            part
                        } else {
                            height.mul_mode::<FMA>(part)
                        }
                    } else {
                        let part = Dd::from(-x).add_f64(c_f + 1.);
                        let term = if unit {
                            part
                        } else {
                            (-height).mul_mode::<FMA>(part)
                        };
                        height.add_fast(term)
                    };
                    col.in_area = col.in_area.add_fast(contrib);
                    if has_blur {
                        let dy = height.to_f64().abs();
                        col.dy_blur += if uniform {
                            dy
                        } else {
                            self.local_blur_at(x, (from + to) * 0.5)[0] * dy
                        };
                    }
                }
            }
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn emit_ortho_row(
        &self,
        row: usize,
        w: [usize; 4],
        left: f64,
        top: f64,
        has_blur: bool,
        uniform: bool,
        enclosed: f64,
        beyond_h: Dd,
        hblur: &[f64],
        cols: &[OrthoCol],
        ro: &mut [Dd],
        out: &mut Covered,
        limit: usize,
    ) -> Result<()> {
        let width = cols.len();
        let mut suffix = beyond_h;
        for c in (0..width).rev() {
            ro[c] = suffix;
            let col = &cols[c];
            if col.has_vert {
                suffix = suffix.add_fast(col.in_h);
            }
            if col.border_h.0 != 0. {
                suffix = suffix.add_fast(col.border_h);
            }
        }

        let mut horiz_depth = 0_i32;
        let mut cur_enclosed = enclosed;
        let mut span_start: Option<usize> = None;
        for c in 0..width {
            let col = &cols[c];
            horiz_depth += col.horiz_diff;
            cur_enclosed -= col.mid_border;
            let is_touched = col.has_vert || horiz_depth > 0;
            if is_touched {
                if let Some(start) = span_start.take() {
                    ensure!(out.len() + 1 < limit, "coverage plan budget exceeded");
                    out.spans.push(Span {
                        row,
                        start,
                        end: w[0] + c,
                    });
                }
                let sum = if col.has_vert {
                    ro[c].add_fast(col.in_area)
                } else {
                    ro[c]
                };
                let fraction = sum.to_f64();
                let doubt = if !has_blur {
                    0.
                } else if col.has_vert {
                    if uniform {
                        self.blur[0] * col.dy_blur
                    } else {
                        col.dy_blur
                    }
                } else if uniform {
                    self.blur[1]
                } else if let Some(&b) = hblur.get(c) {
                    b
                } else {
                    self.local_blur_at(left + c as f64 + 0.5, top + 0.5)[1]
                };
                if fraction > doubt {
                    ensure!(
                        fraction <= 1. + self.slack,
                        "coverage arithmetic outside tolerance: {fraction}"
                    );
                    ensure!(out.len() + 1 < limit, "coverage plan budget exceeded");
                    out.cells.push(Cell {
                        row,
                        col: w[0] + c,
                        fraction: if fraction < 1. - doubt { fraction } else { 1. },
                    });
                } else {
                    ensure!(
                        fraction >= -doubt - self.slack,
                        "coverage arithmetic outside tolerance: {fraction}"
                    );
                }
            } else if cur_enclosed > 0. {
                if span_start.is_none() {
                    span_start = Some(w[0] + c);
                }
            } else if let Some(start) = span_start.take() {
                ensure!(out.len() + 1 < limit, "coverage plan budget exceeded");
                out.spans.push(Span {
                    row,
                    start,
                    end: w[0] + c,
                });
            }
            cur_enclosed -= col.mid_in;
        }
        if let Some(start) = span_start {
            ensure!(out.len() + 1 < limit, "coverage plan budget exceeded");
            out.spans.push(Span {
                row,
                start,
                end: w[2],
            });
        }
        Ok(())
    }

    #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
    #[target_feature(enable = "fma")]
    #[allow(clippy::too_many_arguments)]
    unsafe fn scan_ortho_csr_fma(
        &self,
        ortho: &OrthoBuckets,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.scan_ortho_csr_loop::<true>(ortho, w, left, right, first, scratch, out, limit, cancel)
    }

    /// Exact O(N) CSR-bucketed scanline for axis-aligned polygons built via [`Self::place_for_scan`].
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn scan_ortho_csr_loop<const FMA: bool>(
        &self,
        ortho: &OrthoBuckets,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let width = w[2] - w[0];
        let col_off = w[0] - ortho.window[0];
        let row_base = ortho.window[1];
        let has_blur = self.blur[0] != 0. || self.blur[1] != 0.;
        let uniform = self.local_blur.is_uniform();
        let track_hblur = !ortho.horiz_y.is_empty() && has_blur;

        let Scratch {
            active_verts,
            ortho_cols,
            ortho_hblur,
            right_of,
            ..
        } = scratch;
        active_verts.clear();
        if ortho_cols.len() < width {
            ortho_cols.resize(width, OrthoCol::default());
        }
        if right_of.len() < width {
            right_of.resize(width, Dd::ZERO);
        }
        if track_hblur && ortho_hblur.len() < width {
            ortho_hblur.resize(width, 0.);
        }
        let cols = &mut ortho_cols[..width];
        let ro = &mut right_of[..width];

        // When scanning a sub-window starting below `ortho.window[1]`, seed `active_verts` with
        // any vertical edges from earlier buckets that extend into `w[1]`.
        let start_r = w[1] - row_base;
        if start_r > 0 {
            let pre_end = ortho.v_starts[start_r] as usize;
            for &v in &ortho.verts[..pre_end] {
                if v.y1 > first {
                    active_verts.push(v);
                }
            }
        }

        for row in w[1]..w[3] {
            if (row - w[1]) & 63 == 0 {
                check_cancel(cancel)?;
            }
            let r = row - row_base;
            let top = (row as i64 - self.origin[1]) as f64;
            let bottom = top + 1.;
            let middle = top + 0.5;
            active_verts.retain(|v| v.y1 > top);
            let v_from = ortho.v_starts[r] as usize;
            let v_to = ortho.v_starts[r + 1] as usize;
            let h_from = ortho.h_starts[r] as usize;
            let h_to = ortho.h_starts[r + 1] as usize;
            if active_verts.is_empty() && v_from == v_to && h_from == h_to {
                continue;
            }

            cols.fill(OrthoCol::default());
            let mut enclosed = 0.0_f64;
            let mut beyond_h = Dd::ZERO;

            if !track_hblur {
                for &[hc0, hc1] in &ortho.horiz[h_from..h_to] {
                    let c0 = (hc0 as usize).saturating_sub(col_off);
                    let c1 = (hc1 as usize).saturating_sub(col_off).min(width);
                    if c0 < c1 {
                        cols[c0].horiz_diff += 1;
                        if c1 < width {
                            cols[c1].horiz_diff -= 1;
                        }
                    }
                }
            } else {
                let hb = &mut ortho_hblur[..width];
                hb.fill(0.);
                for (&[hc0, hc1], &hy) in ortho.horiz[h_from..h_to]
                    .iter()
                    .zip(&ortho.horiz_y[h_from..h_to])
                {
                    let c0 = (hc0 as usize).saturating_sub(col_off);
                    let c1 = (hc1 as usize).saturating_sub(col_off).min(width);
                    if c0 < c1 {
                        cols[c0].horiz_diff += 1;
                        if c1 < width {
                            cols[c1].horiz_diff -= 1;
                        }
                        if let LocalBlur::Aligned([_, by]) = self.local_blur {
                            let b = by.at_local(hy);
                            for slot in &mut hb[c0..c1] {
                                if b > *slot {
                                    *slot = b;
                                }
                            }
                        } else {
                            for (c, slot) in (c0..c1).zip(&mut hb[c0..c1]) {
                                let b = self.local_blur_at(left + c as f64 + 0.5, hy)[1];
                                if b > *slot {
                                    *slot = b;
                                }
                            }
                        }
                    }
                }
            }

            for &v in active_verts.iter() {
                self.apply_ortho_vert::<FMA>(
                    v,
                    top,
                    bottom,
                    middle,
                    left,
                    right,
                    has_blur,
                    uniform,
                    cols,
                    &mut enclosed,
                    &mut beyond_h,
                );
            }
            for &v in &ortho.verts[v_from..v_to] {
                if v.y1 > top {
                    self.apply_ortho_vert::<FMA>(
                        v,
                        top,
                        bottom,
                        middle,
                        left,
                        right,
                        has_blur,
                        uniform,
                        cols,
                        &mut enclosed,
                        &mut beyond_h,
                    );
                    if v.y1 > bottom {
                        active_verts.push(v);
                    }
                }
            }

            let hblur = if track_hblur {
                &ortho_hblur[..width]
            } else {
                &[]
            };
            self.emit_ortho_row(
                row, w, left, top, has_blur, uniform, enclosed, beyond_h, hblur, cols, ro, out,
                limit,
            )?;
        }
        Ok(())
    }

    #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
    #[target_feature(enable = "fma")]
    #[allow(clippy::too_many_arguments)]
    unsafe fn scan_orthogonal_fma(
        &self,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.scan_orthogonal_loop::<true>(w, left, right, first, scratch, out, limit, cancel)
    }

    /// Exact single-pass bucketed scanline for axis-aligned (orthogonal) polygons on windows up to
    /// 512 pixels wide when `edges` were retained (e.g. [`Self::place`]).
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn scan_orthogonal_loop<const FMA: bool>(
        &self,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let width = w[2] - w[0];
        let has_blur = self.blur[0] != 0. || self.blur[1] != 0.;
        let uniform = self.local_blur.is_uniform();
        let track_hblur = !uniform && has_blur;
        let mut row = w[1];
        let mut next = self.reach.partition_point(|&reach| reach <= first);
        let Scratch {
            active,
            ortho_cols,
            ortho_hblur,
            right_of,
            ..
        } = scratch;
        active.clear();
        if ortho_cols.len() < width {
            ortho_cols.resize(width, OrthoCol::default());
        }
        if right_of.len() < width {
            right_of.resize(width, Dd::ZERO);
        }
        if track_hblur && ortho_hblur.len() < width {
            ortho_hblur.resize(width, 0.);
        }
        let cols = &mut ortho_cols[..width];
        let ro = &mut right_of[..width];

        while row < w[3] {
            if (row - w[1]) & 63 == 0 {
                check_cancel(cancel)?;
            }
            let top = (row as i64 - self.origin[1]) as f64;
            let bottom = top + 1.;
            let middle = top + 0.5;
            active.retain(|e| e.edge.b.y > top);
            if active.is_empty() && self.edges.get(next).is_none_or(|e| e.a.y >= bottom) {
                let Some(edge) = self.edges.get(next) else {
                    break;
                };
                row = (fast_floor(edge.a.y) as i64 + self.origin[1]) as usize;
                continue;
            }

            cols.fill(OrthoCol::default());
            if track_hblur {
                ortho_hblur[..width].fill(0.);
            }
            let mut enclosed = 0.0_f64;
            let mut beyond_h = Dd::ZERO;

            for ae in active.iter() {
                let edge = &ae.edge;
                self.apply_ortho_vert::<FMA>(
                    OrthoVert {
                        x: edge.a.x,
                        y0: edge.a.y,
                        y1: edge.b.y,
                        side: edge.side,
                    },
                    top,
                    bottom,
                    middle,
                    left,
                    right,
                    has_blur,
                    uniform,
                    cols,
                    &mut enclosed,
                    &mut beyond_h,
                );
            }
            while let Some(edge) = self.edges.get(next).filter(|e| e.a.y < bottom) {
                next += 1;
                if edge.b.y > top {
                    if edge.a.y == edge.b.y {
                        let (lo_x, hi_x) = if edge.a.x <= edge.b.x {
                            (edge.a.x, edge.b.x)
                        } else {
                            (edge.b.x, edge.a.x)
                        };
                        let (first_x, end_x) =
                            (fast_floor(lo_x).max(left), fast_ceil(hi_x).min(right));
                        if first_x < end_x {
                            let c0 = (first_x - left) as usize;
                            let c1 = (end_x - left) as usize;
                            cols[c0].horiz_diff += 1;
                            if c1 < width {
                                cols[c1].horiz_diff -= 1;
                            }
                            if track_hblur && edge.a.y > top && edge.a.y < bottom {
                                let hb = &mut ortho_hblur[..width];
                                if let LocalBlur::Aligned([_, by]) = self.local_blur {
                                    let b = by.at_local(edge.a.y);
                                    for slot in &mut hb[c0..c1] {
                                        if b > *slot {
                                            *slot = b;
                                        }
                                    }
                                } else {
                                    for (c, slot) in (c0..c1).zip(&mut hb[c0..c1]) {
                                        let b =
                                            self.local_blur_at(left + c as f64 + 0.5, edge.a.y)[1];
                                        if b > *slot {
                                            *slot = b;
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        self.apply_ortho_vert::<FMA>(
                            OrthoVert {
                                x: edge.a.x,
                                y0: edge.a.y,
                                y1: edge.b.y,
                                side: edge.side,
                            },
                            top,
                            bottom,
                            middle,
                            left,
                            right,
                            has_blur,
                            uniform,
                            cols,
                            &mut enclosed,
                            &mut beyond_h,
                        );
                        if edge.b.y > bottom {
                            active.push(ActiveEdge::new(*edge));
                        }
                    }
                }
            }

            let hblur = if track_hblur {
                &ortho_hblur[..width]
            } else {
                &[]
            };
            self.emit_ortho_row(
                row, w, left, top, has_blur, uniform, enclosed, beyond_h, hblur, cols, ro, out,
                limit,
            )?;
            row += 1;
        }
        Ok(())
    }

    #[cfg(all(target_arch = "x86_64", not(target_feature = "fma")))]
    #[target_feature(enable = "fma")]
    #[allow(clippy::too_many_arguments)]
    unsafe fn scan_fma(
        &self,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        self.scan_loop::<true>(w, left, right, first, scratch, out, limit, cancel)
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn scan_loop<const FMA: bool>(
        &self,
        w: [usize; 4],
        left: f64,
        right: f64,
        first: f64,
        scratch: &mut Scratch,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let mut row = w[1];
        let mut next = self.reach.partition_point(|&reach| reach <= first);
        scratch.active.clear();
        let track_local = !self.local_blur.is_uniform();
        while row < w[3] {
            if (row - w[1]) & 63 == 0 {
                check_cancel(cancel)?;
            }
            let top = (row as i64 - self.origin[1]) as f64;
            scratch.active.retain(|e| e.edge.b.y > top);
            while let Some(edge) = self.edges.get(next).filter(|e| e.a.y < top + 1.) {
                if edge.b.y > top {
                    scratch.active.push(ActiveEdge::new(*edge));
                }
                next += 1;
            }
            if scratch.active.is_empty() {
                // Rows between two parts of a zone, or rows after the last one.
                let Some(edge) = self.edges.get(next) else {
                    break;
                };
                row = (fast_floor(edge.a.y) as i64 + self.origin[1]) as usize;
                continue;
            }
            scratch.cut_edges_mode::<FMA>(top, top + 1., left, right, track_local);
            let slots = scratch.touched.iter().map(|t| t[1] - t[0]).sum::<f64>() as usize;
            ensure!(
                out.len() + slots + scratch.crossings.len() < limit,
                "coverage plan budget exceeded"
            );
            self.add_cells_mode::<FMA>(row, scratch, &mut out.cells, cancel)?;
            self.add_spans(row, left, right, scratch, &mut out.spans);
            row += 1;
        }
        Ok(())
    }

    /// Exact analytical coverage for an axis-aligned rectangle `[rx0, ry0, rx1, ry1]` in local
    /// pixel coordinates, matching the general scanline's 106-bit fractions and `doubt` clamping.
    #[allow(clippy::too_many_arguments)]
    fn scan_rect(
        &self,
        [rx0, ry0, rx1, ry1]: [f64; 4],
        w: [usize; 4],
        left: f64,
        right: f64,
        out: &mut Covered,
        limit: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let top_w = (w[1] as i64 - self.origin[1]) as f64;
        let bot_w = (w[3] as i64 - self.origin[1]) as f64;
        let x0 = rx0.max(left);
        let x1 = rx1.min(right);
        let y0 = ry0.max(top_w);
        let y1 = ry1.min(bot_w);
        if x0 >= x1 || y0 >= y1 {
            return Ok(());
        }
        let r0 = (y0.floor() as i64 + self.origin[1]) as usize;
        let r1 = (y1.ceil() as i64 + self.origin[1]) as usize;
        let c0_local = x0.floor();
        let c1_local = x1.ceil();
        let c_full_lo = x0.ceil();
        let c_full_hi = x1.floor();
        let col_of = |x: f64| (x as i64 + self.origin[0]) as usize;

        let single_col = c0_local + 1. >= c1_local && (x0 > c0_local || x1 < c0_local + 1.);
        let has_left = !single_col && x0 > c0_local;
        let has_right = !single_col && x1 > c_full_hi && c_full_hi >= c_full_lo;
        let full_cols = if c_full_lo < c_full_hi {
            (c_full_hi - c_full_lo) as usize
        } else {
            0
        };
        let full_start_col = col_of(c_full_lo);
        let full_end_col = full_start_col + full_cols;
        let left_col = col_of(c0_local);
        let right_col = col_of(c_full_hi);

        let w_single_dd = if single_col {
            Dd::sub_f64(x1, x0)
        } else {
            Dd::ZERO
        };
        let w_left_dd = if has_left {
            Dd::sub_f64(c0_local + 1., x0)
        } else {
            Dd::ZERO
        };
        let w_right_dd = if has_right {
            Dd::sub_f64(x1, c_full_hi)
        } else {
            Dd::ZERO
        };

        // Sum local x-blur for vertical edges strictly inside each boundary column so `doubt`
        // matches `add_cells_mode` bit-for-bit.
        let v_blur_in = |cx: f64, py: f64| -> f64 {
            let mut d = 0.;
            if rx0 > cx && rx0 < cx + 1. {
                d += self.local_blur_at(rx0, py)[0];
            }
            if rx1 > cx && rx1 < cx + 1. {
                d += self.local_blur_at(rx1, py)[0];
            }
            d
        };
        let uniform = self.local_blur.is_uniform();
        let rotated_varying = !uniform && matches!(self.local_blur, LocalBlur::Rotated(_));
        let v_single_const = if single_col && !rotated_varying {
            v_blur_in(c0_local, 0.)
        } else {
            0.
        };
        let v_left_const = if has_left && !rotated_varying {
            v_blur_in(c0_local, 0.)
        } else {
            0.
        };
        let v_right_const = if has_right && !rotated_varying {
            v_blur_in(c_full_hi, 0.)
        } else {
            0.
        };

        let push_cell = |cells: &mut Vec<Cell>,
                         row: usize,
                         col: usize,
                         fraction: f64,
                         doubt: f64|
         -> Result<()> {
            if fraction > doubt {
                ensure!(
                    fraction <= 1. + self.slack,
                    "coverage arithmetic outside tolerance: {fraction}"
                );
                cells.push(Cell {
                    row,
                    col,
                    fraction: if fraction < 1. - doubt { fraction } else { 1. },
                });
            } else {
                ensure!(
                    fraction >= -doubt - self.slack,
                    "coverage arithmetic outside tolerance: {fraction}"
                );
            }
            Ok(())
        };

        for row in r0..r1 {
            if (row - r0) & 255 == 0 {
                check_cancel(cancel)?;
            }
            let y = (row as i64 - self.origin[1]) as f64;
            let row_lo = y0.max(y);
            let row_hi = y1.min(y + 1.);
            let full_row = row_lo == y && row_hi == y + 1.;
            let row_slots = if full_row {
                usize::from(single_col)
                    + usize::from(has_left)
                    + usize::from(has_right)
                    + usize::from(full_cols > 0)
            } else {
                (c1_local - c0_local) as usize
            };
            ensure!(
                out.len() + row_slots < limit,
                "coverage plan budget exceeded"
            );
            let row_mid = (row_lo + row_hi) * 0.5;
            let v_single = if single_col {
                if rotated_varying {
                    v_blur_in(c0_local, row_mid)
                } else {
                    v_single_const
                }
            } else {
                0.
            };
            let v_left = if has_left {
                if rotated_varying {
                    v_blur_in(c0_local, row_mid)
                } else {
                    v_left_const
                }
            } else {
                0.
            };
            let v_right = if has_right {
                if rotated_varying {
                    v_blur_in(c_full_hi, row_mid)
                } else {
                    v_right_const
                }
            } else {
                0.
            };
            let row_blur_y = |px: f64| -> f64 {
                if uniform {
                    self.blur[1]
                } else if full_row {
                    self.local_blur_at(px, y + 0.5)[1]
                } else if row_lo > y && row_hi < y + 1. {
                    self.local_blur_at(px, row_lo)[1].max(self.local_blur_at(px, row_hi)[1])
                } else if row_lo > y {
                    self.local_blur_at(px, row_lo)[1]
                } else {
                    self.local_blur_at(px, row_hi)[1]
                }
            };
            if full_row {
                if single_col {
                    let frac = w_single_dd.to_f64();
                    let doubt = if v_single > 0. {
                        v_single
                    } else {
                        row_blur_y(c0_local + 0.5)
                    };
                    push_cell(&mut out.cells, row, left_col, frac, doubt)?;
                } else {
                    if has_left {
                        let frac = w_left_dd.to_f64();
                        let doubt = if v_left > 0. {
                            v_left
                        } else {
                            row_blur_y(c0_local + 0.5)
                        };
                        push_cell(&mut out.cells, row, left_col, frac, doubt)?;
                    }
                    if full_cols > 0 {
                        out.spans.push(Span {
                            row,
                            start: full_start_col,
                            end: full_end_col,
                        });
                    }
                    if has_right {
                        let frac = w_right_dd.to_f64();
                        let doubt = if v_right > 0. {
                            v_right
                        } else {
                            row_blur_y(c_full_hi + 0.5)
                        };
                        push_cell(&mut out.cells, row, right_col, frac, doubt)?;
                    }
                }
            } else {
                let hy_dd = Dd::sub_f64(row_hi, row_lo);
                let hy = hy_dd.to_f64();
                if single_col {
                    let frac = (w_single_dd * hy_dd).to_f64();
                    let doubt = if v_single > 0. {
                        v_single * hy
                    } else {
                        row_blur_y(c0_local + 0.5)
                    };
                    push_cell(&mut out.cells, row, left_col, frac, doubt)?;
                } else {
                    if has_left {
                        let frac = (w_left_dd * hy_dd).to_f64();
                        let doubt = if v_left > 0. {
                            v_left * hy
                        } else {
                            row_blur_y(c0_local + 0.5)
                        };
                        push_cell(&mut out.cells, row, left_col, frac, doubt)?;
                    }
                    if full_cols > 0 {
                        if rotated_varying {
                            out.cells.reserve(full_cols);
                            for offset in 0..full_cols {
                                let col = full_start_col + offset;
                                let px = c_full_lo + offset as f64 + 0.5;
                                let doubt = row_blur_y(px);
                                push_cell(&mut out.cells, row, col, hy, doubt)?;
                            }
                        } else {
                            let doubt = row_blur_y(c_full_lo + 0.5);
                            if hy > doubt {
                                ensure!(
                                    hy <= 1. + self.slack,
                                    "coverage arithmetic outside tolerance: {hy}"
                                );
                                let clamped = if hy < 1. - doubt { hy } else { 1. };
                                out.cells.reserve(full_cols);
                                for col in full_start_col..full_end_col {
                                    out.cells.push(Cell {
                                        row,
                                        col,
                                        fraction: clamped,
                                    });
                                }
                            } else {
                                ensure!(
                                    hy >= -doubt - self.slack,
                                    "coverage arithmetic outside tolerance: {hy}"
                                );
                            }
                        }
                    }
                    if has_right {
                        let frac = (w_right_dd * hy_dd).to_f64();
                        let doubt = if v_right > 0. {
                            v_right * hy
                        } else {
                            row_blur_y(c_full_hi + 0.5)
                        };
                        push_cell(&mut out.cells, row, right_col, frac, doubt)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Add the pixels that edges pass through.
    #[inline(always)]
    fn add_cells_mode<const FMA: bool>(
        &self,
        row: usize,
        scratch: &mut Scratch,
        cells: &mut Vec<Cell>,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let Scratch {
            touched,
            pieces,
            piece_ys,
            right_of,
            through,
            through_ys,
            horiz_segs,
            active_horiz,
            ..
        } = scratch;
        through.clear();
        let mut next = 0;
        let has_blur = self.blur[0] != 0. || self.blur[1] != 0.;
        let uniform = self.local_blur.is_uniform();
        let mut h_next = 0;
        if !uniform {
            through_ys.clear();
            active_horiz.clear();
        }
        let y = (row as i64 - self.origin[1]) as f64;
        let mut ticks = 0u32;
        for &[from, to] in touched.iter() {
            let mut x = from;
            while x < to {
                if ticks & 1023 == 0 {
                    check_cancel(cancel)?;
                }
                ticks = ticks.wrapping_add(1);
                let x1 = x + 1.;
                let x_dd = Dd::from(x);
                let x1_dd = Dd::from(x1);
                if uniform {
                    through.retain(|p| p.right.gt(x_dd));
                    while let Some(piece) = pieces.get(next).filter(|p| p.left.lt(x1_dd)) {
                        if piece.right.gt(x_dd) {
                            through.push(*piece);
                        }
                        next += 1;
                    }
                } else {
                    let mut keep = 0;
                    for i in 0..through.len() {
                        if through[i].right.gt(x_dd) {
                            through[keep] = through[i];
                            through_ys[keep] = through_ys[i];
                            keep += 1;
                        }
                    }
                    through.truncate(keep);
                    through_ys.truncate(keep);
                    while let Some(piece) = pieces.get(next).filter(|p| p.left.lt(x1_dd)) {
                        if piece.right.gt(x_dd) {
                            through.push(*piece);
                            through_ys.push(piece_ys[next]);
                        }
                        next += 1;
                    }
                    if !horiz_segs.is_empty() {
                        active_horiz.retain(|s| s[1] > x);
                        while let Some(&seg) = horiz_segs.get(h_next).filter(|s| s[0] <= x) {
                            if seg[1] > x {
                                active_horiz.push(seg);
                            }
                            h_next += 1;
                        }
                    }
                }
                let sum = if through.len() == 1 {
                    let piece = &through[0];
                    let base = if piece.height.0 < 0. {
                        right_of[next].add_fast(piece.height)
                    } else {
                        right_of[next]
                    };
                    base.add_fast(piece_contrib_mode::<FMA>(piece, x, x1, x_dd, x1_dd))
                } else {
                    let mut sum = right_of[next];
                    for piece in through.iter() {
                        if piece.height.0 < 0. {
                            sum = sum.add_fast(piece.height);
                        }
                    }
                    for piece in through.iter() {
                        sum = sum.add_fast(piece_contrib_mode::<FMA>(piece, x, x1, x_dd, x1_dd));
                    }
                    sum
                };
                let fraction = sum.to_f64();
                // The area that rounding the corners can have moved into this pixel, or out of it:
                // at most 4 coordinate ULPs per edge through the pixel (see docs/NUMERICS.md).
                let doubt = if !has_blur {
                    0.
                } else if through.is_empty() {
                    if uniform {
                        self.blur[1]
                    } else if !active_horiz.is_empty() {
                        let mut d = 0.0_f64;
                        for &[_, _, hy] in active_horiz.iter() {
                            d = d.max(self.local_blur_at(x + 0.5, hy)[1]);
                        }
                        d
                    } else {
                        self.local_blur_at(x + 0.5, y + 0.5)[1]
                    }
                } else if uniform {
                    let mut d = 0.;
                    for piece in through.iter() {
                        let (dx, dy) = if piece.left.ge(x_dd) && piece.right.le(x1_dd) {
                            (
                                (piece.right.to_f64() - piece.left.to_f64()).max(0.),
                                piece.height.to_f64().abs(),
                            )
                        } else {
                            piece.axes_in_pixel(x)
                        };
                        d += self.blur[0] * dy + self.blur[1] * dx;
                    }
                    d
                } else {
                    let mut d = 0.;
                    for (piece, &[y_l, y_r]) in through.iter().zip(through_ys.iter()) {
                        let (left_p, right_p) = (piece.left.to_f64(), piece.right.to_f64());
                        let (dx, dy) = if piece.left.ge(x_dd) && piece.right.le(x1_dd) {
                            ((right_p - left_p).max(0.), piece.height.to_f64().abs())
                        } else {
                            piece.axes_in_pixel(x)
                        };
                        let px = (left_p.max(x) + right_p.min(x1)) * 0.5;
                        let span = right_p - left_p;
                        let py = if span > 0. {
                            let t = ((px - left_p) / span).clamp(0., 1.);
                            y_l + t * (y_r - y_l)
                        } else {
                            (y_l + y_r) * 0.5
                        };
                        let [lbx, lby] = self.local_blur_at(px, py);
                        d += lbx * dy + lby * dx;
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
            let mut from = fast_ceil(start - 0.5).max(left);
            let to = fast_ceil(x - 0.5).min(right);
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

    #[inline(always)]
    fn norm(hi: f64, lo: f64) -> Self {
        let (s, e) = crate::rounding::two_sum(hi, lo);
        Self(s + 0., e + 0.)
    }

    /// Dekker's `FastTwoSum`, exact whenever `|hi| >= |lo|` or `hi == 0.0`.
    #[inline(always)]
    fn quick_norm(hi: f64, lo: f64) -> Self {
        let s = hi + lo;
        let e = lo - (s - hi);
        Self(s + 0., e + 0.)
    }

    #[inline(always)]
    fn from(v: f64) -> Self {
        Self(v + 0., 0.)
    }

    #[inline(always)]
    fn sub_f64(a: f64, b: f64) -> Self {
        Self::norm(a, -b)
    }

    /// Exact 106-bit sum of `self` and a single `f64`, bit-identical to `self + Dd::from(rhs)`.
    #[inline(always)]
    fn add_f64(self, rhs: f64) -> Self {
        let (s, e) = crate::rounding::two_sum(self.0, rhs);
        Self::quick_norm(s, e + self.1)
    }

    /// Bit-exact addition taking single-component fast paths when either operand has `lo == 0`.
    #[inline(always)]
    fn add_fast(self, rhs: Self) -> Self {
        if self.1 == 0. {
            if self.0 == 0. {
                rhs
            } else {
                rhs.add_f64(self.0)
            }
        } else if rhs.1 == 0. {
            if rhs.0 == 0. {
                self
            } else {
                self.add_f64(rhs.0)
            }
        } else {
            self + rhs
        }
    }

    #[inline(always)]
    fn mul_mode<const FMA: bool>(self, rhs: Self) -> Self {
        let (p, e) = two_prod_mode::<FMA>(self.0, rhs.0);
        Self::quick_norm(p, e + (self.0 * rhs.1 + self.1 * rhs.0))
    }

    /// Accurate 2-step double-double division (`DWDivDW2`, Joldes–Muller–Popescu 2017 Alg. 15),
    /// odd under both `self -> -self` and `rhs -> -rhs` and accurate to >102 bits.
    #[inline(always)]
    fn div_mode<const FMA: bool>(self, rhs: Self) -> Self {
        let q1 = self.0 / rhs.0;
        if !q1.is_finite() || q1 == 0. {
            return Self(q1 + 0., 0.);
        }
        let (p, e) = two_prod_mode::<FMA>(q1, rhs.0);
        let r_hi = self.0 - p;
        let q2 = ((r_hi - e) + (self.1 - q1 * rhs.1)) / rhs.0;
        Self::quick_norm(q1, q2)
    }

    #[inline(always)]
    fn abs(self) -> Self {
        if self.0 < 0. { -self } else { self }
    }

    #[inline(always)]
    fn half(self) -> Self {
        Self(self.0 * 0.5 + 0., self.1 * 0.5 + 0.)
    }

    #[inline(always)]
    fn scale_sign(self, sign: f64) -> Self {
        if sign < 0. { -self } else { self }
    }

    #[inline(always)]
    fn to_f64(self) -> f64 {
        self.0
    }

    #[inline(always)]
    fn cmp(self, other: Self) -> std::cmp::Ordering {
        if self.0 < other.0 {
            std::cmp::Ordering::Less
        } else if self.0 > other.0 {
            std::cmp::Ordering::Greater
        } else if self.1 < other.1 {
            std::cmp::Ordering::Less
        } else if self.1 > other.1 {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }

    #[inline(always)]
    fn lt(self, other: Self) -> bool {
        self.0 < other.0 || (self.0 == other.0 && self.1 < other.1)
    }

    #[inline(always)]
    fn le(self, other: Self) -> bool {
        self.0 < other.0 || (self.0 == other.0 && self.1 <= other.1)
    }

    #[inline(always)]
    fn gt(self, other: Self) -> bool {
        self.0 > other.0 || (self.0 == other.0 && self.1 > other.1)
    }

    #[inline(always)]
    fn ge(self, other: Self) -> bool {
        self.0 > other.0 || (self.0 == other.0 && self.1 >= other.1)
    }

    #[inline(always)]
    fn floor(self) -> f64 {
        let f = fast_floor(self.0);
        if f == self.0 && self.1 < 0. {
            f - 1.
        } else {
            f
        }
    }

    #[inline(always)]
    fn ceil(self) -> f64 {
        let c = fast_ceil(self.0);
        if c == self.0 && self.1 > 0. {
            c + 1.
        } else {
            c
        }
    }
}

impl PartialOrd for Dd {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(*other))
    }
}

impl std::ops::Neg for Dd {
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        Self(-self.0 + 0., -self.1 + 0.)
    }
}

impl std::ops::Add for Dd {
    type Output = Self;
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        let (s, e) = crate::rounding::two_sum(self.0, rhs.0);
        let (t, f) = crate::rounding::two_sum(self.1, rhs.1);
        let (hi, m) = crate::rounding::two_sum(s, e + t);
        Self::quick_norm(hi, m + f)
    }
}

impl std::ops::Sub for Dd {
    type Output = Self;
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        self + (-rhs)
    }
}

#[inline(always)]
fn two_prod_mode<const FMA: bool>(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let err = if FMA || cfg!(any(target_arch = "aarch64", target_feature = "fma")) {
        a.mul_add(b, -p)
    } else {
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
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        self.mul_mode::<false>(rhs)
    }
}

impl std::ops::Div for Dd {
    type Output = Self;
    #[inline(always)]
    fn div(self, rhs: Self) -> Self {
        self.div_mode::<false>(rhs)
    }
}

/// Exact 106-bit Green's-theorem contribution of a single row piece inside pixel column `[x, x + 1]`,
/// normalized to positive height (`height < 0` is mirrored around `x + 1` so all four quadrants
/// execute bit-identical operations).
#[inline(always)]
fn piece_contrib_mode<const FMA: bool>(piece: &Piece, x: f64, x1: f64, x_dd: Dd, x1_dd: Dd) -> Dd {
    let pos = piece.height.0 >= 0.;
    let (a, b) = if pos {
        (piece.left.add_f64(-x), piece.right.add_f64(-x))
    } else {
        ((-piece.right).add_f64(x1), (-piece.left).add_f64(x1))
    };
    if piece.left.ge(x_dd) && piece.right.le(x1_dd) {
        let part = if piece.left == piece.right {
            a
        } else {
            (a + b).half()
        };
        if piece.height.1 == 0. && piece.height.0.abs() == 1. {
            part
        } else {
            let abs_h = if pos { piece.height } else { -piece.height };
            abs_h.mul_mode::<FMA>(part)
        }
    } else if a.le(Dd::ZERO) && b.ge(Dd::ONE) {
        b.add_f64(-0.5).mul_mode::<FMA>(piece.scale)
    } else if a.le(Dd::ZERO) {
        b.mul_mode::<FMA>(piece.scale).mul_mode::<FMA>(b).half()
    } else {
        let tri = (-a).add_f64(1.).mul_mode::<FMA>(a.add_f64(1.)).half();
        (b.add_f64(-1.) + tri).mul_mode::<FMA>(piece.scale)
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

/// An active scanline edge with lazily cached bottom-row intersection and `|dy / dx|` scale.
#[derive(Clone, Copy, Debug)]
struct ActiveEdge {
    edge: Edge,
    /// Row `y` where `at_x` was evaluated (`NaN` until cached).
    at_y: f64,
    at_x: Dd,
    /// Cached `|(b.y - a.y) / (b.x - a.x)|` for multi-column pieces (`Dd::ZERO` until needed).
    inv_slope: Dd,
}

impl ActiveEdge {
    #[inline(always)]
    fn new(edge: Edge) -> Self {
        Self {
            edge,
            at_y: f64::NAN,
            at_x: Dd::ZERO,
            inv_slope: Dd::ZERO,
        }
    }
}

/// The piece of an edge inside the current row.
#[derive(Clone, Copy, Debug)]
struct Piece {
    left: Dd,
    right: Dd,
    /// Height of the piece, negative if the zone lies to its right.
    height: Dd,
    /// Precomputed `|height| / (right - left) = |(b.y - a.y) / (b.x - a.x)|` when the piece
    /// crosses multiple pixel columns, else 0.
    scale: Dd,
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

/// Per-column accumulator for [`Zone::scan_orthogonal_loop`].
#[derive(Clone, Copy, Debug, Default)]
struct OrthoCol {
    /// Sum of `height` for vertical pieces on the exact left border `x = left + c`.
    border_h: Dd,
    /// Sum of `height` for vertical pieces strictly inside `(left + c, left + c + 1)`.
    in_h: Dd,
    /// Sum of vertical-piece fractional contributions strictly inside col `c`.
    in_area: Dd,
    /// Sum of vertical-edge blur weights (`|dy|` if uniform, else `lbx * |dy|`) inside col `c`.
    dy_blur: f64,
    /// Sum of `side` for vertical edges crossing row midpoint at exact left border `x = left + c`.
    mid_border: f64,
    /// Sum of `side` for vertical edges crossing row midpoint strictly inside `(left + c, left + c + 1)`.
    mid_in: f64,
    /// Horizontal-edge coverage difference (`+1` at `c0`, `-1` at `c1`).
    horiz_diff: i32,
    /// Whether any vertical piece lies strictly inside col `c`.
    has_vert: bool,
}

/// Memory that is reused from row to row and from zone to zone.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    /// Edges that touch the current row.
    active: Vec<ActiveEdge>,
    /// Their pieces inside the row, from left to right.
    pieces: Vec<Piece>,
    /// Parallel `[y_at_left, y_at_right]` for `pieces`, populated only when `!local_blur.is_uniform()`.
    piece_ys: Vec<[f64; 2]>,
    /// Reusable buffer for sorting `(Piece, [f64; 2])` when `!local_blur.is_uniform()`.
    paired_pieces: Vec<(Piece, [f64; 2])>,
    /// For each piece the height of it and all pieces after it.
    right_of: Vec<Dd>,
    /// Pieces that touch the current pixel.
    through: Vec<Piece>,
    /// Parallel `[y_at_left, y_at_right]` for `through`, populated only when `!local_blur.is_uniform()`.
    through_ys: Vec<[f64; 2]>,
    /// Pixels that edges pass through: `[from, to)`, in order.
    touched: Vec<[f64; 2]>,
    /// Where edges pass the middle of the row, and on which side of them the zone lies.
    crossings: Vec<(f64, f64)>,
    /// How many parts are around the middle of the row at the left end of the window.
    enclosed: f64,
    /// Active horizontal segments `[first_x, end_x, local_y]` inside `(top, bottom)` when `!uniform`.
    horiz_segs: Vec<[f64; 3]>,
    /// Subset of `horiz_segs` covering the current pixel column in `add_cells_mode` when `!uniform`.
    active_horiz: Vec<[f64; 3]>,
    /// Reusable per-column accumulators for [`Zone::scan_orthogonal_loop`] and [`Zone::scan_ortho_csr_loop`].
    ortho_cols: Vec<OrthoCol>,
    /// Reusable per-column local horizontal y-blur for orthogonal scanlines when `!uniform`.
    ortho_hblur: Vec<f64>,
    /// Reusable active vertical edges for [`Zone::scan_ortho_csr_loop`] and [`Zone::blocks`].
    active_verts: Vec<OrthoVert>,
}

impl Scratch {
    /// Total heap backing capacity held by this scratch buffer.
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.active.capacity() * std::mem::size_of::<ActiveEdge>()
            + self.pieces.capacity() * std::mem::size_of::<Piece>()
            + self.piece_ys.capacity() * std::mem::size_of::<[f64; 2]>()
            + self.paired_pieces.capacity() * std::mem::size_of::<(Piece, [f64; 2])>()
            + self.right_of.capacity() * std::mem::size_of::<Dd>()
            + self.through.capacity() * std::mem::size_of::<Piece>()
            + self.through_ys.capacity() * std::mem::size_of::<[f64; 2]>()
            + self.touched.capacity() * std::mem::size_of::<[f64; 2]>()
            + self.crossings.capacity() * std::mem::size_of::<(f64, f64)>()
            + self.horiz_segs.capacity() * std::mem::size_of::<[f64; 3]>()
            + self.active_horiz.capacity() * std::mem::size_of::<[f64; 3]>()
            + self.ortho_cols.capacity() * std::mem::size_of::<OrthoCol>()
            + self.ortho_hblur.capacity() * std::mem::size_of::<f64>()
            + self.active_verts.capacity() * std::mem::size_of::<OrthoVert>()
    }
    /// Cut all active edges to the rows from `top` to `bottom`.
    #[inline(always)]
    fn cut_edges_mode<const FMA: bool>(
        &mut self,
        top: f64,
        bottom: f64,
        left: f64,
        right: f64,
        track_local: bool,
    ) {
        self.pieces.clear();
        self.touched.clear();
        self.crossings.clear();
        self.enclosed = 0.;
        if track_local {
            self.horiz_segs.clear();
            self.piece_ys.clear();
        }
        let middle = (top + bottom) * 0.5;
        let left_dd = Dd::from(left);
        let right_dd = Dd::from(right);
        let mut beyond = Dd::ZERO;
        for active in &mut self.active {
            let edge = &active.edge;
            if edge.a.y == edge.b.y {
                let (lo_x, hi_x) = if edge.a.x <= edge.b.x {
                    (edge.a.x, edge.b.x)
                } else {
                    (edge.b.x, edge.a.x)
                };
                let (first, end) = (fast_floor(lo_x).max(left), fast_ceil(hi_x).min(right));
                if first < end {
                    if self.touched.last() != Some(&[first, end]) {
                        self.touched.push([first, end]);
                    }
                    if track_local && edge.a.y > top && edge.a.y < bottom {
                        self.horiz_segs.push([first, end, edge.a.y]);
                    }
                }
                continue;
            }
            if edge.a.x == edge.b.x {
                let x = edge.a.x;
                let from = edge.a.y.max(top);
                let to = edge.b.y.min(bottom);
                let (first, end) = (fast_floor(x).max(left), fast_ceil(x).min(right));
                if first < end && self.touched.last() != Some(&[first, end]) {
                    self.touched.push([first, end]);
                }
                if edge.a.y <= middle && middle < edge.b.y {
                    if x <= left {
                        self.enclosed -= edge.side;
                    } else if x < right {
                        self.crossings.push((x, edge.side));
                    }
                }
                let height = Dd::sub_f64(to, from).scale_sign(edge.side);
                if height.0 != 0. {
                    let x_dd = Dd::from(x);
                    if x_dd.gt(left_dd) {
                        if x_dd.ge(right_dd) {
                            beyond = beyond.add_fast(height);
                        } else {
                            self.pieces.push(Piece {
                                left: x_dd,
                                right: x_dd,
                                height,
                                scale: Dd::ZERO,
                            });
                            if track_local {
                                self.piece_ys.push([from, to]);
                            }
                        }
                    }
                }
                continue;
            }
            let (u, from) = if edge.a.y >= top {
                (Dd::from(edge.a.x), edge.a.y)
            } else if active.at_y == top {
                (active.at_x, top)
            } else {
                (edge.at_dd_mode::<FMA>(top), top)
            };
            let (v, to) = if edge.b.y <= bottom {
                (Dd::from(edge.b.x), edge.b.y)
            } else {
                let x = edge.at_dd_mode::<FMA>(bottom);
                active.at_y = bottom;
                active.at_x = x;
                (x, bottom)
            };
            let (lo, hi, y_l, y_r) = if u.le(v) {
                (u, v, from, to)
            } else {
                (v, u, to, from)
            };
            let (lo_fl, hi_cl) = (lo.floor(), hi.ceil());
            let (first, end) = (lo_fl.max(left), hi_cl.min(right));
            if first < end && self.touched.last() != Some(&[first, end]) {
                self.touched.push([first, end]);
            }
            if edge.a.y <= middle && middle < edge.b.y {
                let x = if edge.a.y <= top && edge.b.y >= bottom {
                    let (s, e) = crate::rounding::two_sum(u.0, v.0);
                    ((s + (e + (u.1 + v.1))) * 0.5) + 0.
                } else {
                    edge.at_dd_mode::<FMA>(middle).to_f64()
                };
                if x <= left {
                    self.enclosed -= edge.side;
                } else if x < right {
                    self.crossings.push((x, edge.side));
                }
            }
            let height = Dd::sub_f64(to, from).scale_sign(edge.side);
            if height.0 != 0. && hi.gt(left_dd) {
                if lo.ge(right_dd) {
                    beyond = beyond.add_fast(height);
                } else {
                    let scale = if hi_cl > lo_fl + 1. {
                        if active.inv_slope.0 != 0. {
                            active.inv_slope
                        } else {
                            let s = Dd::sub_f64(edge.b.y, edge.a.y)
                                .div_mode::<FMA>(Dd::sub_f64(edge.b.x, edge.a.x).abs());
                            let s = if s.0.is_finite() {
                                s
                            } else {
                                let span = hi - lo;
                                if span.0 > 0. {
                                    height.abs().div_mode::<FMA>(span)
                                } else {
                                    Dd::ZERO
                                }
                            };
                            active.inv_slope = s;
                            s
                        }
                    } else {
                        Dd::ZERO
                    };
                    self.pieces.push(Piece {
                        left: lo,
                        right: hi,
                        height,
                        scale,
                    });
                    if track_local {
                        self.piece_ys.push([y_l, y_r]);
                    }
                }
            }
        }
        join(&mut self.touched);
        match self.crossings.len() {
            0 | 1 => {}
            2 => {
                let a = self.crossings[0];
                let b = self.crossings[1];
                if (a.0.total_cmp(&b.0))
                    .then_with(|| a.1.total_cmp(&b.1))
                    .is_gt()
                {
                    self.crossings.swap(0, 1);
                }
            }
            _ => self
                .crossings
                .sort_unstable_by(|a, b| (a.0.total_cmp(&b.0)).then_with(|| a.1.total_cmp(&b.1))),
        }
        self.right_of.clear();
        if self.touched.is_empty() {
            return;
        }
        if track_local && self.horiz_segs.len() > 1 {
            self.horiz_segs
                .sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        }
        if !track_local {
            match self.pieces.len() {
                0 | 1 => {}
                2 => {
                    if self.pieces[0].left.gt(self.pieces[1].left) {
                        self.pieces.swap(0, 1);
                    }
                }
                _ => self.pieces.sort_unstable_by(|a, b| {
                    a.left
                        .cmp(b.left)
                        .then_with(|| a.right.cmp(b.right))
                        .then_with(|| a.height.cmp(b.height))
                }),
            }
        } else {
            match self.pieces.len() {
                0 | 1 => {}
                2 => {
                    if self.pieces[0].left.gt(self.pieces[1].left) {
                        self.pieces.swap(0, 1);
                        self.piece_ys.swap(0, 1);
                    }
                }
                _ => {
                    self.paired_pieces.clear();
                    self.paired_pieces.extend(
                        self.pieces
                            .iter()
                            .copied()
                            .zip(self.piece_ys.iter().copied()),
                    );
                    self.paired_pieces.sort_unstable_by(|(a, _), (b, _)| {
                        a.left
                            .cmp(b.left)
                            .then_with(|| a.right.cmp(b.right))
                            .then_with(|| a.height.cmp(b.height))
                    });
                    for (i, &(p, ys)) in self.paired_pieces.iter().enumerate() {
                        self.pieces[i] = p;
                        self.piece_ys[i] = ys;
                    }
                }
            }
        }
        self.right_of.resize(self.pieces.len() + 1, beyond);
        for (i, piece) in self.pieces.iter().enumerate().rev() {
            self.right_of[i] = self.right_of[i + 1].add_fast(piece.height);
        }
    }
}

/// Sort ranges and join those that touch.
fn join(ranges: &mut Vec<[f64; 2]>) {
    match ranges.len() {
        0 | 1 => return,
        2 => {
            let (mut a, mut b) = (ranges[0], ranges[1]);
            if a[0].total_cmp(&b[0]).is_gt() {
                std::mem::swap(&mut a, &mut b);
            }
            if b[0] <= a[1] {
                ranges[0] = [a[0], a[1].max(b[1])];
                ranges.truncate(1);
            } else {
                ranges[0] = a;
                ranges[1] = b;
            }
            return;
        }
        _ => {}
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

/// Compile raw 2D/3D WKB/EWKB bytes directly into a batch coverage plan without
/// intermediate GeoJSON `Value` or hex string allocation, using v0.6.0 exact
/// validation, opt-in CRS reprojection, longitude wrapping, and exact coverage.
pub(crate) fn compile_for_batch_wkb(
    grid: &Grid,
    wkb: &[u8],
    src_crs: &str,
    reproject: bool,
    cancel: &AtomicBool,
    max_bytes: usize,
) -> Result<Plan> {
    let begin = Instant::now();
    check_cancel(cancel)?;
    grid.validate_planar()?;
    ensure!(
        !wkb.is_empty() && wkb.len() <= crate::geometry::MAX_WKB_BYTES,
        "WKB payload must have 1..={} bytes",
        crate::geometry::MAX_WKB_BYTES
    );
    let mut shape = Shape::default();
    shape.read_wkb(wkb, cancel)?;
    let fits = |vertices: usize| {
        ensure!(
            Zone::bytes(vertices) <= max_bytes,
            "zone memory budget exceeded: it has {vertices} corners"
        );
        Ok(())
    };
    fits(shape.points.len())?;
    let mut checker = Checker::default();
    if let Err(fault) = checker.check(&shape, cancel)? {
        bail!("invalid polygon: {fault}");
    }
    if src_crs != grid.crs {
        ensure!(
            reproject,
            "query CRS must exactly match source CRS; reprojection is not implicit (pass reproject=true to explicitly reproject)"
        );
        let moved = crate::reproject::Reprojector::with(src_crs, grid, |reprojector| {
            let faults = reprojector.apply(std::slice::from_mut(&mut shape), false, cancel)?;
            if let Some(fault) = faults.into_iter().flatten().next() {
                return Err(fault);
            }
            Ok(())
        })?;
        if moved.is_some() {
            fits(shape.points.len())?;
            if let Err(fault) = checker.check(&shape, cancel)? {
                bail!("invalid polygon: {fault}");
            }
        }
    }
    if let Some(longitudes) = Longitudes::of(grid) {
        longitudes.bring(&mut shape, &mut checker, cancel)?;
        fits(shape.points.len())?;
    }
    let mut zone = Zone {
        world: shape,
        ..Zone::default()
    };
    zone.place_for_scan(grid, max_bytes, cancel)?;
    compile_zone(grid, zone, "scanline", cancel, max_bytes, false, begin)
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
    compile_zone(grid, zone, strategy, cancel, plan_bytes, identify, begin)
}

fn compile_zone(
    grid: &Grid,
    zone: Zone,
    strategy: &str,
    cancel: &AtomicBool,
    plan_bytes: usize,
    identify: bool,
    begin: Instant,
) -> Result<Plan> {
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
    let uniform = zone.local_blur.is_uniform();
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
            let mut cell_blur = [0.0_f64; 2];
            let mut has_verts = false;
            for (strip, sign) in &strips {
                let mut cell = clip(&clip(strip, 0, x, true), 0, x + 1., false);
                if !uniform && !cell.is_empty() {
                    has_verts = true;
                    for p in &cell {
                        let [lbx, lby] = zone.local_blur_at(p.x, p.y);
                        cell_blur[0] = cell_blur[0].max(lbx);
                        cell_blur[1] = cell_blur[1].max(lby);
                    }
                }
                cell.extend(cell.first().copied());
                sum.add(sign * signed_area(&cell).abs());
            }
            let fraction = sum.value();
            ensure!(
                fraction >= -zone.slack && fraction <= 1. + zone.slack,
                "coverage arithmetic outside tolerance: {fraction}"
            );
            let [bx, by] = if uniform || !has_verts {
                zone.local_blur_at(x + 0.5, y + 0.5)
            } else {
                cell_blur
            };
            if fraction > bx.max(by) * 4. {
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
