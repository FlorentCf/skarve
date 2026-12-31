use crate::model::*;
use anyhow::{Result, bail, ensure};
use geo::{Area, BoundingRect, Coord, Intersects, LineString, MultiPolygon, Polygon, Validation};
use serde::Serialize;
use serde_json::Value;
use std::{sync::atomic::AtomicBool, time::Instant};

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

pub(crate) type Ring = Vec<Coord<f64>>;

#[inline]
pub(crate) fn ring_signed_area(coords: &[Coord<f64>]) -> f64 {
    if coords.len() < 4 {
        return 0.0;
    }
    let x0 = coords[0].x;
    let y0 = coords[0].y;
    let mut sum = 0.0_f64;
    for pair in coords.windows(2) {
        let ax = pair[0].x - x0;
        let ay = pair[0].y - y0;
        let bx = pair[1].x - x0;
        let by = pair[1].y - y0;
        sum += ax * by - bx * ay;
    }
    sum * 0.5
}

fn parse_ring(v: &Value, grid: &Grid, count: &mut usize) -> Result<LineString<f64>> {
    let values = v
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("ring must be array"))?;
    ensure!(values.len() >= 4, "closed ring requires >=4 coordinates");
    *count += values.len();
    ensure!(*count <= MAX_VERTICES, "vertex budget exceeded");
    let is_4326 = grid.crs.eq_ignore_ascii_case("EPSG:4326");
    let mut max_dlon = 0.0_f64;
    let mut prev_wx: Option<f64> = None;
    let mut coords = Vec::with_capacity(values.len());
    for p in values {
        let xy = p
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("coordinate must be array"))?;
        ensure!(xy.len() == 2, "only 2D coordinates supported");
        let x = xy[0]
            .as_f64()
            .ok_or_else(|| anyhow::anyhow!("nonfinite coordinate"))?;
        let y = xy[1]
            .as_f64()
            .ok_or_else(|| anyhow::anyhow!("nonfinite coordinate"))?;
        ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
        if is_4326 {
            ensure!(
                (-180.0..=180.0).contains(&x) && (-85.0..=85.0).contains(&y),
                "geographic polar/longitude bounds unsupported"
            );
            if let Some(px0) = prev_wx {
                max_dlon = max_dlon.max((x - px0).abs());
            }
            prev_wx = Some(x);
        }
        let (px, py) = grid.world_to_pixel(x, y);
        ensure!(
            px.is_finite() && py.is_finite() && px.abs() <= 1e9 && py.abs() <= 1e9,
            "coordinate precision budget exceeded"
        );
        coords.push(Coord { x: px, y: py });
    }
    ensure!(
        coords.first() == coords.last(),
        "rings must be explicitly closed"
    );
    if is_4326 {
        ensure!(max_dlon <= 180., "antimeridian edge unsupported");
    }
    Ok(LineString(coords))
}
fn parse_polygon(v: &Value, grid: &Grid, count: &mut usize) -> Result<Option<Polygon<f64>>> {
    let rings = v
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("polygon coordinates must be array"))?;
    ensure!(rings.len() <= 129, "hole-count budget exceeded");
    if rings.is_empty() {
        return Ok(None);
    }
    let exterior = parse_ring(&rings[0], grid, count)?;
    let holes = rings[1..]
        .iter()
        .map(|r| parse_ring(r, grid, count))
        .collect::<Result<Vec<_>>>()?;
    for ring in std::iter::once(&exterior).chain(holes.iter()) {
        ensure!(
            ring_signed_area(&ring.0) != 0.,
            "invalid polygon: degenerate zero-area ring"
        );
    }
    Ok(Some(Polygon::new(exterior, holes)))
}
// Exact same segment predicate as geo's ring validator, with a conservative
// bounding-box sweep to avoid invoking it on disjoint edges. Holes/components
// retain geo's full topological relation checks. No polygon repair occurs.
fn validate_single_ring(ring: &LineString<f64>, cancel: &AtomicBool) -> Result<()> {
    let non_repeated = if ring.0.is_empty() {
        0
    } else {
        1 + ring.0.windows(2).filter(|w| w[0] != w[1]).count()
    };
    ensure!(
        non_repeated >= 4,
        "invalid polygon: too few distinct ring points"
    );
    let mut edges: Vec<_> = ring
        .lines()
        .map(|line| {
            (
                line.start.x.min(line.end.x),
                line.start.x.max(line.end.x),
                line.start.y.min(line.end.y),
                line.start.y.max(line.end.y),
                line,
            )
        })
        .collect();
    edges.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (i, a) in edges.iter().enumerate() {
        check_cancel(cancel)?;
        for b in &edges[i + 1..] {
            if b.0 > a.1 {
                break;
            }
            if a.3 < b.2 || b.3 < a.2 {
                continue;
            }
            if a.4.start == b.4.end || a.4.end == b.4.start {
                continue;
            }
            ensure!(
                !a.4.intersects(&b.4),
                "invalid polygon: ring self-intersection"
            );
        }
    }
    Ok(())
}

