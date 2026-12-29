//! Reusable compiled polygon coverage stencils ([`ZonalPlan`]).
//!
//! When the same set of zones is evaluated against multiple rasters on an identical pixel grid
//! (for example, time series or multi-layer thematic stacks), [`ZonalPlan::build`] performs
//! geometry reading, topology checking, optional repair/reprojection, edge placement, scanline
//! coverage, and tile grouping once. Subsequent [`ZonalPlan::measure_source`] calls validate exact
//! grid equality and reduce directly over the pre-scanned tile pieces with zero rescanning,
//! preserving bit-for-bit parity with fresh [`super::run_with`] queries across all thread counts.
use super::{
    ClassOfZone, Engine, Invalid, Limits, NAMED_FAULTS, Query, Statistic, Table, Weighting, Zones,
    measure::covers_full_tile,
    pixels::{Piece, Pixels},
    statistics,
    supply::{MOST_PARTS, Supply},
    survey::Placed,
    tally::{Memory, Needs, State, Weights},
    tiling::{Tiling, tile_at},
};
use crate::{
    aggregate::Recipe,
    coverage::{Bounds, Cell, Covered, Expected, Scratch, Span, ZONE_BYTES, Zone},
    ground::PixelAreas,
    longitudes::{Longitudes, check_edges, divide_edges},
    model::{Grid, Sum, check_cancel},
    parallel::{self, MAX_THREADS, Permits},
    projection::{is_same, title},
    quantile_select::{self, Selection, Share, WAVE_BYTES},
    reproject::{Reprojector, Route},
    shape::Shape,
    shape_check::{Checker, repair},
    source::{Ahead, RawScalarType, Scan, SharedSource, Wanted},
    typed_reduce::TypedBandView,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use rayon::slice::ParallelSliceMut;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    fs,
    io::Write,
    mem::size_of,
    ops::Range,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Instant,
};

/// Magic header for serialized [`ZonalPlan`] files (`SKZP` v2).
const MAGIC: &[u8; 4] = b"SKZP";
const FORMAT_VERSION: u32 = 2;
const HEADER_LEN: usize = 4 + 4 + 32;
/// Most included feature-attribute columns stored in a single [`ZonalPlan`].
const MAX_PLAN_COLUMNS: usize = 65_535;
/// Most entries for the pixels of one zone during build.
const MAX_ENTRIES: usize = 1 << 28;
/// Corners batched together when reprojecting during build.
const CORNERS_AT_ONCE: usize = 1 << 15;
/// Zones checked per parallel work item ceiling.
const ZONES_PER_GROUP: usize = 256;

/// Canonical, BLAKE3-protected feature-attribute column persisted inside a [`ZonalPlan`].
///
/// Binary value stream (`data`) holds one tagged record per zone (exact length `total_zones`):
/// - `0`: null
/// - `1`: false
/// - `2`: true
/// - `3`: i64 (8 bytes LE)
/// - `4`: u64 (8 bytes LE, values > `i64::MAX`)
/// - `5`: finite f64 (8 bytes LE)
/// - `6`: UTF-8 string (`u32` byte len + bytes)
/// - `7`: canonical UTF-8 JSON for nested array/object (`u32` byte len + bytes)
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlanColumn {
    pub name: String,
    /// Optional semantic hint (`"date"` or `"datetime"`), matching `src/features/request.rs`.
    pub kind: Option<String>,
    pub data: Vec<u8>,
}

/// Largest integer representable without precision loss as an IEEE-754 binary64 (`2^53 - 1`).
pub(crate) const MAX_SAFE_JS_INT: i64 = (1i64 << 53) - 1;

/// Replace any signed/unsigned 64-bit integer outside `±MAX_SAFE_JS_INT` inside a nested JSON
/// value with `null`, recording `[path, decimal_string]` entries so JS consumers can hydrate exact
/// `BigInt`s without sentinel collisions.
pub(crate) fn extract_wide_nested(val: &mut Value, path: &mut Vec<Value>, out: &mut Vec<Value>) {
    match val {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                if !(-MAX_SAFE_JS_INT..=MAX_SAFE_JS_INT).contains(&i) {
                    out.push(json!([path.clone(), i.to_string()]));
                    *val = Value::Null;
                }
            } else if let Some(u) = n.as_u64()
                && u > MAX_SAFE_JS_INT as u64
            {
                out.push(json!([path.clone(), u.to_string()]));
                *val = Value::Null;
            }
        }
        Value::Array(items) => {
            for (idx, item) in items.iter_mut().enumerate() {
                path.push(Value::from(idx));
                extract_wide_nested(item, path, out);
                path.pop();
            }
        }
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                path.push(Value::String(k.clone()));
                extract_wide_nested(v, path, out);
                path.pop();
            }
        }
        _ => {}
    }
}

impl PlanColumn {
    pub fn retained_bytes(&self) -> usize {
        size_of::<Self>()
            .saturating_add(self.name.len())
            .saturating_add(self.kind.as_ref().map_or(0, String::len))
            .saturating_add(self.data.len())
    }

    /// Parse and canonically encode a JSON array of `expected_rows` values under `max_bytes`.
    pub fn from_json_raw(
        name: String,
        kind: Option<String>,
        raw_values: &serde_json::value::RawValue,
        expected_rows: usize,
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        ensure!(
            name.len() <= MAX_PLAN_COLUMNS,
            "included column name exceeds length limit"
        );
        if let Some(ref k) = kind {
            ensure!(
                matches!(k.as_str(), "date" | "datetime"),
                "unsupported included column kind {k:?}"
            );
        }
        let meta_bytes = size_of::<Self>()
            .saturating_add(name.len())
            .saturating_add(kind.as_ref().map_or(0, String::len));
        ensure!(
            meta_bytes <= max_bytes,
            "prepared zones memory budget exceeded"
        );
        let data_budget = max_bytes - meta_bytes;
        let mut data = Vec::with_capacity(expected_rows.min(data_budget));
        let mut count = 0usize;
        let mut de = serde_json::Deserializer::from_str(raw_values.get());
        serde::de::DeserializeSeed::deserialize(
            ColumnArraySeed {
                out: &mut data,
                count: &mut count,
                expected_rows,
                data_budget,
                cancel,
            },
            &mut de,
        )
        .map_err(|err| anyhow!("invalid included column {name:?}: {err}"))?;
        de.end()
            .map_err(|err| anyhow!("invalid included column {name:?}: {err}"))?;
        ensure!(
            count == expected_rows,
            "included column {name:?} has {count} values, expected {expected_rows}"
        );
        Ok(Self { name, kind, data })
    }

    /// Decode this column into the `{"name", "kind"?, "values": [...]}` JSON descriptor used by
    /// `load_zonal_plan` (matching `re_read_zones`).
    ///
    /// When `exact_integers` is `true`, signed/unsigned 64-bit integers outside IEEE-754 binary64
    /// safe-integer range (`±(2^53 - 1)`) are placed as `null` in `values` and carried losslessly
    /// in `"wide_integers"` (`[[row, decimal_str], ...]`) and `"wide_nested"`
    /// (`[[path, decimal_str], ...]`) so JavaScript callers never suffer silent `JSON.parse`
    /// rounding collisions.
    pub fn to_json_descriptor(&self, expected_rows: usize, exact_integers: bool) -> Result<Value> {
        let mut r = ReaderCursor::new(&self.data);
        let mut values = Vec::with_capacity(expected_rows);
        let mut wide_integers = Vec::new();
        let mut wide_nested = Vec::new();
        for row in 0..expected_rows {
            let val = match r.u8()? {
                0 => Value::Null,
                1 => Value::Bool(false),
                2 => Value::Bool(true),
                3 => {
                    let v = i64::from_le_bytes(r.take(8)?.try_into().unwrap());
                    if exact_integers && !(-MAX_SAFE_JS_INT..=MAX_SAFE_JS_INT).contains(&v) {
                        wide_integers.push(json!([row, v.to_string()]));
                        Value::Null
                    } else {
                        Value::Number(v.into())
                    }
                }
                4 => {
                    let v = u64::from_le_bytes(r.take(8)?.try_into().unwrap());
                    if exact_integers && v > MAX_SAFE_JS_INT as u64 {
                        wide_integers.push(json!([row, v.to_string()]));
                        Value::Null
                    } else {
                        Value::Number(v.into())
                    }
                }
                5 => {
                    let f = r.f64()?;
                    serde_json::Number::from_f64(f)
                        .map(Value::Number)
                        .ok_or_else(|| anyhow!("corrupt zonal plan: non-finite column float"))?
                }
                6 => {
                    let len = r.u32()? as usize;
                    let s = std::str::from_utf8(r.take(len)?)
                        .map_err(|_| anyhow!("corrupt zonal plan: invalid UTF-8 in column"))?;
                    Value::String(s.to_owned())
                }
                7 => {
                    let len = r.u32()? as usize;
                    let s = std::str::from_utf8(r.take(len)?)
                        .map_err(|_| anyhow!("corrupt zonal plan: invalid UTF-8 JSON in column"))?;
                    let mut nested = serde_json::from_str::<Value>(s).map_err(|_| {
                        anyhow!("corrupt zonal plan: invalid nested JSON in column")
                    })?;
                    if exact_integers {
                        let mut path = vec![Value::from(row)];
                        extract_wide_nested(&mut nested, &mut path, &mut wide_nested);
                    }
                    nested
                }
                tag => bail!("corrupt zonal plan: unknown column value tag {tag}"),
            };
            values.push(val);
        }
        ensure!(
            r.remaining() == 0,
            "corrupt zonal plan: trailing bytes in column payload"
        );
        let mut obj = serde_json::Map::with_capacity(5);
        obj.insert("name".into(), Value::String(self.name.clone()));
        if let Some(ref kind) = self.kind {
            obj.insert("kind".into(), Value::String(kind.clone()));
        }
        obj.insert("values".into(), Value::Array(values));
        if !wide_integers.is_empty() {
            obj.insert("wide_integers".into(), Value::Array(wide_integers));
        }
        if !wide_nested.is_empty() {
            obj.insert("wide_nested".into(), Value::Array(wide_nested));
        }
        Ok(Value::Object(obj))
    }

    /// Strictly validate every record in a serialized column payload without allocating values.
    fn validate_data(data: &[u8], expected_rows: usize, cancel: &AtomicBool) -> Result<()> {
        let mut r = ReaderCursor::new(data);
        for row in 0..expected_rows {
            if row & 4095 == 0 {
                check_cancel(cancel)?;
            }
            match r.u8()? {
                0 | 1 | 2 => {}
                3 | 4 => {
                    let _ = r.take(8)?;
                }
                5 => {
                    let f = r.f64()?;
                    ensure!(
                        f.is_finite(),
                        "corrupt zonal plan: non-finite float in column"
                    );
                }
                6 => {
                    let len = r.u32()? as usize;
                    let raw = r.take(len)?;
                    std::str::from_utf8(raw)
                        .map_err(|_| anyhow!("corrupt zonal plan: invalid UTF-8 in column"))?;
                }
                7 => {
                    let len = r.u32()? as usize;
                    let raw = r.take(len)?;
                    let s = std::str::from_utf8(raw)
                        .map_err(|_| anyhow!("corrupt zonal plan: invalid UTF-8 JSON in column"))?;
                    serde_json::from_str::<serde::de::IgnoredAny>(s).map_err(|_| {
                        anyhow!("corrupt zonal plan: invalid nested JSON in column")
                    })?;
                }
                tag => bail!("corrupt zonal plan: unknown column value tag {tag}"),
            }
        }
        ensure!(
            r.remaining() == 0,
            "corrupt zonal plan: trailing bytes in column payload"
        );
        Ok(())
    }
}

struct ColumnArraySeed<'a> {
    out: &'a mut Vec<u8>,
    count: &'a mut usize,
    expected_rows: usize,
    data_budget: usize,
    cancel: &'a AtomicBool,
}

impl<'de> serde::de::DeserializeSeed<'de> for ColumnArraySeed<'_> {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> serde::de::Visitor<'de> for ColumnArraySeed<'_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON array of column values")
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        use serde::de::Error;
        while seq
            .next_element_seed(ColumnElemSeed {
                out: self.out,
                data_budget: self.data_budget,
            })?
            .is_some()
        {
            *self.count += 1;
            if *self.count > self.expected_rows {
                return Err(A::Error::custom(format!(
                    "too many values (expected {})",
                    self.expected_rows
                )));
            }
            if *self.count & 4095 == 0
                && let Err(e) = check_cancel(self.cancel)
            {
                return Err(A::Error::custom(e));
            }
        }
        Ok(())
    }
}

struct ColumnElemSeed<'a> {
    out: &'a mut Vec<u8>,
    data_budget: usize,
}

