//! A query as the bindings send it: options in JSON, and zones in JSON or in an Arrow array.
use super::{
    Column, Invalid, LIMITS, Statistic, Zones,
    rasters::{Chosen, Queries, Tables, Weights},
};
use crate::{
    features::{Outlines, unless_null},
    parallel,
    projection::{is_same, title},
    session::Session,
    source::are_distinct,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde::Deserialize;
use serde_json::value::RawValue;
use std::{
    collections::{BTreeMap, HashSet},
    fmt,
    sync::atomic::AtomicBool,
};

/// Rasters that a message names.
const NAMED_RASTERS: usize = 5;

/// A request that cannot be fulfilled, whatever the values in the rasters are.
#[derive(Debug)]
pub(crate) struct Refused(pub anyhow::Error);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:#}", self.0)
    }
}

impl std::error::Error for Refused {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request<'a> {
    rasters: Vec<RequestedRaster>,
    /// Which bands of them, counted from 1. All by default.
    #[serde(default)]
    bands: Option<RequestedBands>,
    /// CRS of the zones, unless they do not say it.
    #[serde(default)]
    crs: Option<String>,
    /// CRS that all rasters should have.
    #[serde(default)]
    raster_crs: Option<String>,
    statistics: Vec<String>,
    #[serde(default)]
    weights: Option<RequestedWeights>,
    /// Values that mark missing pixels, besides those that the rasters themselves name.
    #[serde(default)]
    nodata: Vec<f64>,
    #[serde(default)]
    reproject: bool,
    #[serde(default)]
    invalid: Invalid,
    #[serde(default)]
    threads: Option<usize>,
    /// GeoJSON geometries, unless the zones are passed in another way.
    #[serde(borrow, default)]
    zones: Option<Vec<&'a RawValue>>,
    /// Names of other columns that the caller puts next to those of the result.
    #[serde(default)]
    include: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestedRaster {
    /// Id under which it was opened.
    source: String,
    /// The names of its columns begin with this. Only a single raster can go without.
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "bands are numbers from 1 on, or such numbers for the name of each raster"
)]
enum RequestedBands {
    OfAll(OneOrMore),
    /// For some of the rasters. Of the others, all bands.
    OfSome(BTreeMap<String, OneOrMore>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMore {
    One(usize),
    More(Vec<usize>),
}

impl OneOrMore {
    fn as_slice(&self) -> &[usize] {
        match self {
            Self::One(band) => std::slice::from_ref(band),
            Self::More(bands) => bands,
        }
    }
}

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "weights are the number of a band, or \"area\", or another raster"
)]
enum RequestedWeights {
    /// The band of each raster that holds them, counted from 1.
    Band(usize),
    OfPixels(WeightsOfPixels),
    /// A band of another raster.
    Raster {
        source: String,
        band: Option<usize>,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum WeightsOfPixels {
    /// Their area on the ground.
    Area,
}

/// The answer to a query.
#[derive(Debug)]
pub(crate) struct Answer {
    /// Number of zones, which is the length of each column.
    pub zones: usize,
    /// NaN marks a missing value.
    pub columns: Vec<(String, Vec<f64>)>,
    /// Number of zones that touch the raster. If there are several, the one that most of them touch.
    pub touching: usize,
    /// Number of zones that have no values, or none for some of the rasters, because they are not
    /// valid, and the reasons for the first.
    pub invalid: usize,
    pub faults: Vec<(usize, String)>,
    /// What the caller should know about the result.
    pub warnings: Vec<String>,
}

/// Such as `3 bands`.
pub(super) fn bands(count: usize) -> String {
    match count {
        1 => "1 band".into(),
        _ => format!("{count} bands"),
    }
}

/// Get the position of a band from its number.
fn from_one(band: usize, count: usize, raster: &str) -> Result<usize> {
    ensure!(
        (1..=count).contains(&band),
        "there is no band {band}; {raster} has {}",
        bands(count)
    );
    Ok(band - 1)
}

/// Give rasters different names: a number is added to those that were there before.
fn unique(names: Vec<String>) -> Vec<String> {
    let given: HashSet<String> = names.iter().cloned().collect();
    let mut used = HashSet::new();
    let unique = |name: String| {
        if used.insert(name.clone()) {
            return name;
        }
        let others = (2..).map(|n| format!("{name}_{n}"));
        let mut free = others.filter(|other| !given.contains(other) && used.insert(other.clone()));
        free.next().expect("there are always more numbers")
    };
    names.into_iter().map(unique).collect()
}

/// Run a query on rasters that a session has opened. The zones are in the request, which is JSON,
/// or passed besides it.
pub(crate) fn run(
    session: &Session,
    request: &str,
    zones: Option<&dyn Zones>,
    cancel: &AtomicBool,
) -> Result<Answer> {
    let request: Request<'_> = serde_json::from_str(request).map_err(|error| {
        let error = anyhow::Error::new(error);
        Refused(error.context("invalid request"))
    })?;
    let prepared = Prepared::new(session, &request).map_err(Refused)?;
    match (zones, &request.zones) {
        (Some(zones), None) => prepared.run(&request, zones, cancel),
        (None, Some(texts)) => {
            let threads = parallel::effective_threads(request.threads);
            let texts: Vec<_> = texts.iter().map(|text| unless_null(text)).collect();
            let zones = Outlines::from_texts(&texts, threads, cancel)?;
            prepared.run(&request, &zones, cancel)
        }
        _ => bail!(Refused(anyhow!(
            "a query needs zones, either as an Arrow array or in the request"
        ))),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GridInput {
    width: usize,
    height: usize,
    transform: [f64; 6],
    crs: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestedColumn<'a> {
    name: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(borrow)]
    values: &'a RawValue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PrepareRequest<'a> {
    id: String,
    /// Open raster whose grid and native tile size define the plan (mutually exclusive with `grid`).
    #[serde(default)]
    raster: Option<String>,
    /// Explicit target grid when preparing without an open source.
    #[serde(default)]
    grid: Option<GridInput>,
    /// Optional explicit tile size `[width, height]`.
    #[serde(default)]
    tile_size: Option<[usize; 2]>,
    /// CRS of the zones. Defaults to the grid CRS if omitted.
    #[serde(default)]
    crs: Option<String>,
    #[serde(default)]
    reproject: bool,
    #[serde(default)]
    invalid: Invalid,
    #[serde(default)]
    threads: Option<usize>,
    /// Optional per-call retained memory cap (clamped to session available budget).
    #[serde(default)]
    max_bytes: Option<usize>,
    /// Ordered included feature-attribute columns persisted in the plan and `SKZP` file.
    #[serde(borrow, default)]
    columns: Vec<RequestedColumn<'a>>,
    /// GeoJSON geometries, unless passed as an Arrow WKB array.
    #[serde(borrow, default)]
    zones: Option<Vec<&'a RawValue>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlanMeasureRequest {
    plan: String,
    rasters: Vec<RequestedRaster>,
    #[serde(default)]
    bands: Option<RequestedBands>,
    #[serde(default)]
    raster_crs: Option<String>,
    statistics: Vec<String>,
    #[serde(default)]
    weights: Option<RequestedWeights>,
    #[serde(default)]
    nodata: Vec<f64>,
    #[serde(default)]
    threads: Option<usize>,
    #[serde(default)]
    include: Vec<String>,
}

/// Compile a reusable [`ZonalPlan`](super::plan::ZonalPlan) and register it in `session`.
pub(crate) fn prepare_plan(
    session: &mut Session,
    request: &str,
    zones: Option<&dyn Zones>,
    cancel: &AtomicBool,
) -> Result<serde_json::Value> {
    use super::{
        plan::{PlanBuildOptions, PlanColumn, ZonalPlan},
        tiling::Tiling,
    };
    let req: PrepareRequest<'_> = serde_json::from_str(request).map_err(|error| {
        let error = anyhow::Error::new(error);
        Refused(error.context("invalid prepare_zones request"))
    })?;
    session.admit_zonal_plan(&req.id).map_err(Refused)?;
    let (grid, default_tile) = match (&req.raster, &req.grid) {
        (Some(source_id), None) => {
            let source = session.shared_reader(source_id).map_err(Refused)?;
            let tiling = Tiling::new(source.as_ref());
            (source.metadata().grid.clone(), tiling.tile)
        }
        (None, Some(g)) => {
            let grid = crate::model::Grid {
                width: g.width,
                height: g.height,
                transform: g.transform,
                crs: g.crs.clone(),
            };
            let tile = [512.min(grid.width.max(1)), 512.min(grid.height.max(1))];
            (grid, tile)
        }
        _ => bail!(Refused(anyhow!(
            "prepare_zones needs exactly one of `raster` or `grid`"
        ))),
    };
    let tile_size = req.tile_size.unwrap_or(default_tile);
    let zones_crs = req.crs.clone().unwrap_or_else(|| grid.crs.clone());
    let max_bytes = req
        .max_bytes
        .map_or(session.available(), |b| b.min(session.available()));
    let encode_columns = |expected_rows: usize| -> Result<Vec<PlanColumn>> {
        let mut out = Vec::with_capacity(req.columns.len());
        let mut remaining = max_bytes;
        for col in &req.columns {
            let built = PlanColumn::from_json_raw(
                col.name.clone(),
                col.kind.clone(),
                col.values,
                expected_rows,
                remaining,
                cancel,
            )?;
            remaining = remaining.saturating_sub(built.retained_bytes());
            out.push(built);
        }
        Ok(out)
    };
    let plan = match (zones, &req.zones) {
        (Some(z), None) => {
            let columns = encode_columns(z.len())?;
            ZonalPlan::build(PlanBuildOptions {
                grid,
                tile_size,
                zones: z,
                columns,
                crs: &zones_crs,
                reproject: req.reproject,
                invalid: req.invalid,
                threads: req.threads,
                max_bytes,
                cancel,
            })?
        }
        (None, Some(texts)) => {
            let columns = encode_columns(texts.len())?;
            let threads = parallel::effective_threads(req.threads);
            let texts: Vec<_> = texts.iter().map(|t| unless_null(t)).collect();
            let outlines = Outlines::from_texts(&texts, threads, cancel)?;
            ZonalPlan::build(PlanBuildOptions {
                grid,
                tile_size,
                zones: &outlines,
                columns,
                crs: &zones_crs,
                reproject: req.reproject,
                invalid: req.invalid,
                threads: req.threads,
                max_bytes,
                cancel,
            })?
        }
        _ => bail!(Refused(anyhow!(
            "prepare_zones needs zones, either as an Arrow array or in the request"
        ))),
    };
    let info = plan.info(&req.id);
    session.insert_zonal_plan(req.id, plan)?;
    Ok(info)
}

