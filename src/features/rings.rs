//! Which holes belong to which outlines, for files that only list the rings of a zone.
use crate::{model::check_cancel, shape::orientation};
use anyhow::Result;
use geo::Coord;
use robust::orient2d;
use std::{cell::OnceCell, sync::atomic::AtomicBool};

/// Corners on the same side after which the others are not looked at.
const ENOUGH: usize = 64;

struct Ring<'a> {
    points: &'a [Coord<f64>],
    /// 1 if it runs counterclockwise, -1 if clockwise, and 0 if it encloses nothing.
    turn: i32,
    area: f64,
    low: Coord<f64>,
    high: Coord<f64>,
    bands: OnceCell<Bands>,
}

/// The edges of a ring by height, to find those next to a point.
struct Bands {
    height: f64,
    /// Where the edges of each band begin in `edges`.
    starts: Vec<usize>,
    edges: Vec<u32>,
}

impl<'a> Ring<'a> {
    fn new(points: &'a [Coord<f64>], cancel: &AtomicBool) -> Result<Self> {
        let (turn, area) = orientation(points, cancel)?;
        let mut low = points[0];
        let mut high = points[0];
        for p in points {
            low = Coord {
                x: low.x.min(p.x),
                y: low.y.min(p.y),
            };
            high = Coord {
                x: high.x.max(p.x),
                y: high.y.max(p.y),
            };
        }
        Ok(Self {
            points,
            turn,
            area,
            low,
            high,
            bands: OnceCell::new(),
        })
    }

    fn band(&self, count: usize, height: f64, y: f64) -> usize {
        (((y - self.low.y) / height) as usize).min(count - 1)
    }

    fn bands(&self) -> &Bands {
        self.bands.get_or_init(|| {
            let mut count = (self.points.len() / 4).clamp(1, 1 << 16);
            let mut height = (self.high.y - self.low.y) / count as f64;
            let range = |count: usize, height: f64, edge: &[Coord<f64>]| {
                let [one, other] = [edge[0].y, edge[1].y].map(|y| self.band(count, height, y));
                one.min(other)..=one.max(other)
            };
            // Bound total duplicated edge references so zigzag rings cannot trigger O(V^2) OOM
            // or integer overflow; fall back to a single band when average edge span is high.
            let max_refs = self.points.len().saturating_mul(16).max(4096);
            let mut total_refs = 0usize;
            for edge in self.points.windows(2) {
                let r = range(count, height, edge);
                total_refs = total_refs.saturating_add(r.end() - r.start() + 1);
                if total_refs > max_refs {
                    count = 1;
                    height = self.high.y - self.low.y;
                    break;
                }
            }
            let mut starts = vec![0usize; count + 1];
            if count == 1 {
                let n = self.points.len().saturating_sub(1);
                starts[1] = n;
                let edges = (0..n as u32).collect();
                return Bands {
                    height,
                    starts,
                    edges,
                };
            }
            for edge in self.points.windows(2) {
                range(count, height, edge).for_each(|band| starts[band + 1] += 1);
            }
            for band in 0..count {
                starts[band + 1] += starts[band];
            }
            let mut next = starts.clone();
            let mut edges = vec![0u32; starts[count]];
            for (i, edge) in self.points.windows(2).enumerate() {
                for band in range(count, height, edge) {
                    edges[next[band]] = i as u32;
                    next[band] += 1;
                }
            }
            Bands {
                height,
                starts,
                edges,
            }
        })
    }

    /// Whether the ring goes around a point. `None` if the point lies on it.
    fn surrounds(&self, p: Coord<f64>) -> Option<bool> {
        if p.y < self.low.y || p.y > self.high.y {
            return Some(false);
        }
        let bands = self.bands();
        let count = bands.starts.len() - 1;
        let band = self.band(count, bands.height, p.y);
        let mut is_inside = false;
        for edge in &bands.edges[bands.starts[band]..bands.starts[band + 1]] {
            let [a, b] = [0, 1].map(|i| self.points[*edge as usize + i]);
            let (low, high) = if a.y <= b.y { (a, b) } else { (b, a) };
            if p.y < low.y || p.y > high.y {
                continue;
            }
            let of = |p: Coord<f64>| robust::Coord { x: p.x, y: p.y };
            // Positive if the point lies to the left.
            let side = orient2d(of(low), of(high), of(p));
            if side == 0. {
                if p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) {
                    return None;
                }
            } else if p.y < high.y && side > 0. {
                is_inside = !is_inside;
            }
        }
        Some(is_inside)
    }

    /// Whether another ring lies inside this one. The rings may touch. Rounding can also have moved
    /// some corners to the wrong side, so most of them decide.
    fn contains(&self, other: &Ring<'_>, cancel: &AtomicBool) -> Result<bool> {
        let sides = |low: Coord<f64>, high: Coord<f64>| [low.x, low.y, -high.x, -high.y];
        let (own, others) = (sides(self.low, self.high), sides(other.low, other.high));
        let slack = (other.high.x - other.low.x).max(other.high.y - other.low.y) / 4.;
        if own
            .iter()
            .zip(others)
            .any(|(own, other)| other < own - slack)
        {
            return Ok(false);
        }
        let middle = |edge: &[Coord<f64>]| Coord {
            x: edge[0].x / 2. + edge[1].x / 2.,
            y: edge[0].y / 2. + edge[1].y / 2.,
        };
        let middles = other.points.windows(2).map(middle);
        let (mut inside, mut outside) = (0, 0);
        for (seen, p) in other.points.iter().copied().chain(middles).enumerate() {
            if seen & 255 == 0 {
                check_cancel(cancel)?;
            }
            match self.surrounds(p) {
                Some(true) => inside += 1,
                Some(false) => outside += 1,
                None => {}
            }
            if inside.min(outside) == 0 && inside.max(outside) == ENOUGH {
                break;
            }
        }
        // If all of it lies on this ring, the two are the same.
        Ok(inside >= outside)
    }
}

