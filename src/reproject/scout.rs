//! Finds out how a projection behaves around a raster.
use super::{
    Area, FAR, LONG_DEGREES, MAX_ROUNDS, Point, STRAIGHT, Stage, ZERO, distance, ground, is_finite,
    middle, near,
};
use crate::{
    crs::are_degrees,
    longitudes::TURN,
    model::Grid,
    projection::{Projection, geographic},
    shape::{bounds, signed_area},
};
use anyhow::{Result, anyhow, ensure};
use geo::Coord;

/// The projection is looked at in so many steps along each side of a raster or an area.
const STEPS: usize = 16;
/// Number of nodes in a row of a net.
const ROW: usize = STEPS + 1;
/// How often an area is divided at most.
const MAX_DEPTH: usize = 8;

/// The way from the CRS of some zones to that of a raster. `None` if it is the same.
pub(super) fn stages(from: &str, grid: &Grid) -> Result<Option<Vec<Stage>>> {
    let Some(mut there) = Projection::new(from, &grid.crs)? else {
        return Ok(None);
    };
    let to_degrees = are_degrees(&grid.crs);
    let degrees = if to_degrees {
        grid.crs.clone()
    } else {
        geographic(&grid.crs)?
    };
    let turned = is_turned(from, &degrees)?;
    // The edge of a map is hardly ever a line of the same longitude on a globe that was turned.
    if to_degrees || !turned {
        if let Some(stage) = Scout::stage(&mut there, from, grid, turned)? {
            return Ok(Some(vec![stage]));
        }
    }
    // From one map to another, over longitudes and latitudes. They need to be as exact as they
    // will be on the raster.
    let (place, size) = pixel_in_degrees(grid, &degrees)?;
    let globe = Grid {
        width: 1,
        height: 1,
        transform: [place.x, size, 0., place.y, 0., -size],
        crs: degrees.clone(),
    };
    let mut stages = Vec::new();
    for (from, grid) in [(from, &globe), (&degrees, grid)] {
        let stage = match Projection::new(from, &grid.crs)? {
            Some(mut there) => {
                let turned = is_turned(from, &grid.crs)?;
                Scout::stage(&mut there, from, grid, turned)?
            }
            None => None,
        };
        let way = || anyhow!("no way from {from} to {}", grid.crs);
        stages.push(stage.ok_or_else(way)?);
    }
    Ok(Some(stages))
}

/// Whether two CRSs have different poles. Otherwise their longitudes differ at most by a shift that
/// is about the same everywhere. `false` if one of them is a map.
fn is_turned(one: &str, other: &str) -> Result<bool> {
    // Definitions of such a CRS always say that it was derived from another one.
    let is_derived = |crs: &str| {
        let crs = crs.to_ascii_uppercase();
        let words = ["OB_TRAN", "DERIVING", "DERIVEDGEO", "ROTATED", "ROTATION"];
        words.iter().any(|word| crs.contains(word))
    };
    if ![one, other].into_iter().all(are_degrees) || ![one, other].into_iter().any(is_derived) {
        return Ok(false);
    }
    let Some(mut there) = Projection::new(one, other)? else {
        return Ok(false);
    };
    let nodes = net((-180., -80.).into(), (180., 80.).into());
    let mut images = nodes.clone();
    there.apply(&mut images)?;
    let shifts = nodes.iter().zip(&images).map(|(a, b)| near(b.x - a.x, 0.));
    let mut shifts = shifts.filter(|shift| shift.is_finite());
    let first = shifts.next().unwrap_or(0.);
    Ok(shifts.any(|shift| (near(shift, first) - first).abs() > 1.))
}