/// Evaluate statistics against one or more open rasters using a pre-compiled [`ZonalPlan`].
pub(crate) fn run_plan(session: &Session, request: &str, cancel: &AtomicBool) -> Result<Answer> {
    use super::Weighting;
    use crate::{
        alignment::Fit,
        source::SharedSource,
        stack_source::{Placed as StackPlaced, StackSource},
    };
    use std::sync::Arc;

    let req: PlanMeasureRequest = serde_json::from_str(request).map_err(|error| {
        let error = anyhow::Error::new(error);
        Refused(error.context("invalid zonal_stats_plan request"))
    })?;
    let plan = session.zonal_plan(&req.plan).map_err(Refused)?;
    let synthetic = Request {
        rasters: req.rasters,
        bands: req.bands,
        crs: Some(plan.zones_crs.clone()),
        raster_crs: req.raster_crs,
        statistics: req.statistics,
        weights: req.weights,
        nodata: req.nodata,
        reproject: plan.reproject,
        invalid: plan.invalid_policy,
        threads: req.threads,
        zones: None,
        include: req.include,
    };
    let prepared = Prepared::new(session, &synthetic).map_err(Refused)?;

    // Strictly verify every raster (and optional external weights raster) matches `plan.grid`.
    for (i, chosen) in prepared.rasters.iter().enumerate() {
        let label = if prepared.has_names {
            format!("raster {}", chosen.name)
        } else {
            "the raster".to_owned()
        };
        plan.check_grid(&chosen.raster.metadata().grid, &label)
            .map_err(Refused)?;
        let _ = i;
    }
    if let Weights::Other(ref weights_raster, _) = prepared.weights {
        plan.check_grid(&weights_raster.metadata().grid, "the weights raster")
            .map_err(Refused)?;
    }

    let mut all_columns = Vec::new();
    let mut touching = vec![plan.touching; prepared.rasters.len()];
    let mut run_group = |rasters_idx: &[usize],
                         weighting: Weighting,
                         extra_weights: Option<(&Arc<SharedSource>, usize)>|
     -> Result<()> {
        let (source, bands, origins): (Arc<SharedSource>, Vec<usize>, Vec<[usize; 2]>) =
            if rasters_idx.len() == 1 && extra_weights.is_none() {
                let r_idx = rasters_idx[0];
                let chosen = &prepared.rasters[r_idx];
                let origins = (0..chosen.bands.len()).map(|b| [r_idx, b]).collect();
                (Arc::clone(&chosen.raster), chosen.bands.clone(), origins)
            } else {
                let mut placed: Vec<StackPlaced> = rasters_idx
                    .iter()
                    .map(|&r_idx| StackPlaced {
                        raster: Arc::clone(&prepared.rasters[r_idx].raster),
                        fits: vec![Fit::SAME],
                        takes_nodata: true,
                    })
                    .collect();
                let mut bands = Vec::new();
                let mut origins = Vec::new();
                let mut before = 0usize;
                for &r_idx in rasters_idx {
                    let chosen = &prepared.rasters[r_idx];
                    bands.extend(chosen.bands.iter().map(|&b| before + b));
                    origins.extend((0..chosen.bands.len()).map(|b| [r_idx, b]));
                    before += chosen.raster.metadata().bands.len();
                }
                if let Some((w_src, _)) = extra_weights {
                    placed.push(StackPlaced {
                        raster: Arc::clone(w_src),
                        fits: vec![Fit::SAME],
                        takes_nodata: false,
                    });
                }
                let stack = StackSource::on_grid(plan.grid.clone(), placed)?;
                (Arc::new(stack), bands, origins)
            };
        let actual_weighting = match (weighting, extra_weights) {
            (_, Some((_, w_band))) => {
                let w_offset: usize = rasters_idx
                    .iter()
                    .map(|&r_idx| prepared.rasters[r_idx].raster.metadata().bands.len())
                    .sum();
                Weighting::Band {
                    band: w_offset + w_band,
                    pixels: 1,
                }
            }
            (w, None) => w,
        };
        let table = plan.measure_source(
            source.as_ref(),
            bands,
            actual_weighting,
            synthetic.nodata.clone(),
            prepared.statistics.clone(),
            synthetic.threads,
            LIMITS,
            cancel,
        )?;
        for col in table.columns {
            let [raster, band] = origins[col.band];
            all_columns.push(Column {
                raster,
                band,
                statistic: col.statistic,
                class: col.class,
                values: col.values,
            });
        }
        for &r_idx in rasters_idx {
            touching[r_idx] = table.touching;
        }
        Ok(())
    };

    match &prepared.weights {
        Weights::Own(band) => {
            for r_idx in 0..prepared.rasters.len() {
                run_group(
                    &[r_idx],
                    Weighting::Band {
                        band: *band,
                        pixels: 1,
                    },
                    None,
                )?;
            }
        }
        Weights::Area => {
            let all_idx: Vec<usize> = (0..prepared.rasters.len()).collect();
            run_group(&all_idx, Weighting::Area, None)?;
        }
        Weights::Other(w_src, w_band) => {
            let any_weighted = prepared.statistics.iter().any(|s| s.is_weighted());
            let all_idx: Vec<usize> = (0..prepared.rasters.len()).collect();
            if any_weighted {
                run_group(&all_idx, Weighting::None, Some((w_src, *w_band)))?;
            } else {
                run_group(&all_idx, Weighting::None, None)?;
            }
        }
        Weights::None => {
            let all_idx: Vec<usize> = (0..prepared.rasters.len()).collect();
            run_group(&all_idx, Weighting::None, None)?;
        }
    }

    all_columns.sort_by_key(|c| [c.raster, c.band, c.statistic]);
    let names: Vec<String> = all_columns
        .iter()
        .map(|column| prepared.name(&synthetic, column))
        .collect();
    check_names(&names, &synthetic.include).map_err(Refused)?;

    let mut plan_warnings = Vec::new();
    if !plan.invalid.is_empty() {
        let what = match plan.invalid.len() {
            1 => "1 zone is not valid and has no values".to_owned(),
            n => format!("{n} zones are not valid and have no values"),
        };
        let mut texts: Vec<String> = plan
            .faults
            .iter()
            .map(|(z, msg)| format!("zone {z}: {msg}"))
            .collect();
        let known: HashSet<usize> = plan.faults.iter().map(|(z, _)| *z).collect();
        if plan.invalid.len() > known.len() {
            texts.push(format!("and {} more", plan.invalid.len() - known.len()));
        }
        plan_warnings.push(format!("{what}; {}", texts.join("; ")));
    }
    if plan.total_zones > plan.invalid.len() {
        if plan.total_zones == plan.empty + plan.invalid.len() {
            plan_warnings.push("the zones have no outlines, so there is nothing to measure".into());
        } else if plan.touching == 0 {
            let all_idx: Vec<usize> = (0..prepared.rasters.len()).collect();
            let the_raster = if all_idx.len() == 1 {
                "raster is"
            } else {
                "rasters are"
            };
            plan_warnings.push(format!(
                "no zone touches {}. The zones are in {}, and the {the_raster} in {}",
                prepared.named(&all_idx),
                title(&plan.zones_crs),
                title(&plan.grid.crs)
            ));
        }
        let is_weighted = prepared.statistics.iter().any(|s| s.is_weighted());
        if !matches!(prepared.weights, Weights::None) && !is_weighted {
            plan_warnings.push("no statistic uses the weights, as weighted_mean does".into());
        }
    }

    let values = all_columns.into_iter().map(|c| c.values);
    Ok(Answer {
        zones: plan.total_zones,
        columns: names.into_iter().zip(values).collect(),
        touching: touching.into_iter().max().unwrap_or(0),
        invalid: plan.invalid.len(),
        faults: plan.faults.clone(),
        warnings: plan_warnings,
    })
}

