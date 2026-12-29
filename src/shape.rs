//! Outlines of a zone: how they are read, written and placed on a pixel grid.
//!
//! A zone has any number of parts, each with any number of holes. All rings are stored one after
//! the other in one list of points, so a country with 100,000 islands needs little more memory
//! than its coordinates. `crate::shape_check` decides whether a zone has a clear area.
use crate::model::{Grid, MAX_VERTICES, Sum, check_cancel};
use anyhow::{Context, Result, bail, ensure};
use geo::Coord;
use serde::Deserialize;
use serde_json::{Value, json, value::RawValue};
use std::{borrow::Cow, sync::atomic::AtomicBool};

/// Farthest a corner may lie from the first pixel, in pixels.
const MAX_PIXEL_COORDINATE: f64 = 1e9;
/// Rounding error allowed for in a coordinate, in units in the last place (ULPs). A corner that a
/// GIS has computed as `origin + column * size` is at most this many ULPs from the edge of that
/// pixel.
const ROUNDING_ULPS: f64 = 4.;

/// One unit in the last place of `v` (`0.0` for zero or non-finite values).
#[inline]
pub(crate) fn ulp(v: f64) -> f64 {
    let a = v.abs();
    if a == 0. || !a.is_finite() {
        0.
    } else {
        a.next_up() - a
    }
}
/// Collections inside collections, inside collections, and so on.
pub(crate) const MAX_COLLECTION_DEPTH: usize = 16;

/// One closed ring: `points[start..end]`, whose first and last points are equal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ring {
    pub start: usize,
    pub end: usize,
    pub part: u32,
    pub hole: bool,
    /// Whether the same ring is in the list before, at other longitudes. See
    /// [`crate::longitudes`].
    pub copy: bool,
}

/// Local rounding blur along one axis of an axis-aligned grid.
///
/// Computing blur from the local world coordinate keeps snapping and `doubt` invariant under empty
/// raster padding (shifting the grid origin across a power of two) and under extending an
/// unrelated far polygon edge across a power of two.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct AxisBlur {
    /// World coordinate of local pixel `0.0` as the compensated sum `start[0] + start[1]`.
    pub start: [f64; 2],
    /// Signed world step per pixel.
    pub step: f64,
    /// `ROUNDING_ULPS / step.abs()`.
    pub scale: f64,
    /// Minimum world ULP floor (`ulp(step)`).
    pub step_ulp: f64,
    /// Upper bound over the zone's own coordinate extent along this axis.
    pub max: f64,
    /// True when every coordinate in the zone's extent has the exact same local blur (`max`).
    pub uniform: bool,
}

impl AxisBlur {
    #[inline(always)]
    pub fn at_world(&self, world: f64) -> f64 {
        if self.uniform {
            self.max
        } else {
            ulp(world).max(self.step_ulp) * self.scale
        }
    }

    #[inline(always)]
    pub fn at_local(&self, local: f64) -> f64 {
        if self.uniform {
            self.max
        } else {
            let world = local.mul_add(self.step, self.start[0]) + self.start[1];
            ulp(world).max(self.step_ulp) * self.scale
        }
    }
}

/// Local rounding blur for a rotated or sheared grid (`t[2] != 0 || t[4] != 0`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RotatedBlur {
    pub transform: [f64; 6],
    pub inv_det: f64,
    pub step_ulp: [f64; 2],
    pub max: [f64; 2],
    pub uniform: bool,
}

impl RotatedBlur {
    #[inline(always)]
    pub fn at_local(&self, px: f64, py: f64) -> [f64; 2] {
        if self.uniform {
            self.max
        } else {
            let t = &self.transform;
            let wx = t[0] + px * t[1] + py * t[2];
            let wy = t[3] + px * t[4] + py * t[5];
            let ux = ulp(wx).max(self.step_ulp[0]);
            let uy = ulp(wy).max(self.step_ulp[1]);
            [
                ROUNDING_ULPS * (t[5].abs() * ux + t[2].abs() * uy) * self.inv_det,
                ROUNDING_ULPS * (t[4].abs() * ux + t[1].abs() * uy) * self.inv_det,
            ]
        }
    }
}

/// Coordinate-local rounding blur model for a placed zone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum LocalBlur {
    #[default]
    None,
    Aligned([AxisBlur; 2]),
    Rotated(RotatedBlur),
}

impl LocalBlur {
    #[inline(always)]
    pub fn is_uniform(&self) -> bool {
        match self {
            Self::None => true,
            Self::Aligned([bx, by]) => bx.uniform && by.uniform,
            Self::Rotated(rot) => rot.uniform,
        }
    }
}

/// Where a zone lies on a pixel grid. See [`Shape::to_pixels`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place {
    /// Column and row of the raster at which the pixel coordinates of the zone begin.
    pub origin: [i64; 2],
    /// Upper bound on how far rounding can have moved a corner along columns and rows, in pixels.
    pub blur: [f64; 2],
    /// Local blur model for coordinate-exact snapping and cell doubt.
    pub local_blur: LocalBlur,
}

/// The rings of a zone, in input order. The outer ring of a part comes before its holes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shape {
    pub points: Vec<Coord<f64>>,
    pub rings: Vec<Ring>,
}

/// Twice the signed area of a closed ring relative to its first point, with the sum of the
/// magnitudes of its terms. The latter bounds the rounding error.
fn doubled_area(points: &[Coord<f64>]) -> (Sum, f64) {
    let mut sum = Sum::default();
    let mut magnitude = 0.;
    let Some(&origin) = points.first() else {
        return (sum, magnitude);
    };
    for pair in points.windows(2) {
        let (ax, ay) = (pair[0].x - origin.x, pair[0].y - origin.y);
        let (bx, by) = (pair[1].x - origin.x, pair[1].y - origin.y);
        let (left, right) = (ax * by, bx * ay);
        sum.add(left - right);
        magnitude += left.abs() + right.abs();
    }
    (sum, magnitude)
}