impl ColumnElemSeed<'_> {
    #[inline]
    fn check_space<E: serde::de::Error>(&self, add: usize) -> Result<(), E> {
        if self.out.len().saturating_add(add) > self.data_budget {
            return Err(E::custom("prepared zones memory budget exceeded"));
        }
        Ok(())
    }
}

impl<'de> serde::de::DeserializeSeed<'de> for ColumnElemSeed<'_> {
    type Value = ();
    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> serde::de::Visitor<'de> for ColumnElemSeed<'_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a JSON column value")
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<(), E> {
        self.check_space(1)?;
        self.out.push(0);
        Ok(())
    }
    fn visit_none<E: serde::de::Error>(self) -> Result<(), E> {
        self.visit_unit()
    }
    fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<(), E> {
        self.check_space(1)?;
        self.out.push(if v { 2 } else { 1 });
        Ok(())
    }
    fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<(), E> {
        self.check_space(9)?;
        self.out.push(3);
        self.out.extend_from_slice(&v.to_le_bytes());
        Ok(())
    }
    fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<(), E> {
        self.check_space(9)?;
        if let Ok(signed) = i64::try_from(v) {
            self.out.push(3);
            self.out.extend_from_slice(&signed.to_le_bytes());
        } else {
            self.out.push(4);
            self.out.extend_from_slice(&v.to_le_bytes());
        }
        Ok(())
    }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<(), E> {
        if v.is_finite() {
            self.check_space(9)?;
            self.out.push(5);
            self.out.extend_from_slice(&v.to_le_bytes());
        } else {
            self.check_space(1)?;
            self.out.push(0);
        }
        Ok(())
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<(), E> {
        let len = u32::try_from(v.len()).map_err(|_| E::custom("column string too long"))?;
        self.check_space(5usize.saturating_add(v.len()))?;
        self.out.push(6);
        self.out.extend_from_slice(&len.to_le_bytes());
        self.out.extend_from_slice(v.as_bytes());
        Ok(())
    }
    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, seq: A) -> Result<(), A::Error> {
        use serde::de::Error;
        let val: Value =
            serde::Deserialize::deserialize(serde::de::value::SeqAccessDeserializer::new(seq))?;
        let text = serde_json::to_string(&val).map_err(A::Error::custom)?;
        let len =
            u32::try_from(text.len()).map_err(|_| A::Error::custom("nested JSON too long"))?;
        self.check_space(5usize.saturating_add(text.len()))?;
        self.out.push(7);
        self.out.extend_from_slice(&len.to_le_bytes());
        self.out.extend_from_slice(text.as_bytes());
        Ok(())
    }
    fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<(), A::Error> {
        use serde::de::Error;
        let val: Value =
            serde::Deserialize::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
        let text = serde_json::to_string(&val).map_err(A::Error::custom)?;
        let len =
            u32::try_from(text.len()).map_err(|_| A::Error::custom("nested JSON too long"))?;
        self.check_space(5usize.saturating_add(text.len()))?;
        self.out.push(7);
        self.out.extend_from_slice(&len.to_le_bytes());
        self.out.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

/// Placeholder [`Zones`] implementation carrying only `len` when [`Engine`] measures a [`ZonalPlan`].
struct PlanZones(usize);

impl Zones for PlanZones {
    fn len(&self) -> usize {
        self.0
    }

    fn read(&self, _: usize, _: &mut Shape, _: &AtomicBool) -> Result<bool> {
        bail!("internal error: prepared plan unexpectedly attempted to re-read zone geometry")
    }
}

/// Parameters for compiling a reusable [`ZonalPlan`].
pub(crate) struct PlanBuildOptions<'a> {
    pub grid: Grid,
    pub tile_size: [usize; 2],
    pub zones: &'a dyn Zones,
    pub columns: Vec<PlanColumn>,
    pub crs: &'a str,
    pub reproject: bool,
    pub invalid: Invalid,
    pub threads: Option<usize>,
    pub max_bytes: usize,
    pub cancel: &'a AtomicBool,
}

/// Per-zone summary stored inside a [`ZonalPlan`].
#[derive(Clone, Copy, Debug)]
pub(super) struct PreparedZone {
    pub(super) state: Placed,
    pub(super) expected: Expected,
    pub(super) selected: f64,
    pub(super) pixels: u64,
    pub(super) tiles: u32,
    pub(super) first_tile: u32,
    pub(super) last_tile: u32,
}

/// Pre-grouped coverage pieces belonging to one tile of a [`ZonalPlan`].
#[derive(Clone, Debug)]
pub(super) struct TileStencil {
    pub(super) tile: u64,
    pub(super) bounds: Bounds,
    pub(super) partial_bounds: Bounds,
    pub(super) pieces: Range<usize>,
    pub(super) has_full: bool,
    pub(super) has_partial: bool,
}

/// Immutable, tile-grouped fractional coverage stencil bound to an exact [`Grid`].
pub(crate) struct ZonalPlan {
    pub grid: Grid,
    pub zones_crs: String,
    pub reproject: bool,
    pub invalid_policy: Invalid,
    pub(super) tiling: Tiling,
    pub total_zones: usize,
    pub touching: usize,
    pub empty: usize,
    pub invalid: Vec<usize>,
    pub faults: Vec<(usize, String)>,
    pub(super) zones: Vec<PreparedZone>,
    pub(super) pixels: Pixels,
    pub(super) piece_full: Vec<bool>,
    pub(super) tiles: Vec<TileStencil>,
    pub(crate) columns: Vec<PlanColumn>,
    pub bytes: usize,
    pub build_ms: f64,
}

impl ZonalPlan {
    /// Compile a reusable coverage stencil from `opts.zones` onto `opts.grid`.
    pub fn build(opts: PlanBuildOptions<'_>) -> Result<Self> {
        let begin = Instant::now();
        ensure!(
            cfg!(target_endian = "little"),
            "big-endian computers are not supported"
        );
        check_cancel(opts.cancel)?;
        opts.grid.validate_planar()?;
        ensure!(
            opts.tile_size[0] > 0 && opts.tile_size[1] > 0,
            "tile_size dimensions must be positive"
        );
        ensure!(
            opts.columns.len() <= MAX_PLAN_COLUMNS,
            "too many included columns in prepared zones"
        );
        let mut seen_cols = HashSet::with_capacity(opts.columns.len());
        let mut columns_bytes = 0usize;
        for col in &opts.columns {
            ensure!(
                seen_cols.insert(col.name.as_str()),
                "duplicate included column {:?}",
                col.name
            );
            columns_bytes = columns_bytes.saturating_add(col.retained_bytes());
        }
        let route = if super::moves(opts.crs, &opts.grid, opts.reproject)? {
            Route::new(opts.crs, &opts.grid)?.map(Arc::new)
        } else {
            None
        };
        let tiling =
            Tiling::from_grid_and_tile([opts.grid.width, opts.grid.height], opts.tile_size);
        let total_zones = opts.zones.len();
        let base_bytes = size_of::<Self>()
            .checked_add(
                total_zones
                    .checked_mul(size_of::<PreparedZone>())
                    .ok_or_else(|| anyhow!("prepared zones memory budget exceeded"))?,
            )
            .and_then(|n| n.checked_add(columns_bytes))
            .ok_or_else(|| anyhow!("prepared zones memory budget exceeded"))?;
        ensure!(
            base_bytes <= opts.max_bytes,
            "prepared zones memory budget exceeded"
        );
        let threads = parallel::effective_threads(opts.threads);
        let group_size = if total_zones == 0 {
            1
        } else {
            (total_zones / (threads * 4).max(1)).clamp(1, ZONES_PER_GROUP)
        };
        let group_count = total_zones.div_ceil(group_size);
        let used_bytes = AtomicUsize::new(base_bytes);

        let grid = &opts.grid;
        let zones_in = opts.zones;
        let invalid_policy = opts.invalid;
        let cancel = opts.cancel;
        let max_bytes = opts.max_bytes;

        struct WorkerOut {
            zones: Vec<PreparedZone>,
            pixels: Pixels,
            faults: Vec<(usize, String)>,
            invalid: Vec<usize>,
        }

        let groups = parallel::map_with(
            threads,
            group_count,
            cancel,
            || -> Result<_> {
                let reprojector = route.as_ref().map(Reprojector::new).transpose()?;
                Ok((
                    reprojector,
                    Longitudes::of(grid),
                    Checker::default(),
                    Vec::<Shape>::new(),
                    Vec::<(usize, Option<anyhow::Error>)>::new(),
                    Zone::default(),
                    Scratch::default(),
                    Covered::default(),
                ))
            },
            |(reprojector, longitudes, checker, shapes, notes, zone, scratch, covered), group| {
                let start = group * group_size;
                let end = (start + group_size).min(total_zones);
                let mut out_zones = Vec::with_capacity(end - start);
                let mut local_pixels = Pixels::default();
                let mut faults = Vec::new();
                let mut invalid = Vec::new();
                let mut cursor = start;
                while cursor < end {
                    check_cancel(cancel)?;
                    notes.clear();
                    let mut corners = 0usize;
                    let batch_start = cursor;
                    while cursor < end {
                        let slot = notes.len();
                        if shapes.len() == slot {
                            shapes.push(Shape::default());
                        }
                        let shape = &mut shapes[slot];
                        let read_res = (|| -> Result<()> {
                            if !zones_in.read(cursor, shape, cancel)? {
                                shape.clear();
                            }
                            if let Err(fault) = checker.check(shape, cancel)? {
                                ensure!(invalid_policy == Invalid::Repair, "{fault}");
                                let in_degrees = route
                                    .as_ref()
                                    .map_or(longitudes.is_some(), |r| r.from_degrees());
                                if in_degrees {
                                    check_edges(shape)?;
                                }
                                *shape = repair(shape, checker, cancel)?;
                                if in_degrees {
                                    divide_edges(shape);
                                }
                            }
                            Ok(())
                        })();
                        match read_res {
                            Ok(()) => notes.push((cursor, None)),
                            Err(err) => {
                                shape.clear();
                                notes.push((cursor, Some(err)));
                            }
                        }
                        corners += shapes[slot].points.len();
                        cursor += 1;
                        if reprojector.is_none() || corners >= CORNERS_AT_ONCE {
                            break;
                        }
                    }
                    let count = cursor - batch_start;
                    let batch_shapes = &mut shapes[..count];
                    if let Some(rep) = reprojector.as_mut() {
                        let rep_faults = rep.apply(batch_shapes, false, cancel)?;
                        for (note, fault) in notes.iter_mut().zip(rep_faults) {
                            note.1 = note.1.take().or(fault);
                        }
                    }
                    if let Some(lon) = longitudes.as_ref() {
                        for (shape, note) in batch_shapes.iter_mut().zip(notes.iter_mut()) {
                            if note.1.is_none()
                                && let Err(fault) = lon.bring(shape, checker, cancel)
                            {
                                note.1 = Some(fault);
                            }
                        }
                    }
                    check_cancel(cancel)?;

                    for (slot, (index, fault)) in notes.drain(..).enumerate() {
                        if let Some(err) = fault {
                            faults.push((index, format!("{err:#}")));
                            invalid.push(index);
                            out_zones.push(PreparedZone {
                                state: Placed::Invalid,
                                expected: Expected::default(),
                                selected: 0.,
                                pixels: 0,
                                tiles: 0,
                                first_tile: 0,
                                last_tile: 0,
                            });
                            continue;
                        }
                        std::mem::swap(&mut zone.world, &mut shapes[slot]);
                        if zone.world.points.is_empty() {
                            out_zones.push(PreparedZone {
                                state: Placed::Empty,
                                expected: Expected::default(),
                                selected: 0.,
                                pixels: 0,
                                tiles: 0,
                                first_tile: 0,
                                last_tile: 0,
                            });
                            continue;
                        }
                        if let Err(err) = zone.place_for_scan(grid, ZONE_BYTES, cancel) {
                            check_cancel(cancel)?;
                            faults.push((index, format!("{err:#}")));
                            invalid.push(index);
                            out_zones.push(PreparedZone {
                                state: Placed::Invalid,
                                expected: Expected::default(),
                                selected: 0.,
                                pixels: 0,
                                tiles: 0,
                                first_tile: 0,
                                last_tile: 0,
                            });
                            continue;
                        }
                        let w = zone.window;
                        if w[0] >= w[2] || w[1] >= w[3] {
                            out_zones.push(PreparedZone {
                                state: Placed::Outside,
                                expected: zone.expected,
                                selected: 0.,
                                pixels: 0,
                                tiles: 0,
                                first_tile: 0,
                                last_tile: 0,
                            });
                            continue;
                        }
                        covered.spans.clear();
                        covered.cells.clear();
                        let remaining_bytes =
                            max_bytes.saturating_sub(used_bytes.load(Ordering::Relaxed));
                        let entry_limit = (remaining_bytes / size_of::<Cell>().max(1))
                            .saturating_add(1)
                            .min(MAX_ENTRIES);
                        zone.scan(grid, w, scratch, covered, entry_limit, cancel)?;
                        let (sel_sum, covered_pixels) = covered.total();
                        let selected = sel_sum.value();
                        zone.expected
                            .check(selected)
                            .with_context(|| format!("zone {index}"))?;

                        let tiles_est = tiling.tiles(w).min(usize::MAX as u64) as usize;
                        let est_add = covered
                            .spans
                            .len()
                            .saturating_mul(size_of::<Span>())
                            .saturating_add(covered.cells.len().saturating_mul(size_of::<Cell>()))
                            .saturating_add(
                                tiles_est.saturating_mul(size_of::<Piece>() + size_of::<bool>()),
                            );
                        let before_bytes = used_bytes.load(Ordering::Relaxed);
                        ensure!(
                            before_bytes.saturating_add(est_add) <= max_bytes,
                            "prepared zones memory budget exceeded"
                        );

                        let before_pieces = local_pixels.pieces.len();
                        let before_retained = local_pixels.retained_bytes();
                        local_pixels.add(covered, w, &tiling, index as u32);
                        let added_pieces = local_pixels.pieces.len() - before_pieces;
                        let actual_add = (local_pixels.retained_bytes() - before_retained)
                            .saturating_add(added_pieces);
                        let now = used_bytes.fetch_add(actual_add, Ordering::Relaxed) + actual_add;
                        ensure!(now <= max_bytes, "prepared zones memory budget exceeded");

                        out_zones.push(PreparedZone {
                            state: Placed::Ready,
                            expected: zone.expected,
                            selected,
                            pixels: covered_pixels as u64,
                            tiles: added_pieces as u32,
                            first_tile: 0,
                            last_tile: 0,
                        });
                    }
                }
                Ok(WorkerOut {
                    zones: out_zones,
                    pixels: local_pixels,
                    faults,
                    invalid,
                })
            },
        )?;

        let mut zones = Vec::with_capacity(total_zones);
        let mut pixels = Pixels::default();
        let mut invalid = Vec::new();
        let mut faults = Vec::new();
        for g in groups {
            zones.extend(g.zones);
            invalid.extend(g.invalid);
            if faults.len() < NAMED_FAULTS {
                faults.extend(g.faults);
                faults.truncate(NAMED_FAULTS);
            }
            pixels.append_from(&g.pixels)?;
        }
        if !faults.is_empty() && opts.invalid != Invalid::Null {
            bail!("{}", explain_invalid(&invalid, &faults, opts.invalid));
        }

        parallel::install(threads, || {
            pixels
                .pieces
                .par_sort_unstable_by_key(|p| (p.tile, p.owner));
        })?;

        let mut touching = 0usize;
        let mut empty = 0usize;
        for z in &mut zones {
            match z.state {
                Placed::Ready => touching += 1,
                Placed::Empty => empty += 1,
                Placed::Outside | Placed::Invalid => {}
            }
            z.first_tile = u32::MAX;
            z.last_tile = 0;
        }

        let mut piece_full = Vec::with_capacity(pixels.pieces.len());
        let mut tiles = Vec::new();
        let mut offset = 0usize;
        for tile_pieces in pixels.pieces.chunk_by(|a, b| a.tile == b.tile) {
            let tile_idx = u32::try_from(tiles.len())
                .map_err(|_| anyhow!("prepared zones tile count exceeds u32::MAX"))?;
            let tile_key_val = tile_pieces[0].tile;
            let (tx, ty) = tile_at(tile_key_val);
            let tile_window = tiling.window((tx, ty));
            let mut bounds = Bounds::NOTHING;
            let mut partial_bounds = Bounds::NOTHING;
            let mut has_full = false;
            let mut has_partial = false;
            for piece in tile_pieces {
                let (spans, cells) = pixels.of(piece);
                let full = covers_full_tile(spans, cells, tile_window[2], tile_window[3]);
                piece_full.push(full);
                Pixels::merge_bounds(&mut bounds, piece.bounds);
                if full {
                    has_full = true;
                } else {
                    has_partial = true;
                    Pixels::merge_bounds(&mut partial_bounds, piece.bounds);
                }
                let z = &mut zones[piece.owner as usize];
                z.first_tile = z.first_tile.min(tile_idx);
                z.last_tile = z.last_tile.max(tile_idx);
            }
            tiles.push(TileStencil {
                tile: tile_key_val,
                bounds,
                partial_bounds,
                pieces: offset..offset + tile_pieces.len(),
                has_full,
                has_partial,
            });
            offset += tile_pieces.len();
        }
        for z in &mut zones {
            if z.tiles == 0 {
                z.first_tile = 0;
                z.last_tile = 0;
            }
        }

        let columns = opts.columns;
        let bytes = Self::compute_bytes(
            &zones,
            &pixels,
            &piece_full,
            &tiles,
            &invalid,
            &faults,
            &columns,
        );
        ensure!(
            bytes <= opts.max_bytes,
            "prepared zones memory budget exceeded"
        );

        Ok(Self {
            grid: opts.grid,
            zones_crs: opts.crs.to_owned(),
            reproject: opts.reproject,
            invalid_policy: opts.invalid,
            tiling,
            total_zones,
            touching,
            empty,
            invalid,
            faults,
            zones,
            pixels,
            piece_full,
            tiles,
            columns,
            bytes,
            build_ms: begin.elapsed().as_secs_f64() * 1000.0,
        })
    }