/// What a request asks for.
struct Prepared {
    rasters: Vec<Chosen>,
    /// Whether the names of columns begin with that of the raster.
    has_names: bool,
    statistics: Vec<Statistic>,
    weights: Weights,
}

impl Prepared {
    fn new(session: &Session, request: &Request<'_>) -> Result<Self> {
        let has_names = match &request.rasters[..] {
            [] => bail!("a query needs a raster"),
            [only] => only.name.is_some(),
            _ => true,
        };
        let names = (request.rasters.iter().enumerate()).map(|(i, raster)| {
            (raster.name.clone()).unwrap_or_else(|| format!("raster_{}", i + 1))
        });
        let names = unique(names.collect());
        let the_raster = |i: usize| match has_names {
            true => format!("raster {}", names[i]),
            false => "the raster".into(),
        };
        let mut rasters = Vec::with_capacity(names.len());
        if let Some(RequestedBands::OfSome(bands)) = &request.bands {
            let unknown = bands.keys().find(|name| !names.contains(name));
            ensure!(
                unknown.is_none(),
                "there is no raster {}, for which `bands` has numbers; the rasters are {}",
                unknown.map_or("", |name| name),
                some_of(&names)
            );
        }
        for (i, wanted) in request.rasters.iter().enumerate() {
            let raster = session.shared_reader(&wanted.source)?;
            let count = raster.metadata().bands.len();
            let bands = match &request.bands {
                None => None,
                Some(RequestedBands::OfAll(bands)) => Some(bands),
                Some(RequestedBands::OfSome(bands)) => bands.get(&names[i]),
            };
            let bands: Vec<usize> = match bands {
                None => (0..count).collect(),
                Some(bands) => {
                    let bands = bands.as_slice().iter();
                    let bands = bands.map(|&band| from_one(band, count, &the_raster(i)));
                    bands.collect::<Result<_>>()?
                }
            };
            ensure!(!bands.is_empty(), "{} needs a band", the_raster(i));
            ensure!(are_distinct(&bands), "a band was asked for twice");
            if let Some(expected) = &request.raster_crs {
                let found = &raster.metadata().grid.crs;
                ensure!(
                    is_same(found, expected)?,
                    "{} is in {}, and not in {}",
                    the_raster(i),
                    title(found),
                    title(expected)
                );
            }
            rasters.push(Chosen {
                name: names[i].clone(),
                raster: raster.clone(),
                bands,
            });
        }
        for (i, name) in request.statistics.iter().enumerate() {
            ensure!(
                !request.statistics[..i].contains(name),
                "{name} was asked for twice"
            );
        }
        let statistics = request.statistics.iter().map(|name| Statistic::parse(name));
        let statistics: Vec<Statistic> = statistics.collect::<Result<_>>()?;
        let weights = match &request.weights {
            None => Weights::None,
            Some(RequestedWeights::Band(band)) => {
                for (i, raster) in rasters.iter().enumerate() {
                    let count = raster.raster.metadata().bands.len();
                    from_one(*band, count, &the_raster(i)).context("the weights")?;
                }
                Weights::Own(band - 1)
            }
            Some(RequestedWeights::OfPixels(WeightsOfPixels::Area)) => Weights::Area,
            Some(RequestedWeights::Raster { source, band }) => {
                let raster = session.shared_reader(source)?;
                let count = raster.metadata().bands.len();
                ensure!(
                    band.is_some() || count == 1,
                    "the weights raster has {count} bands; pass the number of the one that has the \
                     weights"
                );
                let band = from_one(band.unwrap_or(1), count, "the weights raster")?;
                Weights::Other(raster.clone(), band)
            }
        };
        let prepared = Self {
            rasters,
            has_names,
            statistics,
            weights,
        };
        // Those of classes are not known yet.
        let mut expected = Vec::new();
        for (raster, chosen) in prepared.rasters.iter().enumerate() {
            for band in 0..chosen.bands.len() {
                let known = prepared.statistics.iter().enumerate();
                let known = known.filter(|(_, statistic)| statistic.has_one_value());
                expected.extend(known.map(|(statistic, _)| {
                    let column = Column {
                        raster,
                        band,
                        statistic,
                        class: None,
                        values: Vec::new(),
                    };
                    prepared.name(request, &column)
                }));
            }
        }
        check_names(&expected, &request.include)?;
        Ok(prepared)
    }

