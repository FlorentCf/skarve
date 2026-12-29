//! Is the area of a zone clear?
//!
//! A point belongs to a zone if the outer ring of a part goes around it and no hole of that part
//! does. Coverage is computed as the area of the outer rings minus the area of the holes. Both
//! agree if no ring goes around a point twice or in the wrong direction, and if outer rings minus
//! holes add up to 1 or, with each part adding 0, to 0. [`Checker::check`] adds up the area where
//! this is not so, in `O(n log n)` for outlines that do not cross.
//!
//! This is less strict than the validity rules of OGC. Parts that share an edge, rings that touch
//! themselves, spikes and repeated points all enclose a clear area and are accepted. So are zones
//! whose parts overlap by less than [`NEGLIGIBLE`] of their area, or by less than rounding the
//! corners can explain: published boundaries often do. [`repair`] resolves all others.
//!
//! The check sweeps a vertical line over the zone from left to right (Bentley and Ottmann, 1979).
//! It keeps the edges that touch the line in order from bottom to top, and for each gap between
//! two of them how often it is enclosed. The order changes only at corners and where neighbors
//! cross. It is always exact: whether a point lies above an edge is decided with adaptive
//! precision, and crossings are fractions of integers.
//!
//! A ring that neither crosses nor touches itself goes around the points inside it once. Other
//! rings are swept a second time, alone.
use crate::{
    model::check_cancel,
    shape::{Ring, Shape, orientation},
};
use anyhow::Result;
use geo::{
    Coord, LineString, MultiPolygon, Polygon,
    algorithm::bool_ops::{BooleanOps, FillRule, OpType},
};
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Float, Signed, ToPrimitive, Zero};
use robust::orient2d;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    mem::size_of,
    sync::atomic::AtomicBool,
};

/// The part of its area that may be unclear before a zone is refused.
pub(crate) const NEGLIGIBLE: f64 = 1e-9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Problem {
    CrossesItself,
    PartsOverlap,
    HoleOutside,
    HolesOverlap,
}

/// A place where the area of a zone is not clear.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fault {
    pub problem: Problem,
    pub at: Coord<f64>,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let what = match self.problem {
            Problem::CrossesItself => "an outline crosses itself",
            Problem::PartsOverlap => "two parts overlap",
            Problem::HoleOutside => "a hole reaches outside its outline",
            Problem::HolesOverlap => "two holes overlap",
        };
        // Seven decimals are about a centimeter in degrees.
        let round = |v: f64| {
            let rounded = (v * 1e7).round() / 1e7;
            if rounded.is_finite() { rounded } else { v }
        };
        let (x, y) = (round(self.at.x), round(self.at.y));
        write!(f, "{what} near ({x}, {y})")
    }
}

/// Twice the signed area of the triangle: positive if `p` lies above the edge from `a` to `b`,
/// where `a` is left of `b` (or below `b` when vertical). The sign is exact.
#[inline]
fn above(a: Coord<f64>, b: Coord<f64>, p: Coord<f64>) -> f64 {
    if a.y == b.y {
        return p.y - a.y;
    }
    if a.x == b.x {
        return a.x - p.x;
    }
    let c = |p: Coord<f64>| robust::Coord { x: p.x, y: p.y };
    orient2d(c(a), c(b), c(p))
}

