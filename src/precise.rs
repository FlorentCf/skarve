//! Exact coverage of zones that are so small or thin that rounding would change their result.
//!
//! This is the method of [`crate::coverage`] in rational numbers. Coordinates and the affine
//! coefficients of the grid count with their exact binary64 values; only the final fractions and
//! areas are rounded. The work grows with the number of pixels along the outline.
use crate::{
    coverage::{Cell, Covered, Span},
    model::{Grid, check_cancel},
    shape::Shape,
};
use anyhow::{Context, Result, ensure};
use num_rational::BigRational as R;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::sync::atomic::AtomicBool;

/// Memory for the exact coordinates of a corner and its edges.
pub(crate) const VERTEX_BYTES: usize = 4096;
/// How many times an edge may meet a pixel. Each takes some microseconds.
const MAX_WORK: f64 = 4e6;

fn exact(v: f64) -> R {
    R::from_float(v).expect("validated finite coordinate")
}

fn integer(v: usize) -> R {
    R::from_integer(v.into())
}

/// An edge in pixels, from its end with the smaller row to the other one.
struct Edge {
    a: [R; 2],
    b: [R; 2],
    /// Whether the zone lies to the left of the edge.
    zone_is_left: bool,
    /// Rows of the ends, rounded outwards.
    rows: [f64; 2],
}

impl Edge {
    fn at(&self, y: &R) -> R {
        &self.a[0] + (y - &self.a[1]) * (&self.b[0] - &self.a[0]) / (&self.b[1] - &self.a[1])
    }
}

/// The piece of an edge inside a row.
struct Piece {
    left: R,
    right: R,
    /// Height of the piece, negative if the zone lies to its right.
    height: R,
    /// Pixels that it passes through: `[first, end)`.
    first: i64,
    end: i64,
}

impl Piece {
    /// The part of the pixel at column `x`, which this piece touches, that lies to its left.
    fn left_part(&self, x: i64) -> R {
        let x = R::from_integer(x.into());
        let (a, b) = (&self.left - &x, &self.right - &x);
        if a == b {
            return a;
        }
        let from = a.clone().max(R::zero());
        let to = b.clone().min(R::one());
        let inside = (&from + &to) * (&to - &from) / integer(2);
        (inside + (&b - &to)) / (b - a)
    }
}

fn place(grid: &Grid, shape: &Shape, cancel: &AtomicBool) -> Result<Vec<[R; 2]>> {
    let t = grid.transform.map(exact);
    let aligned = t[2].is_zero() && t[4].is_zero();
    let determinant = &t[1] * &t[5] - &t[2] * &t[4];
    ensure!(
        !determinant.is_zero(),
        "degenerate non-invertible affine transform"
    );
    let mut points = Vec::with_capacity(shape.points.len());
    for (i, p) in shape.points.iter().enumerate() {
        if i % 64 == 0 {
            check_cancel(cancel)?;
        }
        let (x, y) = (exact(p.x) - &t[0], exact(p.y) - &t[3]);
        points.push(if aligned {
            [x / &t[1], y / &t[5]]
        } else {
            [
                (&t[5] * &x - &t[2] * &y) / &determinant,
                (&t[1] * &y - &t[4] * &x) / &determinant,
            ]
        });
    }
    Ok(points)
}

/// Area of a closed ring, negative if it runs clockwise.
fn signed_area(points: &[[R; 2]], cancel: &AtomicBool) -> Result<R> {
    let mut total = R::zero();
    for (i, pair) in points.windows(2).enumerate() {
        if i % 64 == 0 {
            check_cancel(cancel)?;
        }
        let (a, b) = (&pair[0], &pair[1]);
        // Relative to the first point, which keeps the numbers short.
        let o = &points[0];
        total += (&a[0] - &o[0]) * (&b[1] - &o[1]) - (&b[0] - &o[0]) * (&a[1] - &o[1]);
    }
    Ok(total / integer(2))
}

/// Area of a zone in pixels.
pub(crate) fn area(grid: &Grid, shape: &Shape, cancel: &AtomicBool) -> Result<f64> {
    let points = place(grid, shape, cancel)?;
    let mut total = R::zero();
    for ring in shape.rings.iter().filter(|ring| !ring.copy) {
        let area = signed_area(&points[ring.start..ring.end], cancel)?.abs();
        if ring.hole {
            total -= area;
        } else {
            total += area;
        }
    }
    total
        .to_f64()
        .context("exact polygon area cannot convert to binary64")
}

/// Refuse a zone whose edges cross too many pixels of the window. Takes the edges, and the
/// window, in rounded pixels.
pub(crate) fn check_work(edges: &[crate::coverage::Edge], window: [f64; 4]) -> Result<()> {
    let [x0, y0, x1, y1] = window;
    let part = |a: f64, b: f64, lo: f64, hi: f64| (a.max(b).min(hi) - a.min(b).max(lo)).max(0.);
    let work: f64 = (edges.iter())
        .filter(|e| e.b.y >= y0 && e.a.y <= y1)
        .map(|e| 1. + part(e.a.x, e.b.x, x0, x1) + part(e.a.y, e.b.y, y0, y1))
        .sum();
    ensure!(
        work <= MAX_WORK,
        "exact precision fallback work budget exceeded: the outline of this very thin zone \
         crosses {work:.0} pixels"
    );
    Ok(())
}