pub(crate) fn geometry(
    v: &Value,
    grid: &Grid,
    cancel: &AtomicBool,
) -> Result<(MultiPolygon<f64>, usize)> {
    let (multi, count) =
        if let Some(parsed) = crate::geometry::try_parse_wkb_to_grid(v, grid, cancel)? {
            parsed
        } else {
            let mut count = 0;
            let mut polys = Vec::new();
            match v.get("type").and_then(Value::as_str) {
                Some("Polygon") => {
                    if let Some(p) = parse_polygon(&v["coordinates"], grid, &mut count)? {
                        polys.push(p);
                    }
                }
                Some("MultiPolygon") => {
                    let parts = v["coordinates"]
                        .as_array()
                        .ok_or_else(|| anyhow::anyhow!("multipolygon coordinates must be array"))?;
                    ensure!(parts.len() <= 128, "component-count budget exceeded");
                    for p in parts {
                        if let Some(p) = parse_polygon(p, grid, &mut count)? {
                            polys.push(p);
                        }
                    }
                }
                _ => bail!("only GeoJSON Polygon/MultiPolygon supported"),
            }
            (MultiPolygon(polys), count)
        };
    ensure!(
        multi.0.iter().map(|p| p.interiors().len()).sum::<usize>() <= 128,
        "total hole-count budget exceeded"
    );
    // First error only: collecting pairwise errors can itself become unbounded.
    if multi.0.len() == 1 && multi.0[0].interiors().is_empty() {
        validate_single_ring(multi.0[0].exterior(), cancel)?;
    } else if let Err(error) = multi.check_validation() {
        bail!("invalid polygon or overlapping components: {error}");
    }
    Ok((multi, count))
}