/// Sort the rings of a zone into its parts: for each of them the outer ring, and then its holes.
///
/// In a shapefile, outer rings run clockwise and holes counterclockwise. If that cannot be true,
/// because a hole has nothing around it, then a ring inside of another one is a hole of that, a
/// ring inside of the hole is an outer ring again, and so on.
pub(super) fn sort(rings: &[&[Coord<f64>]], cancel: &AtomicBool) -> Result<Vec<Vec<usize>>> {
    if let [_] = rings {
        return Ok(vec![vec![0]]);
    }
    let rings: Vec<Ring<'_>> = (rings.iter())
        .map(|points| Ring::new(points, cancel))
        .collect::<Result<_>>()?;
    let outer: Vec<usize> = (0..rings.len()).filter(|i| rings[*i].turn <= 0).collect();
    if let [alone] = outer[..] {
        let holes: Vec<usize> = (0..rings.len()).filter(|i| *i != alone).collect();
        if rings[alone].turn < 0 {
            let mut all_inside = true;
            for &i in &holes {
                if !rings[alone].contains(&rings[i], cancel)? {
                    all_inside = false;
                    break;
                }
            }
            if all_inside {
                return Ok(vec![[alone].into_iter().chain(holes).collect()]);
            }
        }
    }
    if let Some(parts) = assign(&rings, &outer, cancel)? {
        return Ok(parts);
    }
    // How many rings lie around each of them.
    let mut depths = Vec::with_capacity(rings.len());
    for (i, ring) in rings.iter().enumerate() {
        check_cancel(cancel)?;
        let mut depth = 0usize;
        for (j, other) in rings.iter().enumerate() {
            // Of two that are the same, the first is around the other.
            let is_larger = other.area > ring.area || (other.area == ring.area && j < i);
            if j != i && is_larger && other.contains(ring, cancel)? {
                depth += 1;
            }
        }
        depths.push(depth);
    }
    let outer: Vec<usize> = (0..rings.len()).filter(|i| depths[*i] % 2 == 0).collect();
    let parts = assign(&rings, &outer, cancel)?;
    Ok(parts.unwrap_or_else(|| (0..rings.len()).map(|i| vec![i]).collect()))
}