/// Where a pixel near the center of a raster is, and the size of the smallest one in degrees.
fn pixel_in_degrees(grid: &Grid, degrees: &str) -> Result<(Point, f64)> {
    let nodes = net(ZERO, size(grid));
    let corners = nodes.iter().flat_map(|p| {
        let corners = [(0., 0.), (1., 0.), (0., 1.)];
        corners.map(|(x, y)| Point::from(grid.pixel_to_world(p.x + x, p.y + y)))
    });
    let mut corners: Vec<Point> = corners.collect();
    if let Some(mut back) = Projection::new(&grid.crs, degrees)? {
        back.apply(&mut corners)?;
    }
    let sizes = corners.chunks(3).flat_map(|corner| {
        let narrow = corner[0].y.to_radians().cos();
        [corner[1], corner[2]].map(|p| {
            let x = near(p.x - corner[0].x, 0.) * narrow;
            x.hypot(p.y - corner[0].y)
        })
    });
    let least = sizes.filter(|size| *size > 0.).fold(1., f64::min);
    let far = |k: &usize| (k / ROW).abs_diff(STEPS / 2) + (k % ROW).abs_diff(STEPS / 2);
    let known = (0..ROW * ROW).filter(|k| is_finite(corners[3 * k]));
    let place = known.min_by_key(far).map_or(ZERO, |k| corners[3 * k]);
    Ok((place, least.max(1e-12)))
}

fn size(grid: &Grid) -> Point {
    (grid.width as f64, grid.height as f64).into()
}

/// Points at equal distances over a rectangle, row by row.
fn net(lo: Point, hi: Point) -> Vec<Point> {
    let at = |lo: f64, hi: f64, i: usize| {
        if i == STEPS {
            hi
        } else {
            lo + (hi - lo) * (i as f64 / STEPS as f64)
        }
    };
    let rows = (0..ROW).map(|j| at(lo.y, hi.y, j));
    rows.flat_map(|y| {
        (0..ROW).map(move |i| Coord {
            x: at(lo.x, hi.x, i),
            y,
        })
    })
    .collect()
}

/// Every three nodes of a net that follow each other in a row, a column, or diagonally.
fn triples() -> impl Iterator<Item = [usize; 3]> {
    (0..ROW * ROW).flat_map(|k| {
        let (right, down) = (k % ROW + 2 < ROW, k + 2 * ROW < ROW * ROW);
        let steps = [
            right.then_some(1),
            down.then_some(ROW),
            (right && down).then_some(ROW + 1),
        ];
        let steps = steps.into_iter().flatten();
        steps.map(move |step| [k, k + step, k + 2 * step])
    })
}

/// The first node of each cell of a net.
fn cells() -> impl Iterator<Item = usize> {
    (0..STEPS * ROW).filter(|k| k % ROW < STEPS)
}

/// The outline of a cell.
fn outline(nodes: &[Point], k: usize) -> [Point; 5] {
    [k, k + 1, k + ROW + 1, k + ROW, k].map(|k| nodes[k])
}

/// Places that a raster shows without coming to the edge of its map.
struct Sheet {
    shift: Point,
    nodes: usize,
    lo: Point,
    hi: Point,
}

struct Sheets {
    sheets: Vec<Sheet>,
    /// The largest difference between neighboring nodes of the net over the raster.
    spacing: Point,
    /// Whether all of the raster shows some place.
    all: bool,
    /// What the nodes of the net show. Not finite if that is nothing.
    places: Vec<Point>,
    /// See [`Stage`].
    mirrored: bool,
}

struct Scout<'a> {
    there: &'a mut Projection,
    /// `None` if the projection only works in one direction.
    back: Option<Projection>,
    grid: &'a Grid,
    /// Whether the zones are in degrees.
    degrees: bool,
}