/// Signed area of a closed ring; counterclockwise rings are positive.
pub(crate) fn signed_area(points: &[Coord<f64>]) -> f64 {
    doubled_area(points).0.value() * 0.5
}

/// Area of a closed ring and its exact sign: 1 for counterclockwise, -1 for clockwise, and 0 for
/// a ring that encloses nothing or as much clockwise as counterclockwise.
pub(crate) fn orientation(points: &[Coord<f64>], cancel: &AtomicBool) -> Result<(i32, f64)> {
    use num_rational::BigRational;
    use num_traits::{Signed, Zero};
    let (sum, magnitude) = doubled_area(points);
    let area = sum.value() * 0.5;
    // Differences, products and the compensated sum are each exact to a few units in the last
    // place of the terms added.
    if area.is_finite() && area.abs() > 8. * f64::EPSILON * magnitude {
        return Ok((if area > 0. { 1 } else { -1 }, area.abs()));
    }
    let exact = |v: f64| BigRational::from_float(v).context("nonfinite coordinate");
    let mut total = BigRational::zero();
    let mut previous: Option<[BigRational; 2]> = None;
    for (i, p) in points.iter().enumerate() {
        if i % 64 == 0 {
            check_cancel(cancel)?;
        }
        let next = [exact(p.x)?, exact(p.y)?];
        if let Some(a) = previous {
            total += &a[0] * &next[1] - &next[0] * &a[1];
        }
        previous = Some(next);
    }
    let sign = if total.is_zero() {
        0
    } else if total.is_positive() {
        1
    } else {
        -1
    };
    Ok((sign, area.abs()))
}

impl Shape {
    pub fn clear(&mut self) {
        self.points.clear();
        self.rings.clear();
    }

    pub fn ring(&self, ring: &Ring) -> &[Coord<f64>] {
        &self.points[ring.start..ring.end]
    }

    /// Add a closed ring. A ring without points is left out.
    pub fn push_ring(
        &mut self,
        points: impl IntoIterator<Item = Coord<f64>>,
        part: u32,
        hole: bool,
    ) {
        let start = self.points.len();
        self.points.extend(points);
        let end = self.points.len();
        if end > start {
            self.rings.push(Ring {
                start,
                end,
                part,
                hole,
                copy: false,
            });
        }
    }

    /// Add all parts of another shape as new parts.
    pub fn append(&mut self, other: &Shape) {
        let (points, parts) = (
            self.points.len(),
            self.rings.last().map_or(0, |r| r.part + 1),
        );
        self.points.extend_from_slice(&other.points);
        self.rings.extend(other.rings.iter().map(|r| Ring {
            start: r.start + points,
            end: r.end + points,
            part: r.part + parts,
            ..*r
        }));
    }

    /// Area of all parts without their holes.
    pub fn area(&self) -> f64 {
        let mut total = Sum::default();
        for ring in &self.rings {
            let area = signed_area(self.ring(ring)).abs();
            total.add(if ring.hole { -area } else { area });
        }
        total.value().max(0.)
    }

    /// Hash of the outline. Is the same for GeoJSON and WKB, and for a `Polygon` and a
    /// `MultiPolygon` with that one part.
    pub fn digest(&self) -> String {
        let mut hash = blake3::Hasher::new();
        hash.update(b"skarve_zone:v2");
        let mut bytes = Vec::with_capacity(4096 + 16);
        for ring in &self.rings {
            bytes.push(u8::from(ring.hole));
            bytes.extend((self.ring(ring).len() as u64).to_le_bytes());
            for p in self.ring(ring) {
                // -0 becomes 0.
                bytes.extend((p.x + 0.).to_le_bytes());
                bytes.extend((p.y + 0.).to_le_bytes());
                if bytes.len() >= 4096 {
                    hash.update(&bytes);
                    bytes.clear();
                }
            }
        }
        hash.update(&bytes);
        hash.finalize().to_hex().to_string()
    }

    /// Smallest and largest coordinates, or `None` without points.
    pub fn bounds(&self) -> Option<(Coord<f64>, Coord<f64>)> {
        (!self.points.is_empty()).then(|| bounds(self.points.iter().copied()))
    }

    /// Read GeoJSON, or the object that wraps WKB in a JSON request.
    pub fn from_value(input: &Value, cancel: &AtomicBool) -> Result<Self> {
        let mut shape = Self::default();
        if let Some(bytes) = crate::geometry::decode_wkb_object(input, cancel)? {
            shape.read_wkb(&bytes, cancel)?;
        } else {
            shape.read_geojson(input, cancel)?;
        }
        Ok(shape)
    }

    fn read_geojson(&mut self, input: &Value, cancel: &AtomicBool) -> Result<()> {
        self.clear();
        let mut part = 0;
        self.add_geojson(input, &mut part, 0, cancel)
    }

    fn add_geojson(
        &mut self,
        input: &Value,
        part: &mut u32,
        depth: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let name = input.get("type").and_then(Value::as_str).unwrap_or("");
        match name {
            "Polygon" => self.add_geojson_polygon(&input["coordinates"], part, cancel),
            "MultiPolygon" => {
                let parts = input["coordinates"]
                    .as_array()
                    .context("multipolygon coordinates must be array")?;
                for polygon in parts {
                    self.add_geojson_polygon(polygon, part, cancel)?;
                }
                Ok(())
            }
            "GeometryCollection" => {
                ensure!(
                    depth < MAX_COLLECTION_DEPTH,
                    "too many nested geometry collections"
                );
                let members = input["geometries"]
                    .as_array()
                    .context("the geometries of a collection must be an array")?;
                for member in members {
                    self.add_geojson(member, part, depth + 1, cancel)?;
                }
                Ok(())
            }
            // Points and lines in a collection do not add to its area.
            "Point" | "MultiPoint" | "LineString" | "MultiLineString"
                if depth > 0 || is_empty(&input["coordinates"]) =>
            {
                Ok(())
            }
            _ => bail!("{}", unsupported(name)),
        }
    }