// Independently authored Sutherland-Hodgman half-plane clipping, applied to
// polygon rings. Opposite bridge traversals cancel in the shoelace integral.
fn clip(ring: &[Coord<f64>], axis: usize, bound: f64, keep_greater: bool) -> Ring {
    if ring.is_empty() {
        return Vec::new();
    }
    let coord = |p: Coord<f64>| if axis == 0 { p.x } else { p.y };
    let inside = |p: Coord<f64>| {
        if keep_greater {
            coord(p) >= bound
        } else {
            coord(p) <= bound
        }
    };
    let mut out = Vec::with_capacity(ring.len() + 2);
    let mut a = *ring.last().unwrap();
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
pub(crate) fn strip(ring: &[Coord<f64>], row: usize) -> Ring {
    clip(&clip(ring, 1, row as f64, true), 1, (row + 1) as f64, false)
}

const RING_BLOCK: usize = 32;

/// Ring paired with per-32-vertex `(min_y, max_y)` block bounds (including each
/// block's incoming predecessor vertex) so `strip_row` skips blocks disjoint from
/// `[row, row + 1]` while producing the exact bit-for-bit identical clipped ring as `strip`.
struct IndexedRing {
    ring: Ring,
    sign: f64,
    blocks: Vec<(f64, f64)>,
}

impl IndexedRing {
    fn new(ring: Ring, sign: f64) -> Self {
        let n = ring.len();
        let mut blocks = Vec::with_capacity(n.div_ceil(RING_BLOCK));
        if n > 0 {
            let mut s = 0usize;
            while s < n {
                let e = (s + RING_BLOCK).min(n);
                let prev = if s == 0 { ring[n - 1] } else { ring[s - 1] };
                let mut min_y = prev.y;
                let mut max_y = prev.y;
                for p in &ring[s..e] {
                    if p.y < min_y {
                        min_y = p.y;
                    }
                    if p.y > max_y {
                        max_y = p.y;
                    }
                }
                blocks.push((min_y, max_y));
                s = e;
            }
        }
        Self { ring, sign, blocks }
    }

    fn strip_row(&self, row: usize) -> Ring {
        let n = self.ring.len();
        if n == 0 {
            return Vec::new();
        }
        let y0 = row as f64;
        let y1 = (row + 1) as f64;
        if n <= RING_BLOCK * 2 {
            return strip(&self.ring, row);
        }
        let mut mid = Vec::with_capacity(32);
        let mut a = self.ring[n - 1];
        for (bi, &(min_y, max_y)) in self.blocks.iter().enumerate() {
            let s = bi * RING_BLOCK;
            let e = (s + RING_BLOCK).min(n);
            if max_y < y0 {
                // Every edge in this block lies strictly below y0 -> emits nothing in pass 1.
                a = self.ring[e - 1];
                continue;
            }
            if min_y > y1 {
                // Every edge in this block lies strictly above y1 -> keep only the final vertex
                // so pass 2 (`y <= y1`) sees the exact predecessor for the next block / wrap-around.
                let last = self.ring[e - 1];
                mid.push(last);
                a = last;
                continue;
            }
            for &b in &self.ring[s..e] {
                let ai = a.y >= y0;
                let bi_in = b.y >= y0;
                if ai != bi_in {
                    let t = (y0 - a.y) / (b.y - a.y);
                    mid.push(Coord {
                        x: a.x + t * (b.x - a.x),
                        y: y0,
                    });
                }
                if bi_in {
                    mid.push(b);
                }
                a = b;
            }
        }
        clip(&mid, 1, y1, false)
    }
}
fn area(ring: &[Coord<f64>], _x: f64, _y: f64) -> f64 {
    if ring.len() < 3 {
        return 0.;
    }
    let (x, y) = (ring[0].x, ring[0].y);
    let mut s = Sum::default();
    let mut a = *ring.last().unwrap();
    for &b in ring {
        s.add((a.x - x) * (b.y - y) - (b.x - x) * (a.y - y));
        a = b;
    }
    s.value().abs() * 0.5
}
pub(crate) fn fraction(strips: &[(Ring, f64)], row: usize, col: usize) -> Result<f64> {
    let mut result = Sum::default();
    for (ring, sign) in strips {
        let cell = clip(&clip(ring, 0, col as f64, true), 0, (col + 1) as f64, false);
        result.add(sign * area(&cell, col as f64, row as f64));
    }
    let f = result.value();
    ensure!(
        f.is_finite() && (-1e-9..=1. + 1e-9).contains(&f),
        "coverage arithmetic outside tolerance: {f}"
    );
    Ok(f.clamp(0., 1.))
}

#[derive(Clone, Copy)]
struct Edge {
    a: Coord<f64>,
    b: Coord<f64>,
    min_y: f64,
    max_y: f64,
    factor: f64,
}
impl Edge {
    #[inline]
    fn new(a: Coord<f64>, b: Coord<f64>, factor: f64) -> Self {
        Self {
            a,
            b,
            min_y: a.y.min(b.y),
            max_y: a.y.max(b.y),
            factor,
        }
    }
}
#[derive(Clone, Copy)]
struct RowEdge {
    left: f64,
    right: f64,
    dy: f64,
}

/// Reusable O(E_row log E_row + B_row) Green's-theorem row integrator.
/// Because boundary columns in `merged_boundary` are queried in strictly increasing
/// `col` order, `split` (`edges.partition_point(|e| e.left < col + 1)`) advances
/// monotonically and `overlapping` retains only edges straddling `(col, col + 1)`
/// in exact `edges` index order — producing bit-identical IEEE-754 sums to a full
/// prefix scan with zero per-row heap allocations.
#[derive(Default)]
struct RowIntegralScratch {
    edges: Vec<RowEdge>,
    suffix: Vec<Sum>,
    overlapping: Vec<RowEdge>,
    split: usize,
}
impl RowIntegralScratch {
    #[inline]
    fn prepare(&mut self, right_tail: Sum) {
        self.edges.sort_by(|a, b| a.left.total_cmp(&b.left));
        self.suffix.clear();
        self.suffix.resize(self.edges.len() + 1, Sum::default());
        self.suffix[self.edges.len()] = right_tail;
        for i in (0..self.edges.len()).rev() {
            self.suffix[i] = self.suffix[i + 1];
            self.suffix[i].add(self.edges[i].dy);
        }
        self.overlapping.clear();
        self.split = 0;
    }

    #[inline]
    fn fraction_monotonic(&mut self, col: usize) -> f64 {
        let left = col as f64;
        let right = left + 1.;
        self.overlapping.retain(|e| e.right > left);
        while self.split < self.edges.len() && self.edges[self.split].left < right {
            let e = self.edges[self.split];
            if e.right > left {
                self.overlapping.push(e);
            }
            self.split += 1;
        }
        let mut sum = self.suffix[self.split];
        for e in &self.overlapping {
            let a = e.left - left;
            let b = e.right - left;
            let width = e.right - e.left;
            let integral = if width == 0. {
                a.clamp(0., 1.)
            } else {
                let enter = (-a / width).clamp(0., 1.);
                let leave = ((1. - a) / width).clamp(0., 1.);
                (a.clamp(0., 1.) + b.clamp(0., 1.)) * 0.5 * (leave - enter) + (1. - leave)
            };
            sum.add(e.dy * integral);
        }
        sum.value()
    }
}

#[inline]
fn merge_intervals_into(intervals: &mut Vec<(usize, usize)>, out: &mut Vec<(usize, usize)>) {
    out.clear();
    if intervals.is_empty() {
        return;
    }
    intervals.sort_unstable();
    for &(a, b) in intervals.iter() {
        if a >= b {
            continue;
        }
        if let Some(last) = out.last_mut() {
            if a <= last.1 {
                last.1 = last.1.max(b);
                continue;
            }
        }
        out.push((a, b));
    }
    intervals.clear();
}

struct HasherWrite<'a>(&'a mut blake3::Hasher);
impl std::io::Write for HasherWrite<'_> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }
    #[inline]
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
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
    let begin = Instant::now();
    check_cancel(cancel)?;
    grid.validate_planar()?;
    ensure!(
        crs == grid.crs,
        "query CRS must exactly match source CRS; reprojection is not implicit"
    );
    ensure!(
        matches!(strategy, "scanline" | "direct"),
        "unknown coverage strategy"
    );
    let (poly, vertices) = geometry(input, grid, cancel)?;
    compile_validated(
        grid,
        Some(input),
        None,
        &poly,
        vertices,
        strategy,
        cancel,
        max_bytes,
        None,
        true,
        begin,
    )
}
pub(crate) fn compile_for_batch(
    grid: &Grid,
    input: &Value,
    crs: &str,
    cancel: &AtomicBool,
    max_bytes: usize,
) -> Result<Plan> {
    let begin = Instant::now();
    check_cancel(cancel)?;
    grid.validate_planar()?;
    ensure!(
        crs == grid.crs,
        "query CRS must exactly match source CRS; reprojection is not implicit"
    );
    let (poly, vertices) = geometry(input, grid, cancel)?;
    compile_validated(
        grid,
        Some(input),
        None,
        &poly,
        vertices,
        "scanline",
        cancel,
        max_bytes,
        None,
        false,
        begin,
    )
}

