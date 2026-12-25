//! One table for several rasters, and weights that are stored in another raster.
//!
//! Rasters with the same pixels are measured together, so that the pixels of the zones are found
//! only once. While that takes, they are bands of a [`StackSource`], and the weights are one more
//! band of it. If the pixels of the weights are not those of the rasters, but consist of them, or
//! the other way round, or both consist of the same smaller ones, these are what is measured.
#[cfg(test)]
use super::LIMITS;
use super::{Column, Invalid, Limits, NAMED_FAULTS, Query, Statistic, Weighting, Zones};
use crate::{
    alignment::{Fit, common_grid},
    projection::{is_same, title},
    source::{MAX_BANDS, SharedSource},
    stack_source::{Placed, StackSource},
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, atomic::AtomicBool},
};

/// Most rasters that are measured together.
const MOST_TOGETHER: usize = 1024;

/// A raster and the bands of it that are measured.
pub(crate) struct Chosen {
    /// For messages, if there are several.
    pub name: String,
    pub raster: Arc<SharedSource>,
    pub bands: Vec<usize>,
}

impl Chosen {
    pub fn copy(&self) -> Self {
        Self {
            name: self.name.clone(),
            raster: Arc::clone(&self.raster),
            bands: self.bands.clone(),
        }
    }
}

/// What the pixels weigh in weighted statistics.
pub(crate) enum Weights {
    None,
    /// Their area on the ground.
    Area,
    /// What is stored in a band of each raster itself.
    Own(usize),
    /// What is stored in a band of another raster.
    Other(Arc<SharedSource>, usize),
}

impl Weights {
    pub fn copy(&self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Area => Self::Area,
            Self::Own(band) => Self::Own(*band),
            Self::Other(raster, band) => Self::Other(Arc::clone(raster), *band),
        }
    }
}

/// Like [`Query`], for several rasters.
pub(crate) struct Queries<'a> {
    pub rasters: Vec<Chosen>,
    pub weights: Weights,
    pub zones: &'a dyn Zones,
    /// CRS of the zones. If they do not say it, it is that of the rasters.
    pub crs: Option<&'a str>,
    pub reproject: bool,
    pub nodata: Vec<f64>,
    pub statistics: Vec<Statistic>,
    pub invalid: Invalid,
    pub threads: Option<usize>,
    pub cancel: &'a AtomicBool,
}

/// Like [`Table`](super::Table), for several rasters.
#[derive(Debug)]
pub(crate) struct Tables {
    pub zones: usize,
    /// All columns of the first raster, then those of the next one.
    pub columns: Vec<Column>,
    /// Number of zones that touch each raster.
    pub touching: Vec<usize>,
    /// Number of zones that are missing, or have no corners.
    pub empty: usize,
    /// Rasters that the weights do not touch.
    pub weightless: Vec<usize>,
    /// Number of zones that are not valid for some of the rasters, and the reasons for the first.
    pub invalid: usize,
    pub faults: Vec<Fault>,
    /// The same number for the raster with the fewest of them.
    pub least_invalid: usize,
}

/// Why a zone has no values.
#[derive(Debug, PartialEq)]
pub(crate) struct Fault {
    pub zone: usize,
    /// The rasters for which it has none, or nothing if that is so for all of them.
    pub rasters: Vec<usize>,
    pub what: String,
}

/// The zones that are not valid for some rasters. In another CRS, this can be other ones.
#[derive(Default)]
pub(super) struct Refused {
    zones: BTreeSet<usize>,
    least: Option<usize>,
    /// The rasters for which something is wrong with a zone.
    faults: BTreeMap<(usize, String), BTreeSet<usize>>,
}

impl Refused {
    /// Add those of some rasters, and what is wrong with the first of them.
    pub fn add(
        &mut self,
        rasters: impl IntoIterator<Item = usize>,
        zones: &[usize],
        faults: Vec<(usize, String)>,
    ) {
        let rasters: BTreeSet<usize> = rasters.into_iter().collect();
        self.zones.extend(zones);
        let least = self.least.unwrap_or(zones.len());
        self.least = Some(least.min(zones.len()));
        for fault in faults {
            self.faults.entry(fault).or_default().extend(&rasters);
        }
    }

    /// Number of zones that are not valid for one of the rasters.
    pub fn len(&self) -> usize {
        self.zones.len()
    }

    /// Number of zones that are not valid for the raster with the fewest of them.
    pub fn least(&self) -> usize {
        self.least.unwrap_or(0)
    }