    /// The name of a column.
    fn name(&self, request: &Request<'_>, column: &Column) -> String {
        let chosen = &self.rasters[column.raster];
        let mut name = request.statistics[column.statistic].clone();
        if chosen.bands.len() > 1 {
            name = format!("band_{}_{name}", chosen.bands[column.band] + 1);
        }
        if self.has_names {
            name = format!("{}_{name}", chosen.name);
        }
        match column.class {
            Some(value) => format!("{name}_{value}"),
            None => name,
        }
    }

    /// Some of the rasters in a message.
    fn named(&self, some: &[usize]) -> String {
        if !self.has_names {
            return "the raster".into();
        }
        let names: Vec<String> = some.iter().map(|&i| self.rasters[i].name.clone()).collect();
        let kind = match some {
            [_] => "raster",
            _ => "the rasters",
        };
        format!("{kind} {}", some_of(&names))
    }

    fn run(self, request: &Request<'_>, zones: &dyn Zones, cancel: &AtomicBool) -> Result<Answer> {
        let queries = Queries {
            rasters: self.rasters.iter().map(Chosen::copy).collect(),
            weights: self.weights.copy(),
            zones,
            crs: request.crs.as_deref(),
            reproject: request.reproject,
            nodata: request.nodata.clone(),
            statistics: self.statistics.clone(),
            invalid: request.invalid,
            threads: request.threads,
            cancel,
        };
        let plan = queries.plan().map_err(Refused)?;
        let tables = queries.measure(plan, LIMITS)?;
        let named = |some: &[usize]| self.named(some);
        let faults = tables.faults.iter().map(|fault| match &fault.rasters[..] {
            [] => (fault.zone, fault.what.clone()),
            some => (fault.zone, format!("{}: {}", named(some), fault.what)),
        });
        let faults: Vec<(usize, String)> = faults.collect();
        let warnings = warnings(&tables, &faults, &queries, named);
        let names = tables
            .columns
            .iter()
            .map(|column| self.name(request, column));
        let names: Vec<String> = names.collect();
        check_names(&names, &request.include).map_err(Refused)?;
        let values = tables.columns.into_iter().map(|column| column.values);
        Ok(Answer {
            zones: tables.zones,
            columns: names.into_iter().zip(values).collect(),
            touching: tables.touching.into_iter().max().unwrap_or(0),
            invalid: tables.invalid,
            faults,
            warnings,
        })
    }
}