/// Compile raw 2D WKB bytes directly into a batch coverage plan without
/// intermediate GeoJSON `Value` or hex string allocation.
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
    let (poly, vertices) =
        crate::geometry::parse_wkb_bytes_to_grid(wkb, src_crs, grid, reproject, cancel)?;
    ensure!(
        poly.0.iter().map(|p| p.interiors().len()).sum::<usize>() <= 128,
        "total hole-count budget exceeded"
    );
    if poly.0.len() == 1 && poly.0[0].interiors().is_empty() {
        validate_single_ring(poly.0[0].exterior(), cancel)?;
    } else if !poly.0.is_empty()
        && let Err(error) = poly.check_validation()
    {
        bail!("invalid polygon or overlapping components: {error}");
    }
    compile_validated(
        grid,
        None,
        Some((wkb, src_crs, reproject)),
        &poly,
        vertices,
        "scanline",
        cancel,
        max_bytes,
        None,
        false,
        begin,
    )
}

/// Precomputed polygon rings and Y-sorted edges shared across all boundary leaves
/// of one hierarchical query, eliminating per-leaf cloning, area, hypot, and sorting.
pub(crate) struct PreparedScanline {
    rings: Vec<IndexedRing>,
    edges: Vec<Edge>,
    prefix_max_y: Vec<f64>,
}

impl PreparedScanline {
    pub(crate) fn new(poly: &MultiPolygon<f64>, vertices: usize) -> Self {
        let mut rings: Vec<IndexedRing> = Vec::new();
        for p in &poly.0 {
            rings.push(IndexedRing::new(p.exterior().0.clone(), 1.));
            for r in p.interiors() {
                rings.push(IndexedRing::new(r.0.clone(), -1.));
            }
        }
        let mut edges = Vec::with_capacity(vertices);
        for ir in &rings {
            let signed = ring_signed_area(&ir.ring);
            let factor = if signed < 0. { -ir.sign } else { ir.sign };
            edges.extend(ir.ring.windows(2).map(|e| Edge::new(e[0], e[1], factor)));
        }
        edges.sort_by(|a, b| a.min_y.total_cmp(&b.min_y));
        let mut prefix_max_y = Vec::with_capacity(edges.len());
        let mut run = f64::NEG_INFINITY;
        for e in &edges {
            run = run.max(e.max_y);
            prefix_max_y.push(run);
        }
        Self {
            rings,
            edges,
            prefix_max_y,
        }
    }

