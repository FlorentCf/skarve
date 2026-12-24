//! Zones that were moved from a map to longitudes and latitudes.
//!
//! On a map, a zone may contain a pole or lie across the 180th meridian without anything special
//! about its outline. Longitudes jump there, so the outline has to be put together again.
use super::{Path, Point, Stage, TOLERANCE, middle, near};
use crate::{
    coverage::clip,
    longitudes::{NOISE, TOLERANCE as DEGREE_TOLERANCE, TURN, divide_edges},
    shape::{Shape, bounds, signed_area},
    shape_check::{Checker, repair},
};
use anyhow::{Result, anyhow};
use geo::Coord;
use std::sync::atomic::AtomicBool;

/// A closed ring with continuous longitudes. The last point may be some turns from the first.
struct Unrolled {
    hole: bool,
    points: Vec<Point>,
    /// How often the ring goes around the globe, positive to the east.
    turns: f64,
    /// Whether this ring encloses the rest of the globe instead of its own area. A large circle
    /// around New York contains both poles, so that its outline on the globe goes the other way
    /// around a place in the Indian Ocean.
    inverted: bool,
}

fn is_pole(p: Point) -> bool {
    p.y.abs() >= 90. - NOISE
}

impl Unrolled {
    /// The zone must be to the left of the ring. `None` if it has less than three corners.
    fn new(points: &[Point], hole: bool) -> Option<Self> {
        let count = points.len().checked_sub(1)?;
        let start = points[..count].iter().position(|p| !is_pole(*p))?;
        let mut out = vec![points[start]];
        // Where the ring comes to a pole and leaves it at the same longitude.
        let mut unclear = None;
        let mut pole = None;
        for i in 1..=count {
            let next = points[(start + i) % count];
            if is_pole(next) {
                pole = Some(90_f64.copysign(next.y));
                continue;
            }
            let last = out[out.len() - 1].x;
            let mut x = near(next.x, last);
            if let Some(y) = pole.take() {
                // The zone is to the left. At the north pole that is the south if one goes west.
                if y > 0. && x > last + NOISE {
                    x -= TURN;
                } else if y < 0. && x < last - NOISE {
                    x += TURN;
                }
                out.push(Coord { x: last, y });
                if (x - last).abs() <= NOISE {
                    unclear = Some(out.len());
                }
                out.push(Coord { x, y });
            }
            out.push(Coord { x, y: next.y });
        }
        let mut turns = ((out[out.len() - 1].x - out[0].x) / TURN).round();
        if let (Some(at), true) = (unclear, turns != 0.) {
            // It goes around the pole there.
            out[at..].iter_mut().for_each(|p| p.x -= turns * TURN);
            turns = 0.;
        }
        if turns == 0. {
            let last = out.len() - 1;
            out[last] = out[0];
        }
        (out.len() > 3).then_some(Self {
            hole,
            points: out,
            turns,
            inverted: false,
        })
    }

    /// Close a ring that goes around the globe over the pole that it encloses.
    fn close(&mut self) {
        if self.turns == 0. {
            return;
        }
        let y = if (self.turns > 0.) != self.hole {
            90.
        } else {
            -90.
        };
        // Starting from the corner nearest to the pole, the way there crosses no other edge.
        let count = self.points.len() - 1;
        let to_pole = |i: &usize| (self.points[*i].y - y).abs();
        let first = (0..count).min_by(|i, j| to_pole(i).total_cmp(&to_pole(j)));
        let first = first.unwrap_or(0);
        let turn = self.turns * TURN;
        let mut points = self.points[first..count].to_vec();
        points.extend(self.points[..=first].iter().map(|p| Coord {
            x: p.x + turn,
            y: p.y,
        }));
        let (start, end) = (points[0], points[count]);
        points.extend([Coord { x: end.x, y }, Coord { x: start.x, y }, start]);
        self.points = points;
        self.turns = 0.;
    }
}