    fn compute_bytes(
        zones: &[PreparedZone],
        pixels: &Pixels,
        piece_full: &[bool],
        tiles: &[TileStencil],
        invalid: &[usize],
        faults: &[(usize, String)],
        columns: &[PlanColumn],
    ) -> usize {
        size_of::<Self>()
            .saturating_add(zones.len().saturating_mul(size_of::<PreparedZone>()))
            .saturating_add(pixels.retained_bytes())
            .saturating_add(piece_full.len())
            .saturating_add(tiles.len().saturating_mul(size_of::<TileStencil>()))
            .saturating_add(invalid.len().saturating_mul(size_of::<usize>()))
            .saturating_add(
                faults
                    .iter()
                    .map(|(_, s)| size_of::<(usize, String)>() + s.len())
                    .sum::<usize>(),
            )
            .saturating_add(
                columns
                    .iter()
                    .map(PlanColumn::retained_bytes)
                    .sum::<usize>(),
            )
    }

    /// Strict grid compatibility check. Fails closed on any dimension, affine, rotation, or CRS
    /// mismatch so stale or shifted stencils can never be applied silently.
    pub fn check_grid(&self, target: &Grid, label: &str) -> Result<()> {
        target.validate_planar()?;
        ensure!(
            target.width == self.grid.width && target.height == self.grid.height,
            "{label} dimensions ({}x{}) do not match prepared zones grid ({}x{})",
            target.width,
            target.height,
            self.grid.width,
            self.grid.height
        );
        let same_transform = target
            .transform
            .iter()
            .zip(&self.grid.transform)
            .all(|(&a, &b)| (a + 0.0).to_bits() == (b + 0.0).to_bits());
        ensure!(
            same_transform,
            "{label} affine transform {:?} does not match prepared zones grid {:?}",
            target.transform,
            self.grid.transform
        );
        ensure!(
            is_same(&target.crs, &self.grid.crs)?,
            "{label} CRS ({}) does not match prepared zones CRS ({})",
            title(&target.crs),
            title(&self.grid.crs)
        );
        Ok(())
    }

    /// Machine-readable summary returned to bindings and callers.
    pub fn info(&self, id: &str) -> Value {
        let included_columns: Vec<&str> = self.columns.iter().map(|c| c.name.as_str()).collect();
        json!({
            "id": id,
            "rows": self.total_zones,
            "touching": self.touching,
            "empty": self.empty,
            "invalid": self.invalid.len(),
            "faults": self.faults,
            "tiles": self.tiles.len(),
            "pieces": self.pixels.pieces.len(),
            "spans": self.pixels.spans_slice().len(),
            "cells": self.pixels.cells_slice().len(),
            "retained_bytes": self.bytes,
            "build_ms": self.build_ms,
            "included_columns": included_columns,
            "grid": {
                "width": self.grid.width,
                "height": self.grid.height,
                "transform": self.grid.transform,
                "crs": self.grid.crs,
            },
            "tile_size": self.tiling.tile,
            "zones_crs": self.zones_crs,
            "reproject": self.reproject,
            "invalid_policy": match self.invalid_policy {
                Invalid::Error => "error",
                Invalid::Null => "null",
                Invalid::Repair => "repair",
            },
        })
    }

    /// Machine-readable summary plus hydrated persisted included columns for `load_zonal_plan`.
    pub fn info_with_columns(&self, id: &str, exact_integers: bool) -> Result<Value> {
        let mut info = self.info(id);
        let cols: Vec<Value> = self
            .columns
            .iter()
            .map(|c| c.to_json_descriptor(self.total_zones, exact_integers))
            .collect::<Result<_>>()?;
        info["columns"] = Value::Array(cols);
        Ok(info)
    }