    /// Exact scanline coverage inside bounded native-grid window `[x0, y0, x1, y1]`,
    /// returning interior full-weight `spans` and boundary fractional `cells`.
    pub(crate) fn compile_window_parts(
        &self,
        grid: &Grid,
        bounds: [usize; 4],
        cancel: &AtomicBool,
    ) -> Result<(Vec<Span>, Vec<Cell>)> {
        let (xmin, lo, xmax, hi) = (bounds[0], bounds[1], bounds[2], bounds[3]);
        if lo >= hi || xmin >= xmax || self.edges.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }
        let xmin_f = xmin as f64;
        let xmax_f = xmax as f64;
        let xmax_p1_f = (xmax + 1) as f64;
        let width_f = grid.width as f64;
        let mut spans = Vec::new();
        let mut cells = Vec::new();
        let mut active: Vec<Edge> = Vec::new();
        let mut next_edge = self.prefix_max_y.partition_point(|&m| m < lo as f64);
        let mut boundary = Vec::new();
        let mut merged_boundary = Vec::new();
        let mut xs = Vec::new();
        let mut integral = RowIntegralScratch::default();
        for row in lo..hi {
            check_cancel(cancel)?;
            let mut strips: Option<Vec<(Ring, f64)>> = None;
            boundary.clear();
            merged_boundary.clear();
            xs.clear();
            integral.edges.clear();
            let mut left_crossings = 0usize;
            let mut right_crossings = 0usize;
            let mut right_tail = Sum::default();
            let row_f = row as f64;
            let row_p1_f = (row + 1) as f64;
            let center = row_f + 0.5;
            active.retain(|e| e.max_y >= row_f);
            while next_edge < self.edges.len() && self.edges[next_edge].min_y <= row_p1_f {
                let e = self.edges[next_edge];
                if e.max_y >= row_f {
                    active.push(e);
                }
                next_edge += 1;
            }
            for edge in &active {
                let (a, b) = (edge.a, edge.b);
                if (a.y > center) != (b.y > center) {
                    let x = a.x + (center - a.y) * (b.x - a.x) / (b.y - a.y);
                    if x < xmin_f {
                        left_crossings += 1;
                    } else if x > xmax_p1_f {
                        right_crossings += 1;
                    } else {
                        xs.push(x);
                    }
                }
                let (low, high, u, v) = if a.y == b.y {
                    (a.y, b.y, a.x, b.x)
                } else {
                    let low = row_f.max(edge.min_y);
                    let high = row_p1_f.min(edge.max_y);
                    let inv_dy = b.y - a.y;
                    let dx = b.x - a.x;
                    (
                        low,
                        high,
                        a.x + (low - a.y) * dx / inv_dy,
                        a.x + (high - a.y) * dx / inv_dy,
                    )
                };
                let e_left = u.min(v);
                let e_right = u.max(v);
                if e_right >= xmin_f && e_left < xmax_f {
                    let l = e_left.floor().max(0.).min(width_f) as usize;
                    let h = (e_right.floor() + 1.).max(0.).min(width_f) as usize;
                    let bl = l.max(xmin);
                    let bh = h.min(xmax);
                    if bl < bh {
                        boundary.push((bl, bh));
                    }
                }
                if a.y != b.y && e_right > xmin_f {
                    let dy = (high - low) * if b.y > a.y { edge.factor } else { -edge.factor };
                    if dy != 0. {
                        if e_left >= xmax_f {
                            right_tail.add(dy);
                        } else {
                            integral.edges.push(RowEdge {
                                left: e_left,
                                right: e_right,
                                dy,
                            });
                        }
                    }
                }
            }
            merge_intervals_into(&mut boundary, &mut merged_boundary);
            if !merged_boundary.is_empty() {
                integral.prepare(right_tail);
                let boundary_n: usize = merged_boundary.iter().map(|(a, b)| b - a).sum();
                ensure!(
                    cells.len() + spans.len() + boundary_n <= MAX_ENTRIES,
                    "coverage plan budget exceeded"
                );
                for &(a, b) in &merged_boundary {
                    for col in a..b {
                        if col % 1024 == 0 {
                            check_cancel(cancel)?;
                        }
                        let fast = integral.fraction_monotonic(col);
                        let f = if !fast.is_finite() || !(1e-10..=1. - 1e-10).contains(&fast) {
                            let ss = strips.get_or_insert_with(|| {
                                self.rings
                                    .iter()
                                    .map(|r| (r.strip_row(row), r.sign))
                                    .filter(|(r, _)| !r.is_empty())
                                    .collect()
                            });
                            fraction(ss, row, col)?
                        } else {
                            fast
                        };
                        if f > 0. {
                            cells.push(Cell {
                                row,
                                col,
                                fraction: f,
                            });
                        }
                    }
                }
            }
            ensure!(
                (left_crossings + xs.len() + right_crossings) % 2 == 0,
                "unpaired scanline intersections"
            );
            if left_crossings % 2 == 1 {
                xs.push(xmin_f - 1.0);
            }
            if right_crossings % 2 == 1 {
                xs.push(xmax_f + 2.0);
            }
            if xs.is_empty() {
                continue;
            }
            if xs.len() > 2 {
                xs.sort_by(f64::total_cmp);
            } else if xs[0] > xs[1] {
                xs.swap(0, 1);
            }
            for pair in xs.chunks_exact(2) {
                let mut a = ((pair[0] - 0.5).ceil().max(0.).min(width_f) as usize).max(xmin);
                let b = ((pair[1] - 0.5).ceil().max(0.).min(width_f) as usize).min(xmax);
                for &(c, d) in &merged_boundary {
                    if d <= a {
                        continue;
                    }
                    if c >= b {
                        break;
                    }
                    if c > a {
                        spans.push(Span {
                            row,
                            start: a,
                            end: c.min(b),
                        });
                    }
                    a = a.max(d);
                    if a >= b {
                        break;
                    }
                }
                if a < b {
                    spans.push(Span {
                        row,
                        start: a,
                        end: b,
                    });
                }
            }
        }
        ensure!(
            cells.len() + spans.len() <= MAX_ENTRIES,
            "coverage plan budget exceeded"
        );
        Ok((spans, cells))
    }
}

/// Reuse the ordinary scanline kernel inside a bounded native-grid leaf. Input
/// and topology were validated once by GeometryPredicate. All coordinates and
/// cell IDs retain the original affine, including exact small-support fallback.
#[allow(dead_code)]
pub(crate) fn compile_window(
    grid: &Grid,
    input: &Value,
    poly: &MultiPolygon<f64>,
    vertices: usize,
    bounds: [usize; 4],
    cancel: &AtomicBool,
) -> Result<Vec<Cell>> {
    let plan = compile_validated(
        grid,
        Some(input),
        None,
        poly,
        vertices,
        "scanline",
        cancel,
        MAX_BYTES,
        Some(bounds),
        false,
        Instant::now(),
    )?;
    let mut cells = plan.cells;
    cells.reserve(plan.intersecting.saturating_sub(cells.len()));
    for span in plan.spans {
        for col in span.start..span.end {
            cells.push(Cell {
                row: span.row,
                col,
                fraction: 1.,
            });
        }
    }
    Ok(cells)
}