/// Put together a zone whose corners were moved to longitudes and latitudes. The inner result is
/// what is wrong with the zone.
pub(super) fn unroll(
    stage: &Stage,
    paths: &[Path],
    zone: &mut Shape,
    checker: &mut Checker,
    cancel: &AtomicBool,
) -> Result<Result<()>> {
    let mut part = 0;
    for paths in paths.chunk_by(|a, b| a.ring.part == b.ring.part) {
        let mut rings = Vec::with_capacity(paths.len());
        for path in paths {
            let from: Vec<Point> = path.corners.iter().map(|corner| corner.from).collect();
            let mut points: Vec<Point> = path.corners.iter().map(|corner| corner.to).collect();
            // Outer rings go counterclockwise around the zone, and holes clockwise.
            if (signed_area(&from) < 0.) != (path.ring.hole != stage.mirrored) {
                points.reverse();
            }
            let Some(mut ring) = Unrolled::new(&points, path.ring.hole) else {
                if path.ring.hole { continue } else { break }
            };
            if ring.turns == 0. {
                // Small errors can only turn around a ring that is about as thin as they are.
                let edges = ring.points.windows(2);
                let length: f64 = edges.map(|edge| stage.pixels(edge[1] - edge[0])).sum();
                let area = signed_area(&ring.points) / stage.grid.determinant().abs();
                let area = if ring.hole { -area } else { area };
                ring.inverted = area < -4. * TOLERANCE * length;
            }
            rings.push(ring);
        }
        let Some(outer) = rings.first() else {
            continue;
        };
        let (lo, hi) = bounds(outer.points.iter().copied());
        let is_plain = rings.iter().all(|ring| ring.turns == 0. && !ring.inverted);
        if is_plain && hi.x - lo.x <= TURN {
            for ring in rings {
                let mut points = ring.points;
                if ring.hole {
                    let (from, to) = bounds(points.iter().copied());
                    let center = middle(from, to).x;
                    let mut turn = near(center, middle(lo, hi).x) - center;
                    if from.x + turn < lo.x - NOISE {
                        turn += TURN;
                    } else if to.x + turn > hi.x + NOISE {
                        turn -= TURN;
                    }
                    points.iter_mut().for_each(|p| p.x += turn);
                }
                zone.push_ring(points, part, ring.hole);
            }
            part += 1;
            continue;
        }
        let open = match cut_open(rings, checker, cancel)? {
            Ok(open) => open,
            Err(fault) => return Ok(Err(fault)),
        };
        let parts = open.rings.last().map_or(0, |ring| ring.part + 1);
        for ring in &open.rings {
            zone.push_ring(open.ring(ring).iter().copied(), part + ring.part, ring.hole);
        }
        part += parts;
    }
    Ok(Ok(()))
}

/// Cut a part that goes around the globe at the 180th meridian. The inner result is what is wrong
/// with it.
fn cut_open(
    rings: Vec<Unrolled>,
    checker: &mut Checker,
    cancel: &AtomicBool,
) -> Result<Result<Shape>> {
    let globe = [
        (-180., -90.),
        (180., -90.),
        (180., 90.),
        (-180., 90.),
        (-180., -90.),
    ];
    let mut pieces = [Vec::new(), Vec::new()];
    // The zone is all of the globe without what its rings enclose there, unless one of them is the
    // outline of a hole that contains the rest of the globe.
    let is_inverted = |hole: bool| rings.iter().any(|ring| ring.inverted && ring.hole == hole);
    if is_inverted(false) && !is_inverted(true) {
        pieces[0].push(globe.map(Point::from).to_vec());
    }
    for mut ring in rings {
        ring.close();
        let kind = usize::from(ring.hole != ring.inverted);
        let (lo, hi) = bounds(ring.points.iter().copied());
        let first = ((-180. - hi.x) / TURN).ceil() as i64;
        let last = ((180. - lo.x) / TURN).floor() as i64;
        for turn in first..=last {
            let moved = ring.points.iter().map(|p| Coord {
                x: p.x + turn as f64 * TURN,
                y: p.y,
            });
            let moved: Vec<Point> = moved.collect();
            let mut points = clip(&clip(&moved, 0, -180., true), 0, 180., false);
            points.extend(points.first().copied());
            let (lo, hi) = bounds(points.iter().copied());
            if points.len() > 3 && lo.x < hi.x && lo.y < hi.y {
                pieces[kind].push(points);
            }
        }
    }
    let mut open = Shape::default();
    for (part, outer) in (0..).zip(&pieces[0]) {
        open.push_ring(outer.iter().copied(), part, false);
        let (lo, hi) = bounds(outer.iter().copied());
        for hole in &pieces[1] {
            let (from, to) = bounds(hole.iter().copied());
            if from.x < hi.x && to.x > lo.x && from.y < hi.y && to.y > lo.y {
                open.push_ring(hole.iter().copied(), part, true);
            }
        }
    }
    if checker.check(&open, cancel)?.is_err() {
        let mut fixed = repair(&open, checker, cancel)?;
        // That rounds. What was at a pole or the 180th meridian must stay there.
        let put_back = |v: &mut f64, limit: f64| {
            if v.abs() > limit - DEGREE_TOLERANCE {
                *v = limit.copysign(*v);
            }
        };
        for p in &mut fixed.points {
            put_back(&mut p.x, TURN / 2.);
            put_back(&mut p.y, 90.);
        }
        divide_edges(&mut fixed);
        open = fixed;
    }
    // On a map that begins again beyond its edge, a zone may cover the same places twice.
    let [outer, holes] = pieces.map(|rings| {
        let areas = rings.iter().map(|ring| signed_area(ring).abs());
        areas.sum::<f64>()
    });
    let is_twice = open.area() < (outer - holes) - 1e-6 * outer;
    Ok(if is_twice {
        Err(anyhow!(
            "geographic bounds exceeded: the zone reaches more than once around the globe"
        ))
    } else {
        Ok(open)
    })
}