impl<'a> Scout<'a> {
    /// `None` if the zones have to be moved to longitudes and latitudes first.
    fn stage(
        there: &'a mut Projection,
        from: &str,
        grid: &'a Grid,
        turned: bool,
    ) -> Result<Option<Stage>> {
        let from_degrees = are_degrees(from);
        let mut scout = Self {
            there,
            back: Projection::new(&grid.crs, from).unwrap_or_default(),
            grid,
            degrees: from_degrees,
        };
        let mut stage = Stage {
            from: from.to_owned(),
            grid: grid.clone(),
            from_degrees,
            to_degrees: are_degrees(&grid.crs),
            unrolls: false,
            mirrored: false,
            areas: Vec::new(),
            inner: (ZERO, ZERO),
            straight: 0.,
            long: if from_degrees {
                LONG_DEGREES
            } else {
                f64::INFINITY
            },
            density: 1.,
        };
        let Sheets {
            sheets,
            spacing,
            all,
            places,
            mirrored,
        } = scout.sheets()?;
        if stage.to_degrees {
            stage.mirrored = mirrored;
            stage.unrolls = !from_degrees || turned;
            if let (true, [sheet]) = (all, &sheets[..])
                && !(stage.unrolls && scout.has_pole(sheet.lo, sheet.hi)?)
            {
                stage.inner = (sheet.lo, sheet.hi);
                stage.straight = scout.straight(sheet.lo, sheet.hi, &places)?;
            }
            return Ok(Some(stage));
        }
        if !from_degrees && !(all && sheets.len() == 1) {
            return Ok(None);
        }
        let poles = if from_degrees {
            scout.poles()?
        } else {
            [false; 2]
        };
        for sheet in &sheets {
            let is_alone = sheets.len() == 1;
            let (mut lo, mut hi) = if all || !is_alone {
                scout.around(sheet, spacing, all, poles)?
            } else {
                // A part of the raster that no node of the net has found could show anything.
                ((-180., -90.).into(), (180., 90.).into())
            };
            // What the raster shows twice counts once.
            if let Some(west) = stage.areas.iter().map(|a| a.lo.x).reduce(f64::min) {
                let east = stage.areas.iter().map(|a| a.hi.x);
                let east = east.fold(west, f64::max);
                if sheet.lo.x < west {
                    (lo.x, hi.x) = (lo.x.max(east - TURN), hi.x.min(west));
                } else {
                    (lo.x, hi.x) = (lo.x.max(east), hi.x.min(west + TURN));
                }
                if lo.x >= hi.x {
                    continue;
                }
            }
            let mut areas = scout.divide(lo, hi, sheet.shift)?;
            if !from_degrees {
                // One area without any edge of the map, or the way over longitudes and latitudes.
                if areas.len() != 1 || (areas[0].lo, areas[0].hi) != (lo, hi) {
                    return Ok(None);
                }
                stage.long = (hi.x - lo.x).max(hi.y - lo.y) / 8.;
            }
            if let (true, true, [area]) = (all, is_alone, &areas[..])
                && !area.round
            {
                stage.inner = (area.lo, area.hi);
                stage.straight = scout.straight(area.lo, area.hi, &places)?;
            }
            if let (true, true, [area]) = (all, is_alone, &mut areas[..]) {
                scout.widen(area)?;
            }
            stage.areas.extend(areas);
        }
        ensure!(
            !stage.areas.is_empty(),
            "the raster is at a position that does not exist in its CRS, {}",
            grid.crs
        );
        stage.density = scout.density(&stage.areas)?;
        for area in &mut stage.areas {
            // From pixels to the CRS of the raster.
            let (x, y) = grid.pixel_to_world(area.shift.x, area.shift.y);
            let (left, top) = (grid.transform[0], grid.transform[3]);
            area.shift = (x - left, y - top).into();
        }
        Ok(Some(stage))
    }

    /// Move points to the raster. The result is in pixels.
    fn look(&mut self, mut points: Vec<Point>) -> Result<Vec<Point>> {
        self.there.apply(&mut points)?;
        for p in &mut points {
            *p = self.grid.world_to_pixel(p.x, p.y).into();
        }
        Ok(points)
    }

