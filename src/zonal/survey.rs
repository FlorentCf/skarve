//! The first pass over the zones: read them, check them, and find out where they are.
use super::{Engine, Invalid, NAMED_FAULTS};
use crate::{
    coverage::{ZONE_BYTES, Zone},
    geometry::Reprojector,
    longitudes::Longitudes,
    model::check_cancel,
    parallel,
    shape::{Ring, Shape},
    shape_check::{Checker, repair},
};
use anyhow::{Result, bail, ensure};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Zones that a worker checks before it takes the next ones.
const ZONES_PER_CHECK: usize = 256;
/// Memory for zones that were reprojected or repaired, so that this need not be repeated.
const KEPT_BYTES: usize = 256 << 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum State {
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
    pub state: State,
    /// Whether it was reprojected or repaired.
    changed: bool,
}

impl Found {
    fn nothing(state: State) -> Self {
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
    pub found: Vec<Found>,
    /// For every group of [`ZONES_PER_CHECK`] zones those that were changed.
    changed: Vec<Shapes>,
    pub invalid: usize,
    pub faults: Vec<(usize, String)>,
}

impl Survey {
    /// Number of zones that touch the raster.
    pub fn touching(&self) -> usize {
        let found = self.found.iter();
        found.filter(|zone| zone.state == State::Ready).count()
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
    pub zone: Zone,
}

impl<'a> Reader<'a> {
    pub fn new(engine: &'a Engine<'a>) -> Result<Self> {
        let reprojector = if engine.moves {
            Reprojector::new(engine.query.crs, &engine.grid.crs)?
        } else {
            None
        };
        Ok(Self {
            engine,
            reprojector,
            longitudes: Longitudes::of(engine.grid),
            checker: Checker::default(),
            zone: Zone::default(),
        })
    }

    /// Read a zone. Its outline is then clear, and in the CRS and longitudes of the raster.
    /// Returns whether it had to be changed for that, or `None` if there is no geometry.
    fn read(&mut self, index: usize) -> Result<Option<bool>> {
        let query = self.engine.query;
        let world = &mut self.zone.world;
        if !query.zones.read(index, world, query.cancel)? || world.points.is_empty() {
            return Ok(None);
        }
        let mut changed = false;
        if let Err(fault) = self.checker.check(world, query.cancel)? {
            ensure!(query.invalid == Invalid::Repair, "{fault}");
            *world = repair(world, &mut self.checker, query.cancel)?;
            changed = true;
        }
        if let Some(reprojector) = &mut self.reprojector {
            reprojector.move_corners(world, query.cancel)?;
            changed = true;
        }
        if let Some(longitudes) = &self.longitudes {
            changed |= longitudes.bring(world, &mut self.checker, query.cancel)?;
        }
        Ok((!world.points.is_empty()).then_some(changed))
    }

    /// Read a zone that the first pass has found to be good.
    pub fn read_again(&mut self, survey: &Survey, position: usize) -> Result<()> {
        let query = self.engine.query;
        let index = survey.first + position;
        let world = &mut self.zone.world;
        if !survey.found[position].changed {
            query.zones.read(index, world, query.cancel)?;
        } else if !survey.changed[position / ZONES_PER_CHECK].get(index, world) {
            self.read(index)?;
        }
        self.place()
    }

    fn place(&mut self) -> Result<()> {
        (self.zone).place(self.engine.grid, ZONE_BYTES, self.engine.query.cancel)
    }

    fn survey(&mut self, index: usize) -> Result<Found> {
        let Some(changed) = self.read(index)? else {
            return Ok(Found::nothing(State::Empty));
        };
        self.place()?;
        let window = self.zone.window;
        let outside = window[0] >= window[2] || window[1] >= window[3];
        Ok(Found {
            window: window.map(|v| v as u32),
            corners: self.zone.vertices() as u32,
            state: if outside {
                State::Outside
            } else {
                State::Ready
            },
            changed,
        })
    }
}

impl Engine<'_> {
    /// Read and check some zones, and find out where they are.
    pub(super) fn survey(&self, first: usize, count: usize) -> Result<Survey> {
        let (cancel, bytes) = (self.query.cancel, AtomicUsize::new(0));
        let groups = parallel::map_with(
            self.threads,
            count.div_ceil(ZONES_PER_CHECK),
            cancel,
            || Reader::new(self),
            |reader, group| {
                let begin = group * ZONES_PER_CHECK;
                let mut all = Vec::with_capacity(ZONES_PER_CHECK);
                let (mut changed, mut faults) = (Shapes::default(), Vec::new());
                for position in begin..(begin + ZONES_PER_CHECK).min(count) {
                    let index = first + position;
                    let found = reader.survey(index).or_else(|fault| {
                        check_cancel(cancel)?;
                        faults.push((index, format!("{fault:#}")));
                        anyhow::Ok(Found::nothing(State::Invalid))
                    })?;
                    if found.changed {
                        let shape = &reader.zone.world;
                        let size = std::mem::size_of_val(&shape.points[..])
                            + std::mem::size_of_val(&shape.rings[..]);
                        if bytes.fetch_add(size, Ordering::Relaxed) + size <= KEPT_BYTES {
                            changed.add(index, shape);
                        }
                    }
                    all.push(found);
                }
                Ok((all, changed, faults))
            },
        )?;
        let mut survey = Survey {
            first,
            found: Vec::with_capacity(count),
            changed: Vec::with_capacity(groups.len()),
            invalid: 0,
            faults: Vec::new(),
        };
        for (found, changed, faults) in groups {
            survey.found.extend(found);
            survey.changed.push(changed);
            survey.invalid += faults.len();
            survey.faults.extend(faults);
            survey.faults.truncate(NAMED_FAULTS);
        }
        if survey.invalid > 0 && self.query.invalid != Invalid::Null {
            bail!("{}", self.explain(&survey));
        }
        Ok(survey)
    }

    fn explain(&self, survey: &Survey) -> String {
        let count = survey.invalid;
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
