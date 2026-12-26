//! Moving zones to the CRS of a raster.
//!
//! An edge of a zone is straight in the CRS of the zone, as GeoJSON defines it. On the raster it
//! may be a curve, and then gets as many corners as it takes to follow that curve.
//!
//! A map projection is made for one region, or has an edge somewhere, like a map of the world. So
//! [`scout`] finds out first which places the raster shows and where its map has an edge. A part
//! of a zone that does not lie in one of these [`Area`]s is cut to them. Of what lies far away
//! only the size is kept.
use crate::{
    coverage::clip,
    longitudes::{GLOBE, NOISE, TOLERANCE as DEGREE_TOLERANCE, TURN, divide_edges},
    model::{Grid, check_cancel},
    per_process::PerProcess,
    projection::Projection,
    shape::{Ring, Shape, bounds, signed_area},
    shape_check::{Checker, repair},
};
use anyhow::{Error, Result, anyhow, ensure};
use geo::Coord;
use std::sync::{Arc, Mutex, PoisonError, atomic::AtomicBool};

mod globe;
mod scout;

type Point = Coord<f64>;

/// An edge that would bend by more pixels than this is divided. The rest gets one more corner,
/// a third farther out than the curve. The zone then has the right size, and no point of its
/// outline is more than about a ten-thousandth of a pixel from where it belongs.
const TOLERANCE: f64 = 3e-4;
/// Edges that bend by less, in pixels, stay straight.
const STRAIGHT: f64 = 1e-4;
/// An edge in degrees that is longer than this is divided in any case.
const LONG_DEGREES: f64 = 5.;
/// An edge with more pixels than this is divided at least once, because a curve that is shaped
/// like an S crosses the straight line in the middle.
const LONG_PIXELS: f64 = 64.;
/// How often an edge is divided at most.
const MAX_ROUNDS: usize = 45;
/// How far from a raster a corner may be, in pixels.
const FAR: f64 = 1e8;
/// Reprojectors that are kept for the next zone.
const IDLE: usize = 32;

const ZERO: Point = Coord { x: 0., y: 0. };