/// The order in which the sweep meets points: from left to right, then from bottom to top.
#[inline]
fn sweep_order(a: Coord<f64>, b: Coord<f64>) -> Ordering {
    if a.x < b.x {
        Ordering::Less
    } else if a.x > b.x {
        Ordering::Greater
    } else if a.y < b.y {
        Ordering::Less
    } else if a.y > b.y {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

#[derive(Clone, Copy, Debug)]
struct Corner {
    at: Coord<f64>,
    vertex: u32,
    ring: u32,
}

/// An edge that touches the sweep line, and the gap directly above it.
#[derive(Clone, Copy, Debug)]
struct Edge {
    left: Coord<f64>,
    right: Coord<f64>,
    ring: u32,
    /// Change of `enclosed` from below to above this edge: 1 or -1.
    rise: i32,
    /// Outer rings around the gap, minus holes around it.
    enclosed: i32,
    /// Sum of the marks of the parts behind `enclosed`. It is 0 if each part adds nothing.
    marks: u64,
    /// Where on the x axis the gap began.
    since: f64,
}

impl Edge {
    #[inline]
    fn side(&self, p: Coord<f64>) -> f64 {
        above(self.left, self.right, p)
    }

    /// Exact sign of [`Self::side`] when `self.left.x <= p.x <= self.right.x` is known.
    /// Avoids calling `orient2d` whenever `p` matches an endpoint or lies strictly outside the
    /// edge's vertical span.
    #[inline]
    fn side_sign(&self, p: Coord<f64>) -> f64 {
        if self.left.x == self.right.x {
            return self.left.x - p.x;
        }
        if self.left.y == self.right.y {
            return p.y - self.left.y;
        }
        if p == self.left || p == self.right {
            return 0.;
        }
        let (lo_y, hi_y) = if self.left.y < self.right.y {
            (self.left.y, self.right.y)
        } else {
            (self.right.y, self.left.y)
        };
        if p.y > hi_y {
            return 1.;
        }
        if p.y < lo_y {
            return -1.;
        }
        let c = |q: Coord<f64>| robust::Coord { x: q.x, y: q.y };
        orient2d(c(self.left), c(self.right), c(p))
    }

    /// Whether the gap is enclosed by exactly one part or by none.
    #[inline]
    fn is_clear(&self) -> bool {
        self.enclosed == 1 || (self.enclosed == 0 && self.marks == 0)
    }

    /// Whether this edge crosses its upper neighbor further to the right. Their order is right
    /// now, so they cross if it is wrong where the first of them ends.
    #[inline]
    fn crosses(&self, upper: &Edge) -> bool {
        match sweep_order(self.right, upper.right) {
            Ordering::Less => upper.side_sign(self.right) > 0.,
            Ordering::Equal => false,
            Ordering::Greater => self.side_sign(upper.right) < 0.,
        }
    }

    /// Area of the gap below `upper` up to `x`, and a point in the middle of it.
    #[cold]
    fn gap(&self, upper: &Edge, x: f64) -> (f64, Coord<f64>) {
        let slope = |e: &Edge| (e.right.y - e.left.y) / (e.right.x - e.left.x);
        let (a, b) = (slope(self), slope(upper));
        let middle = self.since + (x - self.since) * 0.5;
        // Relative to the ends of the edges, so that large coordinates do not cost precision.
        let height =
            (upper.left.y - self.left.y) + b * (middle - upper.left.x) - a * (middle - self.left.x);
        let area = height.abs() * (x - self.since);
        let at = Coord {
            x: middle,
            y: self.left.y + a * (middle - self.left.x) + height * 0.5,
        };
        // An edge straight up has no gap above it.
        if area > 0. && area.is_finite() {
            (area, at)
        } else {
            (0., self.left)
        }
    }
}

/// A point where edges cross, in units of `2^unit`: `(x / w, y / w)` with `w > 0`.
#[derive(Clone, Debug)]
struct Crossing {
    x: BigInt,
    y: BigInt,
    w: BigInt,
    near: Coord<f64>,
}

fn exact(v: f64, unit: i32) -> BigInt {
    let (mantissa, exponent, sign) = v.integer_decode();
    if mantissa == 0 {
        return BigInt::zero();
    }
    (BigInt::from(mantissa) << (i32::from(exponent) - unit)) * sign
}

/// The largest power of two of which all coordinates are multiples.
fn unit_of(shape: &Shape) -> i32 {
    let exponents = shape.points.iter().flat_map(|p| [p.x, p.y]);
    exponents
        .filter(|v| *v != 0.)
        .map(|v| i32::from(v.integer_decode().1))
        .min()
        .unwrap_or(0)
}

impl Crossing {
    fn new(a: &Edge, b: &Edge, unit: i32) -> Self {
        let point = |p: Coord<f64>| [exact(p.x, unit), exact(p.y, unit)];
        let ([ax, ay], [bx, by]) = (point(a.left), point(b.left));
        let ([ux, uy], [vx, vy]) = (point(a.right), point(b.right));
        let (ux, uy, vx, vy) = (ux - &ax, uy - &ay, vx - &bx, vy - &by);
        let mut w = &ux * &vy - &uy * &vx;
        let mut t = (bx - &ax) * vy - (by - &ay) * vx;
        if w.is_negative() {
            (w, t) = (-w, -t);
        }
        let (x, y) = (ax * &w + ux * &t, ay * &w + uy * &t);
        let near = |v: &BigInt| {
            let v = BigRational::new_raw(v.clone(), w.clone());
            // In two steps, because 2^unit alone can be too small for binary64.
            let half = unit / 2;
            v.to_f64().unwrap_or(f64::NAN) * 2_f64.powi(half) * 2_f64.powi(unit - half)
        };
        let near = Coord {
            x: near(&x),
            y: near(&y),
        };
        Self { x, y, w, near }
    }

    /// Whether this point comes before or after a corner.
    fn compare(&self, p: Coord<f64>, unit: i32) -> Ordering {
        let order = |near: f64, v: &BigInt, p: f64| {
            let gap = near - p;
            if gap.abs() > 4. * f64::EPSILON * p.abs().max(near.abs()) {
                gap.total_cmp(&0.)
            } else {
                v.cmp(&(exact(p, unit) * &self.w))
            }
        };
        order(self.near.x, &self.x, p.x).then_with(|| order(self.near.y, &self.y, p.y))
    }

    /// Whether this point lies above, on or below an edge.
    fn side(&self, e: &Edge, unit: i32) -> Ordering {
        let (dx, dy) = (e.right.x - e.left.x, e.right.y - e.left.y);
        let near = e.side(self.near);
        let doubt = (dx.abs() + dy.abs()) * (self.near.x.abs() + self.near.y.abs());
        if near.abs() > 4. * f64::EPSILON * doubt {
            return near.total_cmp(&0.);
        }
        let [lx, ly] = [exact(e.left.x, unit), exact(e.left.y, unit)];
        let dx = exact(e.right.x, unit) - &lx;
        let dy = exact(e.right.y, unit) - &ly;
        (dx * (&self.y - ly * &self.w)).cmp(&(dy * (&self.x - lx * &self.w)))
    }
}

impl Ord for Crossing {
    fn cmp(&self, other: &Self) -> Ordering {
        let order = |a: f64, b: f64, x: &BigInt, y: &BigInt| {
            if (a - b).abs() > 4. * f64::EPSILON * a.abs().max(b.abs()) {
                a.total_cmp(&b)
            } else {
                (x * &other.w).cmp(&(y * &self.w))
            }
        };
        order(self.near.x, other.near.x, &self.x, &other.x)
            .then_with(|| order(self.near.y, other.near.y, &self.y, &other.y))
    }
}
impl PartialOrd for Crossing {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Crossing {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Crossing {}

/// A number per part whose sums and differences only cancel if the parts do.
fn mark(part: u32) -> u64 {
    let mut z = (u64::from(part) + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// The edges at the sweep line from bottom to top, in chunks so that insertion stays cheap when
/// there are many. No chunk is empty.
#[derive(Default)]
struct Line {
    chunks: Vec<Vec<Edge>>,
    spare: Vec<Vec<Edge>>,
}

type Place = (usize, usize);
const CHUNK: usize = 32;

impl Line {
    fn clear(&mut self) {
        for mut chunk in self.chunks.drain(..) {
            chunk.clear();
            if self.spare.len() < 8 {
                self.spare.push(chunk);
            }
        }
    }

    fn alloc_chunk(&mut self, min_cap: usize) -> Vec<Edge> {
        if let Some(mut buf) = self.spare.pop() {
            buf.clear();
            buf.reserve(min_cap);
            buf
        } else {
            Vec::with_capacity(min_cap.max(CHUNK))
        }
    }

    /// Place of the first edge for which `below` is false.
    #[inline]
    fn find(&self, mut below: impl FnMut(&Edge) -> bool) -> Place {
        match self.chunks.as_slice() {
            [] => (0, 0),
            [only] => (0, only.partition_point(below)),
            chunks => {
                let c =
                    chunks.partition_point(|chunk| below(chunk.last().expect("no chunk is empty")));
                match chunks.get(c) {
                    Some(chunk) => (c, chunk.partition_point(below)),
                    None => (c, 0),
                }
            }
        }
    }

    #[inline]
    fn get(&self, (c, i): Place) -> Option<&Edge> {
        self.chunks.get(c)?.get(i)
    }

    #[inline]
    fn next(&self, (c, i): Place) -> Place {
        if i + 1 < self.chunks[c].len() {
            (c, i + 1)
        } else {
            (c + 1, 0)
        }
    }

    #[inline]
    fn before(&self, (c, i): Place) -> Option<Place> {
        if i > 0 {
            Some((c, i - 1))
        } else {
            let c = c.checked_sub(1)?;
            Some((c, self.chunks[c].len() - 1))
        }
    }

    /// Replace the `old` edges from `at` on by `new`.
    fn replace(&mut self, (mut c, mut i): Place, mut old: usize, new: &[Edge]) {
        if self.chunks.get(c).is_some_and(|k| i + old <= k.len()) {
            if old == new.len() {
                self.chunks[c][i..i + old].copy_from_slice(new);
                return;
            }
            if !new.is_empty() || old < self.chunks[c].len() {
                self.chunks[c].splice(i..i + old, new.iter().copied());
                while self.chunks[c].len() > CHUNK {
                    let half = self.chunks[c].len() / 2;
                    let split = half.min(CHUNK);
                    let mut rest = self.alloc_chunk(self.chunks[c].len() - split);
                    rest.extend_from_slice(&self.chunks[c][split..]);
                    self.chunks[c].truncate(split);
                    c += 1;
                    self.chunks.insert(c, rest);
                }
                return;
            }
        }
        while old > 0 {
            if i == self.chunks[c].len() {
                (c, i) = (c + 1, 0);
            }
            let chunk = &mut self.chunks[c];
            let n = old.min(chunk.len() - i);
            chunk.drain(i..i + n);
            old -= n;
            if chunk.is_empty() {
                let mut empty = self.chunks.remove(c);
                empty.clear();
                if self.spare.len() < 8 {
                    self.spare.push(empty);
                }
                i = 0;
            }
        }
        if new.is_empty() {
            return;
        }
        if c == self.chunks.len() {
            match self.chunks.last() {
                Some(last) => (c, i) = (c - 1, last.len()),
                None => {
                    let buf = self.alloc_chunk(new.len());
                    self.chunks.push(buf);
                }
            }
        }
        self.chunks[c].splice(i..i, new.iter().copied());
        // One corner can start more edges than a chunk should hold.
        while self.chunks[c].len() > CHUNK {
            let half = self.chunks[c].len() / 2;
            let split = half.min(CHUNK);
            let mut rest = self.alloc_chunk(self.chunks[c].len() - split);
            rest.extend_from_slice(&self.chunks[c][split..]);
            self.chunks[c].truncate(split);
            c += 1;
            self.chunks.insert(c, rest);
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct MonoChain {
    start_k: usize,
    len: usize,
    forward: bool,
    left_v: Coord<f64>,
    right_v: Coord<f64>,
    min_y: f64,
    max_y: f64,
}

/// One vertical edge of a strictly alternating orthogonal polygon, carrying both of its adjacent
/// horizontal endpoints (H-end / H-start and rise sign). Each vertical edge covers two vertices,
/// cutting sorted sweep events by 3x (`N/2` instead of `1.5N`) and eliminating separate vertex
/// duplicate tracking.
#[derive(Clone, Copy, Debug)]
struct OrthoV {
    x: f64,
    y0: f64,
    y1: f64,
    ring: u32,
    /// Bit 0: bot H-edge ends at `x`; bit 1: bot H-edge rise is `+1`;
    /// bit 2: top H-edge ends at `x`; bit 3: top H-edge rise is `+1`.
    flags: u32,
}

impl OrthoV {
    #[inline(always)]
    fn bot_end(self) -> bool {
        self.flags & 1 != 0
    }
    #[inline(always)]
    fn bot_rise(self) -> i32 {
        if self.flags & 2 != 0 { 1 } else { -1 }
    }
    #[inline(always)]
    fn top_end(self) -> bool {
        self.flags & 4 != 0
    }
    #[inline(always)]
    fn top_rise(self) -> i32 {
        if self.flags & 8 != 0 { 1 } else { -1 }
    }
}

#[derive(Clone, Copy, Debug)]
struct OrthoActive {
    y: f64,
    ring: u32,
    rise: i32,
    mark: u64,
}

/// Checks zones one after the other, reusing its memory.
#[derive(Default)]
pub(crate) struct Checker {
    corners: Vec<Corner>,
    /// For each ring what it adds to `enclosed` where it goes around a point, and its mark.
    rings: Vec<(i32, u64)>,
    line: Line,
    crossings: BTreeSet<Crossing>,
    unit: Option<i32>,
    /// Edges through the current point, and rings with a corner there.
    group: Vec<Edge>,
    visits: Vec<u32>,
    /// Rings that touch or cross themselves.
    touching: Vec<u32>,
    /// Area that is not clear so far, the shape's area, and the lazily computed allowance.
    unclear: f64,
    area: f64,
    limit: Option<f64>,
    /// Reusable scratch for [`Checker::is_simple_by_chains`].
    chains: Vec<MonoChain>,
    chain_order: Vec<usize>,
    chain_active: Vec<usize>,
    /// Reusable scratch for [`Checker::is_clear_orthogonal`].
    ortho_vs: Vec<OrthoV>,
    ortho_active: Vec<OrthoActive>,
}

/// Returns `true` if segments `[a0, a1]` and `[b0, b1]` share any point (crossing, touch, or
/// collinear overlap), where `a0 < a1` and `b0 < b1` in `sweep_order`.
#[inline]
fn segments_intersect_or_touch(
    a0: Coord<f64>,
    a1: Coord<f64>,
    b0: Coord<f64>,
    b1: Coord<f64>,
) -> bool {
    if a1.x < b0.x || b1.x < a0.x {
        return false;
    }
    let (a_lo_y, a_hi_y) = if a0.y < a1.y {
        (a0.y, a1.y)
    } else {
        (a1.y, a0.y)
    };
    let (b_lo_y, b_hi_y) = if b0.y < b1.y {
        (b0.y, b1.y)
    } else {
        (b1.y, b0.y)
    };
    if a_hi_y < b_lo_y || b_hi_y < a_lo_y {
        return false;
    }
    let c = |p: Coord<f64>| robust::Coord { x: p.x, y: p.y };
    let o1 = orient2d(c(a0), c(a1), c(b0));
    let o2 = orient2d(c(a0), c(a1), c(b1));
    if (o1 > 0.0 && o2 > 0.0) || (o1 < 0.0 && o2 < 0.0) {
        return false;
    }
    let o3 = orient2d(c(b0), c(b1), c(a0));
    let o4 = orient2d(c(b0), c(b1), c(a1));
    if (o3 > 0.0 && o4 > 0.0) || (o3 < 0.0 && o4 < 0.0) {
        return false;
    }
    true
}

/// Exact O(n) certificate for a single strictly convex simple ring (winding ±1, zero crossings or
/// self-touches): every corner turns strictly in the same direction (`orient2d != 0`) AND the
/// cycle has exactly 2 `sweep_order` direction reversals (which rules out multi-winding stars).
fn is_strictly_convex_simple_ring(pts: &[Coord<f64>], cancel: &AtomicBool) -> Result<bool> {
    if pts.len() < 4 || pts[0] != *pts.last().unwrap() {
        return Ok(false);
    }
    let m = pts.len() - 1;
    let c = |p: Coord<f64>| robust::Coord { x: p.x, y: p.y };
    let mut sign = 0.0_f64;
    let mut reversals = 0u32;
    let mut prev_dir = sweep_order(pts[m - 1], pts[0]);
    if prev_dir == Ordering::Equal {
        return Ok(false);
    }
    for i in 0..m {
        if i & 4095 == 0 {
            check_cancel(cancel)?;
        }
        let prev = pts[if i == 0 { m - 1 } else { i - 1 }];
        let cur = pts[i];
        let next = pts[i + 1];
        let dir = sweep_order(cur, next);
        if dir == Ordering::Equal {
            return Ok(false);
        }
        if dir != prev_dir {
            reversals += 1;
            if reversals > 2 {
                return Ok(false);
            }
            prev_dir = dir;
        }
        let turn = orient2d(c(prev), c(cur), c(next));
        if turn == 0.0 || !turn.is_finite() {
            return Ok(false);
        }
        if sign == 0.0 {
            sign = turn;
        } else if (turn > 0.0) != (sign > 0.0) {
            return Ok(false);
        }
    }
    Ok(reversals == 2)
}

#[cfg(test)]
fn is_strictly_convex_simple(shape: &Shape, cancel: &AtomicBool) -> Result<bool> {
    if shape.rings.len() != 1 || shape.rings[0].hole {
        return Ok(false);
    }
    is_strictly_convex_simple_ring(shape.ring(&shape.rings[0]), cancel)
}

impl Checker {
    /// Memory for a zone with this many points: corners and edges at the sweep line.
    pub fn bytes(points: usize) -> usize {
        points.saturating_mul(size_of::<Corner>() + size_of::<Edge>())
    }

    /// Exact monotone-chain Jordan curve certificate for any simple single ring.
    ///
    /// Decomposes the ring into maximal strictly `sweep_order`-monotone chains (`K` chains), checks
    /// non-collinearity at all `K` chain junctions, and sweeps only the `K` chains with two-pointer
    /// overlap checks + y-bbox filtering. Whenever any crossing, self-touch, collinear foldback,
    /// repeated vertex, or excessive chain overlap occurs, returns `Ok(false)` so the full
    /// Bentley-Ottmann sweep handles it with bit-identical fault/tolerance semantics.
    fn is_simple_ring_by_chains(
        &mut self,
        pts: &[Coord<f64>],
        cancel: &AtomicBool,
    ) -> Result<bool> {
        const MAX_CHAINS: usize = 4096;
        const MAX_ACTIVE_CHAINS: usize = 64;
        if pts.len() < 4 || pts[0] != *pts.last().unwrap() {
            return Ok(false);
        }
        let m = pts.len() - 1;
        // Find a junction vertex where the sweep_order edge direction reverses.
        let last_ord = sweep_order(pts[m - 1], pts[0]);
        if last_ord == Ordering::Equal {
            return Ok(false);
        }
        let mut prev_fwd = last_ord.is_lt();
        let mut start_v = None;
        for i in 0..m {
            let ord = sweep_order(pts[i], pts[i + 1]);
            if ord == Ordering::Equal {
                return Ok(false);
            }
            let fwd = ord.is_lt();
            if fwd != prev_fwd {
                start_v = Some(i);
                break;
            }
            prev_fwd = fwd;
        }
        let Some(start_v) = start_v else {
            return Ok(false);
        };

        let v_at = |step: usize| -> Coord<f64> {
            let idx = start_v + step;
            pts[if idx < m { idx } else { idx - m }]
        };
        let chain_edge = |c: &MonoChain, j: usize| -> (Coord<f64>, Coord<f64>) {
            if c.forward {
                (v_at(c.start_k + j), v_at(c.start_k + j + 1))
            } else {
                (v_at(c.start_k + c.len - j), v_at(c.start_k + c.len - j - 1))
            }
        };

        self.chains.clear();
        let mut cur_start = 0usize;
        let first_ord = sweep_order(v_at(0), v_at(1));
        if first_ord == Ordering::Equal {
            return Ok(false);
        }
        let mut cur_fwd = first_ord.is_lt();
        let p0 = v_at(0);
        let p1 = v_at(1);
        let mut min_y = p0.y.min(p1.y);
        let mut max_y = p0.y.max(p1.y);

        for k in 1..m {
            if k & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let a = v_at(k);
            let b = v_at(k + 1);
            let ord = sweep_order(a, b);
            if ord == Ordering::Equal {
                return Ok(false);
            }
            let fwd = ord.is_lt();
            if fwd != cur_fwd {
                let len = k - cur_start;
                let (left_v, right_v) = if cur_fwd {
                    (v_at(cur_start), a)
                } else {
                    (a, v_at(cur_start))
                };
                self.chains.push(MonoChain {
                    start_k: cur_start,
                    len,
                    forward: cur_fwd,
                    left_v,
                    right_v,
                    min_y,
                    max_y,
                });
                if self.chains.len() >= MAX_CHAINS {
                    return Ok(false);
                }
                cur_start = k;
                cur_fwd = fwd;
                min_y = a.y.min(b.y);
                max_y = a.y.max(b.y);
            } else {
                min_y = min_y.min(b.y);
                max_y = max_y.max(b.y);
            }
        }
        let len = m - cur_start;
        let end_v = v_at(0);
        let (left_v, right_v) = if cur_fwd {
            (v_at(cur_start), end_v)
        } else {
            (end_v, v_at(cur_start))
        };
        self.chains.push(MonoChain {
            start_k: cur_start,
            len,
            forward: cur_fwd,
            left_v,
            right_v,
            min_y,
            max_y,
        });

        let num_chains = self.chains.len();
        if num_chains < 2 || num_chains > MAX_CHAINS {
            return Ok(false);
        }

        // Check that adjacent chains do not fold back collinearly at their shared junction vertex.
        let rc = |p: Coord<f64>| robust::Coord { x: p.x, y: p.y };
        for i in 0..num_chains {
            let ci = self.chains[i];
            let next = self.chains[if i + 1 < num_chains { i + 1 } else { 0 }];
            let (v, u1, u2) = if ci.forward {
                let (a0, a1) = chain_edge(&ci, ci.len - 1);
                let (b0, _) = chain_edge(&next, next.len - 1);
                (a1, a0, b0)
            } else {
                let (a0, a1) = chain_edge(&ci, 0);
                let (_, b1) = chain_edge(&next, 0);
                (a0, a1, b1)
            };
            let turn = orient2d(rc(v), rc(u1), rc(u2));
            if turn == 0.0 || !turn.is_finite() {
                return Ok(false);
            }
        }

        self.chain_order.clear();
        self.chain_order.extend(0..num_chains);
        self.chain_order
            .sort_unstable_by(|&i, &j| sweep_order(self.chains[i].left_v, self.chains[j].left_v));

        self.chain_active.clear();
        let mut budget = m.saturating_mul(16).max(64);

        for idx in 0..num_chains {
            let ci_idx = self.chain_order[idx];
            let ca = self.chains[ci_idx];
            self.chain_active
                .retain(|&cj_idx| sweep_order(self.chains[cj_idx].right_v, ca.left_v).is_ge());
            if self.chain_active.len() >= MAX_ACTIVE_CHAINS {
                return Ok(false);
            }

            for &cj_idx in &self.chain_active {
                if budget == 0 {
                    return Ok(false);
                }
                budget -= 1;
                let cb = self.chains[cj_idx];
                if ca.max_y < cb.min_y || cb.max_y < ca.min_y {
                    continue;
                }
                let mut share_left = false;
                let mut share_right = false;
                if (ci_idx + 1) % num_chains == cj_idx {
                    if ca.forward {
                        share_right = true;
                    } else {
                        share_left = true;
                    }
                }
                if (cj_idx + 1) % num_chains == ci_idx {
                    if cb.forward {
                        share_right = true;
                    } else {
                        share_left = true;
                    }
                }

                // Binary search the first edge of `cb` reaching `ca.left_v` in `sweep_order`.
                let (mut lo, mut hi) = (0usize, cb.len);
                while lo < hi {
                    let mid = (lo + hi) / 2;
                    if sweep_order(chain_edge(&cb, mid).1, ca.left_v).is_lt() {
                        lo = mid + 1;
                    } else {
                        hi = mid;
                    }
                }
                let (mut ia, mut ib) = (0usize, lo);
                while ia < ca.len && ib < cb.len {
                    if budget == 0 {
                        return Ok(false);
                    }
                    budget -= 1;
                    if budget & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let (a0, a1) = chain_edge(&ca, ia);
                    let (b0, b1) = chain_edge(&cb, ib);
                    if sweep_order(ca.right_v, b0).is_lt() || sweep_order(cb.right_v, a0).is_lt() {
                        break;
                    }
                    let skip_junction = (share_left && ia == 0 && ib == 0)
                        || (share_right && ia + 1 == ca.len && ib + 1 == cb.len);
                    if !skip_junction
                        && sweep_order(a0, b1).is_le()
                        && sweep_order(b0, a1).is_le()
                        && segments_intersect_or_touch(a0, a1, b0, b1)
                    {
                        return Ok(false);
                    }
                    if sweep_order(a1, b1).is_le() {
                        ia += 1;
                    } else {
                        ib += 1;
                    }
                }
            }
            self.chain_active.push(ci_idx);
        }
        Ok(true)
    }

    /// Exact fast certificate for a single simple outer ring or a MultiPolygon of pairwise
    /// bbox-disjoint simple outer rings.
    fn is_simple_by_chains(&mut self, shape: &Shape, cancel: &AtomicBool) -> Result<bool> {
        const MAX_DISJOINT_RINGS: usize = 64;
        if shape.rings.is_empty()
            || shape.rings.len() > MAX_DISJOINT_RINGS
            || shape.rings.iter().any(|r| r.hole)
        {
            return Ok(false);
        }
        if shape.rings.len() == 1 {
            let pts = shape.ring(&shape.rings[0]);
            return Ok(is_strictly_convex_simple_ring(pts, cancel)?
                || self.is_simple_ring_by_chains(pts, cancel)?);
        }
        // Check that all outer-ring bounding boxes are strictly pairwise disjoint.
        let mut boxes = [[0.0_f64; 4]; MAX_DISJOINT_RINGS];
        let count = shape.rings.len();
        for (slot, ring) in boxes[..count].iter_mut().zip(&shape.rings) {
            let pts = shape.ring(ring);
            if pts.len() < 4 {
                return Ok(false);
            }
            let (mut min_x, mut min_y, mut max_x, mut max_y) =
                (pts[0].x, pts[0].y, pts[0].x, pts[0].y);
            for p in &pts[1..] {
                min_x = min_x.min(p.x);
                min_y = min_y.min(p.y);
                max_x = max_x.max(p.x);
                max_y = max_y.max(p.y);
            }
            *slot = [min_x, min_y, max_x, max_y];
        }
        boxes[..count].sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
        for i in 0..count {
            let a = boxes[i];
            for b in &boxes[i + 1..count] {
                if b[0] > a[2] {
                    break;
                }
                if a[1] <= b[3] && b[1] <= a[3] {
                    return Ok(false);
                }
            }
        }
        for ring in &shape.rings {
            let pts = shape.ring(ring);
            if !is_strictly_convex_simple_ring(pts, cancel)?
                && !self.is_simple_ring_by_chains(pts, cancel)?
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Exact fast certificate for strictly alternating axis-aligned (orthogonal) shapes, including
    /// polygons with holes and MultiPolygons (such as polygonized raster regions).
    ///
    /// Because every corner of a strictly alternating orthogonal ring uses one horizontal ray and
    /// one vertical ray, no crossings, edge overlaps, or same-ring vertex self-touches can escape
    /// a single horizontal/vertical x-sweep, and every ring's winding orientation is determined
    /// without floating-point arithmetic from its lexicographically minimum `(y, x)` corner.
    /// Any non-orthogonal edge, overlap, crossing, self-touch, or unclear slab returns `Ok(false)`
    /// so the general Bentley-Ottmann sweep handles it with identical fault and tolerance rules.
    fn is_clear_orthogonal(&mut self, shape: &Shape, cancel: &AtomicBool) -> Result<bool> {
        const MAX_ORTHO_ACTIVE: usize = 256;
        if shape.rings.is_empty() {
            return Ok(false);
        }
        // Quick rejection on the very first edge before clearing/reserving scratch so slanted
        // polygons pay only two floating-point comparisons.
        let first_pts = shape.ring(&shape.rings[0]);
        if first_pts.len() < 5
            || (first_pts[0].x != first_pts[1].x && first_pts[0].y != first_pts[1].y)
        {
            return Ok(false);
        }

        self.ortho_vs.clear();
        self.ortho_active.clear();
        self.ortho_vs.reserve(shape.points.len() / 2 + 1);

        let single_outer = shape.rings.len() == 1 && !shape.rings[0].hole;
        let mut steps = 0usize;

        if single_outer {
            let pts = first_pts;
            if pts[0] != *pts.last().unwrap() {
                return Ok(false);
            }
            let m = pts.len() - 1;
            if m & 1 != 0 {
                return Ok(false);
            }
            let first_horiz = pts[0].y == pts[1].y;
            let first_v = usize::from(first_horiz);
            let mut i = first_v;
            while i < m {
                steps += 1;
                if steps & 4095 == 0 {
                    check_cancel(cancel)?;
                }
                let a = pts[i];
                let b = pts[i + 1];
                let prev = pts[if i == 0 { m - 1 } else { i - 1 }];
                let next_x = pts[if i + 1 == m { 1 } else { i + 2 }].x;
                // Validate this vertical edge (a -> b) AND its preceding horizontal edge (prev -> a).
                if !a.x.is_finite()
                    || !a.y.is_finite()
                    || !b.y.is_finite()
                    || a.x != b.x
                    || a.y == b.y
                    || prev.y != a.y
                    || prev.x == a.x
                {
                    return Ok(false);
                }
                let a_end = prev.x < a.x;
                let b_end = next_x < b.x;
                let x = a.x + 0.0;
                let (y0, y1, flags) = if a.y < b.y {
                    (
                        a.y + 0.0,
                        b.y + 0.0,
                        u32::from(a_end) | (u32::from(b_end) << 2),
                    )
                } else {
                    (
                        b.y + 0.0,
                        a.y + 0.0,
                        u32::from(b_end) | (u32::from(a_end) << 2),
                    )
                };
                self.ortho_vs.push(OrthoV {
                    x,
                    y0,
                    y1,
                    ring: 0,
                    flags,
                });
                i += 2;
            }
        } else {
            for (ring_idx, ring) in shape.rings.iter().enumerate() {
                let pts = shape.ring(ring);
                if pts.len() < 5 || pts[0] != *pts.last().unwrap() {
                    return Ok(false);
                }
                let m = pts.len() - 1;
                if m & 1 != 0 {
                    return Ok(false);
                }
                let first_horiz = pts[0].y == pts[1].y;
                let first_v = usize::from(first_horiz);
                let mut min_idx = 0usize;
                let mut min_p = pts[0];
                if !min_p.x.is_finite() || !min_p.y.is_finite() {
                    return Ok(false);
                }
                let mut i = first_v;
                while i < m {
                    steps += 1;
                    if steps & 4095 == 0 {
                        check_cancel(cancel)?;
                    }
                    let a = pts[i];
                    let b = pts[i + 1];
                    let prev = pts[if i == 0 { m - 1 } else { i - 1 }];
                    if !a.x.is_finite()
                        || !a.y.is_finite()
                        || !b.y.is_finite()
                        || a.x != b.x
                        || a.y == b.y
                        || prev.y != a.y
                        || prev.x == a.x
                    {
                        return Ok(false);
                    }
                    if a.y < min_p.y || (a.y == min_p.y && a.x < min_p.x) {
                        min_idx = i;
                        min_p = a;
                    }
                    if i + 1 < m && (b.y < min_p.y || (b.y == min_p.y && b.x < min_p.x)) {
                        min_idx = i + 1;
                        min_p = b;
                    }
                    i += 2;
                }
                let prev = pts[if min_idx == 0 { m - 1 } else { min_idx - 1 }];
                let next = pts[min_idx + 1];
                let ccw_sign = if next.y == min_p.y
                    && next.x > min_p.x
                    && prev.x == min_p.x
                    && prev.y > min_p.y
                {
                    1_i8
                } else if prev.y == min_p.y
                    && prev.x > min_p.x
                    && next.x == min_p.x
                    && next.y > min_p.y
                {
                    -1_i8
                } else {
                    return Ok(false);
                };
                let ring_pos = (ccw_sign < 0) == ring.hole;
                let r_u32 = ring_idx as u32;
                let mut i = first_v;
                while i < m {
                    let a = pts[i];
                    let b = pts[i + 1];
                    let prev_x = pts[if i == 0 { m - 1 } else { i - 1 }].x;
                    let next_x = pts[if i + 1 == m { 1 } else { i + 2 }].x;
                    let a_end = prev_x < a.x;
                    let a_pos = ring_pos == a_end;
                    let b_end = next_x < b.x;
                    let b_pos = ring_pos != b_end;
                    let x = a.x + 0.0;
                    let (y0, y1, flags) = if a.y < b.y {
                        (
                            a.y + 0.0,
                            b.y + 0.0,
                            u32::from(a_end)
                                | (u32::from(a_pos) << 1)
                                | (u32::from(b_end) << 2)
                                | (u32::from(b_pos) << 3),
                        )
                    } else {
                        (
                            b.y + 0.0,
                            a.y + 0.0,
                            u32::from(b_end)
                                | (u32::from(b_pos) << 1)
                                | (u32::from(a_end) << 2)
                                | (u32::from(a_pos) << 3),
                        )
                    };
                    self.ortho_vs.push(OrthoV {
                        x,
                        y0,
                        y1,
                        ring: r_u32,
                        flags,
                    });
                    i += 2;
                }
            }
        }

        #[inline(always)]
        fn cmp_finite(a: f64, b: f64) -> Ordering {
            if a < b {
                Ordering::Less
            } else if a > b {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }

        self.ortho_vs.sort_unstable_by(|a, b| {
            if a.x < b.x {
                Ordering::Less
            } else if a.x > b.x {
                Ordering::Greater
            } else if a.y0 < b.y0 {
                Ordering::Less
            } else if a.y0 > b.y0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });

        let n = self.ortho_vs.len();
        let mut i = 0usize;
        let mut sweep_steps = 0usize;
        while i < n {
            sweep_steps += 1;
            if sweep_steps & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let cur_x = self.ortho_vs[i].x;
            let group_start = i;
            i += 1;
            while i < n && self.ortho_vs[i].x == cur_x {
                i += 1;
            }
            let group_end = i;

            // Phase 0: remove all horizontal edges ending at cur_x.
            for idx in group_start..group_end {
                let v = self.ortho_vs[idx];
                if v.bot_end() {
                    let Ok(pos) = self
                        .ortho_active
                        .binary_search_by(|h| cmp_finite(h.y, v.y0))
                    else {
                        return Ok(false);
                    };
                    if !single_outer {
                        let act = self.ortho_active[pos];
                        if act.ring != v.ring || act.rise != v.bot_rise() {
                            return Ok(false);
                        }
                    }
                    self.ortho_active.remove(pos);
                }
                if v.top_end() {
                    let Ok(pos) = self
                        .ortho_active
                        .binary_search_by(|h| cmp_finite(h.y, v.y1))
                    else {
                        return Ok(false);
                    };
                    if !single_outer {
                        let act = self.ortho_active[pos];
                        if act.ring != v.ring || act.rise != v.top_rise() {
                            return Ok(false);
                        }
                    }
                    self.ortho_active.remove(pos);
                }
            }

            // Phase 1: verify vertical edges at cur_x neither overlap, touch the same ring at a
            // vertex, nor intersect/T-touch any strictly active horizontal edge (left_x < cur_x < right_x).
            let mut prev_y1 = f64::NEG_INFINITY;
            let mut prev_ring = u32::MAX;
            for idx in group_start..group_end {
                let v = self.ortho_vs[idx];
                if idx > group_start && (prev_y1 > v.y0 || (prev_y1 == v.y0 && prev_ring == v.ring))
                {
                    return Ok(false);
                }
                let pos = self.ortho_active.partition_point(|h| h.y < v.y0);
                if self.ortho_active.get(pos).is_some_and(|h| h.y <= v.y1) {
                    return Ok(false);
                }
                prev_y1 = v.y1;
                prev_ring = v.ring;
            }

            // Phase 2: insert all horizontal edges starting at cur_x, rejecting any collinear overlap.
            for idx in group_start..group_end {
                let v = self.ortho_vs[idx];
                let part_mark = if single_outer {
                    0
                } else {
                    mark(shape.rings[v.ring as usize].part)
                };
                if !v.bot_end() {
                    match self
                        .ortho_active
                        .binary_search_by(|h| cmp_finite(h.y, v.y0))
                    {
                        Ok(_) => return Ok(false),
                        Err(pos) => {
                            if self.ortho_active.len() >= MAX_ORTHO_ACTIVE {
                                return Ok(false);
                            }
                            self.ortho_active.insert(
                                pos,
                                OrthoActive {
                                    y: v.y0,
                                    ring: v.ring,
                                    rise: v.bot_rise(),
                                    mark: part_mark,
                                },
                            );
                        }
                    }
                }
                if !v.top_end() {
                    match self
                        .ortho_active
                        .binary_search_by(|h| cmp_finite(h.y, v.y1))
                    {
                        Ok(_) => return Ok(false),
                        Err(pos) => {
                            if self.ortho_active.len() >= MAX_ORTHO_ACTIVE {
                                return Ok(false);
                            }
                            self.ortho_active.insert(
                                pos,
                                OrthoActive {
                                    y: v.y1,
                                    ring: v.ring,
                                    rise: v.top_rise(),
                                    mark: part_mark,
                                },
                            );
                        }
                    }
                }
            }

            // Phase 3: for multi-ring shapes (holes / MultiPolygons), verify every vertical slab
            // has clear enclosure. A single simple outer ring is already certified by Jordan's theorem.
            if !single_outer {
                let mut enclosed = 0_i32;
                let mut marks = 0_u64;
                let active_len = self.ortho_active.len();
                for (idx, h) in self.ortho_active.iter().enumerate() {
                    enclosed += h.rise;
                    marks = if h.rise > 0 {
                        marks.wrapping_add(h.mark)
                    } else {
                        marks.wrapping_sub(h.mark)
                    };
                    if idx + 1 < active_len && !(enclosed == 1 || (enclosed == 0 && marks == 0)) {
                        return Ok(false);
                    }
                }
                if enclosed != 0 || marks != 0 {
                    return Ok(false);
                }
            }
        }

        Ok(self.ortho_active.is_empty())
    }

    /// Find out whether the area is clear, except for a part that does not matter.
    pub fn check(&mut self, shape: &Shape, cancel: &AtomicBool) -> Result<Result<(), Fault>> {
        if self.is_clear_orthogonal(shape, cancel)? || self.is_simple_by_chains(shape, cancel)? {
            return Ok(Ok(()));
        }
        let area = self.start(shape, cancel)?;
        self.area = area;
        self.limit = None;
        if let Some(fault) = self.sweep(shape, cancel)? {
            return Ok(Err(fault));
        }
        if shape.rings.len() > 1 && !self.touching.is_empty() {
            let mut rings = std::mem::take(&mut self.touching);
            rings.sort_unstable();
            rings.dedup();
            let mut alone = Shape::default();
            for ring in rings {
                alone.clear();
                let points = shape.ring(&shape.rings[ring as usize]);
                alone.push_ring(points.iter().copied(), 0, false);
                self.start(&alone, cancel)?;
                if let Some(fault) = self.sweep(&alone, cancel)? {
                    return Ok(Err(fault));
                }
            }
        }
        Ok(Ok(()))
    }

    /// Prepare a sweep. Returns the area of the outer rings minus that of the holes.
    fn start(&mut self, shape: &Shape, cancel: &AtomicBool) -> Result<f64> {
        check_cancel(cancel)?;
        self.rings.clear();
        self.corners.clear();
        self.line.clear();
        self.crossings.clear();
        self.unit = None;
        self.touching.clear();
        self.unclear = 0.;
        let mut area = 0.;
        for (index, ring) in shape.rings.iter().enumerate() {
            let points = shape.ring(ring);
            // A ring that encloses nothing in total may still cross itself. Any sign shows that.
            let (sign, size) = orientation(points, cancel)?;
            area += if ring.hole { -size } else { size };
            let sign = if (sign < 0) != ring.hole { -1 } else { 1 };
            self.rings.push((sign, mark(ring.part)));
            let corners = (ring.start..ring.end - 1).map(|vertex| Corner {
                at: shape.points[vertex],
                vertex: vertex as u32,
                ring: index as u32,
            });
            self.corners.extend(corners);
        }
        self.corners
            .sort_unstable_by(|a, b| sweep_order(a.at, b.at));
        Ok(area)
    }

    /// Move the sweep line over the zone until too much of the area is not clear.
    fn sweep(&mut self, shape: &Shape, cancel: &AtomicBool) -> Result<Option<Fault>> {
        let mut next = 0;
        let mut steps = 0_usize;
        loop {
            steps += 1;
            if steps % 1024 == 0 {
                check_cancel(cancel)?;
            }
            let corner = self.corners.get(next).map(|c| c.at);
            let mut first = Ordering::Greater;
            if let Some(crossing) = self.crossings.first() {
                let unit = self.unit.expect("known since the first crossing");
                first = corner.map_or(Ordering::Less, |at| crossing.compare(at, unit));
            }
            let stuck = if first.is_lt() {
                let crossing = self.crossings.pop_first().expect("there is one");
                self.pass_crossing(shape, &crossing)
            } else if let Some(at) = corner {
                if first.is_eq() {
                    self.crossings.pop_first();
                }
                self.pass_corner(shape, at, &mut next)
            } else {
                return Ok(None);
            };
            if let Some((place, at)) = stuck {
                let problem = self.name_problem(shape, place);
                return Ok(Some(Fault { problem, at }));
            }
        }
    }

    /// Move the line over a corner: remove edges that end there and add those that start there.
    fn pass_corner(
        &mut self,
        shape: &Shape,
        at: Coord<f64>,
        next: &mut usize,
    ) -> Option<(Place, Coord<f64>)> {
        let place = self.line.find(|e| e.side_sign(at) > 0.);
        let old = self.take_group(place, |e| e.side_sign(at) == 0.);
        let stuck = self.close_gaps(shape, place, old, at.x);
        if stuck.is_some() {
            return stuck;
        }
        self.group.retain(|e| e.right != at);
        self.visits.clear();
        self.visits.extend(self.group.iter().map(|e| e.ring));
        while let Some(corner) = self.corners.get(*next).filter(|c| c.at == at) {
            let ring = &shape.rings[corner.ring as usize];
            let vertex = corner.vertex as usize;
            // The first and last points of a ring are the same corner.
            let previous = if vertex == ring.start {
                ring.end - 2
            } else {
                vertex - 1
            };
            // A repeated point is one corner.
            if shape.points[previous] != at {
                self.visits.push(corner.ring);
            }
            let sign = self.rings[corner.ring as usize].0;
            for (other, rise) in [(previous, -sign), (vertex + 1, sign)] {
                let right = shape.points[other];
                if sweep_order(at, right).is_lt() {
                    self.group.push(Edge {
                        left: at,
                        right,
                        ring: corner.ring,
                        rise,
                        enclosed: 0,
                        marks: 0,
                        since: at.x,
                    });
                }
            }
            *next += 1;
        }
        if self.group.len() > 1 {
            self.group.sort_unstable_by(|a, b| {
                let side = above(at, a.right, b.right);
                if side > 0. {
                    Ordering::Less
                } else if side < 0. {
                    Ordering::Greater
                } else {
                    Ordering::Equal
                }
            });
        }
        self.put_group(shape, place, old, at.x);
        None
    }

    /// Move the line over a point where edges cross: turn their order around.
    #[cold]
    fn pass_crossing(&mut self, shape: &Shape, at: &Crossing) -> Option<(Place, Coord<f64>)> {
        let unit = self.unit.expect("known since the first crossing");
        let place = self.line.find(|e| at.side(e, unit).is_gt());
        let old = self.take_group(place, |e| at.side(e, unit).is_eq());
        let stuck = self.close_gaps(shape, place, old, at.near.x);
        if stuck.is_some() {
            return stuck;
        }
        self.group.reverse();
        self.visits.clear();
        self.visits.extend(self.group.iter().map(|e| e.ring));
        self.put_group(shape, place, old, at.near.x);
        None
    }

    /// Copy the edges through the current point. They are neighbors from `place` on.
    #[inline]
    fn take_group(&mut self, place: Place, through: impl Fn(&Edge) -> bool) -> usize {
        self.group.clear();
        let mut upper = place;
        while let Some(edge) = self.line.get(upper).filter(|e| through(e)) {
            self.group.push(*edge);
            upper = self.line.next(upper);
        }
        self.group.len()
    }

    /// Add up the area of the gaps that end at `x` and are not clear. Returns the largest of them
    /// if that is too much.
    #[inline]
    fn close_gaps(
        &mut self,
        shape: &Shape,
        place: Place,
        old: usize,
        x: f64,
    ) -> Option<(Place, Coord<f64>)> {
        let below = self.line.before(place);
        let is_clear = |p: Place| self.line.get(p).is_none_or(Edge::is_clear);
        if below.is_none_or(is_clear) && self.group.iter().all(Edge::is_clear) {
            return None;
        }
        self.add_unclear(
            shape,
            below.unwrap_or(place),
            old + usize::from(below.is_some()),
            x,
        )
    }

    #[cold]
    fn add_unclear(
        &mut self,
        shape: &Shape,
        from: Place,
        count: usize,
        x: f64,
    ) -> Option<(Place, Coord<f64>)> {
        let limit = *self
            .limit
            .get_or_insert_with(|| self.area.max(0.) * NEGLIGIBLE + resolution(shape));
        let mut largest = (0., None);
        let mut place = from;
        for _ in 0..count {
            let next = self.line.next(place);
            if let (Some(edge), Some(upper)) = (self.line.get(place), self.line.get(next))
                && !edge.is_clear()
            {
                let (area, at) = edge.gap(upper, x);
                self.unclear += area;
                if area > largest.0 {
                    largest = (area, Some((place, at)));
                }
            }
            place = next;
        }
        largest.1.filter(|_| self.unclear > limit)
    }

    /// Replace the `old` edges from `place` on by the group, whose order is now that to the right
    /// of the current point.
    #[inline]
    fn put_group(&mut self, shape: &Shape, place: Place, old: usize, x: f64) {
        if self.visits.len() > 1 {
            self.visits.sort_unstable();
            let twice = self.visits.windows(2).filter(|w| w[0] == w[1]);
            self.touching.extend(twice.map(|w| w[0]));
        }
        let mut upper = place;
        for _ in 0..old {
            upper = self.line.next(upper);
        }
        let upper = self.line.get(upper).copied();
        let (mut enclosed, mut marks) = (0, 0);
        let mut lower = None;
        if let Some((c, i)) = self.line.before(place) {
            let edge = &mut self.line.chunks[c][i];
            edge.since = x;
            (enclosed, marks) = (edge.enclosed, edge.marks);
            lower = Some(*edge);
        }
        for edge in &mut self.group {
            enclosed += edge.rise;
            let mark = self.rings[edge.ring as usize].1;
            marks = if edge.rise > 0 {
                marks.wrapping_add(mark)
            } else {
                marks.wrapping_sub(mark)
            };
            edge.enclosed = enclosed;
            edge.marks = marks;
            edge.since = x;
        }
        // Only edges that have become neighbors here can cross further on. Those in the group
        // have just met.
        let pairs = match (self.group.first(), self.group.last()) {
            (Some(first), Some(last)) => [lower.zip(Some(*first)), Some(*last).zip(upper)],
            _ => [lower.zip(upper), None],
        };
        for (a, b) in pairs.into_iter().flatten() {
            if a.crosses(&b) {
                let unit = *self.unit.get_or_insert_with(|| unit_of(shape));
                self.crossings.insert(Crossing::new(&a, &b, unit));
            }
        }
        self.line.replace(place, old, &self.group);
    }

    /// What is wrong with the gap above the edge at this place?
    #[cold]
    fn name_problem(&self, shape: &Shape, (c, i): Place) -> Problem {
        let ring = |r: &u32| -> &Ring { &shape.rings[*r as usize] };
        // How often does each ring go around the gap?
        let mut around = BTreeMap::<u32, i32>::new();
        let below = self.line.chunks[..c].iter().flatten();
        for edge in below.chain(&self.line.chunks[c][..=i]) {
            *around.entry(edge.ring).or_default() += edge.rise;
        }
        around.retain(|_, n| *n != 0);
        let parts = |hole: bool| {
            let rings = around.keys().map(ring).filter(|r| r.hole == hole);
            let mut parts: Vec<u32> = rings.map(|r| r.part).collect();
            parts.sort_unstable();
            parts
        };
        let (outer, holes) = (parts(false), parts(true));
        let twice = |(r, &n): (&u32, &i32)| n != if ring(r).hole { -1 } else { 1 };
        if around.iter().any(twice) {
            Problem::CrossesItself
        } else if holes.windows(2).any(|w| w[0] == w[1]) {
            Problem::HolesOverlap
        } else if holes.iter().any(|p| !outer.contains(p)) {
            Problem::HoleOutside
        } else {
            Problem::PartsOverlap
        }
    }
}

/// The area that rounding the corners to binary64 can move.
fn resolution(shape: &Shape) -> f64 {
    let (mut length, mut largest) = (0., 0_f64);
    for ring in &shape.rings {
        for edge in shape.ring(ring).windows(2) {
            length += (edge[1].x - edge[0].x).abs() + (edge[1].y - edge[0].y).abs();
            largest = largest.max(edge[0].x.abs()).max(edge[0].y.abs());
        }
    }
    length * largest * f64::EPSILON
}

fn from_geo(polygons: &MultiPolygon<f64>) -> Shape {
    let mut shape = Shape::default();
    for (part, polygon) in polygons.0.iter().enumerate() {
        shape.push_ring(polygon.exterior().0.iter().copied(), part as u32, false);
        for hole in polygon.interiors() {
            shape.push_ring(hole.0.iter().copied(), part as u32, true);
        }
    }
    shape
}

/// Each ring as a polygon of its own. Outer rings run counterclockwise and holes clockwise, so
/// that the sum over all rings is how many parts cover a point.
fn directed(shape: &Shape, cancel: &AtomicBool) -> Result<MultiPolygon<f64>> {
    let mut rings = Vec::with_capacity(shape.rings.len());
    for ring in &shape.rings {
        let mut points = shape.ring(ring).to_vec();
        if (orientation(&points, cancel)?.0 < 0) != ring.hole {
            points.reverse();
        }
        rings.push(Polygon::new(LineString(points), vec![]));
    }
    Ok(MultiPolygon(rings))
}

/// All points that a ring goes around, as parts that do not overlap.
fn enclosed(ring: &[Coord<f64>], checker: &mut Checker, cancel: &AtomicBool) -> Result<Shape> {
    let mut alone = Shape::default();
    alone.push_ring(ring.iter().copied(), 0, false);
    if checker.check(&alone, cancel)?.is_err() {
        alone = union(&alone, cancel)?;
    }
    Ok(alone)
}

/// All points that at least one part covers.
fn union(shape: &Shape, cancel: &AtomicBool) -> Result<Shape> {
    let nothing = MultiPolygon::<f64>(vec![]);
    let rings = directed(shape, cancel)?;
    Ok(from_geo(&rings.boolean_op_with_fill_rule(
        &nothing,
        OpType::Union,
        FillRule::NonZero,
    )))
}

/// A shape with a clear area for the same zone: a point belongs to it if the outer ring of a part
/// goes around the point and no hole of that part does. New corners are rounded to about a
/// billionth of the size of the zone.
pub(crate) fn repair(shape: &Shape, checker: &mut Checker, cancel: &AtomicBool) -> Result<Shape> {
    let mut fixed = Shape::default();
    let mut first = 0;
    while first < shape.rings.len() {
        check_cancel(cancel)?;
        let part = shape.rings[first].part;
        let mut alone = Shape::default();
        for ring in shape.rings[first..].iter().take_while(|r| r.part == part) {
            alone.push_ring(shape.ring(ring).iter().copied(), 0, ring.hole);
            first += 1;
        }
        // Without an outer ring there is nothing that holes could be cut from.
        if alone.rings[0].hole {
            continue;
        }
        if checker.check(&alone, cancel)?.is_err() {
            let outer = enclosed(alone.ring(&alone.rings[0]), checker, cancel)?;
            let mut holes = Shape::default();
            for hole in &alone.rings[1..] {
                holes.append(&enclosed(alone.ring(hole), checker, cancel)?);
            }
            alone = from_geo(&directed(&outer, cancel)?.boolean_op_with_fill_rule(
                &directed(&holes, cancel)?,
                OpType::Difference,
                FillRule::NonZero,
            ));
        }
        fixed.append(&alone);
    }
    if checker.check(&fixed, cancel)?.is_err() {
        fixed = union(&fixed, cancel)?;
    }
    Ok(fixed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn idle() -> AtomicBool {
        AtomicBool::new(false)
    }

    /// Parts, each a list of rings, whose corners are pairs. Closes the rings.
    fn shape(mut parts: Value) -> Shape {
        for ring in
            (parts.as_array_mut().unwrap().iter_mut()).flat_map(|part| part.as_array_mut().unwrap())
        {
            let first = ring[0].clone();
            ring.as_array_mut().unwrap().push(first);
        }
        let input = json!({"type": "MultiPolygon", "coordinates": parts});
        Shape::from_value(&input, &idle()).unwrap()
    }

    fn check(shape: &Shape) -> Result<(), Fault> {
        Checker::default().check(shape, &idle()).unwrap()
    }

    fn repaired(shape: &Shape) -> Shape {
        let fixed = repair(shape, &mut Checker::default(), &idle()).unwrap();
        check(&fixed).unwrap_or_else(|fault| panic!("{fault} after the repair of {shape:?}"));
        fixed
    }

    #[test]
    fn harmless_flaws_are_accepted() {
        let square = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
        for (name, parts, area) in [
            (
                "clockwise",
                json!([[[[0, 0], [0, 4], [4, 4], [4, 0]]]]),
                16.,
            ),
            (
                "repeated corners",
                json!([[[[0, 0], [4, 0], [4, 0], [4, 4], [0, 4], [0, 4]]]]),
                16.,
            ),
            (
                "parts that share an edge",
                json!([[square], [[[4, 1], [8, 1], [8, 4], [4, 4]]]]),
                28.,
            ),
            (
                "a hole in the direction of its outline",
                json!([[square, [[1, 1], [3, 1], [3, 3], [1, 3]]]]),
                12.,
            ),
            (
                "a hole along the outline",
                json!([[square, [[0, 1], [2, 1], [2, 3], [0, 3]]]]),
                12.,
            ),
            (
                "an island in a hole",
                json!([
                    [square, [[1, 1], [3, 1], [3, 3], [1, 3]]],
                    [[[1, 1], [3, 1], [3, 3]]]
                ]),
                14.,
            ),
            (
                "an outline that touches itself",
                json!([[[[0, 0], [2, 2], [4, 0], [4, 4], [2, 2], [0, 4]]]]),
                8.,
            ),
            (
                "spikes across the outline",
                json!([[
                    [[0, 0], [1, 0], [1, 3], [0, 3]],
                    [[1, 1], [1, 2], [0, 1], [3, 0], [0, 1], [3, 1]]
                ]]),
                2.5,
            ),
            (
                "a part without area across another",
                json!([
                    [[[0, 1], [1, 2], [2, 3], [3, 4]]],
                    [[[1, 3], [1, 4], [4, 1], [1, 2]]]
                ]),
                3.,
            ),
            (
                "a hole as large as its part",
                json!([
                    [
                        [[0, 0], [2, 0], [2, 1], [0, 1]],
                        [[0, 0], [2, 0], [2, 1], [0, 1]]
                    ],
                    [[[3, 0], [3, 0], [2, 3], [0, 1]]]
                ]),
                4.,
            ),
        ] {
            let shape = shape(parts);
            assert!(check(&shape).is_ok(), "{name}");
            assert_eq!(shape.area(), area, "{name}");
        }
        // Neighbors whose common corners differ in the last digits, as after a reprojection.
        let neighbors = shape(json!([
            [[
                [-0.6491158739728327, 0.35592523631295986],
                [-0.7029770685606489, 0.5671994511200358],
                [-0.6002777234709169, 0.47221541557362673],
                [-0.49266860116848415, 0.31856870996762643]
            ]],
            [[
                [-0.7029770685606188, 0.5671994511200256],
                [-0.6491158739727896, 0.3559252363129261],
                [-0.649917967555901, 0.34909589725714685],
                [-1.003765175730202, 0.10873380382315986],
                [-1.0526724970907515, 0.11484701913725767],
                [-1.1598635286907095, 0.5535250219200983],
                [-0.7559416837433911, 0.6522233814708082]
            ]]
        ]));
        assert!(check(&neighbors).is_ok());
    }

    #[test]
    fn unclear_areas_are_named_and_repaired() {
        let square = json!([[0, 0], [4, 0], [4, 4], [0, 4]]);
        for (parts, message, area) in [
            (
                json!([[[[0, 0], [4, 4], [4, 0], [0, 4]]]]),
                "an outline crosses itself near (3, 2)",
                8.,
            ),
            (
                json!([[square], [[[2, 2], [6, 2], [6, 6], [2, 6]]]]),
                "two parts overlap near",
                28.,
            ),
            (json!([[square], [square]]), "two parts overlap near", 16.),
            (
                json!([[[
                    [0, 0],
                    [2, 0],
                    [2, 2],
                    [0, 2],
                    [0, 0],
                    [2, 0],
                    [2, 2],
                    [0, 2]
                ]]]),
                "an outline crosses itself near",
                4.,
            ),
            (
                json!([[square, [[3, 1], [6, 1], [6, 3], [3, 3]]]]),
                "a hole reaches outside its outline near",
                14.,
            ),
            (
                json!([[square, [[5, 1], [6, 1], [6, 3], [5, 3]]]]),
                "a hole reaches outside its outline near",
                16.,
            ),
            (
                json!([[
                    square,
                    [[1, 1], [3, 1], [3, 3], [1, 3]],
                    [[2, 1], [4, 1], [4, 3], [2, 3]]
                ]]),
                "two holes overlap near",
                10.,
            ),
            // The hole crosses itself, and only its second half is inside.
            (
                json!([[
                    [[0, 0], [1, 1], [1, 0], [3, 1], [3, 2], [1, 3], [0, 2]],
                    [[0, 3], [2, 2], [1, 3], [0, 2]]
                ]]),
                "near",
                17. / 3.,
            ),
            (
                json!([[
                    [[6, 6], [0, 5], [5, 4], [3, 4], [2, 6], [2, 4], [4, 2]],
                    [[0, 2], [1, 2], [1, 4], [0, 4]]
                ]]),
                "near",
                9.0581197,
            ),
        ] {
            let shape = shape(parts);
            let fault = check(&shape).unwrap_err().to_string();
            assert!(fault.contains(message), "{fault}");
            let found = repaired(&shape).area();
            assert!((found - area).abs() < 1e-7, "{fault}: {found}");
        }
    }

    /// How often a ring goes around a point.
    fn winding(ring: &[Coord<f64>], p: Coord<f64>) -> i32 {
        let turn = |e: &[Coord<f64>]| match (e[0].y <= p.y, e[1].y <= p.y) {
            (true, false) if orient(e[0], e[1], p) > 0. => 1,
            (false, true) if orient(e[0], e[1], p) < 0. => -1,
            _ => 0,
        };
        ring.windows(2).map(turn).sum()
    }

    fn orient(a: Coord<f64>, b: Coord<f64>, p: Coord<f64>) -> f64 {
        (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
    }

    /// The rule of [`repair`].
    fn covers(shape: &Shape, part: u32, p: Coord<f64>) -> bool {
        let around = |hole| {
            (shape.rings.iter())
                .filter(move |r| r.part == part && r.hole == hole)
                .any(|r| winding(shape.ring(r), p) != 0)
        };
        around(false) && !around(true)
    }

    /// Random shapes with corners on a small grid, where nearly everything touches or crosses.
    #[test]
    fn decisions_and_repairs_agree_with_single_points() {
        let mut state = 5_u64;
        let mut random = |below: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) % below
        };
        let (mut accepted, mut refused) = (0, 0);
        for number in 0..3000 {
            let size = 3 + random(4);
            let mut ring = |_| {
                let corners = 3 + random(5);
                let corner = |_| json!([random(size), random(size)]);
                Value::from((0..corners).map(corner).collect::<Vec<_>>())
            };
            let parts: Vec<Value> = (0..1 + number % 3)
                .map(|part| (0..1 + (number / 3 + part) % 3).map(&mut ring).collect())
                .collect();
            let shape = shape(parts.into());
            let points: Vec<_> = (0..40)
                .map(|i| Coord {
                    x: (i as f64 * 0.754_877_666 + 0.013_7).fract() * (size - 1) as f64,
                    y: (i as f64 * 0.569_840_291 + 0.004_9).fract() * (size - 1) as f64,
                })
                .collect();
            let parts = shape.rings.last().map_or(0, |r| r.part + 1);
            let around = |p| (0..parts).filter(|&part| covers(&shape, part, p)).count();
            let clear = check(&shape).is_ok();
            if clear {
                accepted += 1;
            } else {
                refused += 1;
            }
            let result = if clear {
                shape.clone()
            } else {
                repaired(&shape)
            };
            for &p in &points {
                // With a clear area, the rings around a point add up to 1 inside the zone.
                let sum: i32 = (result.rings.iter())
                    .map(|r| {
                        let ring = result.ring(r);
                        let (sign, _) = orientation(ring, &idle()).unwrap();
                        let sign = if r.hole { -sign } else { sign };
                        sign * winding(ring, p)
                    })
                    .sum();
                let expected = around(p);
                assert!(!clear || expected < 2, "shape {number}: {p:?} {shape:?}");
                assert_eq!(
                    sum,
                    i32::from(expected > 0),
                    "shape {number}: {p:?} {shape:?}"
                );
            }
        }
        assert!(accepted > 200 && refused > 200, "{accepted} {refused}");
    }

    #[test]
    fn strictly_convex_fast_path_rejects_stars_and_accepts_convex_rings() {
        let cancel = idle();
        // CCW & CW rectangles and regular 32-gon must hit the O(n) convex fast-path.
        let rect_ccw = shape(json!([[[[0, 0], [4, 0], [4, 3], [0, 3]]]]));
        assert!(is_strictly_convex_simple(&rect_ccw, &cancel).unwrap());
        assert!(check(&rect_ccw).is_ok());

        let rect_cw = shape(json!([[[[0, 0], [0, 3], [4, 3], [4, 0]]]]));
        assert!(is_strictly_convex_simple(&rect_cw, &cancel).unwrap());
        assert!(check(&rect_cw).is_ok());

        let ngon: Vec<[f64; 2]> = (0..32)
            .map(|i| {
                let a = (i as f64) * std::f64::consts::TAU / 32.0;
                [a.cos(), a.sin()]
            })
            .collect();
        let circle = shape(json!([[ngon]]));
        assert!(is_strictly_convex_simple(&circle, &cancel).unwrap());
        assert!(check(&circle).is_ok());

        // Pentagram (winding 2) has consistent strict orient2d turn sign at all 5 vertices,
        // so it MUST be rejected by the sweep_order reversal count and caught as CrossesItself.
        let star: Vec<[f64; 2]> = (0..5)
            .map(|i| {
                let a = ((i * 2) as f64) * std::f64::consts::TAU / 5.0;
                [a.cos(), a.sin()]
            })
            .collect();
        let pentagram = shape(json!([[star]]));
        assert!(!is_strictly_convex_simple(&pentagram, &cancel).unwrap());
        assert_eq!(
            check(&pentagram).unwrap_err().problem,
            Problem::CrossesItself
        );
    }

    #[test]
    fn monotone_chain_certificate_matches_bentley_ottmann_exhaustively() {
        let cancel = idle();
        let mut checker = Checker::default();
        let mut ref_checker = Checker::default();
        let mut sweep_only = |s: &Shape| -> bool {
            ref_checker.area = ref_checker.start(s, &cancel).unwrap();
            ref_checker.limit = None;
            ref_checker.sweep(s, &cancel).unwrap().is_none()
        };

        // 1. Non-convex simple polygons MUST be certified true (C-shape, U-shape, spiral, comb).
        let c_shape = shape(json!([[[
            [0, 0],
            [4, 0],
            [4, 1],
            [1, 1],
            [1, 3],
            [4, 3],
            [4, 4],
            [0, 4]
        ]]]));
        assert!(!is_strictly_convex_simple(&c_shape, &cancel).unwrap());
        assert!(checker.is_simple_by_chains(&c_shape, &cancel).unwrap());
        assert!(sweep_only(&c_shape));

        // Vertical-edge simple staircase.
        let stair = shape(json!([[[
            [0, 0],
            [2, 0],
            [2, 1],
            [4, 1],
            [4, 2],
            [2, 2],
            [2, 3],
            [0, 3]
        ]]]));
        assert!(checker.is_simple_by_chains(&stair, &cancel).unwrap());
        assert!(sweep_only(&stair));

        // 2. Self-crossing, figure-8, bow-tie, pinch, spike, collinear foldback MUST NOT certify.
        let bowtie = shape(json!([[[[0, 0], [4, 4], [4, 0], [0, 4]]]]));
        assert!(!checker.is_simple_by_chains(&bowtie, &cancel).unwrap());
        assert!(!sweep_only(&bowtie));

        let pinch = shape(json!([[[[0, 0], [2, 2], [4, 0], [4, 4], [2, 2], [0, 4]]]]));
        assert!(!checker.is_simple_by_chains(&pinch, &cancel).unwrap());

        let spike = shape(json!([[[[0, 0], [4, 0], [2, 0], [4, 4], [0, 4]]]]));
        assert!(!checker.is_simple_by_chains(&spike, &cancel).unwrap());

        let vertical_cross = shape(json!([[[[0, 0], [2, 0], [2, 4], [1, 2], [3, 2], [0, 4]]]]));
        assert!(
            !checker
                .is_simple_by_chains(&vertical_cross, &cancel)
                .unwrap()
        );
        assert!(!sweep_only(&vertical_cross));

        // 3. 1,000 randomized single-ring polygons (mix of simple non-convex & self-crossing):
        // whenever is_simple_by_chains returns true, Bentley-Ottmann MUST agree 100%.
        let mut seed = 0x51a7_c0de_1234_5678_u64;
        let mut next_u64 = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        let mut certified = 0usize;
        let mut rejected_cross = 0usize;
        for case in 0..1000 {
            let n = 4 + (next_u64() % 24) as usize;
            let mut pts = Vec::with_capacity(n + 1);
            if case % 2 == 0 {
                // Star-shaped non-convex simple polygon (monotone-ish with wavy radius).
                for i in 0..n {
                    let angle = (i as f64) * std::f64::consts::TAU / (n as f64);
                    let r = 1.0 + ((next_u64() % 100) as f64) * 0.05;
                    pts.push([
                        (r * angle.cos() * 100.0).round() / 100.0,
                        (r * angle.sin() * 100.0).round() / 100.0,
                    ]);
                }
            } else {
                // Random unconstrained vertex walk (frequently self-crossing).
                for _ in 0..n {
                    let x = ((next_u64() % 9) as i64 - 4) as f64;
                    let y = ((next_u64() % 9) as i64 - 4) as f64;
                    pts.push([x, y]);
                }
            }
            let s = shape(json!([[pts]]));
            let fast = checker.is_simple_by_chains(&s, &cancel).unwrap();
            let exact = sweep_only(&s);
            if fast {
                assert!(
                    exact,
                    "monotone-chain certificate false positive on case {case}: {s:?}"
                );
                certified += 1;
            } else if !exact {
                rejected_cross += 1;
            }
        }
        assert!(
            certified >= 400 && rejected_cross >= 300,
            "expected rich mix of certified ({certified}) and crossing ({rejected_cross}) cases"
        );

        // 4. High-chain-count (>256 x-monotone chains) simple non-convex polygon MUST certify,
        // while a self-crossing high-chain polygon MUST NOT certify and MUST fail check().
        let n_hi = 1024usize;
        let hi_simple_pts: Vec<[f64; 2]> = (0..n_hi)
            .map(|i| {
                let a = (i as f64) * std::f64::consts::TAU / (n_hi as f64);
                let r = 100.0 * (1.0 + 0.05 * (180.0 * a).sin());
                [r * a.cos(), r * a.sin()]
            })
            .collect();
        let hi_simple = shape(json!([[hi_simple_pts]]));
        assert!(checker.is_simple_by_chains(&hi_simple, &cancel).unwrap());
        assert!(sweep_only(&hi_simple));

        let mut hi_cross_pts = hi_simple_pts.clone();
        hi_cross_pts.swap(100, 600);
        let hi_cross = shape(json!([[hi_cross_pts]]));
        assert!(!checker.is_simple_by_chains(&hi_cross, &cancel).unwrap());
        assert!(!sweep_only(&hi_cross));
        assert!(check(&hi_cross).is_err());

        // 5. MultiPolygon with pairwise strictly disjoint simple parts MUST certify;
        // overlapping or nested parts MUST NOT certify and MUST match Bentley-Ottmann.
        let disjoint_mp = shape(json!([
            [[
                [0, 0],
                [4, 0],
                [4, 1],
                [1, 1],
                [1, 3],
                [4, 3],
                [4, 4],
                [0, 4]
            ]],
            [[[10, 10], [14, 10], [14, 14], [10, 14]]],
            [[[-8, -8], [-5, -8], [-5, -6], [-7, -6], [-7, -4], [-8, -4]]]
        ]));
        assert!(checker.is_simple_by_chains(&disjoint_mp, &cancel).unwrap());
        assert!(sweep_only(&disjoint_mp));

        let overlap_mp = shape(json!([
            [[[0, 0], [4, 0], [4, 4], [0, 4]]],
            [[[2, 2], [6, 2], [6, 6], [2, 6]]]
        ]));
        assert!(!checker.is_simple_by_chains(&overlap_mp, &cancel).unwrap());
        assert_eq!(
            check(&overlap_mp).unwrap_err().problem,
            Problem::PartsOverlap
        );

        let nested_mp = shape(json!([
            [[[0, 0], [10, 0], [10, 10], [0, 10]]],
            [[[2, 2], [4, 2], [4, 4], [2, 4]]]
        ]));
        assert!(!checker.is_simple_by_chains(&nested_mp, &cancel).unwrap());
        assert_eq!(
            check(&nested_mp).unwrap_err().problem,
            Problem::PartsOverlap
        );
    }

    #[test]
    fn orthogonal_fast_path_agrees_with_bentley_ottmann() {
        let cancel = idle();
        let mut checker = Checker::default();
        let sweep_only = |s: &Shape| -> Result<(), Problem> {
            let mut c = Checker::default();
            c.area = c.start(s, &cancel).unwrap();
            c.limit = None;
            if let Some(f) = c.sweep(s, &cancel).unwrap() {
                return Err(f.problem);
            }
            if s.rings.len() > 1 && !c.touching.is_empty() {
                let mut rings = std::mem::take(&mut c.touching);
                rings.sort_unstable();
                rings.dedup();
                let mut alone = Shape::default();
                for ring in rings {
                    alone.clear();
                    let points = s.ring(&s.rings[ring as usize]);
                    alone.push_ring(points.iter().copied(), 0, false);
                    c.start(&alone, &cancel).unwrap();
                    if let Some(f) = c.sweep(&alone, &cancel).unwrap() {
                        return Err(f.problem);
                    }
                }
            }
            Ok(())
        };

        // 1. Valid staircase polygon with multiple holes (including diagonally touching holes
        //    and a hole touching a concave outer corner), plus a diagonally touching second part
        //    and an island inside a hole.
        let mut staircase_ring = Vec::new();
        let steps = 40;
        staircase_ring.push([0.0, 0.0]);
        staircase_ring.push([(steps + 2) as f64, 0.0]);
        staircase_ring.push([(steps + 2) as f64, 1.0]);
        for k in (1..=steps).rev() {
            staircase_ring.push([(k + 1) as f64, (steps - k + 1) as f64]);
            staircase_ring.push([(k + 1) as f64, (steps - k + 2) as f64]);
        }
        staircase_ring.push([0.0, (steps + 1) as f64]);
        let stair = shape(json!([[staircase_ring]]));
        assert!(checker.is_clear_orthogonal(&stair, &cancel).unwrap());
        assert!(sweep_only(&stair).is_ok());

        // Same staircase reversed (CW) and with -0.0 coordinates.
        let mut stair_cw = Shape::default();
        let mut pts_cw: Vec<Coord<f64>> = stair.ring(&stair.rings[0]).to_vec();
        pts_cw.reverse();
        for p in &mut pts_cw {
            if p.x == 0.0 {
                p.x = -0.0;
            }
            if p.y == 0.0 {
                p.y = -0.0;
            }
        }
        stair_cw.push_ring(pts_cw, 0, false);
        assert!(checker.is_clear_orthogonal(&stair_cw, &cancel).unwrap());
        assert!(sweep_only(&stair_cw).is_ok());

        // Complex MultiPolygon: outer L-shape with hole touching concave corner + two diagonally
        // touching holes + island inside a hole + second part touching outer corner diagonally.
        let rich = shape(json!([
            [
                // Outer part 0: large box with a step at (10, 10)
                [[0, 0], [12, 0], [12, 10], [10, 10], [10, 12], [0, 12]],
                // Hole touching concave corner (10, 10) from inside (SW quadrant)
                [[9, 9], [9, 10], [10, 10], [10, 9]],
                // Two diagonally touching holes at (4, 4)
                [[2, 2], [2, 4], [4, 4], [4, 2]],
                [[4, 4], [4, 6], [6, 6], [6, 4]],
                // Large hole containing an island (part 1)
                [[1, 7], [1, 11], [5, 11], [5, 7]]
            ],
            // Part 1: island strictly inside part 0's hole
            [[[2, 8], [4, 8], [4, 10], [2, 10]]],
            // Part 2: diagonally touching part 0 at (12, 10)
            [[[12, 10], [14, 10], [14, 12], [12, 12]]]
        ]));
        assert!(checker.is_clear_orthogonal(&rich, &cancel).unwrap());
        assert!(sweep_only(&rich).is_ok());

        // 2. Invalid orthogonal shapes MUST return Ok(false) and match Bentley-Ottmann faults.
        let invalid_cases: Vec<(Shape, Problem)> = vec![
            // Self-crossing orthogonal loop
            (
                shape(json!([[[
                    [0, 0],
                    [4, 0],
                    [4, 2],
                    [2, 2],
                    [2, -1],
                    [3, -1],
                    [3, 3],
                    [0, 3]
                ]]])),
                Problem::CrossesItself,
            ),
            // Overlapping orthogonal parts
            (
                shape(json!([
                    [[[0, 0], [4, 0], [4, 4], [0, 4]]],
                    [[[2, 2], [6, 2], [6, 6], [2, 6]]]
                ])),
                Problem::PartsOverlap,
            ),
            // Nested orthogonal parts
            (
                shape(json!([
                    [[[0, 0], [8, 0], [8, 8], [0, 8]]],
                    [[[2, 2], [4, 2], [4, 4], [2, 4]]]
                ])),
                Problem::PartsOverlap,
            ),
            // Hole outside its outer ring (touching diagonally at (4, 4))
            (
                shape(json!([[
                    [[0, 0], [4, 0], [4, 4], [0, 4]],
                    [[4, 4], [4, 6], [6, 6], [6, 4]]
                ]])),
                Problem::HoleOutside,
            ),
            // Overlapping holes
            (
                shape(json!([[
                    [[0, 0], [10, 0], [10, 10], [0, 10]],
                    [[2, 2], [2, 6], [6, 6], [6, 2]],
                    [[4, 4], [4, 8], [8, 8], [8, 4]]
                ]])),
                Problem::HolesOverlap,
            ),
            // Nested hole inside another hole of the same part
            (
                shape(json!([[
                    [[0, 0], [10, 0], [10, 10], [0, 10]],
                    [[1, 1], [1, 9], [9, 9], [9, 1]],
                    [[3, 3], [3, 7], [7, 7], [7, 3]]
                ]])),
                Problem::HolesOverlap,
            ),
        ];
        for (idx, (s, expected_problem)) in invalid_cases.iter().enumerate() {
            assert!(
                !checker.is_clear_orthogonal(s, &cancel).unwrap(),
                "invalid orthogonal case {idx} must not certify"
            );
            assert_eq!(
                sweep_only(s).unwrap_err(),
                *expected_problem,
                "Bentley-Ottmann fault mismatch on case {idx}"
            );
            assert_eq!(
                check(s).unwrap_err().problem,
                *expected_problem,
                "check() fault mismatch on case {idx}"
            );
        }

        // Single ring with a self-touching corner (figure-8 at (2, 2)) must NOT certify fast
        // (falls back to Bentley-Ottmann).
        let fig8_touch = shape(json!([[[
            [0, 0],
            [2, 0],
            [2, 2],
            [4, 2],
            [4, 4],
            [2, 4],
            [2, 2],
            [0, 2]
        ]]]));
        assert!(!checker.is_clear_orthogonal(&fig8_touch, &cancel).unwrap());
        assert!(check(&fig8_touch).is_ok());

        // Hole belonging to a different part (part 1 hole inside part 0 outer): must fail.
        let mut wrong_part_hole = Shape::default();
        wrong_part_hole.push_ring(
            [
                Coord { x: 0., y: 0. },
                Coord { x: 10., y: 0. },
                Coord { x: 10., y: 10. },
                Coord { x: 0., y: 10. },
                Coord { x: 0., y: 0. },
            ],
            0,
            false,
        );
        wrong_part_hole.push_ring(
            [
                Coord { x: 2., y: 2. },
                Coord { x: 2., y: 4. },
                Coord { x: 4., y: 4. },
                Coord { x: 4., y: 2. },
                Coord { x: 2., y: 2. },
            ],
            1,
            true,
        );
        assert!(
            !checker
                .is_clear_orthogonal(&wrong_part_hole, &cancel)
                .unwrap()
        );
        assert_eq!(
            check(&wrong_part_hole).unwrap_err().problem,
            Problem::HoleOutside
        );

        // 3. Randomized differential test: 300 random axis-aligned boxes/L-shapes/holes/parts
        //    verifying that whenever is_clear_orthogonal returns true, Bentley-Ottmann agrees 100%.
        let mut state: u64 = 0x51a7_ca5e_900d_f00d;
        let mut next_u32 = || -> u32 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 32) as u32
        };
        let mut certified = 0usize;
        let mut rejected_invalid = 0usize;
        for _ in 0..300 {
            let mut s = Shape::default();
            let parts = (next_u32() % 4 + 1) as u32;
            for p in 0..parts {
                let x0 = (next_u32() % 12) as f64;
                let y0 = (next_u32() % 12) as f64;
                let w = (next_u32() % 5 + 2) as f64;
                let h = (next_u32() % 5 + 2) as f64;
                let mut ring = vec![
                    Coord { x: x0, y: y0 },
                    Coord { x: x0 + w, y: y0 },
                    Coord {
                        x: x0 + w,
                        y: y0 + h,
                    },
                    Coord { x: x0, y: y0 + h },
                    Coord { x: x0, y: y0 },
                ];
                if next_u32() & 1 == 1 {
                    ring.reverse();
                }
                s.push_ring(ring, p, false);
                if next_u32() % 3 == 0 {
                    let hx0 = x0 + (next_u32() % 3) as f64;
                    let hy0 = y0 + (next_u32() % 3) as f64;
                    let hw = (next_u32() % 3 + 1) as f64;
                    let hh = (next_u32() % 3 + 1) as f64;
                    let hole = vec![
                        Coord { x: hx0, y: hy0 },
                        Coord {
                            x: hx0,
                            y: hy0 + hh,
                        },
                        Coord {
                            x: hx0 + hw,
                            y: hy0 + hh,
                        },
                        Coord {
                            x: hx0 + hw,
                            y: hy0,
                        },
                        Coord { x: hx0, y: hy0 },
                    ];
                    s.push_ring(hole, p, true);
                }
            }
            let fast = checker.is_clear_orthogonal(&s, &cancel).unwrap();
            let ref_ok = sweep_only(&s).is_ok();
            if fast {
                assert!(ref_ok, "is_clear_orthogonal certified an invalid shape!");
                certified += 1;
            } else if !ref_ok {
                rejected_invalid += 1;
            }
        }
        assert!(
            certified >= 40 && rejected_invalid >= 100,
            "expected mix of certified ({certified}) and invalid ({rejected_invalid}) cases"
        );
    }
}