    /// Read GeoJSON that was not parsed yet. This is several times as fast as `from_value`.
    pub fn read_text(&mut self, text: &RawValue, cancel: &AtomicBool) -> Result<()> {
        self.clear();
        let mut part = 0;
        self.add_text(text, &mut part, 0, cancel)
    }

    fn add_text(
        &mut self,
        text: &RawValue,
        part: &mut u32,
        depth: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let geometry = GeometryText::read(text)?;
        let coordinates = geometry.coordinates.map_or("", RawValue::get);
        let mut numbers = Numbers::new(coordinates);
        match &*geometry.kind {
            "Polygon" => self.add_text_polygon(&mut numbers, part, cancel),
            "MultiPolygon" => {
                numbers.begin("multipolygon coordinates must be array")?;
                while numbers.has_more() {
                    self.add_text_polygon(&mut numbers, part, cancel)?;
                }
                Ok(())
            }
            "GeometryCollection" => {
                ensure!(
                    depth < MAX_COLLECTION_DEPTH,
                    "too many nested geometry collections"
                );
                let members = geometry
                    .geometries
                    .context("the geometries of a collection must be an array")?;
                for member in members {
                    self.add_text(member, part, depth + 1, cancel)?;
                }
                Ok(())
            }
            // Points and lines in a collection do not add to its area.
            "Point" | "MultiPoint" | "LineString" | "MultiLineString"
                if depth > 0 || is_empty_text(coordinates) =>
            {
                Ok(())
            }
            // WKB in an object.
            "WKB" if depth == 0 => {
                *self = Self::from_value(&serde_json::from_str(text.get())?, cancel)?;
                Ok(())
            }
            name => bail!("{}", unsupported(name)),
        }
    }

    fn add_text_polygon(
        &mut self,
        numbers: &mut Numbers<'_>,
        part: &mut u32,
        cancel: &AtomicBool,
    ) -> Result<()> {
        numbers.begin("polygon coordinates must be array")?;
        let mut is_hole = false;
        while numbers.has_more() {
            check_cancel(cancel)?;
            numbers.begin("ring must be array")?;
            let start = self.points.len();
            while numbers.has_more() {
                numbers.begin("coordinate must be array")?;
                let mut position = [0.; 2];
                let mut count = 0;
                while numbers.has_more() {
                    match position.get_mut(count) {
                        Some(number) => *number = numbers.next()?,
                        // Heights and measures do not change the area on the map.
                        None => numbers.skip()?,
                    }
                    count += 1;
                }
                ensure!(
                    (2..=4).contains(&count),
                    "a coordinate must have 2 to 4 numbers"
                );
                if self.points.len() == self.points.capacity() {
                    self.reserve(1)?;
                }
                let [x, y] = position;
                self.points.push(Coord { x, y });
            }
            ensure!(
                self.points.len() - start >= 4,
                "closed ring requires >=4 coordinates"
            );
            self.reserve(0)?;
            self.finish_ring(start, *part, is_hole)?;
            is_hole = true;
        }
        *part += 1;
        Ok(())
    }

    fn add_geojson_polygon(
        &mut self,
        polygon: &Value,
        part: &mut u32,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let rings = polygon
            .as_array()
            .context("polygon coordinates must be array")?;
        for (index, ring) in rings.iter().enumerate() {
            check_cancel(cancel)?;
            let ring = ring.as_array().context("ring must be array")?;
            ensure!(ring.len() >= 4, "closed ring requires >=4 coordinates");
            self.reserve(ring.len())?;
            let start = self.points.len();
            for position in ring {
                let position = position.as_array().context("coordinate must be array")?;
                // Heights and measures may follow; they do not change the area on the map.
                ensure!(
                    (2..=4).contains(&position.len()),
                    "a coordinate must have 2 to 4 numbers"
                );
                let x = position[0].as_f64().context("nonfinite coordinate")?;
                let y = position[1].as_f64().context("nonfinite coordinate")?;
                ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
                self.points.push(Coord { x, y });
            }
            self.finish_ring(start, *part, index > 0)?;
        }
        *part += 1;
        Ok(())
    }

    /// Check that `more` points are allowed before any memory is taken for them.
    pub(crate) fn reserve(&mut self, more: usize) -> Result<()> {
        ensure!(
            self.points
                .len()
                .checked_add(more)
                .is_some_and(|n| n <= MAX_VERTICES),
            "vertex budget exceeded: a zone can have up to {MAX_VERTICES} vertices"
        );
        self.points.reserve(more);
        Ok(())
    }

    pub(crate) fn finish_ring(&mut self, start: usize, part: u32, hole: bool) -> Result<()> {
        let end = self.points.len();
        ensure!(
            self.points[start] == self.points[end - 1],
            "rings must be explicitly closed"
        );
        self.rings.push(Ring {
            start,
            end,
            part,
            hole,
            copy: false,
        });
        Ok(())
    }

    /// Read an outline in WKB, or the text of one in GeoJSON.
    pub fn read_bytes(&mut self, bytes: &[u8], cancel: &AtomicBool) -> Result<()> {
        // WKB begins with a 0 or a 1, and JSON never does.
        if bytes.first().is_some_and(|first| *first > 1)
            && let Ok(text) = serde_json::from_slice(bytes)
        {
            return self.read_text(text, cancel);
        }
        self.read_wkb(bytes, cancel)
    }

