//! The first pass over the zones: read them, check them, and find out where they are.
use super::{Engine, Invalid, NAMED_FAULTS};
use crate::{
    coverage::{ZONE_BYTES, Zone},
    longitudes::{Longitudes, check_edges, divide_edges},
    model::check_cancel,
    parallel,
    reproject::Reprojector,
    shape::{Ring, Shape},
    shape_check::{Checker, repair},
};
use anyhow::{Error, Result, bail, ensure};
use std::{
    mem::{size_of_val, swap},
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

/// Zones that a worker checks before it takes the next ones.
const ZONES_PER_CHECK: usize = 256;
/// Corners of all zones that are moved to another CRS at once, unless a single one has more.
const CORNERS_AT_ONCE: usize = 1 << 15;
/// Memory for zones that were reprojected or repaired, so that this need not be repeated.
const KEPT_BYTES: usize = 256 << 20;
/// Memory for already-placed zones kept from `survey` into `measure` to avoid re-placing.
const PLACED_BYTES: usize = 64 << 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Placed {
    /// Touches the raster.
    Ready,
    /// Lies outside the raster.
    Outside,
    /// Has no geometry.
    Empty,
    Invalid,
}

/// What is known about a zone.
#[derive(Clone, Copy, Debug)]
pub(super) struct Found {
    /// Pixels it can touch: `[x0, y0, x1, y1]`.
    window: [u32; 4],
    pub corners: u32,
    pub state: Placed,
    /// Whether it was reprojected or repaired.
    changed: bool,
}

impl Found {
    fn nothing(state: Placed) -> Self {
        Self {
            window: [0; 4],
            corners: 0,
            state,
            changed: false,
        }
    }

    pub fn window(&self) -> [usize; 4] {
        self.window.map(|v| v as usize)
    }

    /// Number of pixels in the window.
    pub fn pixels(&self) -> u64 {
        let [x0, y0, x1, y1] = self.window.map(u64::from);
        (x1 - x0) * (y1 - y0)
    }
}

pub(super) struct Survey {
    /// Index of the first zone.
    pub first: usize,
    /// Zones grouped together per parallel survey chunk.
    zones_per_group: usize,
    pub found: Vec<Found>,
    /// Shrunk placed zones kept in memory when within [`PLACED_BYTES`].
    pub placed: Vec<Option<Arc<Zone>>>,
    /// For every group of `zones_per_group` zones those that were changed.
    changed: Vec<Shapes>,
    /// What is wrong with the first zones that are not valid.
    pub faults: Vec<(usize, String)>,
}

impl Survey {
    /// Number of zones that touch the raster.
    pub fn touching(&self) -> usize {
        let found = self.found.iter();
        found.filter(|zone| zone.state == Placed::Ready).count()
    }

    /// Number of zones that are missing, or have no corners.
    pub fn empty(&self) -> usize {
        let found = self.found.iter();
        found.filter(|zone| zone.state == Placed::Empty).count()
    }

    /// The zones that are not valid.
    pub fn invalid(&self) -> impl Iterator<Item = usize> {
        let found = (self.first..).zip(&self.found);
        let found = found.filter(|(_, zone)| zone.state == Placed::Invalid);
        found.map(|(index, _)| index)
    }
}

/// Many shapes in one.
#[derive(Default)]
struct Shapes {
    all: Shape,
    /// Index of a zone, and where its points and rings end.
    ends: Vec<(usize, usize, usize)>,
}

impl Shapes {
    fn add(&mut self, index: usize, shape: &Shape) {
        self.all.append(shape);
        self.ends
            .push((index, self.all.points.len(), self.all.rings.len()));
    }

    /// Copy a zone to `shape`. Returns `false` if it was not kept.
    fn get(&self, index: usize, shape: &mut Shape) -> bool {
        let Ok(at) = self.ends.binary_search_by_key(&index, |e| e.0) else {
            return false;
        };
        let (points, rings) = at
            .checked_sub(1)
            .map_or((0, 0), |before| (self.ends[before].1, self.ends[before].2));
        let (_, points_end, rings_end) = self.ends[at];
        let first_part = self.all.rings[rings].part;
        shape.clear();
        shape
            .points
            .extend_from_slice(&self.all.points[points..points_end]);
        shape
            .rings
            .extend(self.all.rings[rings..rings_end].iter().map(|r| Ring {
                start: r.start - points,
                end: r.end - points,
                part: r.part - first_part,
                ..*r
            }));
        true
    }
}

/// Reads zones and places them on the raster.
pub(super) struct Reader<'a> {
    engine: &'a Engine<'a>,
    reprojector: Option<Reprojector>,
    longitudes: Option<Longitudes>,
    checker: Checker,
    /// The zones that were read last, whether each was changed, and what is wrong with it.
    shapes: Vec<Shape>,
    notes: Vec<(bool, Option<Error>)>,
    pub zone: Zone,
}