    /// Evaluate statistics on `source` using this pre-scanned stencil.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn measure_source(
        &self,
        source: &SharedSource,
        bands: Vec<usize>,
        weights: Weighting,
        nodata: Vec<f64>,
        statistics: Vec<Statistic>,
        threads: Option<usize>,
        limits: Limits,
        cancel: &AtomicBool,
    ) -> Result<Table> {
        ensure!(
            cfg!(target_endian = "little"),
            "big-endian computers are not supported"
        );
        check_cancel(cancel)?;
        let meta = source.metadata();
        self.check_grid(&meta.grid, "the raster")?;

        let mut read = bands.clone();
        if let Weighting::Band { band, .. } = weights {
            read.push(band);
        }
        ensure!(
            !bands.is_empty() && read.iter().all(|&b| b < meta.bands.len()),
            "the raster has {} bands, and a query needs one or more of them",
            meta.bands.len()
        );
        ensure!(
            !statistics.is_empty(),
            "a query needs at least one statistic"
        );

        let needs = statistics::needs(&statistics, weights)?;
        let (weight_band, weight_pixels) = match weights {
            Weighting::Band { band, pixels } if needs.any_weights() => (Some(band), pixels),
            _ => (None, 1),
        };
        let needs_ground =
            needs.any_areas() || (needs.any_weights() && matches!(weights, Weighting::Area));
        let ground = needs_ground.then(|| PixelAreas::new(&meta.grid));

        let zones_count = self.total_zones;
        let simple = statistics.iter().filter(|s| s.has_one_value()).count() * bands.len();
        let make_column = |statistic: &Statistic| -> Result<Vec<AtomicU64>> {
            let n = if statistic.has_one_value() {
                zones_count
            } else {
                0
            };
            let mut col = Vec::new();
            col.try_reserve_exact(n).with_context(|| {
                let gb = (simple as f64) * (n as f64) * 8e-9;
                format!("{simple} columns for {n} zones need {gb:.1} GB of memory")
            })?;
            col.resize_with(n, || AtomicU64::new(f64::NAN.to_bits()));
            Ok(col)
        };
        let columns = bands
            .iter()
            .flat_map(|_| statistics.iter().map(make_column))
            .collect::<Result<_>>()?;
        let distinct =
            |band: &usize| match RawScalarType::from_gdal_name(&meta.bands[*band].data_type)
                .map(|t| t.byte_width())
            {
                Ok(1) => 1 << 8,
                Ok(2) => 1 << 16,
                _ => u64::MAX,
            };
        let threads = parallel::effective_threads(threads);
        let requests = source.requests_at_once();
        let workers = match requests {
            0 | 1 => threads,
            _ => requests.max(2 * threads).min(MAX_THREADS),
        };
        let placeholder_zones = PlanZones(zones_count);
        let query = Query {
            source,
            zones: &placeholder_zones,
            crs: &self.zones_crs,
            reproject: self.reproject,
            bands: bands.clone(),
            weights,
            nodata,
            statistics,
            invalid: self.invalid_policy,
            threads: Some(threads),
            cancel,
        };
        let engine = Engine {
            query: &query,
            limits,
            grid: &meta.grid,
            route: None,
            keeps_values: needs.recipe.quantiles || needs.recipe.weighted_quantiles,
            distinct: bands.iter().map(distinct).max().unwrap_or(u64::MAX),
            weights: weight_band,
            weight_pixels: weight_pixels as f64,
            ground: ground.transpose()?,
            needs,
            threads,
            requests,
            workers,
            processors: (workers > threads).then(|| Permits::new(threads)),
            columns,
            classes: Mutex::new(super::Classes {
                values: vec![BTreeSet::new(); bands.len()],
                entries: Vec::new(),
            }),
        };

        source.verify_before_query()?;
        crate::source::check_on_failure(source, || {
            let _scan = Scan::new(source);
            self.execute_engine(&engine)
        })?;
        source.verify_immutable()?;

        Ok(Table {
            columns: engine.into_columns()?,
            touching: self.touching,
            empty: self.empty,
            invalid: self.invalid.clone(),
            faults: self.faults.clone(),
        })
    }

    fn execute_engine(&self, engine: &Engine<'_>) -> Result<()> {
        let limits = &engine.limits;
        let read_tiling = self.tiling.for_source(engine.query.source);
        let recipe = &engine.needs.recipe;
        let selects = recipe.quantiles && !recipe.classes && engine.distinct == u64::MAX;

        // Finish empty, outside, and zero-tile corner zones upfront, and identify large-quantile
        // zones that should run through bounded multi-pass quantile selection.
        let mut large_zones = HashSet::new();
        let mut classes = Vec::new();
        for (index, z) in self.zones.iter().enumerate() {
            match z.state {
                Placed::Invalid => continue,
                Placed::Empty => {
                    let nothing = engine.query.bands.iter().map(|_| State::new(&engine.needs));
                    engine.finish(index, f64::NAN, 0, nothing, &mut classes)?;
                }
                Placed::Outside => {
                    let nothing = engine.query.bands.iter().map(|_| State::new(&engine.needs));
                    engine.finish(index, 1., 0, nothing, &mut classes)?;
                }
                Placed::Ready => {
                    if z.tiles == 0 {
                        let nothing = engine.query.bands.iter().map(|_| State::new(&engine.needs));
                        engine.finish(index, z.expected.area, 0, nothing, &mut classes)?;
                    } else if selects && z.pixels > limits.quantiles {
                        large_zones.insert(index as u32);
                    }
                }
            }
        }
        engine.keep(&mut classes)?;

        if !self.tiles.is_empty() && large_zones.len() < self.touching {
            let at_once = engine.query.bands.len().min(limits.bands);
            let total_bands = engine.query.bands.len();
            for first_band in (0..total_bands).step_by(at_once) {
                let band_range = first_band..(first_band + at_once).min(total_bands);
                self.measure_normal_tiles(engine, read_tiling, band_range, &large_zones)?;
            }
        }

        if !large_zones.is_empty() {
            let mut sorted_large: Vec<u32> = large_zones.into_iter().collect();
            sorted_large.sort_unstable();
            for owner in sorted_large {
                self.measure_large_zone(engine, read_tiling, owner)?;
            }
        }
        Ok(())
    }

    fn measure_normal_tiles(
        &self,
        engine: &Engine<'_>,
        read_tiling: Tiling,
        band_range: Range<usize>,
        large_zones: &HashSet<u32>,
    ) -> Result<()> {
        let bands = band_range.len();
        let raster_bands = &engine.query.bands[band_range.clone()];
        let groups = engine.groups(&read_tiling, raster_bands);
        let needs = &engine.needs;

        let use_summaries = needs.recipe.simple
            && !needs.any_areas()
            && !needs.any_weights()
            && !needs.extrema_coords
            && engine.query.nodata.is_empty()
            && engine
                .query
                .source
                .stored_summaries()
                .is_some_and(|provider| {
                    let layout = provider.summary_layout();
                    [layout.tile_edge, layout.tile_edge] == read_tiling.tile
                        && !layout.levels.is_empty()
                });

        let tasks = self.partition_tiles(engine, read_tiling, bands);
        let workers = engine.workers.min(tasks.len()).max(1);

        let boundary_chunks = parallel::map_with(
            workers,
            tasks.len(),
            engine.query.cancel,
            || {
                Ok((
                    Supply::new(engine, workers),
                    needs.copy(),
                    Memory::default(),
                    Vec::<Option<State>>::new(),
                    Vec::<crate::persistent::TileSummary>::new(),
                    Vec::<ClassOfZone>::new(),
                ))
            },
            |(supply, local_needs, memory, tile_states, summaries, classes), task_idx| {
                let summary_provider = use_summaries
                    .then(|| engine.query.source.stored_summaries())
                    .flatten();
                let summary_nx = summary_provider.map_or(0, |p| p.summary_layout().levels[0].0);
                let tile_range = tasks[task_idx].clone();
                let (t_start, t_end) = (tile_range.start, tile_range.end);
                supply.begin()?;

                let mut raw_tiles: Vec<(u64, Bounds)> = Vec::new();
                let mut summary_nodes: Vec<usize> = Vec::new();
                for tile_idx in tile_range.clone() {
                    let tile = &self.tiles[tile_idx];
                    if summary_provider.is_some() {
                        if tile.has_full && engine.requests > 0 {
                            let (tx, ty) = tile_at(tile.tile);
                            summary_nodes.push(ty * summary_nx + tx);
                        }
                        if tile.has_partial {
                            raw_tiles.push((tile.tile, tile.partial_bounds));
                        }
                    } else {
                        raw_tiles.push((tile.tile, tile.bounds));
                    }
                }
                if let Some(provider) = summary_provider
                    && engine.requests > 0
                    && !summary_nodes.is_empty()
                {
                    for chunk in raster_bands.chunks(20) {
                        provider.prefetch_summary_nodes(
                            &summary_nodes,
                            chunk,
                            engine.query.cancel,
                        )?;
                    }
                }

                let part_wanted = |i: usize| {
                    let (tile, part) = raw_tiles[i / groups.len()];
                    Wanted {
                        window: read_tiling.part(tile, part),
                        bands: &groups[i % groups.len()].bands,
                    }
                };
                let (mut next_raw, total_parts) = (0usize, raw_tiles.len() * groups.len());
                let mut ready = || {
                    next_raw += 1;
                    supply.get((next_raw - 1..total_parts).map(part_wanted))
                };

                let mut local_multi: HashMap<u32, (u32, Vec<State>)> = HashMap::new();
                let mut boundary_parts: Vec<(u32, usize, Vec<State>)> = Vec::new();

                for tile_idx in tile_range {
                    check_cancel(engine.query.cancel)?;
                    let tile = &self.tiles[tile_idx];
                    let pieces = &self.pixels.pieces[tile.pieces.clone()];
                    let piece_flags = &self.piece_full[tile.pieces.clone()];

                    tile_states.clear();
                    tile_states.resize_with(pieces.len() * bands, || Some(State::new(local_needs)));

                    if tile.has_full
                        && let Some(provider) = summary_provider
                    {
                        let (tx, ty) = tile_at(tile.tile);
                        let node = ty * summary_nx + tx;
                        summaries.clear();
                        for chunk in raster_bands.chunks(20) {
                            summaries.extend(provider.read_summary(
                                node,
                                chunk,
                                engine.query.cancel,
                            )?);
                        }
                        ensure!(
                            summaries.len() == bands,
                            "source returned incompatible summary band count"
                        );
                        for ((piece, &full), p_states) in pieces
                            .iter()
                            .zip(piece_flags)
                            .zip(tile_states.chunks_mut(bands))
                        {
                            if !full || large_zones.contains(&piece.owner) {
                                continue;
                            }
                            for (slot, summary) in p_states.iter_mut().zip(summaries.iter()) {
                                let st = slot.as_mut().context("a state was used twice")?;
                                st.acc.merge_summary(
                                    summary.sum,
                                    summary.valid_count,
                                    summary.min,
                                    summary.max,
                                );
                            }
                        }
                    }

                    let need_raw = if summary_provider.is_some() {
                        tile.has_partial
                    } else {
                        true
                    };
                    if need_raw {
                        let tile_window = read_tiling.window(tile_at(tile.tile));
                        let tile_origin = [tile_window[0], tile_window[1]];
                        let read_part = if summary_provider.is_some() {
                            tile.partial_bounds
                        } else {
                            tile.bounds
                        };
                        let (_, view_shift) = read_tiling.read_window(tile.tile, read_part, true);
                        let mut each =
                            |band: usize, view: &TypedBandView<'_>, weights: Weights<'_>| {
                                for (pi, (piece, p_states)) in
                                    pieces.iter().zip(tile_states.chunks_mut(bands)).enumerate()
                                {
                                    if large_zones.contains(&piece.owner)
                                        || (summary_provider.is_some() && piece_flags[pi])
                                    {
                                        continue;
                                    }
                                    let st = p_states[band]
                                        .as_mut()
                                        .context("a state was used twice")?;
                                    let (spans, cells) = self.pixels.of(piece);
                                    st.add(
                                        local_needs,
                                        view,
                                        weights,
                                        tile_origin,
                                        view_shift,
                                        spans,
                                        cells,
                                        memory,
                                        engine.query.cancel,
                                    )?;
                                }
                                Ok(())
                            };
                        engine.read_tile(
                            &read_tiling,
                            (tile.tile, read_part),
                            true,
                            &groups,
                            &mut ready,
                            &mut each,
                        )?;
                    }

                    // Drain per-piece states in exact ascending tile order.
                    for (piece, p_states) in pieces.iter().zip(tile_states.chunks_mut(bands)) {
                        let owner = piece.owner;
                        if large_zones.contains(&owner) {
                            continue;
                        }
                        let z = &self.zones[owner as usize];
                        if z.tiles == 1 {
                            let iter = p_states.iter_mut().filter_map(Option::take);
                            engine.finish(
                                owner as usize,
                                z.expected.area,
                                band_range.start,
                                iter,
                                classes,
                            )?;
                        } else if (z.first_tile as usize) >= t_start
                            && (z.last_tile as usize) < t_end
                        {
                            match local_multi.entry(owner) {
                                std::collections::hash_map::Entry::Vacant(slot) => {
                                    let vec: Vec<State> =
                                        p_states.iter_mut().filter_map(Option::take).collect();
                                    slot.insert((z.tiles - 1, vec));
                                }
                                std::collections::hash_map::Entry::Occupied(mut slot) => {
                                    let (rem, acc) = slot.get_mut();
                                    for (dst, src) in acc
                                        .iter_mut()
                                        .zip(p_states.iter_mut().filter_map(Option::take))
                                    {
                                        dst.merge(local_needs, src)?;
                                    }
                                    *rem -= 1;
                                    if *rem == 0 {
                                        let (_, finished) = slot.remove();
                                        engine.finish(
                                            owner as usize,
                                            z.expected.area,
                                            band_range.start,
                                            finished.into_iter(),
                                            classes,
                                        )?;
                                    }
                                }
                            }
                        } else {
                            let vec: Vec<State> =
                                p_states.iter_mut().filter_map(Option::take).collect();
                            boundary_parts.push((owner, tile_idx, vec));
                        }
                    }
                }

                supply.end();
                engine.keep(classes)?;
                Ok(boundary_parts)
            },
        )?;

        // Left-fold boundary-crossing zones tile-by-tile in exact ascending tile_idx order.
        let mut merged: BTreeMap<u32, Vec<State>> = BTreeMap::new();
        for chunk in boundary_chunks {
            for (owner, _tile_idx, states) in chunk {
                match merged.entry(owner) {
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        slot.insert(states);
                    }
                    std::collections::btree_map::Entry::Occupied(mut slot) => {
                        for (dst, src) in slot.get_mut().iter_mut().zip(states) {
                            dst.merge(needs, src)?;
                        }
                    }
                }
            }
        }
        let mut classes = Vec::new();
        for (owner, states) in merged {
            let z = &self.zones[owner as usize];
            engine.finish(
                owner as usize,
                z.expected.area,
                band_range.start,
                states.into_iter(),
                &mut classes,
            )?;
        }
        engine.keep(&mut classes)
    }

    fn partition_tiles(
        &self,
        engine: &Engine<'_>,
        read_tiling: Tiling,
        bands: usize,
    ) -> Vec<Range<usize>> {
        let n = self.tiles.len();
        if n == 0 {
            return Vec::new();
        }
        if engine.workers <= 1 || n <= 1 {
            return vec![0..n];
        }
        let tile_decode = ((bands as u64) * (read_tiling.tile_bytes(engine.query.source) as u64))
            .clamp(4096, 1 << 20);
        let weight = |tile: &TileStencil| -> u64 {
            let mut entries = 0u64;
            for p in &self.pixels.pieces[tile.pieces.clone()] {
                entries += u64::from(p.spans[1] - p.spans[0]) + u64::from(p.cells[1] - p.cells[0]);
            }
            tile_decode + entries.saturating_mul(64)
        };
        let total_weight: u64 = self.tiles.iter().map(weight).sum();
        let wanted = (engine.workers * 4).min(n) as u64;
        let target = (total_weight / wanted.max(1)).max(1 << 16);
        let mut ranges = Vec::new();
        let (mut start, mut acc) = (0usize, 0u64);
        for (i, tile) in self.tiles.iter().enumerate() {
            acc += weight(tile);
            if acc >= target || i + 1 == n {
                ranges.push(start..i + 1);
                start = i + 1;
                acc = 0;
            }
        }
        ranges
    }

    /// Bounded multi-pass quantile selection for a single large zone using its pre-scanned pieces.
    fn measure_large_zone(
        &self,
        engine: &Engine<'_>,
        read_tiling: Tiling,
        owner: u32,
    ) -> Result<()> {
        let z = &self.zones[owner as usize];
        let mut piece_indices = Vec::with_capacity(z.tiles as usize);
        for tile_idx in (z.first_tile as usize)..=(z.last_tile as usize) {
            let range = self.tiles[tile_idx].pieces.clone();
            let slice = &self.pixels.pieces[range.clone()];
            if let Ok(local) = slice.binary_search_by_key(&owner, |p| p.owner) {
                piece_indices.push(range.start + local);
            }
        }
        if piece_indices.is_empty() {
            let nothing = engine.query.bands.iter().map(|_| State::new(&engine.needs));
            let mut classes = Vec::new();
            engine.finish(owner as usize, z.expected.area, 0, nothing, &mut classes)?;
            return engine.keep(&mut classes);
        }

        struct PlanLargeTiles<'a> {
            plan: &'a ZonalPlan,
            engine: &'a Engine<'a>,
            tiling: Tiling,
            piece_indices: &'a [usize],
            bands: &'a [usize],
            states: Vec<Mutex<Option<State>>>,
            needs: Needs,
        }

        impl quantile_select::Tiles for PlanLargeTiles<'_> {
            fn len(&self) -> usize {
                self.piece_indices.len()
            }

            fn pixels(&self, tile: usize) -> (&[Span], &[Cell]) {
                let piece = &self.plan.pixels.pieces[self.piece_indices[tile]];
                self.plan.pixels.of(piece)
            }

            fn download(&self, reads: &[(usize, Vec<usize>)]) -> Result<Ahead> {
                let (engine, query) = (self.engine, self.engine.query);
                if engine.requests == 0 {
                    return Ok(Ahead::nothing_for(reads.len()));
                }
                let reads = &reads[..reads.len().min(MOST_PARTS)];
                let bands: Vec<Vec<usize>> = reads
                    .iter()
                    .map(|(_, wanted)| {
                        wanted
                            .iter()
                            .map(|&i| self.bands[i])
                            .chain(engine.weights)
                            .collect()
                    })
                    .collect();
                let parts: Vec<Wanted<'_>> = reads
                    .iter()
                    .zip(&bands)
                    .map(|(&(tile, _), b)| {
                        let piece = &self.plan.pixels.pieces[self.piece_indices[tile]];
                        Wanted {
                            window: self.tiling.prefetch_window(piece.tile, piece.bounds, false),
                            bands: b,
                        }
                    })
                    .collect();
                query.source.download(&parts, WAVE_BYTES, query.cancel)
            }

            fn read(
                &self,
                tile: usize,
                wanted: &[usize],
                visit: &mut dyn FnMut(usize, &TypedBandView<'_>) -> Result<()>,
            ) -> Result<()> {
                let piece = &self.plan.pixels.pieces[self.piece_indices[tile]];
                let (spans, cells) = self.plan.pixels.of(piece);
                let tile_window = self.tiling.window(tile_at(piece.tile));
                let tile_origin = [tile_window[0], tile_window[1]];
                let bands: Vec<usize> = wanted.iter().map(|&i| self.bands[i]).collect();
                let groups = self.engine.groups(&self.tiling, &bands);
                let mut memory = Memory::default();
                let mut each = |i: usize, view: &TypedBandView<'_>, weights: Weights<'_>| {
                    let mut guard = super::lock(&self.states[tile * self.bands.len() + wanted[i]]);
                    if guard.is_none() {
                        let st = guard.insert(State::new(&self.needs));
                        st.add(
                            &self.needs,
                            view,
                            weights,
                            tile_origin,
                            [0, 0],
                            spans,
                            cells,
                            &mut memory,
                            self.engine.query.cancel,
                        )?;
                    }
                    drop(guard);
                    visit(i, view)
                };
                let ready = &mut || Ok(());
                self.engine.read_tile(
                    &self.tiling,
                    (piece.tile, piece.bounds),
                    false,
                    &groups,
                    ready,
                    &mut each,
                )
            }
        }

        let recipe = &engine.needs.recipe;
        let options = &recipe.options;
        let probabilities = options.target_unweighted_probabilities();
        let bands = &engine.query.bands;
        let share = Share::new(engine.query.source, probabilities.len(), bands.len());
        let mut classes = Vec::new();
        for (group, wanted) in bands.chunks(share.bands).enumerate() {
            let states_len = piece_indices.len() * wanted.len();
            let mut source = PlanLargeTiles {
                plan: self,
                engine,
                tiling: read_tiling,
                piece_indices: &piece_indices,
                bands: wanted,
                states: (0..states_len).map(|_| Mutex::default()).collect(),
                needs: Needs {
                    recipe: Recipe::new(&options.without_unweighted_quantiles()),
                    ..engine.needs.clone()
                },
            };
            let mut selections: Vec<Selection> = wanted
                .iter()
                .map(|_| Selection::survey(&probabilities, piece_indices.len(), share))
                .collect();
            quantile_select::run_parallel(
                &source,
                &mut selections,
                engine.threads,
                engine.query.cancel,
            )?;
            let mut band_states = Vec::with_capacity(wanted.len());
            for (b, selection) in selections.into_iter().enumerate() {
                let mut total: Option<State> = None;
                for t in 0..piece_indices.len() {
                    if let Some(st) = source.states[t * wanted.len() + b]
                        .get_mut()
                        .unwrap()
                        .take()
                    {
                        match &mut total {
                            Some(acc) => acc.merge(&source.needs, st)?,
                            None => total = Some(st),
                        }
                    }
                }
                let mut st = total.unwrap_or_else(|| State::new(&engine.needs));
                selection.finish(st.acc.add_unweighted_quantiles(recipe))?;
                band_states.push(st);
            }
            engine.finish(
                owner as usize,
                z.expected.area,
                group * share.bands,
                band_states.into_iter(),
                &mut classes,
            )?;
        }
        engine.keep(&mut classes)
    }

    /// Serialize this plan to a deterministic BLAKE3-checksummed `SKZP` v1 byte stream.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut buf = Vec::with_capacity(HEADER_LEN + self.bytes.min(64 << 20));
        buf.extend_from_slice(MAGIC);
        buf.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        buf.extend_from_slice(&[0u8; 32]); // BLAKE3 placeholder

        put_u64(&mut buf, self.grid.width as u64);
        put_u64(&mut buf, self.grid.height as u64);
        for t in self.grid.transform {
            put_f64(&mut buf, t);
        }
        put_str(&mut buf, &self.grid.crs)?;
        put_str(&mut buf, &self.zones_crs)?;
        buf.push(u8::from(self.reproject));
        buf.push(match self.invalid_policy {
            Invalid::Error => 0,
            Invalid::Null => 1,
            Invalid::Repair => 2,
        });
        put_u64(&mut buf, self.tiling.tile[0] as u64);
        put_u64(&mut buf, self.tiling.tile[1] as u64);
        put_u64(&mut buf, self.total_zones as u64);
        put_u64(&mut buf, self.touching as u64);
        put_u64(&mut buf, self.empty as u64);

        put_u64(&mut buf, self.invalid.len() as u64);
        for &idx in &self.invalid {
            put_u64(&mut buf, idx as u64);
        }
        put_u64(&mut buf, self.faults.len() as u64);
        for (idx, msg) in &self.faults {
            put_u64(&mut buf, *idx as u64);
            put_str(&mut buf, msg)?;
        }

        for z in &self.zones {
            buf.push(match z.state {
                Placed::Ready => 0,
                Placed::Outside => 1,
                Placed::Empty => 2,
                Placed::Invalid => 3,
            });
            for v in z.expected.parts() {
                put_f64(&mut buf, v);
            }
            put_f64(&mut buf, z.selected);
            put_u64(&mut buf, z.pixels);
            put_u32(&mut buf, z.tiles);
            put_u32(&mut buf, z.first_tile);
            put_u32(&mut buf, z.last_tile);
        }

        let pieces = &self.pixels.pieces;
        let spans = self.pixels.spans_slice();
        let cells = self.pixels.cells_slice();
        put_u64(&mut buf, pieces.len() as u64);
        put_u64(&mut buf, spans.len() as u64);
        put_u64(&mut buf, cells.len() as u64);
        put_u64(&mut buf, self.tiles.len() as u64);

        for (p, &full) in pieces.iter().zip(&self.piece_full) {
            put_u64(&mut buf, p.tile);
            put_u32(&mut buf, p.owner);
            put_u32(&mut buf, p.spans[0]);
            put_u32(&mut buf, p.spans[1]);
            put_u32(&mut buf, p.cells[0]);
            put_u32(&mut buf, p.cells[1]);
            put_bounds(&mut buf, p.bounds);
            let [s0, s1] = p.area.parts();
            put_f64(&mut buf, s0);
            put_f64(&mut buf, s1);
            buf.push(u8::from(full));
        }
        for s in spans {
            put_u32(&mut buf, s.row as u32);
            put_u32(&mut buf, s.start as u32);
            put_u32(&mut buf, s.end as u32);
        }
        for c in cells {
            put_u32(&mut buf, c.row as u32);
            put_u32(&mut buf, c.col as u32);
            put_f64(&mut buf, c.fraction);
        }
        for t in &self.tiles {
            put_u64(&mut buf, t.tile);
            put_bounds(&mut buf, t.bounds);
            put_bounds(&mut buf, t.partial_bounds);
            put_u32(&mut buf, t.pieces.start as u32);
            put_u32(&mut buf, t.pieces.end as u32);
            buf.push(u8::from(t.has_full) | (u8::from(t.has_partial) << 1));
        }

        let col_count = u32::try_from(self.columns.len())
            .map_err(|_| anyhow!("too many included columns to serialize"))?;
        put_u32(&mut buf, col_count);
        for col in &self.columns {
            put_str(&mut buf, &col.name)?;
            buf.push(match col.kind.as_deref() {
                None => 0,
                Some("date") => 1,
                Some("datetime") => 2,
                Some(k) => bail!("unsupported included column kind {k:?}"),
            });
            let data_len = u32::try_from(col.data.len())
                .map_err(|_| anyhow!("included column payload too large to serialize"))?;
            put_u32(&mut buf, data_len);
            buf.extend_from_slice(&col.data);
        }

        let hash = blake3::hash(&buf[HEADER_LEN..]);
        buf[8..40].copy_from_slice(hash.as_bytes());
        Ok(buf)
    }

    /// Deserialize and strictly validate an `SKZP` v2 byte stream, enforcing `max_bytes` BEFORE
    /// allocating payload vectors.
    pub fn from_bytes(bytes: &[u8], max_bytes: usize, cancel: &AtomicBool) -> Result<Self> {
        let begin = Instant::now();
        check_cancel(cancel)?;
        ensure!(
            bytes.len() >= HEADER_LEN,
            "corrupt zonal plan: file too short"
        );
        ensure!(&bytes[0..4] == MAGIC, "corrupt zonal plan: invalid magic");
        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        ensure!(
            version == FORMAT_VERSION,
            "unsupported zonal plan version {version}"
        );
        let expected_hash = &bytes[8..40];
        let actual_hash = blake3::hash(&bytes[HEADER_LEN..]);
        ensure!(
            actual_hash.as_bytes() == expected_hash,
            "corrupt zonal plan: checksum mismatch"
        );

        let mut r = ReaderCursor::new(&bytes[HEADER_LEN..]);
        let width = r.u64()? as usize;
        let height = r.u64()? as usize;
        let mut transform = [0.0; 6];
        for t in &mut transform {
            *t = r.f64()?;
        }
        let crs = r.string(65_536)?;
        let grid = Grid {
            width,
            height,
            transform,
            crs,
        };
        grid.validate_planar()?;
        let zones_crs = r.string(65_536)?;
        let reproject_byte = r.u8()?;
        ensure!(
            reproject_byte <= 1,
            "corrupt zonal plan: invalid reproject flag"
        );
        let reproject = reproject_byte != 0;
        let invalid_policy = match r.u8()? {
            0 => Invalid::Error,
            1 => Invalid::Null,
            2 => Invalid::Repair,
            v => bail!("corrupt zonal plan: invalid policy {v}"),
        };
        let tile_w = r.u64()? as usize;
        let tile_h = r.u64()? as usize;
        ensure!(
            tile_w > 0 && tile_h > 0 && tile_w <= grid.width && tile_h <= grid.height,
            "corrupt zonal plan: invalid tile size"
        );
        let tiling = Tiling::from_grid_and_tile([grid.width, grid.height], [tile_w, tile_h]);

        let total_zones = r.u64()? as usize;
        let touching = r.u64()? as usize;
        let empty = r.u64()? as usize;
        ensure!(
            touching <= total_zones && empty <= total_zones,
            "corrupt zonal plan: zone counts out of range"
        );

        let invalid_len = r.u64()? as usize;
        ensure!(
            invalid_len <= total_zones,
            "corrupt zonal plan: invalid list exceeds zone count"
        );
        ensure!(
            invalid_len.saturating_mul(size_of::<usize>()) <= max_bytes,
            "prepared zones memory budget exceeded"
        );
        let mut invalid = Vec::with_capacity(invalid_len);
        for _ in 0..invalid_len {
            let idx = r.u64()? as usize;
            ensure!(
                idx < total_zones,
                "corrupt zonal plan: invalid index out of bounds"
            );
            invalid.push(idx);
        }
        let faults_len = r.u64()? as usize;
        ensure!(
            faults_len <= NAMED_FAULTS && faults_len <= total_zones,
            "corrupt zonal plan: too many faults"
        );
        let mut faults = Vec::with_capacity(faults_len);
        for _ in 0..faults_len {
            let idx = r.u64()? as usize;
            ensure!(
                idx < total_zones,
                "corrupt zonal plan: fault index out of bounds"
            );
            let msg = r.string(4096)?;
            faults.push((idx, msg));
        }

        let zones_mem = total_zones
            .checked_mul(size_of::<PreparedZone>())
            .ok_or_else(|| anyhow!("prepared zones memory budget exceeded"))?;
        ensure!(
            zones_mem <= max_bytes,
            "prepared zones memory budget exceeded"
        );
        // Verify remaining bytes can at least hold total_zones serialized records (53 bytes each).
        ensure!(
            r.remaining() >= total_zones.saturating_mul(53),
            "corrupt zonal plan: truncated zone table"
        );
        let mut zones = Vec::with_capacity(total_zones);
        let mut check_touching = 0usize;
        let mut check_empty = 0usize;
        for _ in 0..total_zones {
            let state = match r.u8()? {
                0 => {
                    check_touching += 1;
                    Placed::Ready
                }
                1 => Placed::Outside,
                2 => {
                    check_empty += 1;
                    Placed::Empty
                }
                3 => Placed::Invalid,
                v => bail!("corrupt zonal plan: invalid zone state {v}"),
            };
            let expected = Expected::from_parts([r.f64()?, r.f64()?, r.f64()?])?;
            let selected = r.f64()?;
            ensure!(
                selected.is_finite() && selected >= 0.,
                "corrupt zonal plan: invalid selected area"
            );
            let pixels_count = r.u64()?;
            let z_tiles = r.u32()?;
            let first_tile = r.u32()?;
            let last_tile = r.u32()?;
            zones.push(PreparedZone {
                state,
                expected,
                selected,
                pixels: pixels_count,
                tiles: z_tiles,
                first_tile,
                last_tile,
            });
        }
        ensure!(
            check_touching == touching && check_empty == empty,
            "corrupt zonal plan: touching/empty header mismatch"
        );

        let pieces_len = r.u64()? as usize;
        let spans_len = r.u64()? as usize;
        let cells_len = r.u64()? as usize;
        let tiles_len = r.u64()? as usize;

        // Pre-check exact retained memory AND minimum remaining serialized byte length BEFORE allocation.
        let mut est_bytes = size_of::<Self>()
            .saturating_add(zones_mem)
            .saturating_add(pieces_len.saturating_mul(size_of::<Piece>() + 1))
            .saturating_add(spans_len.saturating_mul(size_of::<Span>()))
            .saturating_add(cells_len.saturating_mul(size_of::<Cell>()))
            .saturating_add(tiles_len.saturating_mul(size_of::<TileStencil>()))
            .saturating_add(invalid_len.saturating_mul(size_of::<usize>()));
        ensure!(
            est_bytes <= max_bytes,
            "prepared zones memory budget exceeded"
        );
        let needed_payload = pieces_len
            .checked_mul(61)
            .and_then(|n| n.checked_add(spans_len.checked_mul(12)?))
            .and_then(|n| n.checked_add(cells_len.checked_mul(16)?))
            .and_then(|n| n.checked_add(tiles_len.checked_mul(49)?))
            .and_then(|n| n.checked_add(4)) // trailing columns count u32
            .ok_or_else(|| anyhow!("corrupt zonal plan: size overflow"))?;
        ensure!(
            r.remaining() >= needed_payload,
            "corrupt zonal plan: payload length mismatch"
        );
        check_cancel(cancel)?;

        let mut pieces = Vec::with_capacity(pieces_len);
        let mut piece_full = Vec::with_capacity(pieces_len);
        let mut prev_key: Option<(u64, u32)> = None;
        for _ in 0..pieces_len {
            let tile = r.u64()?;
            let owner = r.u32()?;
            ensure!(
                (owner as usize) < total_zones,
                "corrupt zonal plan: piece owner out of bounds"
            );
            if let Some(prev) = prev_key {
                ensure!(
                    prev < (tile, owner),
                    "corrupt zonal plan: pieces not strictly sorted"
                );
            }
            prev_key = Some((tile, owner));
            let s0 = r.u32()?;
            let s1 = r.u32()?;
            let c0 = r.u32()?;
            let c1 = r.u32()?;
            ensure!(
                s0 <= s1 && (s1 as usize) <= spans_len && c0 <= c1 && (c1 as usize) <= cells_len,
                "corrupt zonal plan: piece slice out of range"
            );
            let bounds = r.bounds(tile_w, tile_h)?;
            let area = Sum::from_parts([r.f64()?, r.f64()?])?;
            let full = r.u8()?;
            ensure!(full <= 1, "corrupt zonal plan: invalid full flag");
            pieces.push(Piece {
                tile,
                owner,
                spans: [s0, s1],
                cells: [c0, c1],
                bounds,
                area,
            });
            piece_full.push(full != 0);
        }

        let mut spans = Vec::with_capacity(spans_len);
        for _ in 0..spans_len {
            let row = r.u32()? as usize;
            let start = r.u32()? as usize;
            let end = r.u32()? as usize;
            ensure!(
                row < tile_h && start < end && end <= tile_w,
                "corrupt zonal plan: span out of tile bounds"
            );
            spans.push(Span { row, start, end });
        }

        let mut cells = Vec::with_capacity(cells_len);
        for _ in 0..cells_len {
            let row = r.u32()? as usize;
            let col = r.u32()? as usize;
            let fraction = r.f64()?;
            ensure!(
                row < tile_h
                    && col < tile_w
                    && fraction.is_finite()
                    && fraction > 0.
                    && fraction <= 1.,
                "corrupt zonal plan: cell out of bounds or invalid fraction"
            );
            cells.push(Cell { row, col, fraction });
        }

        let mut tiles = Vec::with_capacity(tiles_len);
        let mut expected_piece_start = 0usize;
        let mut prev_tile: Option<u64> = None;
        for _ in 0..tiles_len {
            let tile = r.u64()?;
            if let Some(prev) = prev_tile {
                ensure!(prev < tile, "corrupt zonal plan: tiles not strictly sorted");
            }
            prev_tile = Some(tile);
            let (tx, ty) = tile_at(tile);
            ensure!(
                tx * tile_w < grid.width && ty * tile_h < grid.height,
                "corrupt zonal plan: tile outside grid"
            );
            let actual_w = (grid.width - tx * tile_w).min(tile_w);
            let actual_h = (grid.height - ty * tile_h).min(tile_h);
            let bounds = r.bounds(actual_w, actual_h)?;
            let partial_bounds = r.bounds(actual_w, actual_h)?;
            let p0 = r.u32()? as usize;
            let p1 = r.u32()? as usize;
            ensure!(
                p0 == expected_piece_start && p0 < p1 && p1 <= pieces_len,
                "corrupt zonal plan: tile piece range non-contiguous"
            );
            expected_piece_start = p1;
            let flags = r.u8()?;
            ensure!(flags <= 3, "corrupt zonal plan: invalid tile flags");
            let has_full = (flags & 1) != 0;
            let has_partial = (flags & 2) != 0;
            for pi in p0..p1 {
                let p = &pieces[pi];
                ensure!(
                    p.tile == tile,
                    "corrupt zonal plan: piece tile does not match parent tile"
                );
                let is_full = piece_full[pi];
                if is_full {
                    ensure!(has_full, "corrupt zonal plan: full piece missing tile flag");
                } else {
                    ensure!(
                        has_partial,
                        "corrupt zonal plan: partial piece missing tile flag"
                    );
                }
                let check_bounds = if is_full { bounds } else { partial_bounds };
                let [bx0, by0, bx1, by1] = bounds.0;
                let [cx0, cy0, cx1, cy1] = check_bounds.0;
                ensure!(
                    !bounds.is_empty() && !check_bounds.is_empty(),
                    "corrupt zonal plan: empty tile bounds for non-empty piece"
                );
                for s in &spans[p.spans[0] as usize..p.spans[1] as usize] {
                    ensure!(
                        s.row < actual_h
                            && s.end <= actual_w
                            && s.row >= by0
                            && s.row < by1
                            && s.start >= bx0
                            && s.end <= bx1
                            && s.row >= cy0
                            && s.row < cy1
                            && s.start >= cx0
                            && s.end <= cx1,
                        "corrupt zonal plan: span outside tile bounds"
                    );
                }
                for c in &cells[p.cells[0] as usize..p.cells[1] as usize] {
                    ensure!(
                        c.row < actual_h
                            && c.col < actual_w
                            && c.row >= by0
                            && c.row < by1
                            && c.col >= bx0
                            && c.col < bx1
                            && c.row >= cy0
                            && c.row < cy1
                            && c.col >= cx0
                            && c.col < cx1,
                        "corrupt zonal plan: cell outside tile bounds"
                    );
                }
            }
            tiles.push(TileStencil {
                tile,
                bounds,
                partial_bounds,
                pieces: p0..p1,
                has_full,
                has_partial,
            });
        }
        ensure!(
            expected_piece_start == pieces_len,
            "corrupt zonal plan: unconsumed pieces"
        );
        for z in &zones {
            if z.tiles > 0 {
                ensure!(
                    (z.first_tile as usize) < tiles_len
                        && (z.last_tile as usize) < tiles_len
                        && z.first_tile <= z.last_tile,
                    "corrupt zonal plan: zone tile bounds out of range"
                );
            }
        }

        let col_count = r.u32()? as usize;
        ensure!(
            col_count <= MAX_PLAN_COLUMNS,
            "corrupt zonal plan: too many included columns"
        );
        let col_headers_mem = col_count
            .checked_mul(size_of::<PlanColumn>())
            .ok_or_else(|| anyhow!("prepared zones memory budget exceeded"))?;
        ensure!(
            est_bytes.saturating_add(col_headers_mem) <= max_bytes,
            "prepared zones memory budget exceeded"
        );
        let mut columns = Vec::with_capacity(col_count);
        let mut seen_names = HashSet::with_capacity(col_count);
        for _ in 0..col_count {
            check_cancel(cancel)?;
            let name = r.string(MAX_PLAN_COLUMNS)?;
            ensure!(
                seen_names.insert(name.clone()),
                "corrupt zonal plan: duplicate included column"
            );
            let kind = match r.u8()? {
                0 => None,
                1 => Some("date".to_owned()),
                2 => Some("datetime".to_owned()),
                v => bail!("corrupt zonal plan: invalid column kind {v}"),
            };
            let data_len = r.u32()? as usize;
            let col_mem = size_of::<PlanColumn>()
                .saturating_add(name.len())
                .saturating_add(kind.as_ref().map_or(0, String::len))
                .saturating_add(data_len);
            est_bytes = est_bytes.saturating_add(col_mem);
            ensure!(
                est_bytes <= max_bytes,
                "prepared zones memory budget exceeded"
            );
            let raw = r.take(data_len)?;
            PlanColumn::validate_data(raw, total_zones, cancel)?;
            columns.push(PlanColumn {
                name,
                kind,
                data: raw.to_vec(),
            });
        }
        ensure!(r.remaining() == 0, "corrupt zonal plan: trailing bytes");

        let pixels = Pixels::from_parts(pieces, spans, cells);
        let retained = Self::compute_bytes(
            &zones,
            &pixels,
            &piece_full,
            &tiles,
            &invalid,
            &faults,
            &columns,
        );
        ensure!(
            retained <= max_bytes,
            "prepared zones memory budget exceeded"
        );

        Ok(Self {
            grid,
            zones_crs,
            reproject,
            invalid_policy,
            tiling,
            total_zones,
            touching,
            empty,
            invalid,
            faults,
            zones,
            pixels,
            piece_full,
            tiles,
            columns,
            bytes: retained,
            build_ms: begin.elapsed().as_secs_f64() * 1000.0,
        })
    }

    /// Write this plan atomically to `path` as a BLAKE3-checksummed `SKZP` v2 file.
    pub fn save_to_path(&self, path: &Path) -> Result<(usize, String, f64)> {
        let begin = Instant::now();
        let data = self.to_bytes()?;
        let hash = blake3::Hash::from_bytes(data[8..40].try_into().unwrap())
            .to_hex()
            .to_string();
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        ensure!(
            parent.exists(),
            "parent directory {} does not exist",
            parent.display()
        );
        let tmp = parent.join(format!(
            ".{}.tmp.{}.{}",
            path.file_name().and_then(|n| n.to_str()).unwrap_or("plan"),
            std::process::id(),
            begin.elapsed().as_nanos()
        ));
        let write_res = (|| -> Result<()> {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            file.write_all(&data)?;
            file.sync_all()?;
            fs::rename(&tmp, path)?;
            Ok(())
        })();
        if write_res.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        write_res?;
        Ok((data.len(), hash, begin.elapsed().as_secs_f64() * 1000.0))
    }

    /// Load and strictly validate an `SKZP` v1 file from `path`.
    pub fn load_from_path(path: &Path, max_bytes: usize, cancel: &AtomicBool) -> Result<Self> {
        check_cancel(cancel)?;
        let meta = fs::metadata(path)
            .with_context(|| format!("could not read zonal plan {}", path.display()))?;
        ensure!(
            meta.len() <= (max_bytes as u64).saturating_mul(2).max(HEADER_LEN as u64),
            "prepared zones file exceeds memory budget"
        );
        let data = fs::read(path)
            .with_context(|| format!("could not read zonal plan {}", path.display()))?;
        Self::from_bytes(&data, max_bytes, cancel)
    }
}