#[allow(clippy::too_many_arguments)]
fn compile_validated(
    grid: &Grid,
    input: Option<&Value>,
    wkb_fallback: Option<(&[u8], &str, bool)>,
    poly: &MultiPolygon<f64>,
    vertices: usize,
    strategy: &str,
    cancel: &AtomicBool,
    max_bytes: usize,
    window: Option<[usize; 4]>,
    compute_identity: bool,
    begin: Instant,
) -> Result<Plan> {
    let polygon_area = poly.unsigned_area();
    ensure!(polygon_area.is_finite(), "nonfinite polygon area");
    let (grid_id, identity) = if compute_identity {
        let gid = grid.identity();
        let mut hash = blake3::Hasher::new();
        hash.update(gid.as_bytes());
        hash.update(b"native_grid_planar:v1");
        if window.is_none()
            && let Some(val) = input
        {
            serde_json::to_writer(HasherWrite(&mut hash), val)?;
        }
        (gid, hash.finalize().to_hex().to_string())
    } else {
        (String::new(), String::new())
    };
    let mut plan = Plan {
        grid: grid.clone(),
        grid_id,
        identity,
        spans: vec![],
        cells: vec![],
        selected: 0.,
        polygon_area,
        intersecting: 0,
        strategy: strategy.to_string(),
        validation_ms: begin.elapsed().as_secs_f64() * 1000.,
        compilation_ms: 0.,
    };
    let compile_start = Instant::now();
    let Some(bbox) = poly.bounding_rect() else {
        return Ok(plan);
    };
    let w = window.unwrap_or([0, 0, grid.width, grid.height]);
    let lo = (bbox.min().y.floor().max(0.).min(grid.height as f64) as usize).max(w[1]);
    let hi = (bbox.max().y.ceil().max(0.).min(grid.height as f64) as usize).min(w[3]);
    if window.is_some() && lo >= hi {
        return Ok(plan);
    }
    ensure!(
        (hi - lo)
            .checked_mul(vertices)
            .is_some_and(|n| n <= 500_000_000),
        "geometry work budget exceeded"
    );
    let xmin = (bbox.min().x.floor().max(0.).min(grid.width as f64) as usize).max(w[0]);
    let xmax = (bbox.max().x.ceil().max(0.).min(grid.width as f64) as usize).min(w[2]);
    if window.is_some() && xmin >= xmax {
        return Ok(plan);
    }
    // Fast L1 perimeter upper-bound skips `.hypot()` sqrt calls for >99.99% of polygons:
    // since Euclidean perimeter <= L1 perimeter, if polygon_area >= 1e-4 and
    // polygon_area >= l1_perimeter * 1e-7, then polygon_area >= euclidean_perimeter * 1e-7.
    let needs_precise = if polygon_area <= 0. {
        false
    } else if polygon_area < 1e-4 {
        true
    } else {
        let l1_perim: f64 = poly
            .0
            .iter()
            .flat_map(|p| std::iter::once(p.exterior()).chain(p.interiors().iter()))
            .flat_map(|r| r.lines())
            .map(|e| (e.end.x - e.start.x).abs() + (e.end.y - e.start.y).abs())
            .sum();
        if polygon_area >= l1_perim * 1e-7 {
            false
        } else {
            let perimeter: f64 = poly
                .0
                .iter()
                .flat_map(|p| std::iter::once(p.exterior()).chain(p.interiors().iter()))
                .flat_map(|r| r.lines())
                .map(|e| (e.end.x - e.start.x).hypot(e.end.y - e.start.y))
                .sum();
            polygon_area < perimeter * 1e-7
        }
    };
    if needs_precise {
        // Small support can make a mean ill-conditioned even when f64 area
        // errors are far below the normal absolute coverage tolerance.
        // Expand the rounded bbox by one cell; exact arithmetic decides which
        // cells truly have positive area. Work and memory remain bounded.
        let bounds = [
            xmin.saturating_sub(1).max(w[0]),
            (xmax + 1).min(w[2]),
            lo.saturating_sub(1).max(w[1]),
            (hi + 1).min(w[3]),
        ];
        let owned_fallback;
        let precise_input: &Value = if let Some(val) = input {
            val
        } else if let Some((wkb, src_crs, reproject)) = wkb_fallback {
            let gj = crate::geometry::wkb_bytes_to_geojson(wkb, cancel)?;
            owned_fallback =
                crate::geometry::prepare_geometry(&gj, src_crs, &grid.crs, reproject, cancel)?
                    .0
                    .into_owned();
            &owned_fallback
        } else {
            bail!("missing geometry payload for exact rational small-support fallback");
        };
        let (cells, selected, area) =
            crate::precise::coverage(grid, precise_input, bounds, vertices, max_bytes, cancel)?;
        plan.intersecting = cells.len();
        plan.cells = cells;
        plan.selected = selected;
        plan.polygon_area = area;
        ensure!(
            area > 0. && selected <= area + 1e-8 + area.abs() * 1e-10,
            "exact coverage exceeds polygon area"
        );
        plan.strategy = "exact_rational_small_support".to_owned();
        plan.compilation_ms = compile_start.elapsed().as_secs_f64() * 1000.;
        return Ok(plan);
    }
    if strategy == "direct" {
        ensure!(
            (hi - lo)
                .checked_mul(xmax - xmin)
                .is_some_and(|n| n <= MAX_ENTRIES),
            "direct coverage cell budget exceeded"
        );
    }
    let mut rings: Vec<IndexedRing> = Vec::new();
    for p in &poly.0 {
        rings.push(IndexedRing::new(p.exterior().0.clone(), 1.));
        for r in p.interiors() {
            rings.push(IndexedRing::new(r.0.clone(), -1.));
        }
    }
    let mut edges = Vec::with_capacity(vertices);
    for ir in &rings {
        let signed = ring_signed_area(&ir.ring);
        let factor = if signed < 0. { -ir.sign } else { ir.sign };
        edges.extend(ir.ring.windows(2).map(|e| Edge::new(e[0], e[1], factor)));
    }
    edges.sort_by(|a, b| a.min_y.total_cmp(&b.min_y));
    let mut active: Vec<Edge> = Vec::new();
    let mut next_edge = 0;
    let mut selected = Sum::default();
    let mut xs = Vec::new();
    let mut boundary = Vec::new();
    let mut merged_boundary = Vec::new();
    let mut integral = RowIntegralScratch::default();
    let width_f = grid.width as f64;
    let entry_budget = MAX_ENTRIES.min(max_bytes / 48);
    for row in lo..hi {
        check_cancel(cancel)?;
        // Lazily retain the independent clipper for direct extraction and for
        // near-zero/full or out-of-tolerance integrals. No epsilon discards
        // slivers: ambiguous fractions are recomputed by the original method.
        let mut strips: Option<Vec<(Ring, f64)>> = None;
        boundary.clear();
        merged_boundary.clear();
        xs.clear();
        integral.edges.clear();
        let row_f = row as f64;
        let row_p1_f = (row + 1) as f64;
        let center = row_f + 0.5;
        if strategy == "direct" {
            boundary.push((xmin, xmax));
        } else {
            active.retain(|e| e.max_y >= row_f);
            while next_edge < edges.len() && edges[next_edge].min_y <= row_p1_f {
                let e = edges[next_edge];
                if e.max_y >= row_f {
                    active.push(e);
                }
                next_edge += 1;
            }
            for edge in &active {
                let (a, b) = (edge.a, edge.b);
                if (a.y > center) != (b.y > center) {
                    xs.push(a.x + (center - a.y) * (b.x - a.x) / (b.y - a.y));
                }
                let (low, high, u, v) = if a.y == b.y {
                    (a.y, b.y, a.x, b.x)
                } else {
                    let low = row_f.max(edge.min_y);
                    let high = row_p1_f.min(edge.max_y);
                    let inv_dy = b.y - a.y;
                    let dx = b.x - a.x;
                    (
                        low,
                        high,
                        a.x + (low - a.y) * dx / inv_dy,
                        a.x + (high - a.y) * dx / inv_dy,
                    )
                };
                let e_left = u.min(v);
                let e_right = u.max(v);
                let l = e_left.floor().max(0.).min(width_f) as usize;
                let h = (e_right.floor() + 1.).max(0.).min(width_f) as usize;
                let bl = l.max(xmin);
                let bh = h.min(xmax);
                if bl < bh {
                    boundary.push((bl, bh));
                }
                if a.y != b.y {
                    let dy = (high - low) * if b.y > a.y { edge.factor } else { -edge.factor };
                    if dy != 0. {
                        integral.edges.push(RowEdge {
                            left: e_left,
                            right: e_right,
                            dy,
                        });
                    }
                }
            }
        }
        merge_intervals_into(&mut boundary, &mut merged_boundary);
        if !merged_boundary.is_empty() {
            integral.prepare(Sum::default());
            let boundary_n: usize = merged_boundary.iter().map(|(a, b)| b - a).sum();
            ensure!(
                plan.cells.len() + plan.spans.len() + boundary_n <= entry_budget,
                "coverage plan budget exceeded"
            );
            for &(a, b) in &merged_boundary {
                for col in a..b {
                    if col % 1024 == 0 {
                        check_cancel(cancel)?;
                    }
                    let fast = if strategy == "direct" {
                        f64::NAN
                    } else {
                        integral.fraction_monotonic(col)
                    };
                    let f = if strategy == "direct"
                        || !fast.is_finite()
                        || !(1e-10..=1. - 1e-10).contains(&fast)
                    {
                        let ss = strips.get_or_insert_with(|| {
                            rings
                                .iter()
                                .map(|r| (r.strip_row(row), r.sign))
                                .filter(|(r, _)| !r.is_empty())
                                .collect()
                        });
                        fraction(ss, row, col)?
                    } else {
                        fast
                    };
                    if f > 0. {
                        selected.add(f);
                        plan.intersecting += 1;
                        plan.cells.push(Cell {
                            row,
                            col,
                            fraction: f,
                        });
                    }
                }
            }
        }
        if strategy == "scanline" && !xs.is_empty() {
            if xs.len() > 2 {
                xs.sort_by(f64::total_cmp);
            } else if xs.len() == 2 && xs[0] > xs[1] {
                xs.swap(0, 1);
            }
            ensure!(xs.len() % 2 == 0, "unpaired scanline intersections");
            for pair in xs.chunks_exact(2) {
                let mut a = ((pair[0] - 0.5).ceil().max(0.).min(width_f) as usize).max(xmin);
                let b = ((pair[1] - 0.5).ceil().max(0.).min(width_f) as usize).min(xmax);
                for &(c, d) in &merged_boundary {
                    if d <= a {
                        continue;
                    }
                    if c >= b {
                        break;
                    }
                    if c > a {
                        plan.spans.push(Span {
                            row,
                            start: a,
                            end: c.min(b),
                        });
                    }
                    a = a.max(d);
                    if a >= b {
                        break;
                    }
                }
                if a < b {
                    plan.spans.push(Span {
                        row,
                        start: a,
                        end: b,
                    });
                }
            }
        }
    }
    ensure!(
        plan.cells.len() + plan.spans.len() <= entry_budget,
        "coverage plan budget exceeded"
    );
    for s in &plan.spans {
        selected.add((s.end - s.start) as f64);
        plan.intersecting += s.end - s.start;
    }
    ensure!(
        plan.intersecting <= MAX_CELLS,
        "selected-cell work budget exceeded"
    );
    plan.selected = selected.value();
    ensure!(
        plan.selected <= polygon_area + 1e-8 + polygon_area.abs() * 1e-10,
        "coverage exceeds polygon area"
    );
    plan.compilation_ms = compile_start.elapsed().as_secs_f64() * 1000.;
    Ok(plan)
}