    /// What is wrong with the first zones, given the number of rasters.
    pub fn faults(self, rasters: usize) -> Vec<Fault> {
        // No raster can miss one of these, because all have named as many of their first ones.
        let first = self.faults.into_iter().take(NAMED_FAULTS);
        let fault = |((zone, what), names): (_, BTreeSet<usize>)| Fault {
            zone,
            rasters: match names.len() == rasters {
                true => Vec::new(),
                false => names.into_iter().collect(),
            },
            what,
        };
        first.map(fault).collect()
    }
}

/// What there is to do for [`Queries`].
pub(crate) struct Plan {
    parts: Vec<Part>,
    /// Rasters that the weights do not touch.
    weightless: Vec<usize>,
}

/// Rasters that are measured together.
struct Part {
    source: Arc<SharedSource>,
    /// Bands of `source`, and for each its raster and its position in the bands of that.
    bands: Vec<usize>,
    origins: Vec<[usize; 2]>,
    weights: Weighting,
    /// Positions in [`Queries::statistics`].
    statistics: Vec<usize>,
}

impl Queries<'_> {
    #[cfg(test)]
    pub fn run(&self) -> Result<Tables> {
        self.measure(self.plan()?, LIMITS)
    }

    /// Check that the rasters, the zones and the weights go together, without reading them.
    pub fn plan(&self) -> Result<Plan> {
        let mut plan = Plan {
            parts: Vec::new(),
            weightless: Vec::new(),
        };
        for group in self.groups() {
            let grid = |raster: usize| &self.rasters[raster].raster.metadata().grid;
            if self.crs.is_none() {
                ensure!(
                    is_same(&grid(0).crs, &grid(group[0]).crs)?,
                    "the zones do not say their CRS, and the rasters have different ones: raster \
                     {} is in {}, and raster {} in {}",
                    self.rasters[0].name,
                    title(&grid(0).crs),
                    self.rasters[group[0]].name,
                    title(&grid(group[0]).crs)
                );
            }
            let moves = super::moves(self.crs(), grid(group[0]), self.reproject);
            let found = moves.and_then(|_| self.parts(&group, &mut plan.weightless));
            plan.parts.extend(self.about(group[0], found)?);
        }
        plan.weightless.sort_unstable();
        Ok(plan)
    }

    pub fn measure(&self, plan: Plan, limits: Limits) -> Result<Tables> {
        let mut all = Tables {
            zones: self.zones.len(),
            columns: Vec::new(),
            touching: vec![0; self.rasters.len()],
            empty: 0,
            weightless: plan.weightless,
            invalid: 0,
            faults: Vec::new(),
            least_invalid: 0,
        };
        let mut refused = Refused::default();
        for part in &plan.parts {
            let statistics = part.statistics.iter().map(|&i| self.statistics[i]);
            let query = Query {
                source: part.source.as_ref(),
                zones: self.zones,
                crs: self.crs(),
                reproject: self.reproject,
                bands: part.bands.clone(),
                weights: part.weights,
                nodata: self.nodata.clone(),
                statistics: statistics.collect(),
                invalid: self.invalid,
                threads: self.threads,
                cancel: self.cancel,
            };
            let table = self.about(part.origins[0][0], super::run_with(&query, limits))?;
            all.columns.extend(table.columns.into_iter().map(|column| {
                let [raster, band] = part.origins[column.band];
                Column {
                    raster,
                    band,
                    statistic: part.statistics[column.statistic],
                    ..column
                }
            }));
            for &[raster, _] in &part.origins {
                all.touching[raster] = table.touching;
            }
            all.empty = table.empty;
            let rasters = part.origins.iter().map(|&[raster, _]| raster);
            refused.add(rasters, &table.invalid, table.faults);
        }
        (all.invalid, all.least_invalid) = (refused.len(), refused.least());
        all.faults = refused.faults(self.rasters.len());
        // The columns of classes keep their order.
        (all.columns).sort_by_key(|column| [column.raster, column.band, column.statistic]);
        Ok(all)
    }

    /// The CRS of the zones.
    pub fn crs(&self) -> &str {
        let first = || &self.rasters[0].raster.metadata().grid.crs[..];
        self.crs.unwrap_or_else(first)
    }

    /// If there are several rasters, let a message say which one it is about.
    fn about<T>(&self, raster: usize, result: Result<T>) -> Result<T> {
        match &self.rasters[..] {
            [_] => result,
            rasters => result.with_context(|| format!("raster {}", rasters[raster].name)),
        }
    }

    /// Divide the rasters into those that are measured together. They have exactly the same grid, so
    /// that the results for a raster do not depend on the others.
    fn groups(&self) -> Vec<Vec<usize>> {
        let mut groups: Vec<(Vec<usize>, usize)> = Vec::new();
        for (i, own) in self.rasters.iter().enumerate() {
            let own = own.raster.metadata();
            // A query has the same weights for all of its bands.
            let can_join = !matches!(self.weights, Weights::Own(_));
            let group = groups.iter_mut().find(|(group, bands)| {
                can_join
                    && group.len() < MOST_TOGETHER
                    && bands + own.bands.len() <= MAX_BANDS
                    && self.rasters[group[0]].raster.metadata().grid == own.grid
            });
            match group {
                Some((group, bands)) => {
                    group.push(i);
                    *bands += own.bands.len();
                }
                None => groups.push((vec![i], own.bands.len())),
            }
        }
        groups.into_iter().map(|(group, _)| group).collect()
    }

    /// The queries for some rasters with the same grid.
    fn parts(&self, group: &[usize], weightless: &mut Vec<usize>) -> Result<Vec<Part>> {
        let all: Vec<usize> = (0..self.statistics.len()).collect();
        let (weighted, others): (Vec<usize>, Vec<usize>) =
            (all.iter()).partition(|&&i| self.statistics[i].is_weighted());
        let (weights, band) = match &self.weights {
            Weights::Other(weights, band) if !weighted.is_empty() => (weights, *band),
            Weights::Own(band) => {
                return Ok(vec![self.part(
                    group,
                    Weighting::Band {
                        band: *band,
                        pixels: 1,
                    },
                    all,
                )?]);
            }
            Weights::Area => return Ok(vec![self.part(group, Weighting::Area, all)?]),
            _ => return Ok(vec![self.part(group, Weighting::None, all)?]),
        };
        let count = weights.metadata().bands.len();
        ensure!(
            band < count,
            "there is no band {}; the weights raster has {}",
            band + 1,
            super::request::bands(count)
        );
        let grid = &self.rasters[group[0]].raster.metadata().grid;
        let common = common_grid(grid, &weights.metadata().grid)?;
        if common.weights.is_empty() {
            weightless.extend(group);
        }
        let mut placed = self.placed(group, common.factor);
        let before = placed
            .iter()
            .map(|placed| placed.raster.metadata().bands.len());
        let band = before.sum::<usize>() + band;
        let factor = common.weights.first().map_or([1; 2], |fit| fit.factor);
        placed.push(Placed {
            raster: Arc::clone(weights),
            fits: common.weights.clone(),
            takes_nodata: false,
        });
        let is_same = common.factor == [1; 2];
        let (bands, origins) = self.bands(group);
        let mut parts = vec![Part {
            source: Arc::new(StackSource::on_grid(common.grid(grid), placed)?),
            bands,
            origins,
            weights: Weighting::Band {
                band,
                pixels: factor[0] * factor[1],
            },
            statistics: if is_same { all } else { weighted },
        }];
        if !is_same && !others.is_empty() {
            // They are about the pixels of the raster itself.
            parts.push(self.part(group, Weighting::None, others)?);
        }
        Ok(parts)
    }

    /// Measure rasters as they are.
    fn part(&self, group: &[usize], weights: Weighting, statistics: Vec<usize>) -> Result<Part> {
        let first = &self.rasters[group[0]];
        let (source, (bands, origins)) = if let [_] = group {
            let bands = first.bands.clone();
            let origins = (0..bands.len()).map(|band| [group[0], band]).collect();
            (Arc::clone(&first.raster), (bands, origins))
        } else {
            let grid = first.raster.metadata().grid.clone();
            let stack = StackSource::on_grid(grid, self.placed(group, [1; 2]))?;
            (Arc::new(stack) as Arc<SharedSource>, self.bands(group))
        };
        Ok(Part {
            source,
            bands,
            origins,
            weights,
            statistics,
        })
    }

    fn placed(&self, group: &[usize], factor: [usize; 2]) -> Vec<Placed> {
        let placed = |&raster: &usize| Placed {
            raster: Arc::clone(&self.rasters[raster].raster),
            fits: vec![Fit {
                factor,
                ..Fit::SAME
            }],
            takes_nodata: true,
        };
        group.iter().map(placed).collect()
    }

    /// The bands of a stack of some rasters that are measured, and where they come from.
    fn bands(&self, group: &[usize]) -> (Vec<usize>, Vec<[usize; 2]>) {
        let (mut bands, mut origins, mut before) = (Vec::new(), Vec::new(), 0);
        for &raster in group {
            let own = &self.rasters[raster];
            bands.extend(own.bands.iter().map(|band| before + band));
            origins.extend((0..own.bands.len()).map(|band| [raster, band]));
            before += own.raster.metadata().bands.len();
        }
        (bands, origins)
    }
}