fn explain_invalid(invalid: &[usize], faults: &[(usize, String)], policy: Invalid) -> String {
    let count = invalid.len();
    let mut text = match count {
        1 => "1 zone is not valid".to_owned(),
        _ => format!("{count} zones are not valid"),
    };
    for (index, fault) in faults {
        text += &format!("; zone {index}: {fault}");
    }
    if count > faults.len() {
        text += "; and so on";
    }
    text += " (zones are counted from 0). Pass invalid=\"null\" to leave such zones empty";
    if policy == Invalid::Error {
        text += ", or invalid=\"repair\" to resolve outlines that cross themselves";
    }
    text
}

#[inline]
fn put_u32(buf: &mut Vec<u8>, v: u32) {
    buf.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}
#[inline]
fn put_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn put_str(buf: &mut Vec<u8>, s: &str) -> Result<()> {
    let len = u32::try_from(s.len()).map_err(|_| anyhow!("string too long to serialize"))?;
    put_u32(buf, len);
    buf.extend_from_slice(s.as_bytes());
    Ok(())
}
fn put_bounds(buf: &mut Vec<u8>, b: Bounds) {
    if b.is_empty() {
        for _ in 0..4 {
            put_u32(buf, u32::MAX);
        }
    } else {
        for v in b.0 {
            put_u32(buf, v as u32);
        }
    }
}