fn edges(grid: &Grid, shape: &Shape, cancel: &AtomicBool) -> Result<Vec<Edge>> {
    let points = place(grid, shape, cancel)?;
    let mut edges = Vec::with_capacity(points.len());
    for ring in &shape.rings {
        let ring_points = &points[ring.start..ring.end];
        let turns_left = signed_area(ring_points, cancel)?.is_positive();
        for edge in ring_points.windows(2) {
            let down = edge[0][1] <= edge[1][1];
            let (a, b) = if down {
                (&edge[0], &edge[1])
            } else {
                (&edge[1], &edge[0])
            };
            let row = |v: &R| v.to_f64().unwrap_or(f64::NAN);
            edges.push(Edge {
                a: a.clone(),
                b: b.clone(),
                zone_is_left: (turns_left != ring.hole) == down,
                rows: [row(&a[1]).next_down(), row(&b[1]).next_up()],
            });
        }
    }
    edges.sort_by(|a, b| a.rows[0].total_cmp(&b.rows[0]));
    Ok(edges)
}

/// Add the pixels of `window` that the zone covers to `out`, row by row.
pub(crate) fn scan(
    grid: &Grid,
    shape: &Shape,
    window: [usize; 4],
    out: &mut Covered,
    limit: usize,
    cancel: &AtomicBool,
) -> Result<()> {
    let [x0, y0, x1, y1] = window.map(|v| v as i64);
    let edges = edges(grid, shape, cancel)?;
    let (mut active, mut next) = (Vec::<usize>::new(), 0);
    for row in y0..y1 {
        check_cancel(cancel)?;
        let (top, bottom) = (integer(row as usize), integer(row as usize + 1));
        active.retain(|&i| edges[i].rows[1] >= row as f64);
        while let Some(edge) = edges.get(next).filter(|e| e.rows[0] <= (row + 1) as f64) {
            if edge.rows[1] >= row as f64 {
                active.push(next);
            }
            next += 1;
        }
        let mut pieces = Vec::new();
        let mut touched = Vec::new();
        for edge in active.iter().map(|&i| &edges[i]) {
            if edge.b[1] <= top || edge.a[1] >= bottom {
                continue;
            }
            let (u, from) = if edge.a[1] >= top {
                (edge.a[0].clone(), &edge.a[1])
            } else {
                (edge.at(&top), &top)
            };
            let (v, to) = if edge.b[1] <= bottom {
                (edge.b[0].clone(), &edge.b[1])
            } else {
                (edge.at(&bottom), &bottom)
            };
            let height = if edge.zone_is_left {
                to - from
            } else {
                from - to
            };
            let (left, right) = if u <= v { (u, v) } else { (v, u) };
            let whole = |v: R| v.to_integer().to_i64().context("pixel out of range");
            let (first, end) = (whole(left.floor())?, whole(right.ceil())?);
            // An edge between two columns touches no pixel, but the zone begins or ends there.
            if first.max(x0) < end.min(x1) || (first == end && x0 < first && first < x1) {
                touched.push([first.max(x0), end.min(x1)]);
            }
            if !height.is_zero() {
                pieces.push(Piece {
                    left,
                    right,
                    height,
                    first,
                    end,
                });
            }
        }
        pieces.sort_by_key(|p| p.first);
        // For each piece the height of it and all pieces after it.
        let mut right_of = vec![R::zero(); pieces.len() + 1];
        for (i, piece) in pieces.iter().enumerate().rev() {
            right_of[i] = &right_of[i + 1] + &piece.height;
        }
        touched.sort_unstable();
        // Pixels between two touched ones are entirely inside or outside.
        let mut done = x0;
        for [from, to] in touched.into_iter().chain([[x1, x1]]) {
            let span = |from: i64, to: i64, out: &mut Covered| {
                let next = pieces.partition_point(|p| p.first <= from);
                if from < to && right_of[next].is_positive() {
                    out.spans.push(Span {
                        row: row as usize,
                        start: from as usize,
                        end: to as usize,
                    });
                }
            };
            span(done, from, out);
            for col in from.max(done)..to {
                let next = pieces.partition_point(|p| p.first <= col);
                let mut fraction = right_of[next].clone();
                for (i, piece) in pieces[..next].iter().filter(|p| p.end > col).enumerate() {
                    if i % 16 == 0 {
                        check_cancel(cancel)?;
                    }
                    fraction += &piece.height * piece.left_part(col);
                }
                // Parts may overlap, or holes reach outside, by less than their corners are exact.
                if fraction.is_positive() {
                    let fraction = fraction
                        .to_f64()
                        .context("exact fraction cannot convert to binary64")?;
                    ensure!(
                        fraction > 0.,
                        "positive exact coverage below binary64 precision"
                    );
                    out.cells.push(Cell {
                        row: row as usize,
                        col: col as usize,
                        fraction: fraction.min(1.),
                    });
                }
            }
            done = done.max(to);
            ensure!(out.len() <= limit, "coverage plan budget exceeded");
        }
    }
    Ok(())
}