    /// Replace the contents with a WKB or EWKB geometry. Z and M values are skipped.
    pub fn read_wkb(&mut self, bytes: &[u8], cancel: &AtomicBool) -> Result<()> {
        self.clear();
        let mut reader = WkbReader { bytes };
        let mut part = 0;
        self.add_wkb(&mut reader, &mut part, 0, cancel)?;
        ensure!(
            reader.bytes.is_empty(),
            "unexpected trailing bytes in WKB payload"
        );
        Ok(())
    }

    /// Whether this WKB is a single `Polygon`.
    pub fn is_wkb_polygon(bytes: &[u8]) -> Result<bool> {
        Ok(WkbReader { bytes }.header()?.kind == 3)
    }

    fn add_wkb(
        &mut self,
        reader: &mut WkbReader<'_>,
        part: &mut u32,
        depth: usize,
        cancel: &AtomicBool,
    ) -> Result<()> {
        check_cancel(cancel)?;
        ensure!(
            depth <= MAX_COLLECTION_DEPTH,
            "too many nested geometry collections"
        );
        let header = reader.header()?;
        match header.kind {
            3 => {
                self.add_wkb_polygon(reader, &header, part, cancel)?;
            }
            6 => {
                for _ in 0..reader.count(header.little, 5)? {
                    let member = reader.header()?;
                    ensure!(
                        member.kind == 3,
                        "a WKB MultiPolygon must contain Polygons only"
                    );
                    self.add_wkb_polygon(reader, &member, part, cancel)?;
                }
            }
            7 => {
                for _ in 0..reader.count(header.little, 5)? {
                    self.add_wkb(reader, part, depth + 1, cancel)?;
                }
            }
            kind @ (1 | 2 | 4 | 5) => {
                let is_empty = reader.skip_places(&header)?;
                // Points and lines in a collection do not add to its area.
                ensure!(depth > 0 || is_empty, "{}", unsupported(wkb_name(kind)));
            }
            kind => bail!("{}", unsupported(wkb_name(kind))),
        }
        Ok(())
    }

    fn add_wkb_polygon(
        &mut self,
        reader: &mut WkbReader<'_>,
        header: &WkbHeader,
        part: &mut u32,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let stride = header.dimensions * 8;
        for index in 0..reader.count(header.little, 4)? {
            check_cancel(cancel)?;
            let count = reader.count(header.little, stride)?;
            // Some writers store an empty polygon as one ring without points.
            if count == 0 {
                continue;
            }
            ensure!(count >= 4, "closed ring requires >=4 coordinates");
            self.reserve(count)?;
            let start = self.points.len();
            let raw = reader.take(count * stride)?;
            let number = |b: &[u8]| -> f64 {
                let b: [u8; 8] = b.try_into().expect("eight bytes");
                if header.little {
                    f64::from_le_bytes(b)
                } else {
                    f64::from_be_bytes(b)
                }
            };
            let mut finite = true;
            self.points.extend(raw.chunks_exact(stride).map(|p| {
                let point = Coord {
                    x: number(&p[..8]),
                    y: number(&p[8..16]),
                };
                finite &= point.x.is_finite() && point.y.is_finite();
                point
            }));
            ensure!(finite, "nonfinite coordinate");
            self.finish_ring(start, *part, index > 0)?;
        }
        *part += 1;
        Ok(())
    }

    /// The zone as GeoJSON: a `MultiPolygon` if that is asked for or needed, else a `Polygon`.
    pub fn to_geojson(&self, multi: bool) -> Value {
        let mut parts: Vec<Vec<Value>> = Vec::new();
        let mut current = None;
        for ring in &self.rings {
            if current != Some(ring.part) {
                current = Some(ring.part);
                parts.push(Vec::new());
            }
            let points: Vec<Value> = self.ring(ring).iter().map(|p| json!([p.x, p.y])).collect();
            parts
                .last_mut()
                .expect("a part was added")
                .push(Value::Array(points));
        }
        if !multi && parts.len() < 2 {
            json!({"type": "Polygon", "coordinates": parts.pop().unwrap_or_default()})
        } else {
            json!({"type": "MultiPolygon", "coordinates": parts})
        }
    }

    /// The zone as a little-endian WKB `MultiPolygon`.
    pub fn to_wkb(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.write_wkb(&mut out);
        out
    }

    /// Append the zone to `out` as a little-endian WKB `MultiPolygon`.
    pub fn write_wkb(&self, out: &mut Vec<u8>) {
        out.reserve(9 + self.points.len() * 16 + self.rings.len() * 13);
        out.push(1);
        out.extend(6_u32.to_le_bytes());
        let count_at = out.len();
        out.extend(0_u32.to_le_bytes());
        let mut parts = 0_u32;
        let mut first = 0;
        while first < self.rings.len() {
            let part = self.rings[first].part;
            let rings = self.rings[first..]
                .iter()
                .take_while(|r| r.part == part)
                .count();
            out.push(1);
            out.extend(3_u32.to_le_bytes());
            out.extend((rings as u32).to_le_bytes());
            for ring in &self.rings[first..first + rings] {
                out.extend(((ring.end - ring.start) as u32).to_le_bytes());
                for p in self.ring(ring) {
                    out.extend(p.x.to_le_bytes());
                    out.extend(p.y.to_le_bytes());
                }
            }
            parts += 1;
            first += rings;
        }
        out[count_at..count_at + 4].copy_from_slice(&parts.to_le_bytes());
    }