    /// Find the places that the raster shows.
    fn sheets(&mut self) -> Result<Sheets> {
        // Slightly inside of the raster: a point on the edge of a map may come back at the other
        // end.
        let size = size(self.grid);
        let nodes = net(size * 1e-7, size * (1. - 1e-7));
        let world = nodes.iter().map(|p| self.grid.pixel_to_world(p.x, p.y));
        let mut places: Vec<Point> = world.map(Point::from).collect();
        match &mut self.back {
            Some(back) => back.apply(&mut places)?,
            None => places.fill((f64::NAN, f64::NAN).into()),
        }
        let again = self.look(places.clone())?;
        // A place that comes back somewhere else is beyond the edge of the map. There some maps
        // begin again, with the same distance everywhere.
        let shifts: Vec<Point> = nodes.iter().zip(&again).map(|(a, b)| *a - *b).collect();
        let is_same = |a: Point, b: Point| (a.x - b.x).abs() < 0.1 && (a.y - b.y).abs() < 0.1;
        let good: Vec<bool> = (0..nodes.len())
            .map(|k| {
                let first = (k / ROW).saturating_sub(1).min(STEPS - 2);
                let mut others = (first..first + 3).map(|j| shifts[j * ROW + k % ROW]);
                is_same(shifts[k], ZERO)
                    || self.degrees && others.all(|other| is_same(other, shifts[k]))
            })
            .collect();
        if self.degrees {
            unroll_net(&mut places, &good);
        }
        // Neighbors that belong to the same sheet.
        let pairs = (0..places.len()).flat_map(|k| {
            let right = (k % ROW < STEPS).then_some(k + 1);
            let down = (k + ROW < ROW * ROW).then_some(k + ROW);
            [right, down]
                .into_iter()
                .flatten()
                .map(move |other| (k, other))
        });
        let pairs = pairs.filter(|&(a, b)| good[a] && good[b] && is_same(shifts[a], shifts[b]));
        let steps = pairs.map(|(a, b)| places[b] - places[a]);
        let (_, spacing) = bounds(steps.map(|step| (step.x.abs(), step.y.abs()).into()));
        let mut sheets: Vec<Sheet> = Vec::new();
        for (k, &place) in places.iter().enumerate().filter(|&(k, _)| good[k]) {
            let shift = if is_same(shifts[k], ZERO) {
                ZERO
            } else {
                shifts[k]
            };
            let known = sheets.iter_mut().find(|s| is_same(s.shift, shift));
            if let Some(sheet) = known {
                sheet.nodes += 1;
                (sheet.lo, sheet.hi) = bounds([sheet.lo, sheet.hi, place]);
            } else {
                sheets.push(Sheet {
                    shift,
                    nodes: 1,
                    lo: place,
                    hi: place,
                });
            }
        }
        sheets.sort_by_key(|sheet| std::cmp::Reverse(sheet.nodes));
        if sheets.is_empty() {
            sheets.push(Sheet {
                shift: ZERO,
                nodes: 0,
                lo: ZERO,
                hi: ZERO,
            });
        }
        let nowhere = (f64::NAN, f64::NAN).into();
        for (place, _) in places.iter_mut().zip(&good).filter(|(_, good)| !**good) {
            *place = nowhere;
        }
        // A circle to the left on the raster should also be one in the CRS of the zones.
        let world: Vec<Point> = nodes
            .iter()
            .map(|p| self.grid.pixel_to_world(p.x, p.y).into())
            .collect();
        let sides = cells().map(|k| {
            let [here, there] = [&places, &world].map(|n| signed_area(&outline(n, k)));
            here * there
        });
        let votes = sides.filter(|side| *side != 0. && side.is_finite());
        Ok(Sheets {
            sheets,
            spacing,
            all: good.iter().all(|&good| good),
            mirrored: votes.map(f64::signum).sum::<f64>() < 0.,
            places,
        })
    }

    /// Whether a pole of the longitudes and latitudes of the raster is in a rectangle. Around it,
    /// even very short edges become curves.
    fn has_pole(&mut self, lo: Point, hi: Point) -> Result<bool> {
        let Some(back) = &mut self.back else {
            return Ok(true);
        };
        let along = (0..STEPS).map(|i| i as f64 * TURN / STEPS as f64 - 180.);
        let poles = along.flat_map(|x| [-90., 90.].map(|y| Coord { x, y }));
        let mut poles: Vec<Point> = poles.collect();
        back.apply(&mut poles)?;
        let more = (hi - lo) / STEPS as f64;
        let (lo, hi) = (lo - more, hi + more);
        let within = |p: &Point| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y;
        Ok(poles.iter().any(within))
    }