#[cfg(test)]
mod indexed_ring_tests {
    use super::*;

    #[test]
    fn indexed_ring_strip_matches_reference_bit_for_bit() {
        // High-vertex star + concave bays + vertices landing exactly on integer rows.
        let n = 1024usize;
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..n {
            let theta = (i as f64) * std::f64::consts::TAU / (n as f64);
            let r = if i % 2 == 0 {
                80.0 + 17.0 * (5.0 * theta).sin()
            } else {
                35.0 + 11.0 * (7.0 * theta).cos()
            };
            let mut y = 100.0 + r * theta.sin();
            if i % 17 == 0 {
                y = y.round();
            }
            pts.push(Coord {
                x: 100.0 + r * theta.cos(),
                y,
            });
        }
        pts.push(pts[0]);
        let indexed = IndexedRing::new(pts.clone(), 1.0);
        for row in 0..220 {
            let expected = strip(&pts, row);
            let actual = indexed.strip_row(row);
            assert_eq!(actual.len(), expected.len(), "row {row} len mismatch");
            for (k, (a, e)) in actual.iter().zip(&expected).enumerate() {
                assert_eq!(
                    a.x.to_bits(),
                    e.x.to_bits(),
                    "row {row} idx {k} x mismatch: {a:?} vs {e:?}"
                );
                assert_eq!(
                    a.y.to_bits(),
                    e.y.to_bits(),
                    "row {row} idx {k} y mismatch: {a:?} vs {e:?}"
                );
            }
        }
    }