fn middle(a: Point, b: Point) -> Point {
    Coord {
        x: 0.5 * (a.x + b.x),
        y: 0.5 * (a.y + b.y),
    }
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

fn is_finite(p: Point) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

/// Of all longitudes that mean the same place as `x`, the one nearest to another longitude.
fn near(x: f64, other: f64) -> f64 {
    x + TURN * ((other - x) / TURN).round()
}

/// How much ground a ring encloses, in some unit. In degrees, the same square counts less if it
/// is farther north.
fn ground(points: &[Point], degrees: bool) -> f64 {
    if !degrees {
        return signed_area(points).abs();
    }
    let edges = points.windows(2).map(|edge| {
        let [a, b] = [edge[0], edge[1]].map(|p| p.y.to_radians());
        // The mean of the sine of the latitude along the edge.
        let half = (b - a) / 2.;
        let mean = ((a + b) / 2.).sin() * if half == 0. { 1. } else { half.sin() / half };
        (edge[1].x - edge[0].x).to_radians() * mean
    });
    edges.sum::<f64>().abs()
}

/// A rectangle in the CRS of the zones in which places next to each other are also next to each
/// other on the map.
#[derive(Clone, Copy, Debug)]
struct Area {
    /// The raster, or a part of it, and some distance around that.
    lo: Point,
    hi: Point,
    /// A larger rectangle, or the same, in which that is still true. A part of a zone that lies
    /// in there need not be cut.
    outer: (Point, Point),
    /// Added to what the projection returns, for a raster that goes beyond the edge of its map.
    shift: Point,
    /// Whether one can go around the globe without coming to an edge of the map.
    round: bool,
}

/// What has to be known about a raster and its projection to move zones there.
#[derive(Debug)]
struct Stage {
    from: String,
    grid: Grid,
    /// Whether coordinates are longitudes and latitudes in degrees.
    from_degrees: bool,
    to_degrees: bool,
    /// Whether the longitudes of the raster jump somewhere where the coordinates of the zones do
    /// not. That is so if the zones are on a map, or if the globe was turned: the rasters of some
    /// climate models have their own north pole.
    unrolls: bool,
    /// Whether east and west are the wrong way around in the CRS of the zones.
    mirrored: bool,
    /// Where a zone can touch the raster. Empty for a raster in degrees, which has no edges:
    /// [`crate::longitudes`] finds a zone wherever it is.
    areas: Vec<Area>,
    /// An edge between two corners in this rectangle is straight enough if the square of its
    /// length is at most `straight`.
    inner: (Point, Point),
    straight: f64,
    /// A longer edge is divided in any case.
    long: f64,
    /// The size on the raster of one unit of [`ground`].
    density: f64,
}

/// How to move zones to a raster. Threads share it.
#[derive(Debug)]
pub(crate) struct Route {
    stages: Vec<Stage>,
}

impl Route {
    /// `None` if the zones are already in the CRS of the raster.
    pub fn new(from: &str, grid: &Grid) -> Result<Option<Self>> {
        let stages = scout::stages(from, grid)?;
        Ok(stages.map(|stages| Self { stages }))
    }

    /// Whether the zones are in degrees.
    pub fn from_degrees(&self) -> bool {
        self.stages[0].from_degrees
    }

    fn leads(&self, from: &str, grid: &Grid) -> bool {
        let (first, last) = (&self.stages[0], &self.stages[self.stages.len() - 1]);
        first.from == from && last.grid == *grid
    }
}

/// A corner of a zone, before and after it was moved.
#[derive(Clone, Copy, Debug)]
struct Corner {
    from: Point,
    to: Point,
    /// Whether the edge to the next corner may need more corners.
    open: bool,
}

/// A ring on its way to the raster.
#[derive(Debug)]
struct Path {
    zone: usize,
    ring: Ring,
    /// See [`Area::shift`].
    shift: Point,
    corners: Vec<Corner>,
    open: bool,
}

impl Path {
    fn new(zone: usize, ring: Ring, shift: Point, points: impl Iterator<Item = Point>) -> Self {
        let corners = points.map(|from| Corner {
            from,
            to: from,
            open: false,
        });
        Self {
            zone,
            ring,
            shift,
            corners: corners.collect(),
            open: false,
        }
    }
}

/// Moves zones to the CRS of a raster. Every thread needs its own.
pub(crate) struct Reprojector {
    route: Arc<Route>,
    projections: Vec<Projection>,
    checker: Checker,
}

static POOL: PerProcess<Mutex<Vec<Reprojector>>> = PerProcess::new();

impl Reprojector {
    pub fn new(route: &Arc<Route>) -> Result<Self> {
        let projections = route.stages.iter().map(|stage| {
            let projection = Projection::new(&stage.from, &stage.grid.crs)?;
            projection.ok_or_else(|| anyhow!("{} has changed", stage.from))
        });
        Ok(Self {
            projections: projections.collect::<Result<_>>()?,
            route: route.clone(),
            checker: Checker::default(),
        })
    }

    /// Use a reprojector that was needed before, or make one. `None` if the zones are already in
    /// the CRS of the raster.
    pub fn with<T>(
        from: &str,
        grid: &Grid,
        work: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<Option<T>> {
        let pool = || POOL.get().lock().unwrap_or_else(PoisonError::into_inner);
        let mut idle = pool();
        let known = idle.iter().position(|r| r.route.leads(from, grid));
        let known = known.map(|at| idle.remove(at));
        drop(idle);
        let mut reprojector = match known {
            Some(reprojector) => reprojector,
            None => match Route::new(from, grid)? {
                Some(route) => Self::new(&Arc::new(route))?,
                None => return Ok(None),
            },
        };
        let result = work(&mut reprojector);
        let mut idle = pool();
        let oldest = (idle.len() >= IDLE).then(|| idle.remove(0));
        idle.push(reprojector);
        drop((idle, oldest));
        result.map(Some)
    }

    /// Move zones, each of which has a clear area. Returns for each why it cannot be moved. If
    /// moving makes two edges cross that did not cross before, the overlap is resolved.
    ///
    /// With `all_parts`, those far away from the raster are moved, too, if they have a place on
    /// its map. The result is then the same for all rasters that show other places of that map.
    pub fn apply(
        &mut self,
        zones: &mut [Shape],
        all_parts: bool,
        cancel: &AtomicBool,
    ) -> Result<Vec<Option<Error>>> {
        let mut faults: Vec<_> = zones.iter().map(|_| None).collect();
        for (stage, projection) in self.route.stages.iter().zip(&mut self.projections) {
            let mut paths = Vec::new();
            let mut kept = vec![1.; zones.len()];
            for (index, zone) in zones.iter().enumerate() {
                check_cancel(cancel)?;
                if faults[index].is_none() && !zone.points.is_empty() {
                    let checker = &mut self.checker;
                    match stage.cut(index, zone, all_parts, &mut paths, checker, cancel) {
                        Ok(share) => kept[index] = share,
                        Err(fault) => faults[index] = Some(fault),
                    }
                }
            }
            stage.follow(projection, &mut paths, cancel)?;
            let mut paths = paths.into_iter().peekable();
            for (index, zone) in zones.iter_mut().enumerate() {
                check_cancel(cancel)?;
                let mut mine = Vec::new();
                while let Some(path) = paths.next_if(|path| path.zone == index) {
                    mine.push(path);
                }
                if faults[index].is_none() && !zone.points.is_empty() {
                    faults[index] = stage
                        .finish(zone, &mine, kept[index], &mut self.checker, cancel)?
                        .err();
                }
            }
        }
        Ok(faults)
    }
}

impl Stage {
    /// Size of a zone on the ground.
    fn size(&self, zone: &Shape) -> f64 {
        let sizes = zone.rings.iter().map(|ring| {
            let size = ground(zone.ring(ring), self.from_degrees);
            if ring.hole { -size } else { size }
        });
        sizes.sum()
    }

    /// Latitudes that are a tiny bit beyond a pole have no place on a map.
    fn clamp(&self, p: Point) -> Point {
        let y = if self.from_degrees {
            p.y.clamp(-90., 90.)
        } else {
            p.y
        };
        Coord { x: p.x, y }
    }

    /// Cut a zone to the areas of the raster. Returns which share of it is there.
    fn cut(
        &self,
        index: usize,
        zone: &Shape,
        all_parts: bool,
        paths: &mut Vec<Path>,
        checker: &mut Checker,
        cancel: &AtomicBool,
    ) -> Result<f64> {
        let (lo, hi) = bounds(zone.points.iter().copied());
        if self.from_degrees {
            GLOBE.check(zone, lo, hi)?;
            if hi.x - lo.x > TURN + NOISE {
                // Fails if two parts cover the same place.
                GLOBE.bring(&mut zone.clone(), checker, cancel)?;
            }
        }
        if self.to_degrees {
            paths.extend(zone.rings.iter().map(|ring| {
                let points = zone.ring(ring).iter().map(|p| self.clamp(*p));
                Path::new(index, *ring, ZERO, points)
            }));
            return Ok(1.);
        }
        let mut is_cut = false;
        let mut kept = 0.;
        let mut part = 0;
        let mut rings = &zone.rings[..];
        while let Some(&Ring { part: name, .. }) = rings.first() {
            let count = rings.iter().take_while(|r| r.part == name).count();
            let (these, others) = rings.split_at(count);
            rings = others;
            let (lo, hi) = bounds(zone.ring(&these[0]).iter().copied());
            ensure!(
                !self.from_degrees || hi.x - lo.x <= TURN + 2. * DEGREE_TOLERANCE,
                "geographic bounds exceeded: the zone reaches from longitude {} to {}, which is \
                 more than once around the globe",
                lo.x,
                hi.x
            );
            let places = self.areas.iter().flat_map(|area| {
                let near = if all_parts {
                    area.outer
                } else {
                    (area.lo, area.hi)
                };
                let turns = self.turns(area.round, near, lo, hi);
                turns
                    .into_iter()
                    .map(move |x| (area, near, Coord { x, y: 0. }))
            });
            let mut is_whole = false;
            for (area, near, turn) in places {
                let (lo, hi) = (self.clamp(lo + turn), self.clamp(hi + turn));
                let (first, last) = area.outer;
                is_whole = lo.y >= first.y
                    && hi.y <= last.y
                    && (area.round || lo.x >= first.x - NOISE && hi.x <= last.x + NOISE);
                let pieces = these.iter().map(|ring| {
                    let points = zone.ring(ring).iter().map(|p| {
                        let mut p = self.clamp(*p + turn);
                        if is_whole && !area.round {
                            // A corner on the 180th meridian belongs to both ends of a map.
                            p.x = p.x.clamp(first.x, last.x);
                        }
                        p
                    });
                    (*ring, points.collect::<Vec<_>>())
                });
                let mut pieces: Vec<(Ring, Vec<Point>)> = pieces.collect();
                if !is_whole {
                    clip_rings(&mut pieces, near, area.round);
                }
                for (ring, points) in pieces {
                    let size = ground(&points, self.from_degrees);
                    kept += if ring.hole { -size } else { size };
                    let ring = Ring { part, ..ring };
                    paths.push(Path::new(index, ring, area.shift, points.into_iter()));
                }
                part += 1;
                if is_whole {
                    break;
                }
            }
            is_cut |= !is_whole;
        }
        if !is_cut {
            return Ok(1.);
        }
        let share = kept / self.size(zone);
        Ok(if share > 1. - 1e-9 { 1. } else { share.max(0.) })
    }

    /// The degrees by which a part can be moved around the globe to touch an area, which reaches
    /// from one corner to another.
    fn turns(&self, round: bool, area: (Point, Point), lo: Point, hi: Point) -> Vec<f64> {
        if hi.y <= area.0.y || lo.y >= area.1.y {
            return Vec::new();
        }
        if round {
            return vec![0.];
        }
        let (west, east) = (area.0.x, area.1.x);
        if !self.from_degrees {
            let touches = hi.x > west && lo.x < east;
            return if touches { vec![0.] } else { Vec::new() };
        }
        let first = ((west - hi.x) / TURN).ceil() as i64;
        let last = ((east - lo.x) / TURN).floor() as i64;
        let turns = (first..=last).map(|turn| turn as f64 * TURN);
        turns
            .filter(|turn| hi.x + turn > west + NOISE && lo.x + turn < east - NOISE)
            .collect()
    }

    /// A distance on the raster in pixels.
    fn pixels(&self, d: Point) -> f64 {
        let [_, a, b, _, c, e] = self.grid.transform;
        if b == 0. && c == 0. {
            return (d.x / a).hypot(d.y / e);
        }
        let x = (e * d.x - b * d.y) / self.grid.determinant();
        let y = (a * d.y - c * d.x) / self.grid.determinant();
        x.hypot(y)
    }

    /// From one place on the raster to another, which may be on the other side of the 180th
    /// meridian.
    fn step(&self, a: Point, b: Point) -> Point {
        let mut step = b - a;
        if self.unrolls {
            step.x = near(step.x, 0.);
        }
        step
    }

    /// Move points to the raster.
    fn project(
        &self,
        projection: &mut Projection,
        from: &[Point],
        to: &mut Vec<Point>,
    ) -> Result<()> {
        to.clear();
        to.extend_from_slice(from);
        projection.apply(to)?;
        if self.from_degrees && self.to_degrees && !self.unrolls {
            // The projection returns longitudes from -180 to 180.
            for (to, from) in to.iter_mut().zip(from) {
                to.x = near(to.x, from.x);
            }
        }
        Ok(())
    }

    /// Whether an edge is so short that it stays straight.
    fn is_short(&self, a: Point, b: Point) -> bool {
        let (lo, hi) = self.inner;
        let inside = |p: Point| p.x >= lo.x && p.y >= lo.y && p.x <= hi.x && p.y <= hi.y;
        let step = b - a;
        step == ZERO || step.x * step.x + step.y * step.y <= self.straight && inside(a) && inside(b)
    }

    /// Move the corners of all paths, and add corners where an edge becomes a curve.
    fn follow(
        &self,
        projection: &mut Projection,
        paths: &mut [Path],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let (mut from, mut to) = (Vec::new(), Vec::new());
        let corners = paths.iter().flat_map(|path| &path.corners);
        from.extend(corners.map(|corner| corner.from));
        self.project(projection, &from, &mut to)?;
        let mut moved = to.iter();
        for path in &mut *paths {
            for (corner, to) in path.corners.iter_mut().zip(&mut moved) {
                corner.to = *to;
            }
            for i in 1..path.corners.len() {
                let open = !self.is_short(path.corners[i - 1].from, path.corners[i].from);
                path.corners[i - 1].open = open;
                path.open |= open;
            }
        }
        for round in 0..MAX_ROUNDS {
            check_cancel(cancel)?;
            from.clear();
            for path in paths.iter().filter(|path| path.open) {
                let edges = path.corners.windows(2).filter(|edge| edge[0].open);
                from.extend(edges.map(|edge| middle(edge[0].from, edge[1].from)));
            }
            if from.is_empty() {
                break;
            }
            self.project(projection, &from, &mut to)?;
            let mut middles = from.iter().zip(&to);
            for path in paths.iter_mut().filter(|path| path.open) {
                path.open = false;
                let before = std::mem::take(&mut path.corners);
                path.corners.reserve(before.len() + before.len() / 4 + 4);
                for (i, &corner) in before.iter().enumerate() {
                    if !corner.open {
                        path.corners.push(corner);
                        continue;
                    }
                    let next = before[i + 1];
                    let (&from, &to) = middles.next().expect("one for each open edge");
                    let (first, second) = (self.step(corner.to, to), self.step(to, next.to));
                    let whole = first + second;
                    // From the middle of the straight line to that of the curve.
                    let bend = (first - second) * 0.5;
                    let is_long = distance(corner.from, next.from) > self.long
                        || self.to_degrees && whole.x.abs().max(whole.y.abs()) > LONG_DEGREES
                        || round == 0 && self.pixels(whole) > LONG_PIXELS;
                    let open = is_long || self.pixels(bend) > TOLERANCE;
                    path.open |= open;
                    path.corners.push(Corner { open, ..corner });
                    if open {
                        path.corners.push(Corner { from, to, open });
                    } else if self.pixels(bend) > STRAIGHT {
                        let to = to + bend / 3.;
                        path.corners.push(Corner { from, to, open });
                    }
                }
            }
        }
        Ok(())
    }

    /// Put a zone together after its rings were moved.
    fn finish(
        &self,
        zone: &mut Shape,
        paths: &[Path],
        kept: f64,
        checker: &mut Checker,
        cancel: &AtomicBool,
    ) -> Result<Result<()>> {
        let mut corners = paths.iter().flat_map(|path| &path.corners);
        if let Some(corner) = corners.find(|corner| !is_finite(corner.to)) {
            return Ok(Err(anyhow!(
                "CRS coordinate reprojection failed: ({}, {}) has no place in the CRS of the \
                 raster",
                corner.from.x,
                corner.from.y
            )));
        }
        let size = if kept < 1. { self.size(zone) } else { 0. };
        zone.clear();
        if self.unrolls {
            if let Err(fault) = globe::unroll(self, paths, zone, checker, cancel)? {
                return Ok(Err(fault));
            }
        } else {
            for path in paths {
                let corners = path.corners.iter().map(|corner| corner.to + path.shift);
                zone.push_ring(corners, path.ring.part, path.ring.hole);
            }
        }
        if checker.check(zone, cancel)?.is_err() {
            *zone = repair(zone, checker, cancel)?;
            if self.to_degrees {
                divide_edges(zone);
            }
        }
        if kept < 1. {
            // The projection does not enlarge all places by the same factor. That of the part on
            // the raster is taken for the rest, too.
            let rest = if kept > 1e-3 {
                zone.area() * (1. / kept - 1.)
            } else {
                size * (1. - kept) * self.density
            };
            self.add_square(zone, rest / self.grid.determinant().abs());
        }
        Ok(Ok(()))
    }

    /// Add a square with as many pixels as the part of a zone that lies far away. It is to the
    /// lower right of the raster and of the rest of the zone.
    fn add_square(&self, zone: &mut Shape, pixels: f64) {
        let side = pixels.sqrt().clamp(1e-3, FAR);
        let (lo, hi) = bounds(zone.points.iter().copied());
        let corners = [(lo.x, lo.y), (hi.x, lo.y), (hi.x, hi.y), (lo.x, hi.y)];
        let corners = corners.map(|(x, y)| self.grid.world_to_pixel(x, y).into());
        let raster = (self.grid.width as f64, self.grid.height as f64).into();
        let last = corners
            .into_iter()
            .filter(|p| is_finite(*p))
            .chain([raster]);
        let first = bounds(last).1 + (2., 2.).into();
        let corners = [(0., 0.), (0., side), (side, side), (side, 0.), (0., 0.)];
        let corners = corners.map(|(x, y)| {
            let corner = self.grid.pixel_to_world(first.x + x, first.y + y);
            corner.into()
        });
        let part = zone.rings.last().map_or(0, |ring| ring.part + 1);
        zone.push_ring(corners, part, false);
    }
}

/// Cut the rings of a part to a rectangle, or to a belt around the globe.
fn clip_rings(rings: &mut Vec<(Ring, Vec<Point>)>, (lo, hi): (Point, Point), round: bool) {
    let mut sides = vec![(1, lo.y, true), (1, hi.y, false)];
    if !round {
        sides.extend([(0, lo.x, true), (0, hi.x, false)]);
    }
    for &(axis, bound, keep_greater) in &sides {
        for (_, points) in &mut *rings {
            *points = clip(points, axis, bound, keep_greater);
            points.extend(points.first().copied());
        }
    }
    // Where a ring leaves the rectangle and comes back several times, edges along the side lie on
    // top of each other. They only cancel if they have the same corners.
    for (axis, bound, _) in sides {
        let across = |p: Point| if axis == 0 { p.x } else { p.y };
        let along = |p: Point| if axis == 0 { p.y } else { p.x };
        let on_side = rings.iter().flat_map(|(_, points)| points);
        let on_side = on_side.filter(|p| across(**p) == bound).map(|p| along(*p));
        let mut corners: Vec<f64> = on_side.collect();
        corners.sort_by(f64::total_cmp);
        corners.dedup();
        if corners.len() < 3 {
            continue;
        }
        for (_, points) in &mut *rings {
            let before = std::mem::take(points);
            for edge in before.windows(2) {
                points.push(edge[0]);
                if edge.iter().any(|p| across(*p) != bound) {
                    continue;
                }
                let (a, b) = (along(edge[0]), along(edge[1]));
                let first = corners.partition_point(|v| *v <= a.min(b));
                let last = corners.partition_point(|v| *v < a.max(b));
                let between = corners.get(first..last).unwrap_or_default().iter();
                let point = |v: &f64| {
                    if axis == 0 {
                        Coord { x: bound, y: *v }
                    } else {
                        Coord { x: *v, y: bound }
                    }
                };
                if a < b {
                    points.extend(between.map(point));
                } else {
                    points.extend(between.rev().map(point));
                }
            }
            points.extend(before.last().copied());
        }
    }
    rings.retain(|(_, points)| {
        let (lo, hi) = bounds(points.iter().copied());
        points.len() > 3 && lo.x < hi.x && lo.y < hi.y
    });
}

#[cfg(test)]
mod tests;