    /// Whether the south and the north pole are on the raster, or close to it.
    fn poles(&mut self) -> Result<[bool; 2]> {
        let mut found = [false; 2];
        let size = size(self.grid);
        let more = size * (2. / STEPS as f64);
        for (found, y) in found.iter_mut().zip([-90., 90.]) {
            let along = (0..STEPS).map(|i| Coord {
                x: i as f64 * TURN / STEPS as f64 - 180.,
                y,
            });
            let points = self.look(along.collect())?;
            *found = points.iter().any(|p| {
                p.x >= -more.x && p.x <= size.x + more.x && p.y >= -more.y && {
                    p.y <= size.y + more.y
                }
            });
        }
        Ok(found)
    }

    /// The surroundings of a sheet, with some distance from the raster if the map has that.
    fn around(
        &mut self,
        sheet: &Sheet,
        spacing: Point,
        all: bool,
        poles: [bool; 2],
    ) -> Result<(Point, Point)> {
        // As far as the next node would be, and two pixels.
        let pixels = self.grid.width.min(self.grid.height) as f64 / STEPS as f64;
        let more = spacing * (1. + 2. / pixels);
        let mut best = None;
        for part in [1., 1. / 8., 1. / 64., 0.] {
            let (mut lo, mut hi) = (sheet.lo - more * part, sheet.hi + more * part);
            if self.degrees {
                (lo.y, hi.y) = (lo.y.max(-90.), hi.y.min(90.));
                if poles[0] || !all {
                    lo.y = -90.;
                }
                if poles[1] || !all {
                    hi.y = 90.;
                }
                if poles[0] || poles[1] || hi.x - lo.x >= TURN {
                    (lo.x, hi.x) = (-180., 180.);
                }
            }
            best.get_or_insert((lo, hi));
            if self.look(net(lo, hi))?.into_iter().all(is_finite) {
                return Ok((lo, hi));
            }
        }
        Ok(best.expect("the first one"))
    }