    #[test]
    fn prepared_scanline_window_x_pruning_matches_full_compile() {
        let grid = Grid {
            width: 256,
            height: 256,
            transform: [0.0, 1.0, 0.0, 256.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let n = 512usize;
        let mut outer = Vec::with_capacity(n + 1);
        for i in 0..n {
            let theta = (i as f64) * std::f64::consts::TAU / (n as f64);
            let r = 85.0 + 25.0 * (7.0 * theta).sin() + 10.0 * (13.0 * theta).cos();
            outer.push(vec![128.0 + r * theta.cos(), 128.0 + r * theta.sin()]);
        }
        outer.push(outer[0].clone());
        let mut hole = Vec::with_capacity(65);
        for i in 0..64 {
            let theta = -(i as f64) * std::f64::consts::TAU / 64.0;
            let r = 24.0 + 5.0 * (3.0 * theta).cos();
            hole.push(vec![128.0 + r * theta.cos(), 128.0 + r * theta.sin()]);
        }
        hole.push(hole[0].clone());
        let geom = serde_json::json!({
            "type": "Polygon",
            "coordinates": [outer, hole]
        });
        let cancel = AtomicBool::new(false);
        let full = compile_for_batch(&grid, &geom, "EPSG:3857", &cancel, MAX_BYTES).unwrap();
        let (poly, vertices) = geometry(&geom, &grid, &cancel).unwrap();
        let prepared = PreparedScanline::new(&poly, vertices);

        let mut expected = vec![0.0f64; grid.width * grid.height];
        for s in &full.spans {
            for col in s.start..s.end {
                expected[s.row * grid.width + col] = 1.0;
            }
        }
        for c in &full.cells {
            expected[c.row * grid.width + c.col] = c.fraction;
        }

        let mut actual = vec![0.0f64; grid.width * grid.height];
        for wy in (0..grid.height).step_by(32) {
            for wx in (0..grid.width).step_by(32) {
                let bounds = [
                    wx,
                    wy,
                    (wx + 32).min(grid.width),
                    (wy + 32).min(grid.height),
                ];
                let (spans, cells) = prepared
                    .compile_window_parts(&grid, bounds, &cancel)
                    .unwrap();
                for s in spans {
                    assert!(s.row >= bounds[1] && s.row < bounds[3]);
                    assert!(s.start >= bounds[0] && s.end <= bounds[2] && s.start < s.end);
                    for col in s.start..s.end {
                        actual[s.row * grid.width + col] = 1.0;
                    }
                }
                for c in cells {
                    assert!(c.row >= bounds[1] && c.row < bounds[3]);
                    assert!(c.col >= bounds[0] && c.col < bounds[2]);
                    actual[c.row * grid.width + c.col] = c.fraction;
                }
            }
        }
        for row in 0..grid.height {
            for col in 0..grid.width {
                let a = actual[row * grid.width + col];
                let e = expected[row * grid.width + col];
                assert!(
                    (a - e).abs() <= 1e-12,
                    "X-pruned window mismatch at ({row}, {col}): actual={a} expected={e}"
                );
            }
        }
    }
}