    /// Write the zone to `out` in pixels of `grid`: columns to the right, rows down.
    ///
    /// The coordinates begin at the first column and row that the zone touches. A small zone
    /// therefore keeps all its digits, wherever it lies on the raster. A corner that is within
    /// rounding error of the edge between two pixels is put on that edge. Otherwise a zone made
    /// of whole pixels would also touch their neighbors.
    pub fn to_pixels(&self, grid: &Grid, out: &mut Shape) -> Result<Place> {
        out.clear();
        out.rings.extend_from_slice(&self.rings);
        let Some((lo, hi)) = self.bounds() else {
            return Ok(Place::default());
        };
        let too_far =
            "coordinate precision budget exceeded: the zone reaches too far from the raster";
        let t = &grid.transform;
        if t[2] != 0. || t[4] != 0. {
            let mut near = true;
            out.points.extend(self.points.iter().map(|p| {
                let (x, y) = grid.world_to_pixel(p.x, p.y);
                near &= x.abs() <= MAX_PIXEL_COORDINATE && y.abs() <= MAX_PIXEL_COORDINATE;
                Coord { x, y }
            }));
            ensure!(near, too_far);
            let det = grid.determinant().abs();
            let inv_det = 1. / det;
            let step_ulp = [ulp(t[1]).max(ulp(t[2])), ulp(t[4]).max(ulp(t[5]))];
            let max_x = lo.x.abs().max(hi.x.abs());
            let min_x = if lo.x <= 0. && hi.x >= 0. {
                0.
            } else {
                lo.x.abs().min(hi.x.abs())
            };
            let max_y = lo.y.abs().max(hi.y.abs());
            let min_y = if lo.y <= 0. && hi.y >= 0. {
                0.
            } else {
                lo.y.abs().min(hi.y.abs())
            };
            let ux_max = ulp(max_x).max(step_ulp[0]);
            let ux_min = ulp(min_x).max(step_ulp[0]);
            let uy_max = ulp(max_y).max(step_ulp[1]);
            let uy_min = ulp(min_y).max(step_ulp[1]);
            let max = [
                ROUNDING_ULPS * (t[5].abs() * ux_max + t[2].abs() * uy_max) * inv_det,
                ROUNDING_ULPS * (t[4].abs() * ux_max + t[1].abs() * uy_max) * inv_det,
            ];
            let rot = RotatedBlur {
                transform: *t,
                inv_det,
                step_ulp,
                max,
                uniform: ux_min == ux_max && uy_min == uy_max,
            };
            return Ok(Place {
                origin: [0, 0],
                blur: max,
                local_blur: LocalBlur::Rotated(rot),
            });
        }
        let columns = Axis::new(t[0], t[1], lo.x, hi.x).context(too_far)?;
        let rows = Axis::new(t[3], t[5], lo.y, hi.y).context(too_far)?;
        out.points.extend(self.points.iter().map(|p| Coord {
            x: columns.place(p.x),
            y: rows.place(p.y),
        }));
        Ok(Place {
            origin: [columns.first, rows.first],
            blur: [columns.blur.max, rows.blur.max],
            local_blur: LocalBlur::Aligned([columns.blur, rows.blur]),
        })
    }
}

/// Smallest and largest coordinates. Without points, the first are infinite.
pub(crate) fn bounds(points: impl IntoIterator<Item = Coord<f64>>) -> (Coord<f64>, Coord<f64>) {
    let (most, least) = (f64::INFINITY, f64::NEG_INFINITY);
    let nothing = (Coord { x: most, y: most }, Coord { x: least, y: least });
    points.into_iter().fold(nothing, |(lo, hi), p| {
        let lo = (lo.x.min(p.x), lo.y.min(p.y)).into();
        (lo, (hi.x.max(p.x), hi.y.max(p.y)).into())
    })
}

/// Columns or rows of a grid whose axes run along those of its CRS.
struct Axis {
    /// The first column or row that the zone touches.
    first: i64,
    /// Where it begins, as the exact sum of two numbers.
    start: [f64; 2],
    step: f64,
    blur: AxisBlur,
}

impl Axis {
    /// `None` if the zone, which reaches from `lo` to `hi`, is too far away.
    fn new(origin: f64, step: f64, lo: f64, hi: f64) -> Option<Self> {
        let ends = [(lo - origin) / step, (hi - origin) / step];
        if !ends.iter().all(|v| v.abs() <= MAX_PIXEL_COORDINATE) {
            return None;
        }
        let first = ends[0].min(ends[1]).floor();
        // origin + first * step, with the rounding errors of the product and of the sum.
        let offset = first * step;
        let product_error = first.mul_add(step, -offset);
        let start = origin + offset;
        let moved = start - origin;
        let sum_error = (origin - (start - moved)) + (offset - moved);
        let start = [start, sum_error + product_error];
        let step_ulp = ulp(step);
        let scale = ROUNDING_ULPS / step.abs();
        let max_mag = lo.abs().max(hi.abs());
        let min_mag = if lo <= 0. && hi >= 0. {
            0.
        } else {
            lo.abs().min(hi.abs())
        };
        let max_ulp = ulp(max_mag).max(step_ulp);
        let min_ulp = ulp(min_mag).max(step_ulp);
        let blur = AxisBlur {
            start,
            step,
            scale,
            step_ulp,
            max: max_ulp * scale,
            uniform: min_ulp == max_ulp,
        };
        Some(Self {
            first: first as i64,
            start,
            step,
            blur,
        })
    }

    /// The coordinate in pixels, snapped onto the edge of a pixel if within local `blur`.
    #[inline(always)]
    fn place(&self, v: f64) -> f64 {
        let pixel = ((v - self.start[0]) - self.start[1]) / self.step;
        let edge = fast_floor(pixel + 0.5);
        if (pixel - edge).abs() <= self.blur.at_world(v) {
            edge
        } else {
            pixel
        }
    }
}