impl<'a> Reader<'a> {
    pub fn new(engine: &'a Engine<'a>) -> Result<Self> {
        let reprojector = engine.route.as_ref().map(Reprojector::new).transpose()?;
        Ok(Self {
            engine,
            reprojector,
            longitudes: Longitudes::of(engine.grid),
            checker: Checker::default(),
            shapes: Vec::new(),
            notes: Vec::new(),
            zone: Zone::default(),
        })
    }

    /// Read one or more of some zones and return how many. Those with a clear area are then in
    /// the CRS and longitudes of the raster.
    fn read(&mut self, zones: Range<usize>) -> Result<usize> {
        let cancel = self.engine.query.cancel;
        self.notes.clear();
        let mut corners = 0;
        for index in zones {
            let count = self.notes.len();
            if self.shapes.len() == count {
                self.shapes.push(Shape::default());
            }
            let note = self.read_one(index, count).map_or_else(
                |fault| {
                    self.shapes[count].clear();
                    (false, Some(fault))
                },
                |changed| (changed, None),
            );
            self.notes.push(note);
            corners += self.shapes[count].points.len();
            // One by one if there is nothing to move, because each is then used right away.
            if self.reprojector.is_none() || corners >= CORNERS_AT_ONCE {
                break;
            }
        }
        let shapes = &mut self.shapes[..self.notes.len()];
        if let Some(reprojector) = &mut self.reprojector {
            let faults = reprojector.apply(shapes, false, cancel)?;
            for (note, fault) in self.notes.iter_mut().zip(faults) {
                *note = (true, note.1.take().or(fault));
            }
        }
        if let Some(longitudes) = &self.longitudes {
            for (shape, note) in shapes.iter_mut().zip(&mut self.notes) {
                if note.1.is_none() {
                    match longitudes.bring(shape, &mut self.checker, cancel) {
                        Ok(changed) => note.0 |= changed,
                        Err(fault) => note.1 = Some(fault),
                    }
                }
            }
        }
        // Being stopped is not the fault of a zone.
        check_cancel(cancel)?;
        Ok(self.notes.len())
    }

    /// Read a zone and make its area clear. Returns whether that needed a change.
    fn read_one(&mut self, index: usize, place: usize) -> Result<bool> {
        let query = self.engine.query;
        let shape = &mut self.shapes[place];
        if !query.zones.read(index, shape, query.cancel)? {
            shape.clear();
        }
        let Err(fault) = self.checker.check(shape, query.cancel)? else {
            return Ok(false);
        };
        ensure!(query.invalid == Invalid::Repair, "{fault}");
        let route = self.engine.route.as_ref();
        let in_degrees = route.map_or(self.longitudes.is_some(), |route| route.from_degrees());
        if in_degrees {
            check_edges(shape)?;
        }
        *shape = repair(shape, &mut self.checker, query.cancel)?;
        if in_degrees {
            divide_edges(shape);
        }
        Ok(true)
    }

    /// Read a zone that the first pass has found to be good.
    pub fn read_again(&mut self, survey: &Survey, position: usize) -> Result<()> {
        let query = self.engine.query;
        let index = survey.first + position;
        let world = &mut self.zone.world;
        if !survey.found[position].changed {
            query.zones.read(index, world, query.cancel)?;
        } else if !survey.changed[position / survey.zones_per_group].get(index, world) {
            self.read(index..index + 1)?;
            swap(&mut self.zone.world, &mut self.shapes[0]);
        }
        self.place()
    }

    fn place(&mut self) -> Result<()> {
        (self.zone).place(self.engine.grid, ZONE_BYTES, self.engine.query.cancel)
    }