/// Some names for a message.
fn some_of(names: &[String]) -> String {
    let shown = names[..names.len().min(NAMED_RASTERS)].join(", ");
    match names.len().saturating_sub(NAMED_RASTERS) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}

/// Fails if two columns would have the same name.
fn check_names(columns: &[String], included: &[String]) -> Result<()> {
    let mut used = HashSet::new();
    for name in columns {
        ensure!(
            used.insert(name),
            "two columns would have the name {name:?}; give the rasters other names"
        );
        ensure!(
            !included.contains(name),
            "the zones have a column {name}, which is also the name of a statistic"
        );
    }
    Ok(())
}

/// What the caller should know about a result, given what is wrong with the first zones and a
/// function for the names of rasters.
fn warnings(
    tables: &Tables,
    faults: &[(usize, String)],
    queries: &Queries<'_>,
    named: impl Fn(&[usize]) -> String,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if tables.invalid > 0 {
        let what = match tables.invalid {
            1 => "1 zone is not valid and has no values".into(),
            n => format!("{n} zones are not valid and have no values"),
        };
        let rasters = match tables.least_invalid < tables.invalid {
            true => " for some of the rasters",
            false => "",
        };
        let texts = faults.iter();
        let mut texts: Vec<String> = texts
            .map(|(zone, fault)| format!("zone {zone}: {fault}"))
            .collect();
        let known: HashSet<usize> = faults.iter().map(|(zone, _)| *zone).collect();
        if tables.invalid > known.len() {
            texts.push(format!("and {} more", tables.invalid - known.len()));
        }
        warnings.push(format!("{what}{rasters}; {}", texts.join("; ")));
    }
    if tables.zones == tables.least_invalid {
        return warnings;
    }
    if tables.zones == tables.empty + tables.least_invalid {
        warnings.push("the zones have no outlines, so there is nothing to measure".into());
        return warnings;
    }
    let rasters = &queries.rasters;
    let untouched = tables
        .touching
        .iter()
        .enumerate()
        .filter(|(_, count)| **count == 0);
    let untouched: Vec<usize> = untouched.map(|(i, _)| i).collect();
    if let Some(&first) = untouched.first() {
        let mut warning = format!("no zone touches {}", named(&untouched));
        let crs = |i: usize| &rasters[i].raster.metadata().grid.crs;
        if untouched.iter().all(|&i| crs(i) == crs(first)) {
            let (zones, raster) = (title(queries.crs()), title(crs(first)));
            let the_raster = if untouched.len() == 1 {
                "raster is"
            } else {
                "rasters are"
            };
            warning += &format!(". The zones are in {zones}, and the {the_raster} in {raster}");
        }
        warnings.push(warning);
    }
    if !tables.weightless.is_empty() {
        let rasters = named(&tables.weightless);
        warnings.push(format!("the weights raster does not touch {rasters}"));
    }
    let is_weighted = queries
        .statistics
        .iter()
        .any(|statistic| statistic.is_weighted());
    if !matches!(queries.weights, Weights::None) && !is_weighted {
        warnings.push("no statistic uses the weights, as weighted_mean does".into());
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rasters_get_different_names() {
        let names = |given: &[&str]| unique(given.iter().map(|&name| name.into()).collect());
        assert_eq!(names(&["a", "b"]), ["a", "b"]);
        assert_eq!(names(&["a", "a", "a"]), ["a", "a_2", "a_3"]);
        assert_eq!(
            names(&["a", "a", "a_2", "a_2"]),
            ["a", "a_3", "a_2", "a_2_2"]
        );
    }
}