/// Exact `f64::floor` for finite values with `|x| < 2^52` (falling back to `f64::floor`
/// otherwise), avoiding `libm::floor` PLT calls on targets without SSE4.1 `roundsd`.
#[inline(always)]
pub(crate) fn fast_floor(x: f64) -> f64 {
    const LIMIT: f64 = 4_503_599_627_370_496.0; // 2^52
    if x.abs() < LIMIT {
        let t = (x as i64) as f64;
        t - f64::from(u8::from(x < t))
    } else {
        x.floor()
    }
}

/// Exact `f64::ceil` for finite values with `|x| < 2^52` (falling back to `f64::ceil`
/// otherwise), avoiding `libm::ceil` PLT calls on targets without SSE4.1 `roundsd`.
#[inline(always)]
pub(crate) fn fast_ceil(x: f64) -> f64 {
    const LIMIT: f64 = 4_503_599_627_370_496.0; // 2^52
    if x.abs() < LIMIT {
        let t = (x as i64) as f64;
        t + f64::from(u8::from(x > t))
    } else {
        x.ceil()
    }
}

/// Whether a list has nothing in it, except for other lists that have nothing in them.
fn is_empty(coordinates: &Value) -> bool {
    let items = coordinates.as_array();
    items.is_some_and(|items| items.iter().all(is_empty))
}

/// The same for a text with valid JSON.
pub(crate) fn is_empty_text(coordinates: &str) -> bool {
    let is_part = |c: u8| matches!(c, b'[' | b']' | b',') || c.is_ascii_whitespace();
    coordinates.starts_with('[') && coordinates.bytes().all(is_part)
}

fn unsupported(name: &str) -> String {
    match name {
        "Point" | "MultiPoint" | "LineString" | "MultiLineString" => {
            format!("a zone must be a Polygon or MultiPolygon: a {name} has no area")
        }
        "" => "a zone must be a Polygon or MultiPolygon in GeoJSON or WKB".to_owned(),
        _ => format!("a zone must be a Polygon or MultiPolygon, not {name}"),
    }
}

pub(crate) fn wkb_name(kind: u32) -> &'static str {
    match kind {
        1 => "Point",
        2 => "LineString",
        3 => "Polygon",
        4 => "MultiPoint",
        5 => "MultiLineString",
        6 => "MultiPolygon",
        7 => "GeometryCollection",
        8 => "CircularString",
        9 => "CompoundCurve",
        10 => "CurvePolygon",
        11 => "MultiCurve",
        12 => "MultiSurface",
        15 => "PolyhedralSurface",
        16 => "TIN",
        17 => "Triangle",
        _ => "an unknown WKB type",
    }
}

/// A geometry in GeoJSON whose coordinates were not parsed yet.
#[derive(Deserialize)]
pub(crate) struct GeometryText<'a> {
    #[serde(borrow, default, rename = "type")]
    pub kind: Cow<'a, str>,
    #[serde(borrow, default)]
    pub coordinates: Option<&'a RawValue>,
    #[serde(borrow, default)]
    pub geometries: Option<Vec<&'a RawValue>>,
}

impl<'a> GeometryText<'a> {
    pub fn read(text: &'a RawValue) -> Result<Self> {
        ensure!(text.get().starts_with('{'), "{}", unsupported(""));
        Ok(serde_json::from_str(text.get())?)
    }
}

/// Reads the numbers in lists of lists. Their text has to be valid JSON.
pub(crate) struct Numbers<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Numbers<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { text, at: 0 }
    }

    /// The next character that is not a space, or 0 at the end.
    fn peek(&mut self) -> u8 {
        let rest = &self.text.as_bytes()[self.at..];
        let next = rest.iter().position(|c| !c.is_ascii_whitespace());
        self.at += next.unwrap_or(rest.len());
        next.map_or(0, |at| rest[at])
    }

    /// Go into a list. Fails with `problem` if there is something else.
    pub fn begin(&mut self, problem: &'static str) -> Result<()> {
        ensure!(self.peek() == b'[', problem);
        self.at += 1;
        Ok(())
    }

    /// Go to the next item of a list, or behind the list if there are no more.
    pub fn has_more(&mut self) -> bool {
        let next = self.peek();
        if matches!(next, b',' | b']') {
            self.at += 1;
        }
        !matches!(next, b']' | 0)
    }

    /// The characters up to the end of a number.
    fn word(&mut self) -> &'a str {
        self.peek();
        let rest = &self.text[self.at..];
        let is_part = |c: &u8| matches!(c, b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E');
        let end = rest.bytes().position(|c| !is_part(&c));
        let word = &rest[..end.unwrap_or(rest.len())];
        self.at += word.len();
        word
    }

    pub fn next(&mut self) -> Result<f64> {
        let number = self.word().parse::<f64>().ok();
        let number = number.filter(|number| number.is_finite());
        number.context("nonfinite coordinate")
    }

    /// Leave a number out, or `null` in its place.
    pub fn skip(&mut self) -> Result<()> {
        let is_null = self.word().is_empty() && self.text[self.at..].starts_with("null");
        if is_null {
            self.at += 4;
        }
        ensure!(
            matches!(self.peek(), b',' | b']'),
            "a coordinate must have 2 to 4 numbers"
        );
        Ok(())
    }
}

pub(crate) struct WkbHeader {
    pub little: bool,
    pub kind: u32,
    /// How many numbers a point has.
    pub dimensions: usize,
    /// Whether the third one is a height.
    pub has_height: bool,
}