    /// The longitudes in a rectangle at which the map is cut open, such as the 180th meridian.
    fn cuts(&mut self, lo: Point, hi: Point) -> Result<Vec<f64>> {
        struct Gap {
            ends: [Point; 2],
            images: [Point; 2],
            width: f64,
        }
        let nodes = net(lo, hi);
        let images = self.look(nodes.clone())?;
        let mut gaps: Vec<Gap> = (0..nodes.len() - 1)
            .filter(|k| k % ROW < STEPS)
            .map(|k| Gap {
                ends: [nodes[k], nodes[k + 1]],
                images: [images[k], images[k + 1]],
                width: distance(images[k], images[k + 1]),
            })
            .filter(|gap| gap.width > 1.)
            .collect();
        for round in 0..MAX_ROUNDS {
            let points = gaps.iter().map(|gap| middle(gap.ends[0], gap.ends[1]));
            let images = self.look(points.collect())?;
            let mut images = images.into_iter();
            gaps.retain_mut(|gap| {
                let image = images.next().expect("one for each");
                let [left, right] = gap.images.map(|end| distance(end, image));
                let straight = middle(gap.images[0], gap.images[1]);
                if round == 0 && distance(image, straight) <= gap.width / 4. {
                    return false;
                }
                let end = usize::from(left >= right);
                gap.ends[end] = middle(gap.ends[0], gap.ends[1]);
                gap.images[end] = image;
                // The images of two places that come closer do the same, except at a cut.
                left.max(right) > gap.width / 1000.
            });
        }
        let cuts = gaps.iter().map(|gap| {
            let x = middle(gap.ends[0], gap.ends[1]).x;
            let round = (x * 1e6).round() / 1e6;
            if (x - round).abs() < 1e-9 { round } else { x }
        });
        let mut cuts: Vec<f64> = cuts.collect();
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-7);
        Ok(cuts)
    }

    /// Whether the map continues in the same place at another longitude.
    fn continues(&mut self, x: [f64; 2], lo: f64, hi: f64) -> Result<bool> {
        let rows = (0..ROW).map(|j| lo + (hi - lo) * (j as f64 / STEPS as f64));
        let points = rows.flat_map(|y| x.map(|x| Coord { x, y })).collect();
        let images = self.look(points)?;
        Ok(images.chunks(2).all(|pair| {
            let gap = distance(pair[0], pair[1]);
            gap.is_nan() || gap < 1.
        }))
    }

    /// Divide the surroundings of a sheet so that no part has an edge of the map inside.
    fn divide(&mut self, lo: Point, hi: Point, shift: Point) -> Result<Vec<Area>> {
        let whole = Area {
            lo,
            hi,
            outer: (lo, hi),
            shift,
            round: false,
        };
        let mut good = Vec::new();
        if !self.degrees {
            self.keep_good(whole, 0, &mut good)?;
            return Ok(good);
        }
        let mut starts = self.cuts(lo, hi)?;
        let is_round = hi.x - lo.x >= TURN && self.continues([lo.x, hi.x], lo.y, hi.y)?;
        if is_round && starts.is_empty() {
            let round = true;
            self.keep_good(Area { round, ..whole }, 0, &mut good)?;
            return Ok(good);
        }
        let mut ends = starts.clone();
        if is_round {
            // Start at a cut instead of the 180th meridian.
            ends.rotate_left(1);
            *ends.last_mut().expect("there is a cut") += TURN;
        } else {
            starts.insert(0, lo.x);
            ends.push(hi.x);
        }
        for (west, east) in starts.into_iter().zip(ends) {
            if east <= west {
                continue;
            }
            let mut area = whole;
            (area.lo.x, area.hi.x) = (west, east);
            // The projection puts a cut itself on one of its two sides.
            if !self.continues([west, west + 1e-9], lo.y, hi.y)? {
                area.lo.x += 1e-9;
            }
            if !self.continues([east - 1e-9, east], lo.y, hi.y)? {
                area.hi.x -= 1e-9;
            }
            self.keep_good(area, 0, &mut good)?;
        }
        Ok(good)
    }

    /// Keep the parts of an area that touch the raster, and where the map has neither holes nor
    /// edges.
    fn keep_good(&mut self, area: Area, depth: usize, good: &mut Vec<Area>) -> Result<()> {
        let images = self.look(net(area.lo, area.hi))?;
        let (lo, hi) = bounds(images.iter().copied().filter(|p| is_finite(*p)));
        let more = (hi - lo) / STEPS as f64;
        let size = size(self.grid);
        let touches = lo.x + area.shift.x - more.x <= size.x + 1.
            && lo.y + area.shift.y - more.y <= size.y + 1.
            && hi.x + area.shift.x + more.x >= -1.
            && hi.y + area.shift.y + more.y >= -1.;
        if !touches {
            return Ok(());
        }
        if is_smooth(&images) {
            let outer = (area.lo, area.hi);
            good.push(Area { outer, ..area });
        } else if depth < MAX_DEPTH {
            let center = middle(area.lo, area.hi);
            for (west, east) in [(area.lo.x, center.x), (center.x, area.hi.x)] {
                for (south, north) in [(area.lo.y, center.y), (center.y, area.hi.y)] {
                    let quarter = Area {
                        lo: (west, south).into(),
                        hi: (east, north).into(),
                        round: false,
                        ..area
                    };
                    self.keep_good(quarter, depth + 1, good)?;
                }
            }
        }
        Ok(())
    }

    /// Find out how far around an area the map goes on without an edge.
    fn widen(&mut self, area: &mut Area) -> Result<()> {
        let mut more = (area.hi - area.lo) * 0.5;
        for _ in 0..MAX_ROUNDS {
            let (mut lo, mut hi) = (area.lo - more, area.hi + more);
            if self.degrees {
                (lo.y, hi.y) = (lo.y.max(-90.), hi.y.min(90.));
                if area.round {
                    (lo.x, hi.x) = (area.lo.x, area.hi.x);
                } else if hi.x - lo.x > TURN {
                    let center = middle(lo, hi).x;
                    (lo.x, hi.x) = (center - TURN / 2., center + TURN / 2.);
                }
            }
            let images = self.look(net(lo, hi))?;
            let is_far = images.iter().any(|p| p.x.abs().max(p.y.abs()) > FAR);
            if (lo, hi) == area.outer || is_far || !is_smooth(&images) {
                break;
            }
            area.outer = (lo, hi);
            more = more * 2.;
        }
        Ok(())
    }

    /// The square of the length up to which edges stay straight enough in a rectangle, and at the
    /// places in it that the raster shows.
    fn straight(&mut self, lo: Point, hi: Point, places: &[Point]) -> Result<f64> {
        let every_other = |k: &usize| k / ROW % 2 == 0 && k % ROW % 2 == 0;
        let centers = [&net(lo, hi)[..], places].map(|nodes| {
            let nodes = (0..nodes.len()).filter(every_other).map(|k| nodes[k]);
            nodes.collect::<Vec<Point>>()
        });
        let centers = centers.concat();
        let inside = |p: Point| Coord {
            x: p.x.clamp(lo.x, hi.x),
            y: p.y.clamp(lo.y, hi.y),
        };
        let mut straight = (distance(lo, hi) / 8.).powi(2);
        for _ in 0..MAX_ROUNDS {
            let half = straight.sqrt() / 2.;
            let steps = [(1., 0.), (0., 1.), (0.7, 0.7), (0.7, -0.7)];
            let points = centers.iter().flat_map(|&center| {
                steps.iter().flat_map(move |&(x, y)| {
                    let step = Coord { x, y } * half;
                    let ends = [inside(center - step), inside(center + step)];
                    [ends[0], middle(ends[0], ends[1]), ends[1]]
                })
            });
            let points: Vec<Point> = points.collect();
            let images = self.look(points.clone())?;
            let mut most = 0_f64;
            for (edge, image) in points.chunks(3).zip(images.chunks(3)) {
                let length = distance(edge[0], edge[2]);
                if length > 0. {
                    let bend = distance(image[1], middle(image[0], image[2])) / (length * length);
                    // It leaves the map if that is not a number.
                    most = most.max(if bend.is_nan() { f64::INFINITY } else { bend });
                }
            }
            // Elsewhere they may bend twice as much.
            let enough = STRAIGHT / (2. * most).max(1e-300);
            if straight <= enough {
                return Ok(straight);
            }
            straight = (enough / 2.).max(straight / 1e6);
        }
        Ok(0.)
    }

    /// The size on the raster of one unit of [`ground`], where a map is closest to the center of
    /// the raster.
    fn density(&mut self, areas: &[Area]) -> Result<f64> {
        let center = size(self.grid) * 0.5;
        let (mut nearest, mut density) = (f64::INFINITY, 1.);
        for area in areas {
            let nodes = net(area.lo, area.hi);
            let images = self.look(nodes.clone())?;
            for k in cells() {
                let image = outline(&images, k);
                let far = distance(middle(image[0], image[2]) + area.shift, center);
                let there = ground(&image, false) * self.grid.determinant().abs();
                let here = ground(&outline(&nodes, k), self.degrees);
                if far < nearest && there > 0. && here > 0. {
                    (nearest, density) = (far, there / here);
                }
            }
        }
        Ok(density)
    }
}