    /// Find out where one of the zones is that were read last.
    fn find(&mut self, place: usize) -> Result<Found> {
        let (changed, fault) = &mut self.notes[place];
        let changed = *changed;
        if let Some(fault) = fault.take() {
            return Err(fault);
        }
        swap(&mut self.zone.world, &mut self.shapes[place]);
        if self.zone.world.points.is_empty() {
            return Ok(Found::nothing(Placed::Empty));
        }
        self.place()?;
        let window = self.zone.window;
        let outside = window[0] >= window[2] || window[1] >= window[3];
        Ok(Found {
            window: window.map(|v| v as u32),
            corners: self.zone.vertices() as u32,
            state: if outside {
                Placed::Outside
            } else {
                Placed::Ready
            },
            changed,
        })
    }
}

impl Engine<'_> {
    /// Read and check some zones, and find out where they are.
    pub(super) fn survey(&self, first: usize, count: usize) -> Result<Survey> {
        let (cancel, bytes, placed_bytes) =
            (self.query.cancel, AtomicUsize::new(0), AtomicUsize::new(0));
        let zones_per_group = if count == 0 {
            1
        } else {
            (count / (self.threads * 4).max(1)).clamp(1, ZONES_PER_CHECK)
        };
        let groups = parallel::map_with(
            self.threads,
            count.div_ceil(zones_per_group),
            cancel,
            || Reader::new(self),
            |reader, group| {
                let begin = group * zones_per_group;
                let end = (begin + zones_per_group).min(count);
                let mut all = Vec::with_capacity(end - begin);
                let mut placed = Vec::with_capacity(end - begin);
                let (mut changed, mut faults) = (Shapes::default(), Vec::new());
                while begin + all.len() < end {
                    let next = first + begin + all.len();
                    for place in 0..reader.read(next..first + end)? {
                        let index = next + place;
                        let found = reader.find(place).or_else(|fault| {
                            check_cancel(cancel)?;
                            faults.push((index, format!("{fault:#}")));
                            anyhow::Ok(Found::nothing(Placed::Invalid))
                        })?;
                        if found.changed {
                            let shape = &reader.zone.world;
                            let size =
                                size_of_val(&shape.points[..]) + size_of_val(&shape.rings[..]);
                            if bytes.fetch_add(size, Ordering::Relaxed) + size <= KEPT_BYTES {
                                changed.add(index, shape);
                            }
                        }
                        let kept_zone = if found.state == Placed::Ready
                            && placed_bytes.load(Ordering::Relaxed) < PLACED_BYTES
                        {
                            let mut z = std::mem::take(&mut reader.zone);
                            z.shrink();
                            let z_bytes = z.retained_bytes();
                            if placed_bytes.fetch_add(z_bytes, Ordering::Relaxed) + z_bytes
                                <= PLACED_BYTES
                            {
                                Some(Arc::new(z))
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        placed.push(kept_zone);
                        all.push(found);
                    }
                }
                Ok((all, placed, changed, faults))
            },
        )?;
        let mut survey = Survey {
            first,
            zones_per_group,
            found: Vec::with_capacity(count),
            placed: Vec::with_capacity(count),
            changed: Vec::with_capacity(groups.len()),
            faults: Vec::new(),
        };
        for (found, placed, changed, faults) in groups {
            survey.found.extend(found);
            survey.placed.extend(placed);
            survey.changed.push(changed);
            survey.faults.extend(faults);
            survey.faults.truncate(NAMED_FAULTS);
        }
        if !survey.faults.is_empty() && self.query.invalid != Invalid::Null {
            bail!("{}", self.explain(&survey));
        }
        Ok(survey)
    }

    fn explain(&self, survey: &Survey) -> String {
        let count = survey.invalid().count();
        let mut text = match count {
            1 => "1 zone is not valid".to_owned(),
            _ => format!("{count} zones are not valid"),
        };
        for (index, fault) in &survey.faults {
            text += &format!("; zone {index}: {fault}");
        }
        if count > survey.faults.len() {
            text += "; and so on";
        }
        text += " (zones are counted from 0). Pass invalid=\"null\" to leave such zones empty";
        if self.query.invalid == Invalid::Error {
            text += ", or invalid=\"repair\" to resolve outlines that cross themselves";
        }
        text
    }
}