pub(crate) struct WkbReader<'a> {
    pub bytes: &'a [u8],
}

impl<'a> WkbReader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(n <= self.bytes.len(), "unexpected end of WKB payload");
        let (head, tail) = self.bytes.split_at(n);
        self.bytes = tail;
        Ok(head)
    }

    fn skip(&mut self, n: usize) -> Result<()> {
        self.take(n).map(|_| ())
    }

    fn number(&mut self, little: bool) -> Result<u32> {
        let b: [u8; 4] = self.take(4)?.try_into().expect("four bytes");
        Ok(if little {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    }

    pub fn double(&mut self, little: bool) -> Result<f64> {
        let b: [u8; 8] = self.take(8)?.try_into().expect("eight bytes");
        Ok(if little {
            f64::from_le_bytes(b)
        } else {
            f64::from_be_bytes(b)
        })
    }

    /// Read how many items follow. Each needs at least `item` bytes, so a damaged count is
    /// refused before memory is taken for it.
    pub fn count(&mut self, little: bool, item: usize) -> Result<usize> {
        let count = self.number(little)? as usize;
        ensure!(
            count
                .checked_mul(item)
                .is_some_and(|n| n <= self.bytes.len()),
            "unexpected end of WKB payload"
        );
        Ok(count)
    }

    pub fn header(&mut self) -> Result<WkbHeader> {
        let little = match self.take(1)?[0] {
            0 => false,
            1 => true,
            _ => bail!("invalid WKB byte order marker"),
        };
        let code = self.number(little)?;
        // PostGIS marks Z, M and an SRID in the high bits; ISO adds 1000, 2000 or 3000.
        let (z, m, srid) = (
            code & 0x8000_0000 != 0,
            code & 0x4000_0000 != 0,
            code & 0x2000_0000 != 0,
        );
        let code = code & 0x1fff_ffff;
        let (iso_z, iso_m) = match code / 1000 {
            0 => (false, false),
            1 => (true, false),
            2 => (false, true),
            3 => (true, true),
            _ => bail!("invalid WKB geometry type {code}"),
        };
        if srid {
            // The caller names the CRS. It is never taken from the geometry.
            self.skip(4)?;
        }
        Ok(WkbHeader {
            little,
            kind: code % 1000,
            dimensions: 2 + usize::from(z || iso_z) + usize::from(m || iso_m),
            has_height: z || iso_z,
        })
    }

    /// Go behind points or lines, and see whether there are none in fact.
    fn skip_places(&mut self, header: &WkbHeader) -> Result<bool> {
        let stride = header.dimensions * 8;
        match header.kind {
            1 => {
                let place = [self.double(header.little)?, self.double(header.little)?];
                self.skip(stride - 16)?;
                // This is how WKB says that a point has no place.
                Ok(place.iter().all(|number| number.is_nan()))
            }
            2 => {
                let count = self.count(header.little, stride)?;
                self.skip(count * stride)?;
                Ok(count == 0)
            }
            _ => {
                let mut is_empty = true;
                for _ in 0..self.count(header.little, 5)? {
                    let member = self.header()?;
                    ensure!(
                        matches!(member.kind, 1 | 2),
                        "{}",
                        unsupported(wkb_name(member.kind))
                    );
                    is_empty &= self.skip_places(&member)?;
                }
                Ok(is_empty)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle() -> AtomicBool {
        AtomicBool::new(false)
    }

    fn shape(input: Value) -> Result<Shape> {
        Shape::from_value(&input, &idle())
    }

    fn square(x: f64, y: f64, size: f64) -> Value {
        json!([[
            [x, y],
            [x + size, y],
            [x + size, y + size],
            [x, y + size],
            [x, y]
        ]])
    }

    #[test]
    fn collections_contribute_their_polygons() {
        let mixed = json!({"type": "GeometryCollection", "geometries": [
            {"type": "Point", "coordinates": [9., 9.]},
            {"type": "Polygon", "coordinates": square(0., 0., 2.)},
            {"type": "LineString", "coordinates": [[0., 0.], [5., 5.]]},
            {"type": "GeometryCollection", "geometries": [
                {"type": "MultiPolygon", "coordinates": [square(5., 5., 1.), square(8., 8., 3.)]}]}]});
        let read = shape(mixed).unwrap();
        assert_eq!(read.area(), 4. + 1. + 9.);
        assert_eq!(
            read.rings.iter().map(|r| r.part).collect::<Vec<_>>(),
            [0, 1, 2]
        );
        let error = shape(json!({"type": "LineString", "coordinates": [[0., 0.], [5., 5.]]}));
        assert!(error.unwrap_err().to_string().contains("has no area"));
        let mut nested = json!({"type": "Polygon", "coordinates": square(0., 0., 2.)});
        for _ in 0..=MAX_COLLECTION_DEPTH {
            nested = json!({"type": "GeometryCollection", "geometries": [nested]});
        }
        assert!(shape(nested).unwrap_err().to_string().contains("nested"));
    }

    /// Such outlines are what is left where two others only touch.
    #[test]
    fn an_outline_without_any_place_is_empty() {
        for kind in ["Point", "MultiPoint", "LineString", "MultiLineString"] {
            for (coordinates, is_empty) in [
                (json!([]), true),
                (json!([[], [[], []]]), true),
                (json!([1, 2]), false),
                (json!([[], [1, 2]]), false),
                (json!([null]), false),
                (json!(null), false),
                (json!("[]"), false),
            ] {
                let outline = json!({"type": kind, "coordinates": coordinates});
                let text = serde_json::to_string_pretty(&outline).unwrap();
                let mut read = Shape::default();
                let from_text = read.read_text(serde_json::from_str(&text).unwrap(), &idle());
                let from_value = shape(outline).map(|shape| shape.points.len());
                assert_eq!(from_value.ok(), is_empty.then_some(0), "{text}");
                assert_eq!(from_text.is_ok(), is_empty, "{text}");
                assert!(read.points.is_empty() && read.rings.is_empty());
            }
        }
        let header = |kind: u32| [&[1][..], &kind.to_le_bytes()].concat();
        let count = |count: u32| count.to_le_bytes().to_vec();
        let place = |numbers: &[f64]| -> Vec<u8> {
            numbers
                .iter()
                .flat_map(|number| number.to_le_bytes())
                .collect()
        };
        let none = [header(1), place(&[f64::NAN; 2])].concat();
        let one = [header(1), place(&[1., 2.])].concat();
        for (wkb, is_empty) in [
            (none.clone(), true),
            ([header(1001), place(&[f64::NAN; 3])].concat(), true),
            ([header(2), count(0)].concat(), true),
            ([header(4), count(0)].concat(), true),
            (
                [header(4), count(2), none.clone(), none.clone()].concat(),
                true,
            ),
            ([header(5), count(1), header(2), count(0)].concat(), true),
            (one.clone(), false),
            ([header(1), place(&[1., f64::NAN])].concat(), false),
            ([header(2), count(1), place(&[1., 2.])].concat(), false),
            ([header(4), count(2), none.clone(), one].concat(), false),
            ([header(4), count(1), header(4), count(0)].concat(), false),
            ([header(4), count(2), none.clone()].concat(), false),
            (none[..20].to_vec(), false),
        ] {
            let mut read = Shape::default();
            let result = read.read_wkb(&wkb, &idle());
            assert_eq!(result.is_ok(), is_empty, "{wkb:?}: {result:?}");
            assert!(read.points.is_empty() && read.rings.is_empty());
        }
    }

    /// Every WKB dialect must give the same rings: both byte orders, the ISO and the PostGIS way
    /// to announce Z and M, and an SRID.
    #[test]
    fn wkb_dialects_agree() {
        let ring = [[0., 0.], [4., 0.], [4., 3.], [0., 0.]];
        let encode = |little: bool, code: u32, srid: bool, extra: usize| {
            let mut out = vec![u8::from(little)];
            let int = |v: u32, out: &mut Vec<u8>| {
                out.extend(if little {
                    v.to_le_bytes()
                } else {
                    v.to_be_bytes()
                })
            };
            int(code, &mut out);
            if srid {
                int(4326, &mut out);
            }
            int(1, &mut out);
            int(ring.len() as u32, &mut out);
            for p in ring {
                for v in p.into_iter().chain(std::iter::repeat_n(f64::NAN, extra)) {
                    out.extend(if little {
                        v.to_le_bytes()
                    } else {
                        v.to_be_bytes()
                    });
                }
            }
            out
        };
        for little in [true, false] {
            for (code, srid, extra) in [
                (3, false, 0),
                (1003, false, 1),
                (2003, false, 1),
                (3003, false, 2),
                (0x8000_0003, false, 1),
                (0x4000_0003, false, 1),
                (0xe000_0003, true, 2),
                (0x2000_0003, true, 0),
            ] {
                let bytes = encode(little, code, srid, extra);
                let mut read = Shape::default();
                read.read_wkb(&bytes, &idle()).unwrap();
                assert_eq!((read.rings.len(), read.area()), (1, 6.), "{code:#x}");
                for cut in 0..bytes.len() {
                    assert!(Shape::default().read_wkb(&bytes[..cut], &idle()).is_err());
                }
            }
        }
        // A count that the payload cannot hold is refused before anything is allocated.
        let mut huge = encode(true, 3, false, 0);
        huge[9..13].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Shape::default().read_wkb(&huge, &idle()).is_err());
    }

    #[test]
    fn wkb_and_geojson_round_trip() {
        let hole = json!([[1., 1.], [2., 1.], [2., 2.], [1., 1.]]);
        let mut with_hole = square(0., 0., 4.);
        with_hole.as_array_mut().unwrap().push(hole);
        for input in [
            json!({"type": "Polygon", "coordinates": with_hole}),
            json!({"type": "MultiPolygon", "coordinates": [with_hole, square(9., 9., 1.)]}),
            json!({"type": "MultiPolygon", "coordinates": []}),
        ] {
            let read = shape(input.clone()).unwrap();
            assert_eq!(read.to_geojson(input["type"] == "MultiPolygon"), input);
            let mut again = Shape::default();
            again.read_wkb(&read.to_wkb(), &idle()).unwrap();
            assert_eq!(again, read);
            assert_eq!(again.digest(), read.digest());
        }
    }

    #[test]
    fn orientation_is_exact() {
        let ring = |p: &[[f64; 2]]| -> Vec<Coord<f64>> {
            p.iter().map(|p| Coord { x: p[0], y: p[1] }).collect()
        };
        let sign = |p: &[[f64; 2]]| orientation(&ring(p), &idle()).unwrap().0;
        assert_eq!(sign(&[[0., 0.], [1., 0.], [1., 1.], [0., 0.]]), 1);
        assert_eq!(sign(&[[0., 0.], [1., 1.], [1., 0.], [0., 0.]]), -1);
        assert_eq!(sign(&[[0., 0.], [1., 1.], [2., 2.], [0., 0.]]), 0);
        // The third point is one unit in the last place to the left or right of the line.
        let far: f64 = 1e6 + 0.1;
        for (y, expected) in [(far.next_up(), 1), (far, 0), (far.next_down(), -1)] {
            assert_eq!(
                sign(&[[0.1, 0.1], [3e5, 3e5], [far, y], [0.1, 0.1]]),
                expected
            );
        }
    }
}