struct ReaderCursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ReaderCursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&e| e <= self.data.len())
            .ok_or_else(|| anyhow!("corrupt zonal plan: unexpected end of data"))?;
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn f64(&mut self) -> Result<f64> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn string(&mut self, max_len: usize) -> Result<String> {
        let len = self.u32()? as usize;
        ensure!(len <= max_len, "corrupt zonal plan: string exceeds limit");
        let raw = self.take(len)?;
        std::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| anyhow!("corrupt zonal plan: invalid UTF-8"))
    }

    fn bounds(&mut self, tile_w: usize, tile_h: usize) -> Result<Bounds> {
        let raw = [self.u32()?, self.u32()?, self.u32()?, self.u32()?];
        if raw == [u32::MAX; 4] {
            return Ok(Bounds::NOTHING);
        }
        let b = raw.map(|v| v as usize);
        ensure!(
            b[0] < b[2] && b[2] <= tile_w && b[1] < b[3] && b[3] <= tile_h,
            "corrupt zonal plan: bounds out of tile range"
        );
        Ok(Bounds(b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage},
        session::Session,
        source::RawScalarType,
    };
    use serde_json::json;

    fn make_f32_source(
        grid: Grid,
        bands_data: Vec<(Vec<f32>, Option<Vec<u8>>, Option<f64>, f64, f64)>,
    ) -> MemoryRasterSource {
        let bands = bands_data
            .into_iter()
            .enumerate()
            .map(|(i, (vals, mask, nodata, scale, offset))| {
                let mut le = Vec::with_capacity(vals.len() * 4);
                for v in vals {
                    le.extend_from_slice(&v.to_le_bytes());
                }
                let mut band =
                    MemoryBandInput::new(RawScalarType::Float32, MemoryStorage::Owned(le.into()))
                        .with_scale_offset(scale, offset);
                band.description = format!("b{}", i + 1);
                if let Some(m) = mask {
                    band = band.with_mask(MemoryStorage::Owned(m.into()));
                }
                if let Some(nd) = nodata {
                    band = band.with_nodata(nd);
                }
                band
            })
            .collect();
        MemoryRasterSource::new(grid, bands, false).unwrap()
    }

    fn assert_columns_bit_exact(a: &[(String, Vec<f64>)], b: &[(String, Vec<f64>)]) {
        assert_eq!(a.len(), b.len(), "column count mismatch");
        for ((na, va), (nb, vb)) in a.iter().zip(b.iter()) {
            assert_eq!(na, nb, "column name mismatch");
            assert_eq!(va.len(), vb.len(), "column {na} length mismatch");
            for (row, (&x, &y)) in va.iter().zip(vb.iter()).enumerate() {
                if x.is_nan() && y.is_nan() {
                    continue;
                }
                assert_eq!(
                    x.to_bits(),
                    y.to_bits(),
                    "column {na} row {row}: plan={x:?} fresh={y:?}"
                );
            }
        }
    }

    fn test_zones_json() -> Value {
        json!([
            // 0: Axis-aligned rectangle crossing tile boundaries
            {"type": "Polygon", "coordinates": [[[2.2, 2.3], [22.7, 2.3], [22.7, 21.8], [2.2, 21.8], [2.2, 2.3]]]},
            // 1: Polygon with hole
            {"type": "Polygon", "coordinates": [
                [[4.0, 4.0], [28.0, 4.0], [28.0, 28.0], [4.0, 28.0], [4.0, 4.0]],
                [[10.0, 10.0], [10.0, 18.0], [18.0, 18.0], [18.0, 10.0], [10.0, 10.0]]
            ]},
            // 2: MultiPolygon spanning multiple tiles
            {"type": "MultiPolygon", "coordinates": [
                [[[1.5, 1.5], [7.5, 1.5], [7.5, 7.5], [1.5, 7.5], [1.5, 1.5]]],
                [[[20.25, 20.25], [30.75, 20.25], [30.75, 30.75], [20.25, 30.75], [20.25, 20.25]]]
            ]},
            // 3: Exact-tie diamond (PR #20 Bug 2)
            {"type": "Polygon", "coordinates": [[[6.0, 8.0], [8.0, 3.0], [10.0, 8.0], [8.0, 13.0], [6.0, 8.0]]]},
            // 4: Subpixel polygon (triggers exact rational coverage)
            {"type": "Polygon", "coordinates": [[[12.4, 12.4], [12.4001, 12.4], [12.4001, 12.4001], [12.4, 12.4001], [12.4, 12.4]]]},
            // 5: Outside raster
            {"type": "Polygon", "coordinates": [[[100.0, 100.0], [105.0, 100.0], [105.0, 105.0], [100.0, 105.0], [100.0, 100.0]]]},
            // 6: Empty / null zone
            null
        ])
    }

    #[test]
    fn zonal_plan_matches_fresh_zonal_stats_across_layers_masks_weights_and_threads() {
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width: 32,
            height: 32,
            transform: [0.0, 1.0, 0.0, 32.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let n = 32 * 32;
        let vals_a: Vec<f32> = (0..n).map(|i| ((i * 17 + 3) % 23) as f32).collect();
        let vals_b: Vec<f32> = (0..n)
            .map(|i| {
                if i % 7 == 0 {
                    -9999.0
                } else {
                    (i as f32) * 0.5 - 50.0
                }
            })
            .collect();
        let mask_b: Vec<u8> = (0..n).map(|i| u8::from(i % 5 != 0)).collect();
        let weights_v: Vec<f32> = (0..n).map(|i| ((i % 9) + 1) as f32).collect();
        let all_nodata: Vec<f32> = vec![-9999.0; n];

        let mut session = Session::default();
        session
            .register_memory_source(
                "r_a".into(),
                make_f32_source(grid.clone(), vec![(vals_a, None, None, 1.0, 0.0)]),
            )
            .unwrap();
        session
            .register_memory_source(
                "r_b".into(),
                make_f32_source(
                    grid.clone(),
                    vec![(vals_b, Some(mask_b), Some(-9999.0), 2.5, 10.0)],
                ),
            )
            .unwrap();
        session
            .register_memory_source(
                "w".into(),
                make_f32_source(grid.clone(), vec![(weights_v, None, None, 1.0, 0.0)]),
            )
            .unwrap();
        session
            .register_memory_source(
                "r_empty".into(),
                make_f32_source(
                    grid.clone(),
                    vec![(all_nodata, None, Some(-9999.0), 1.0, 0.0)],
                ),
            )
            .unwrap();

        let zones = test_zones_json();
        let info = session
            .prepare_zones(
                json!({
                    "id": "p_default",
                    "raster": "r_a",
                    "zones": zones,
                }),
                None,
                &cancel,
            )
            .unwrap();
        assert_eq!(info["rows"], 7);
        assert_eq!(info["touching"], 5);
        assert_eq!(info["empty"], 1);
        assert!(info["retained_bytes"].as_u64().unwrap() > 0);
        session
            .prepare_zones(
                json!({
                    "id": "p_tiled",
                    "raster": "r_a",
                    "tile_size": [8, 8],
                    "zones": zones,
                }),
                None,
                &cancel,
            )
            .unwrap();

        let stats = vec![
            "count",
            "sum",
            "mean",
            "min",
            "max",
            "std",
            "var",
            "median",
            "p25",
            "p75",
            "majority",
            "variety",
            "weighted_mean",
            "weighted_sum",
            "weighted_p50",
        ];

        // Test changing layers, masks, scale/offset, all-invalid layer, extra nodata, multi-raster,
        // and threads = 1 vs 2 vs 4.
        let cases = [
            json!({"rasters": [{"source": "r_a"}], "statistics": stats, "weights": {"source": "w"}}),
            json!({"rasters": [{"source": "r_b"}], "statistics": stats, "weights": {"source": "w"}, "nodata": [10.0]}),
            json!({"rasters": [{"source": "r_empty"}], "statistics": stats, "weights": "area"}),
            json!({"rasters": [{"source": "r_a", "name": "a"}, {"source": "r_b", "name": "b"}], "statistics": ["count", "sum", "mean", "median", "majority"]}),
        ];
        for case in cases {
            let mut fresh_req = case.clone();
            fresh_req["zones"] = zones.clone();
            fresh_req["threads"] = json!(1);
            let fresh = session.zonal_stats(fresh_req, None, &cancel).unwrap();

            // Same tiling as fresh: 0-ULP bit-exact across ALL stats and thread counts.
            for threads in [1, 2, 4] {
                let mut plan_req = case.clone();
                plan_req["plan"] = json!("p_default");
                plan_req["threads"] = json!(threads);
                let res = session.zonal_stats_plan(plan_req, &cancel).unwrap();
                assert_columns_bit_exact(&res.columns, &fresh.columns);
            }

            // Custom 8x8 multi-tile plan: 0-ULP bit-exact across 1/2/4 threads, exact on order/extrema/count,
            // and within floating-point merge tolerance (<=1e-14 rel) on moments/sums vs single-tile fresh.
            let mut tiled_ref: Option<Vec<(String, Vec<f64>)>> = None;
            for threads in [1, 2, 4] {
                let mut plan_req = case.clone();
                plan_req["plan"] = json!("p_tiled");
                plan_req["threads"] = json!(threads);
                let res = session.zonal_stats_plan(plan_req, &cancel).unwrap();
                if let Some(ref base) = tiled_ref {
                    assert_columns_bit_exact(&res.columns, base);
                } else {
                    for ((na, va), (nb, vb)) in res.columns.iter().zip(&fresh.columns) {
                        assert_eq!(na, nb);
                        for (row, (&x, &y)) in va.iter().zip(vb).enumerate() {
                            if x.is_nan() && y.is_nan() {
                                continue;
                            }
                            if na.ends_with("std")
                                || na.ends_with("var")
                                || na.ends_with("sum")
                                || na.ends_with("mean")
                            {
                                let tol = 1e-13 * y.abs().max(1.0);
                                assert!(
                                    (x - y).abs() <= tol,
                                    "column {na} row {row}: tiled={x:?} fresh={y:?}"
                                );
                            } else {
                                assert_eq!(
                                    x.to_bits(),
                                    y.to_bits(),
                                    "column {na} row {row}: tiled={x:?} fresh={y:?}"
                                );
                            }
                        }
                    }
                    tiled_ref = Some(res.columns);
                }
            }
        }
    }

    #[test]
    fn zonal_plan_rejects_incompatible_grids_and_corrupt_files_and_cancellation() {
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width: 16,
            height: 16,
            transform: [0.0, 1.0, 0.0, 16.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let vals = vec![1.0_f32; 16 * 16];
        let mut session = Session::default();
        session
            .register_memory_source(
                "ok".into(),
                make_f32_source(grid.clone(), vec![(vals.clone(), None, None, 1.0, 0.0)]),
            )
            .unwrap();
        // Half-pixel translation
        session
            .register_memory_source(
                "shifted".into(),
                make_f32_source(
                    Grid {
                        transform: [0.5, 1.0, 0.0, 16.0, 0.0, -1.0],
                        ..grid.clone()
                    },
                    vec![(vals.clone(), None, None, 1.0, 0.0)],
                ),
            )
            .unwrap();
        // Changed dimensions
        session
            .register_memory_source(
                "resized".into(),
                make_f32_source(
                    Grid {
                        width: 16,
                        height: 15,
                        ..grid.clone()
                    },
                    vec![(vec![1.0_f32; 16 * 15], None, None, 1.0, 0.0)],
                ),
            )
            .unwrap();
        // Different CRS
        session
            .register_memory_source(
                "other_crs".into(),
                make_f32_source(
                    Grid {
                        crs: "EPSG:4326".into(),
                        ..grid.clone()
                    },
                    vec![(vals.clone(), None, None, 1.0, 0.0)],
                ),
            )
            .unwrap();

        let zones = json!([{"type": "Polygon", "coordinates": [[[2.0, 2.0], [10.0, 2.0], [10.0, 10.0], [2.0, 10.0], [2.0, 2.0]]]}]);

        // Cancelled prepare_zones must fail and leave NO usable plan registered.
        let cancelled = AtomicBool::new(true);
        assert!(
            session
                .prepare_zones(
                    json!({"id": "cancelled", "raster": "ok", "zones": zones}),
                    None,
                    &cancelled
                )
                .is_err()
        );
        assert!(session.zonal_plan("cancelled").is_err());

        session
            .prepare_zones(
                json!({"id": "p_ok", "raster": "ok", "tile_size": [8, 8], "zones": zones}),
                None,
                &cancel,
            )
            .unwrap();

        for bad in ["shifted", "resized", "other_crs"] {
            let err = session
                .zonal_stats_plan(
                    json!({"plan": "p_ok", "rasters": [{"source": bad}], "statistics": ["sum"]}),
                    &cancel,
                )
                .unwrap_err();
            assert!(
                err.to_string().contains("match prepared zones"),
                "{bad}: unexpected error {err}"
            );
        }

        // Incompatible weights raster must also fail closed.
        assert!(
            session
                .zonal_stats_plan(
                    json!({"plan": "p_ok", "rasters": [{"source": "ok"}], "weights": {"source": "shifted"}, "statistics": ["weighted_mean"]}),
                    &cancel,
                )
                .is_err()
        );

        // Serialization round-trip, corruption detection, and budget enforcement.
        let plan = session.zonal_plan("p_ok").unwrap();
        let raw = plan.to_bytes().unwrap();
        let reloaded = ZonalPlan::from_bytes(&raw, usize::MAX, &cancel).unwrap();
        assert_eq!(reloaded.grid, plan.grid);
        assert_eq!(reloaded.tiles.len(), plan.tiles.len());
        assert_eq!(reloaded.pixels.pieces.len(), plan.pixels.pieces.len());

        // Single-bit flip in payload must fail checksum.
        let mut flipped = raw.clone();
        *flipped.last_mut().unwrap() ^= 0x01;
        assert!(
            ZonalPlan::from_bytes(&flipped, usize::MAX, &cancel)
                .err()
                .expect("corrupt plan must fail")
                .to_string()
                .contains("checksum mismatch")
        );
        // Truncated file must fail.
        assert!(ZonalPlan::from_bytes(&raw[..raw.len() - 1], usize::MAX, &cancel).is_err());
        // Budget exceeded BEFORE allocation must fail cleanly.
        assert!(
            ZonalPlan::from_bytes(&raw, 16, &cancel)
                .err()
                .expect("over-budget plan must fail")
                .to_string()
                .contains("memory budget exceeded")
        );

        // Disk save/load round-trip via Session ops.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("plan.skzp");
        let saved = session
            .call(
                json!({"op": "save_zonal_plan", "plan": "p_ok", "path": path.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert!(saved["bytes"].as_u64().unwrap() > 40);
        let loaded = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_disk", "path": path.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert_eq!(loaded["rows"], 1);
        let r1 = session
            .zonal_stats_plan(json!({"plan": "p_ok", "rasters": [{"source": "ok"}], "statistics": ["sum", "mean"]}), &cancel)
            .unwrap();
        let r2 = session
            .zonal_stats_plan(json!({"plan": "p_disk", "rasters": [{"source": "ok"}], "statistics": ["sum", "mean"]}), &cancel)
            .unwrap();
        assert_columns_bit_exact(&r1.columns, &r2.columns);
    }

    #[test]
    fn zonal_plan_persists_included_columns_and_enforces_max_bytes() {
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width: 16,
            height: 16,
            transform: [0.0, 1.0, 0.0, 16.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let vals = vec![2.0_f32; 16 * 16];
        let mut session = Session::default();
        session
            .register_memory_source(
                "ok".into(),
                make_f32_source(grid, vec![(vals, None, None, 1.0, 0.0)]),
            )
            .unwrap();
        let zones = json!([
            {"type": "Polygon", "coordinates": [[[1.0, 1.0], [5.0, 1.0], [5.0, 5.0], [1.0, 5.0], [1.0, 1.0]]]},
            {"type": "Polygon", "coordinates": [[[6.0, 6.0], [12.0, 6.0], [12.0, 12.0], [6.0, 12.0], [6.0, 6.0]]]},
            null
        ]);
        // Per-call max_bytes = 1 must fail closed without registering the plan.
        let err = session
            .prepare_zones(
                json!({
                    "id": "p_tiny",
                    "raster": "ok",
                    "zones": zones,
                    "max_bytes": 1,
                    "columns": [{"name": "zone_id", "values": ["outer", "hole", "empty"]}]
                }),
                None,
                &cancel,
            )
            .unwrap_err();
        assert!(
            err.to_string().contains("memory budget exceeded"),
            "unexpected error: {err}"
        );
        assert!(session.zonal_plan("p_tiny").is_err());

        // Swapping IDs on identical geometries must produce distinct SKZP bytes and checksums.
        let cols_a = json!([
            {"name": "zone_id", "values": ["outer", "hole", "empty"]},
            {"name": "rank", "values": [1, -42, null]},
            {"name": "flag", "values": [true, false, null]},
            {"name": "day", "kind": "date", "values": ["2026-01-02", null, "2026-12-28"]},
            {"name": "meta", "values": [{"k": [1, 2]}, 3.25, null]}
        ]);
        let cols_b = json!([
            {"name": "zone_id", "values": ["hole", "outer", "empty"]},
            {"name": "rank", "values": [1, -42, null]},
            {"name": "flag", "values": [true, false, null]},
            {"name": "day", "kind": "date", "values": ["2026-01-02", null, "2026-12-28"]},
            {"name": "meta", "values": [{"k": [1, 2]}, 3.25, null]}
        ]);
        let info_a = session
            .prepare_zones(
                json!({"id": "p_a", "raster": "ok", "zones": zones, "columns": cols_a}),
                None,
                &cancel,
            )
            .unwrap();
        assert_eq!(
            info_a["included_columns"],
            json!(["zone_id", "rank", "flag", "day", "meta"])
        );
        session
            .prepare_zones(
                json!({"id": "p_b", "raster": "ok", "zones": zones, "columns": cols_b}),
                None,
                &cancel,
            )
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path_a = dir.path().join("a.skzp");
        let path_b = dir.path().join("b.skzp");
        let saved_a = session
            .call(
                json!({"op": "save_zonal_plan", "plan": "p_a", "path": path_a.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        let saved_b = session
            .call(
                json!({"op": "save_zonal_plan", "plan": "p_b", "path": path_b.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert_ne!(saved_a["blake3"], saved_b["blake3"]);
        assert_ne!(
            std::fs::read(&path_a).unwrap(),
            std::fs::read(&path_b).unwrap()
        );

        // Per-call max_bytes on load_zonal_plan must reject before allocating.
        let load_err = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_over", "path": path_a.to_str().unwrap(), "max_bytes": 1}),
                &cancel,
            )
            .unwrap_err();
        assert!(
            load_err.to_string().contains("memory budget"),
            "unexpected load error: {load_err}"
        );
        assert!(session.zonal_plan("p_over").is_err());

        // Disk reload hydrates exact ordered columns and kinds.
        let loaded_a = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_a_disk", "path": path_a.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert_eq!(loaded_a["columns"], cols_a);
        let loaded_b = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_b_disk", "path": path_b.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert_eq!(loaded_b["columns"], cols_b);
    }

    #[test]
    fn exact_integers_mode_preserves_64bit_signed_unsigned_and_nested_ids() {
        let cancel = AtomicBool::new(false);
        let grid = Grid {
            width: 8,
            height: 8,
            transform: [0.0, 1.0, 0.0, 8.0, 0.0, -1.0],
            crs: "EPSG:3857".into(),
        };
        let mut session = Session::default();
        session
            .register_memory_source(
                "r".into(),
                make_f32_source(grid, vec![(vec![1.0_f32; 64], None, None, 1.0, 0.0)]),
            )
            .unwrap();
        let zones: Vec<Value> = (0..6)
            .map(|i| {
                let x = i as f64;
                json!({"type": "Polygon", "coordinates": [[[x, 0.0], [x + 1.0, 0.0], [x + 1.0, 1.0], [x, 1.0], [x, 0.0]]]})
            })
            .collect();
        let cols = json!([
            {
                "name": "key",
                "values": [
                    9007199254740992_i64,
                    9007199254740993_i64,
                    9223372036854775809_u64,
                    9223372036854775810_u64,
                    -9223372036854775808_i64,
                    18446744073709551615_u64
                ]
            },
            {
                "name": "safe",
                "values": [-9007199254740991_i64, -1, 0, 1, 42, 9007199254740991_i64]
            },
            {
                "name": "nested",
                "values": [
                    {"id": 9007199254740993_i64, "ok": 7},
                    [18446744073709551615_u64, -9223372036854775808_i64],
                    {"plain": "text"},
                    null,
                    [1, 2, 3],
                    {"deep": {"u": 9223372036854775809_u64}}
                ]
            }
        ]);
        session
            .prepare_zones(
                json!({"id": "p", "raster": "r", "zones": zones, "columns": cols}),
                None,
                &cancel,
            )
            .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("wide.skzp");
        session
            .call(
                json!({"op": "save_zonal_plan", "plan": "p", "path": path.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();

        // Default (exact_integers omitted / false) returns exact raw JSON integers for Python/Rust.
        let default_loaded = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_default", "path": path.to_str().unwrap()}),
                &cancel,
            )
            .unwrap();
        assert_eq!(default_loaded["columns"], cols);

        // Non-boolean exact_integers is refused cleanly.
        assert!(
            session
                .call(
                    json!({"op": "load_zonal_plan", "id": "p_bad", "path": path.to_str().unwrap(), "exact_integers": "yes"}),
                    &cancel,
                )
                .is_err()
        );

        // exact_integers: true puts wide signed/unsigned 64-bit integers in sidecar tables while
        // keeping safe JS integers inline with no sidecar overhead.
        let exact_loaded = session
            .call(
                json!({"op": "load_zonal_plan", "id": "p_exact", "path": path.to_str().unwrap(), "exact_integers": true}),
                &cancel,
            )
            .unwrap();
        let loaded_cols = exact_loaded["columns"].as_array().unwrap();
        assert_eq!(
            loaded_cols[0]["values"],
            json!([null, null, null, null, null, null])
        );
        assert_eq!(
            loaded_cols[0]["wide_integers"],
            json!([
                [0, "9007199254740992"],
                [1, "9007199254740993"],
                [2, "9223372036854775809"],
                [3, "9223372036854775810"],
                [4, "-9223372036854775808"],
                [5, "18446744073709551615"]
            ])
        );
        assert!(loaded_cols[1].get("wide_integers").is_none());
        assert_eq!(
            loaded_cols[1]["values"],
            json!([-9007199254740991_i64, -1, 0, 1, 42, 9007199254740991_i64])
        );
        assert!(loaded_cols[2].get("wide_integers").is_none());
        assert_eq!(
            loaded_cols[2]["wide_nested"],
            json!([
                [[0, "id"], "9007199254740993"],
                [[1, 0], "18446744073709551615"],
                [[1, 1], "-9223372036854775808"],
                [[5, "deep", "u"], "9223372036854775809"]
            ])
        );
    }
}