/// Give each hole to the smallest outer ring around it. `None` if a hole has none.
fn assign(
    rings: &[Ring<'_>],
    outer: &[usize],
    cancel: &AtomicBool,
) -> Result<Option<Vec<Vec<usize>>>> {
    let mut parts: Vec<Vec<usize>> = outer.iter().map(|i| vec![*i]).collect();
    let mut by_area: Vec<usize> = (0..outer.len()).collect();
    by_area.sort_by(|one, other| {
        rings[outer[*one]]
            .area
            .total_cmp(&rings[outer[*other]].area)
    });
    let mut is_outer = vec![false; rings.len()];
    outer.iter().for_each(|i| is_outer[*i] = true);
    for (i, ring) in rings.iter().enumerate().filter(|(i, _)| !is_outer[*i]) {
        check_cancel(cancel)?;
        // Nothing larger fits into a ring, except for what rounding does to its area.
        let first = by_area.partition_point(|at| rings[outer[*at]].area < ring.area * (1. - 1e-9));
        let mut found = None;
        for &at in &by_area[first..] {
            if rings[outer[at]].contains(ring, cancel)? {
                found = Some(at);
                break;
            }
        }
        match found {
            Some(at) => parts[at].push(i),
            None => return Ok(None),
        }
    }
    Ok(Some(parts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::tests::Random;

    const CANCEL: AtomicBool = AtomicBool::new(false);

    /// A square around a point, clockwise as an outer ring in a shapefile.
    fn square(x: f64, y: f64, half: f64) -> Vec<Coord<f64>> {
        let corners = [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.), (-1., -1.)];
        let corner = |(dx, dy)| Coord {
            x: x + dx * half,
            y: y + dy * half,
        };
        corners.map(corner).to_vec()
    }

    fn hole(x: f64, y: f64, half: f64) -> Vec<Coord<f64>> {
        square(x, y, half).into_iter().rev().collect()
    }

    fn sorted(rings: &[Vec<Coord<f64>>]) -> Vec<Vec<usize>> {
        let rings: Vec<&[Coord<f64>]> = rings.iter().map(|ring| &ring[..]).collect();
        sort(&rings, &CANCEL).unwrap()
    }

    #[test]
    fn a_hole_belongs_to_the_smallest_ring_around_it() {
        let lake = hole(0., 0., 5.);
        let island = square(0., 0., 4.);
        let pond = hole(1., 1., 1.);
        let other = square(30., 0., 5.);
        let rings = [square(0., 0., 10.), pond, other, lake, island];
        assert_eq!(sorted(&rings), [vec![0, 3], vec![2], vec![4, 1]]);
        assert_eq!(sorted(&[hole(0., 0., 1.)]), [[0]]);
        // All of them run in the wrong direction, or all in the same.
        let reversed = rings.clone().map(|ring| ring.into_iter().rev().collect());
        assert_eq!(sorted(&reversed), [vec![0, 3], vec![2], vec![4, 1]]);
        let same = [hole(0., 0., 10.), hole(0., 0., 5.), hole(30., 0., 5.)];
        assert_eq!(sorted(&same), [vec![0, 1], vec![2]]);
        // A ring that touches its hole at every corner of that.
        let diamond = [(0., -10.), (10., 0.), (0., 10.), (-10., 0.), (0., -10.)];
        let diamond = diamond.map(|(x, y)| Coord { x, y }).to_vec();
        let rings = [square(0., 0., 10.), diamond, square(50., 0., 10.)];
        assert_eq!(sorted(&rings), [vec![0, 1], vec![2]]);
        // Two that only touch at a corner.
        let rings = [square(0., 0., 1.), hole(2., 2., 1.), square(2., 2., 3.)];
        assert_eq!(sorted(&rings), [vec![0], vec![2, 1]]);
        // A ring without an area is a part that adds nothing.
        let line = [(0., 0.), (1., 0.), (0., 0.), (0., 0.)].map(|(x, y)| Coord { x, y });
        let rings = [square(0., 0., 10.), line.to_vec(), hole(5., 5., 1.)];
        assert_eq!(sorted(&rings), [vec![0, 2], vec![1]]);
        // Rounding has moved two corners of a hole outside.
        let edge = [
            (10. + 1e-9, -1.),
            (10. + 1e-9, 1.),
            (5., 1.),
            (5., -1.),
            (10. + 1e-9, -1.),
        ];
        let edge = edge.map(|(x, y)| Coord { x, y }).to_vec();
        assert_eq!(sorted(&[square(0., 0., 10.), edge.clone()]), [[0, 1]]);
        let rings = [square(0., 0., 10.), edge, square(20., 0., 10.)];
        assert_eq!(sorted(&rings), [vec![0, 1], vec![2]]);
    }

    #[test]
    fn a_point_is_inside_or_outside_of_a_ring() {
        let mut random = Random(11);
        for round in 0..200 {
            // Corners on a small grid, so that points often lie on edges and at the same height.
            let mut points: Vec<Coord<f64>> = (0..3 + round % 40)
                .map(|_| Coord {
                    x: random.int(0, 12) as f64,
                    y: random.int(0, 12) as f64,
                })
                .collect();
            points.push(points[0]);
            let ring = Ring::new(&points, &CANCEL).unwrap();
            for x in -1..=13 {
                for y in 0..=12 {
                    let p = Coord {
                        x: x as f64,
                        y: y as f64,
                    };
                    let mut expected = Some(false);
                    for edge in points.windows(2) {
                        let (a, b) = (edge[0], edge[1]);
                        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
                        let is_between = |v: f64, a: f64, b: f64| v >= a.min(b) && v <= a.max(b);
                        if cross == 0. && is_between(p.x, a.x, b.x) && is_between(p.y, a.y, b.y) {
                            expected = None;
                            break;
                        }
                        // The edge passes to the right of the point.
                        let spans = (a.y > p.y) != (b.y > p.y);
                        if spans && (cross > 0.) == (b.y > a.y) {
                            expected = expected.map(|is_inside| !is_inside);
                        }
                    }
                    assert_eq!(ring.surrounds(p), expected, "round {round}: {p:?}");
                }
            }
        }
    }

    #[test]
    fn zigzag_ring_bands_never_overflow_or_oom() {
        // 131,076-vertex zigzag alternating between y=0 and y=10 previously overflowed u32
        // (`131,075 * 32,769 > u32::MAX`) and attempted a >16 GiB band-edge allocation.
        let n = 131_076usize;
        let mut outer = Vec::with_capacity(n + 1);
        for i in 0..n {
            outer.push(Coord {
                x: i as f64,
                y: if i % 2 == 0 { 0.0 } else { 10.0 },
            });
        }
        outer.push(outer[0]);
        let ring = Ring::new(&outer, &CANCEL).unwrap();
        let bands = ring.bands();
        assert_eq!(bands.starts.len(), 2);
        assert_eq!(bands.edges.len(), n);
        assert_eq!(ring.surrounds(Coord { x: -1.0, y: 5.0 }), Some(false));
    }
}