/// Whether a map has neither holes nor edges between the nodes of a net, given their places on it
/// in pixels.
fn is_smooth(images: &[Point]) -> bool {
    images.iter().all(|p| is_finite(*p))
        && triples().all(|[a, b, c]| {
            let width = distance(images[a], images[c]);
            width <= 1. || distance(images[b], middle(images[a], images[c])) < 0.35 * width
        })
}

/// Make the longitudes of the good nodes of a net continuous.
fn unroll_net(places: &mut [Point], good: &[bool]) {
    let mut done = vec![false; places.len()];
    let mut first = None;
    for start in 0..places.len() {
        if !good[start] || done[start] {
            continue;
        }
        let other = *first.get_or_insert(places[start].x);
        places[start].x = near(places[start].x, other);
        done[start] = true;
        let mut open = vec![start];
        while let Some(k) = open.pop() {
            let (i, j) = (k % ROW, k / ROW);
            let around = [
                (i > 0).then(|| k - 1),
                (i < STEPS).then(|| k + 1),
                (j > 0).then(|| k - ROW),
                (j < STEPS).then(|| k + ROW),
            ];
            for other in around.into_iter().flatten() {
                if good[other] && !done[other] {
                    places[other].x = near(places[other].x, places[k].x);
                    done[other] = true;
                    open.push(other);
                }
            }
        }
    }
}
