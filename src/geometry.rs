//! Bounded WKB geometry decoding and explicit opt-in CRS reprojection.
//!
//! Geometry inputs default to strict native-grid CRS matching with zero
//! implicit coordinate transformation. Callers may supply GeoJSON
//! `Polygon`/`MultiPolygon` objects or explicit 2D WKB objects
//! `{"type": "WKB", "hex": "..."}`, and may opt into explicit CRS
//! reprojection (`reproject: true`) using GDAL/PROJ with traditional GIS
//! `(x, y)` / `(lon, lat)` axis order.
use crate::model::{MAX_VERTICES, check_cancel};
use anyhow::{Context, Result, bail, ensure};
#[cfg(feature = "gdal")]
use gdal::spatial_ref::{AxisMappingStrategy, CoordTransform, SpatialRef};
use serde_json::{Value, json};
use std::{borrow::Cow, sync::atomic::AtomicBool};

/// Maximum raw WKB payload accepted per geometry (16 MiB, <= 32 MiB hex).
pub const MAX_WKB_BYTES: usize = 16 * 1024 * 1024;
const MAX_COMPONENTS: usize = 128;
const MAX_RINGS_PER_POLYGON: usize = 129;
const MAX_TOTAL_HOLES: usize = 128;
const TRANSFORM_CHUNK: usize = 4096;

const WKB_POLYGON: u32 = 3;
const WKB_MULTIPOLYGON: u32 = 6;
const EWKB_Z_FLAG: u32 = 0x8000_0000;
const EWKB_M_FLAG: u32 = 0x4000_0000;
const EWKB_SRID_FLAG: u32 = 0x2000_0000;

/// Encode raw WKB bytes into the JSON wire representation accepted by Skarve.
pub fn wkb_to_value(bytes: &[u8]) -> Value {
    let mut hex = String::with_capacity(bytes.len() * 2);
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for &b in bytes {
        hex.push(DIGITS[(b >> 4) as usize] as char);
        hex.push(DIGITS[(b & 0x0f) as usize] as char);
    }
    json!({"type": "WKB", "hex": hex})
}

fn hex_nibble(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => bail!("invalid hexadecimal character in WKB payload"),
    }
}

fn decode_hex(hex: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let s = hex
        .strip_prefix("0x")
        .or_else(|| hex.strip_prefix("0X"))
        .unwrap_or(hex);
    ensure!(
        !s.is_empty() && s.len() % 2 == 0,
        "WKB hex must be nonempty and even-length"
    );
    let byte_len = s.len() / 2;
    ensure!(
        byte_len <= MAX_WKB_BYTES,
        "WKB payload exceeds 16 MiB budget"
    );
    let raw = s.as_bytes();
    let mut out = Vec::with_capacity(byte_len);
    for (i, pair) in raw.chunks_exact(2).enumerate() {
        if i % 8192 == 0 {
            check_cancel(cancel)?;
        }
        out.push((hex_nibble(pair[0])? << 4) | hex_nibble(pair[1])?);
    }
    Ok(out)
}

fn decode_base64(input: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let raw = input.as_bytes();
    ensure!(
        !raw.is_empty() && raw.len() % 4 == 0,
        "WKB base64 must be nonempty and a multiple of 4 characters"
    );
    let max_out = (raw.len() / 4) * 3;
    ensure!(
        max_out <= MAX_WKB_BYTES + 2,
        "WKB payload exceeds 16 MiB budget"
    );
    #[inline]
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::with_capacity(max_out);
    let chunks = raw.len() / 4;
    for (ci, c) in raw.chunks_exact(4).enumerate() {
        if ci % 4096 == 0 {
            check_cancel(cancel)?;
        }
        let a = val(c[0]).ok_or_else(|| anyhow::anyhow!("invalid base64 character in WKB"))?;
        let b = val(c[1]).ok_or_else(|| anyhow::anyhow!("invalid base64 character in WKB"))?;
        let pad2 = c[2] == b'=';
        let pad3 = c[3] == b'=';
        if pad2 {
            ensure!(
                pad3 && ci + 1 == chunks && (b & 0x0f) == 0,
                "invalid base64 padding in WKB"
            );
            out.push((a << 2) | (b >> 4));
        } else if pad3 {
            ensure!(ci + 1 == chunks, "invalid base64 padding in WKB");
            let cv = val(c[2]).ok_or_else(|| anyhow::anyhow!("invalid base64 character in WKB"))?;
            ensure!((cv & 0x03) == 0, "invalid base64 padding in WKB");
            out.push((a << 2) | (b >> 4));
            out.push((b << 4) | (cv >> 2));
        } else {
            let cv = val(c[2]).ok_or_else(|| anyhow::anyhow!("invalid base64 character in WKB"))?;
            let dv = val(c[3]).ok_or_else(|| anyhow::anyhow!("invalid base64 character in WKB"))?;
            out.push((a << 2) | (b >> 4));
            out.push((b << 4) | (cv >> 2));
            out.push((cv << 6) | dv);
        }
    }
    ensure!(
        !out.is_empty() && out.len() <= MAX_WKB_BYTES,
        "WKB payload must be 1..=16 MiB"
    );
    Ok(out)
}

fn decode_wkb_object(input: &Value, cancel: &AtomicBool) -> Result<Option<Vec<u8>>> {
    if input.get("type").and_then(Value::as_str) != Some("WKB") {
        return Ok(None);
    }
    let obj = input
        .as_object()
        .context("WKB geometry must be a JSON object")?;
    ensure!(
        obj.keys()
            .all(|k| k == "type" || k == "hex" || k == "base64"),
        "WKB geometry accepts only 'type' and 'hex' or 'base64' fields"
    );
    match (obj.get("hex"), obj.get("base64")) {
        (Some(v), None) => {
            let hex = v
                .as_str()
                .context("WKB geometry requires a hexadecimal 'hex' string")?;
            Ok(Some(decode_hex(hex, cancel)?))
        }
        (None, Some(v)) => {
            let b64 = v
                .as_str()
                .context("WKB geometry requires a base64 'base64' string")?;
            Ok(Some(decode_base64(b64, cancel)?))
        }
        _ => bail!("WKB geometry requires exactly one of 'hex' or 'base64'"),
    }
}

struct WkbCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
    vertices: usize,
    total_holes: usize,
}

impl<'a> WkbCursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            pos: 0,
            vertices: 0,
            total_holes: 0,
        }
    }

    fn read_exact(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).context("WKB length overflow")?;
        ensure!(end <= self.bytes.len(), "unexpected end of WKB payload");
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_byte_order(&mut self) -> Result<bool> {
        match self.read_exact(1)?[0] {
            0 => Ok(false), // big-endian (XDR)
            1 => Ok(true),  // little-endian (NDR)
            _ => bail!("invalid WKB byte order marker"),
        }
    }

    fn read_u32(&mut self, le: bool) -> Result<u32> {
        let b: [u8; 4] = self.read_exact(4)?.try_into().unwrap();
        Ok(if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    }

    fn read_f64(&mut self, le: bool) -> Result<f64> {
        let b: [u8; 8] = self.read_exact(8)?.try_into().unwrap();
        Ok(if le {
            f64::from_le_bytes(b)
        } else {
            f64::from_be_bytes(b)
        })
    }

    fn read_header(&mut self) -> Result<(bool, u32)> {
        let le = self.read_byte_order()?;
        let raw_type = self.read_u32(le)?;
        ensure!(
            raw_type & (EWKB_Z_FLAG | EWKB_M_FLAG) == 0,
            "only 2D WKB Polygon/MultiPolygon supported"
        );
        let has_srid = raw_type & EWKB_SRID_FLAG != 0;
        let base_type = raw_type & !EWKB_SRID_FLAG;
        ensure!(
            base_type < 1000,
            "only 2D WKB Polygon/MultiPolygon supported"
        );
        if has_srid {
            // Skip explicit EWKB SRID; Skarve requires an explicit request CRS
            // rather than inferring CRS silently from embedded geometry metadata.
            let _ = self.read_u32(le)?;
        }
        Ok((le, base_type))
    }

    fn read_polygon_rings(&mut self, le: bool, cancel: &AtomicBool) -> Result<Vec<Value>> {
        let ring_count = self.read_u32(le)? as usize;
        ensure!(
            ring_count <= MAX_RINGS_PER_POLYGON,
            "hole-count budget exceeded"
        );
        if ring_count > 1 {
            self.total_holes = self
                .total_holes
                .checked_add(ring_count - 1)
                .context("hole-count overflow")?;
            ensure!(
                self.total_holes <= MAX_TOTAL_HOLES,
                "total hole-count budget exceeded"
            );
        }
        let mut rings = Vec::with_capacity(ring_count);
        for _ in 0..ring_count {
            let point_count = self.read_u32(le)? as usize;
            ensure!(point_count >= 4, "closed ring requires >=4 coordinates");
            self.vertices = self
                .vertices
                .checked_add(point_count)
                .context("vertex count overflow")?;
            ensure!(self.vertices <= MAX_VERTICES, "vertex budget exceeded");
            let needed = point_count
                .checked_mul(16)
                .context("WKB ring byte size overflow")?;
            ensure!(
                self.pos
                    .checked_add(needed)
                    .is_some_and(|end| end <= self.bytes.len()),
                "unexpected end of WKB ring"
            );
            let mut coords = Vec::with_capacity(point_count);
            for i in 0..point_count {
                if i % 1024 == 0 {
                    check_cancel(cancel)?;
                }
                let x = self.read_f64(le)?;
                let y = self.read_f64(le)?;
                ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
                coords.push(json!([x, y]));
            }
            ensure!(
                coords.first() == coords.last(),
                "rings must be explicitly closed"
            );
            rings.push(Value::Array(coords));
        }
        Ok(rings)
    }

    fn read_polygon_grid_reproj(
        &mut self,
        le: bool,
        grid: &crate::model::Grid,
        reprojector: Option<&Reprojector<'_>>,
        cancel: &AtomicBool,
    ) -> Result<Option<geo::Polygon<f64>>> {
        use geo::{Coord, LineString, Polygon};
        let ring_count = self.read_u32(le)? as usize;
        ensure!(
            ring_count <= MAX_RINGS_PER_POLYGON,
            "hole-count budget exceeded"
        );
        if ring_count == 0 {
            return Ok(None);
        }
        if ring_count > 1 {
            self.total_holes = self
                .total_holes
                .checked_add(ring_count - 1)
                .context("hole-count overflow")?;
            ensure!(
                self.total_holes <= MAX_TOTAL_HOLES,
                "total hole-count budget exceeded"
            );
        }
        let is_4326 = grid.crs.eq_ignore_ascii_case("EPSG:4326");
        let mut rings = Vec::with_capacity(ring_count);
        for _ in 0..ring_count {
            check_cancel(cancel)?;
            let point_count = self.read_u32(le)? as usize;
            ensure!(point_count >= 4, "closed ring requires >=4 coordinates");
            self.vertices = self
                .vertices
                .checked_add(point_count)
                .context("vertex count overflow")?;
            ensure!(self.vertices <= MAX_VERTICES, "vertex budget exceeded");
            let needed = point_count
                .checked_mul(16)
                .context("WKB ring byte size overflow")?;
            ensure!(
                self.pos
                    .checked_add(needed)
                    .is_some_and(|end| end <= self.bytes.len()),
                "unexpected end of WKB ring"
            );
            let mut coords = Vec::with_capacity(point_count);
            let mut max_dlon = 0.0_f64;
            let mut prev_wx: Option<f64> = None;
            if let Some(reproj) = reprojector {
                let mut xs = Vec::with_capacity(point_count);
                let mut ys = Vec::with_capacity(point_count);
                for i in 0..point_count {
                    if i % 1024 == 0 {
                        check_cancel(cancel)?;
                    }
                    let x = self.read_f64(le)?;
                    let y = self.read_f64(le)?;
                    ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
                    xs.push(x);
                    ys.push(y);
                }
                ensure!(
                    xs.first() == xs.last() && ys.first() == ys.last(),
                    "rings must be explicitly closed"
                );
                let unique = xs.len() - 1;
                let mut offset = 0;
                while offset < unique {
                    check_cancel(cancel)?;
                    let end = (offset + TRANSFORM_CHUNK).min(unique);
                    transform_coords_chunk(reproj, &mut xs[offset..end], &mut ys[offset..end])?;
                    offset = end;
                }
                if !xs.is_empty() {
                    let last = xs.len() - 1;
                    xs[last] = xs[0];
                    ys[last] = ys[0];
                }
                for (&x, &y) in xs.iter().zip(ys.iter()) {
                    ensure!(
                        x.is_finite() && y.is_finite(),
                        "reprojected coordinate is nonfinite"
                    );
                    if is_4326 {
                        ensure!(
                            (-180.0..=180.0).contains(&x) && (-85.0..=85.0).contains(&y),
                            "geographic polar/longitude bounds unsupported"
                        );
                        if let Some(px0) = prev_wx {
                            max_dlon = max_dlon.max((x - px0).abs());
                        }
                        prev_wx = Some(x);
                    }
                    let (px, py) = grid.world_to_pixel(x, y);
                    ensure!(
                        px.is_finite() && py.is_finite() && px.abs() <= 1e9 && py.abs() <= 1e9,
                        "coordinate precision budget exceeded"
                    );
                    coords.push(Coord { x: px, y: py });
                }
            } else {
                for i in 0..point_count {
                    if i % 1024 == 0 {
                        check_cancel(cancel)?;
                    }
                    let x = self.read_f64(le)?;
                    let y = self.read_f64(le)?;
                    ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
                    if is_4326 {
                        ensure!(
                            (-180.0..=180.0).contains(&x) && (-85.0..=85.0).contains(&y),
                            "geographic polar/longitude bounds unsupported"
                        );
                        if let Some(px0) = prev_wx {
                            max_dlon = max_dlon.max((x - px0).abs());
                        }
                        prev_wx = Some(x);
                    }
                    let (px, py) = grid.world_to_pixel(x, y);
                    ensure!(
                        px.is_finite() && py.is_finite() && px.abs() <= 1e9 && py.abs() <= 1e9,
                        "coordinate precision budget exceeded"
                    );
                    coords.push(Coord { x: px, y: py });
                }
                ensure!(
                    coords.first() == coords.last(),
                    "rings must be explicitly closed"
                );
            }
            if is_4326 {
                ensure!(max_dlon <= 180., "antimeridian edge unsupported");
            }
            ensure!(
                crate::coverage::ring_signed_area(&coords) != 0.,
                "invalid polygon: degenerate zero-area ring"
            );
            rings.push(LineString(coords));
        }
        let mut iter = rings.into_iter();
        let exterior = iter.next().expect("non-empty rings");
        let holes: Vec<_> = iter.collect();
        Ok(Some(Polygon::new(exterior, holes)))
    }
}

/// Fast zero-DOM direct parser from raw 2D ISO WKB / EWKB bytes straight into
/// grid-space `MultiPolygon<f64>`, bypassing intermediate GeoJSON `Value` trees.
/// When `src_crs != grid.crs` and `reproject == true`, coordinates are transformed
/// in-place without allocating JSON arrays.
pub(crate) fn parse_wkb_bytes_to_grid(
    bytes: &[u8],
    src_crs: &str,
    grid: &crate::model::Grid,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<(geo::MultiPolygon<f64>, usize)> {
    check_cancel(cancel)?;
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_WKB_BYTES,
        "WKB payload must be 1..=16 MiB"
    );
    let reprojector = build_reprojector_if_needed(src_crs, &grid.crs, reproject)?;
    let mut cursor = WkbCursor::new(bytes);
    let (le, geom_type) = cursor.read_header()?;
    let mut polys = Vec::new();
    match geom_type {
        WKB_POLYGON => {
            if let Some(p) =
                cursor.read_polygon_grid_reproj(le, grid, reprojector.as_ref(), cancel)?
            {
                polys.push(p);
            }
        }
        WKB_MULTIPOLYGON => {
            let part_count = cursor.read_u32(le)? as usize;
            ensure!(
                part_count <= MAX_COMPONENTS,
                "component-count budget exceeded"
            );
            polys.reserve(part_count);
            for _ in 0..part_count {
                check_cancel(cancel)?;
                let (part_le, part_type) = cursor.read_header()?;
                ensure!(
                    part_type == WKB_POLYGON,
                    "WKB MultiPolygon elements must be 2D Polygons"
                );
                if let Some(p) =
                    cursor.read_polygon_grid_reproj(part_le, grid, reprojector.as_ref(), cancel)?
                {
                    polys.push(p);
                }
            }
        }
        _ => bail!("only 2D WKB Polygon/MultiPolygon supported"),
    }
    ensure!(
        cursor.pos == cursor.bytes.len(),
        "unexpected trailing bytes in WKB payload"
    );
    Ok((geo::MultiPolygon(polys), cursor.vertices))
}

/// Fast zero-DOM direct parser from a `{"type": "WKB", "hex"|"base64": ...}` object
/// straight into grid-space `MultiPolygon<f64>`, bypassing intermediate GeoJSON `Value` trees.
pub(crate) fn try_parse_wkb_to_grid(
    input: &Value,
    grid: &crate::model::Grid,
    cancel: &AtomicBool,
) -> Result<Option<(geo::MultiPolygon<f64>, usize)>> {
    let Some(bytes) = decode_wkb_object(input, cancel)? else {
        return Ok(None);
    };
    Ok(Some(parse_wkb_bytes_to_grid(
        &bytes, &grid.crs, grid, false, cancel,
    )?))
}

/// Parse 2D ISO WKB or PostGIS EWKB (`Polygon` or `MultiPolygon`) into GeoJSON.
pub fn wkb_bytes_to_geojson(bytes: &[u8], cancel: &AtomicBool) -> Result<Value> {
    check_cancel(cancel)?;
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_WKB_BYTES,
        "WKB payload must be 1..=16 MiB"
    );
    let mut cursor = WkbCursor::new(bytes);
    let (le, geom_type) = cursor.read_header()?;
    let value = match geom_type {
        WKB_POLYGON => {
            let rings = cursor.read_polygon_rings(le, cancel)?;
            json!({"type": "Polygon", "coordinates": rings})
        }
        WKB_MULTIPOLYGON => {
            let part_count = cursor.read_u32(le)? as usize;
            ensure!(
                part_count <= MAX_COMPONENTS,
                "component-count budget exceeded"
            );
            let mut parts = Vec::with_capacity(part_count);
            for _ in 0..part_count {
                check_cancel(cancel)?;
                let (part_le, part_type) = cursor.read_header()?;
                ensure!(
                    part_type == WKB_POLYGON,
                    "WKB MultiPolygon elements must be 2D Polygons"
                );
                let rings = cursor.read_polygon_rings(part_le, cancel)?;
                parts.push(Value::Array(rings));
            }
            json!({"type": "MultiPolygon", "coordinates": parts})
        }
        _ => bail!("only 2D WKB Polygon/MultiPolygon supported"),
    };
    ensure!(
        cursor.pos == cursor.bytes.len(),
        "unexpected trailing bytes in WKB payload"
    );
    Ok(value)
}

/// Normalize a geometry value: GeoJSON passes through borrowed (zero-copy),
/// while `{"type": "WKB", "hex"|"base64": "..."}` is decoded into GeoJSON.
pub fn normalize_geometry<'a>(input: &'a Value, cancel: &AtomicBool) -> Result<Cow<'a, Value>> {
    if let Some(bytes) = decode_wkb_object(input, cancel)? {
        return Ok(Cow::Owned(wkb_bytes_to_geojson(&bytes, cancel)?));
    }
    Ok(Cow::Borrowed(input))
}

enum Reprojector<'a> {
    #[cfg(not(feature = "gdal"))]
    Native { src_crs: &'a str, dst_crs: &'a str },
    #[cfg(feature = "gdal")]
    Gdal(CoordTransform, std::marker::PhantomData<&'a str>),
}

fn transform_coords_chunk(
    reprojector: &Reprojector<'_>,
    xs: &mut [f64],
    ys: &mut [f64],
) -> Result<()> {
    match reprojector {
        #[cfg(not(feature = "gdal"))]
        Reprojector::Native { src_crs, dst_crs } => {
            crate::proj_native::transform_coords_in_place(src_crs, dst_crs, xs, ys)
                .context("CRS coordinate reprojection failed")?;
        }
        #[cfg(feature = "gdal")]
        Reprojector::Gdal(transform, _) => {
            transform
                .transform_coords(xs, ys, &mut [])
                .context("CRS coordinate reprojection failed")?;
        }
    }
    Ok(())
}

fn build_reprojector_if_needed<'a>(
    src_crs: &'a str,
    dst_crs: &'a str,
    reproject: bool,
) -> Result<Option<Reprojector<'a>>> {
    if src_crs == dst_crs {
        return Ok(None);
    }
    ensure!(
        reproject,
        "query CRS must exactly match source CRS; reprojection is not implicit (pass reproject=true to explicitly reproject)"
    );
    ensure!(
        !src_crs.trim().is_empty() && !dst_crs.trim().is_empty(),
        "explicit source and target CRS definitions are required for reprojection"
    );
    #[cfg(feature = "gdal")]
    {
        let mut src_sr = SpatialRef::from_definition(src_crs)
            .with_context(|| format!("invalid query CRS for reprojection: {src_crs}"))?;
        let mut dst_sr = SpatialRef::from_definition(dst_crs)
            .with_context(|| format!("invalid source raster CRS for reprojection: {dst_crs}"))?;
        src_sr.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        dst_sr.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        if src_sr == dst_sr {
            return Ok(None);
        }
        let transform = CoordTransform::new(&src_sr, &dst_sr).with_context(|| {
            format!("cannot build coordinate transform from {src_crs} to {dst_crs}")
        })?;
        Ok(Some(Reprojector::Gdal(transform, std::marker::PhantomData)))
    }
    #[cfg(not(feature = "gdal"))]
    {
        match crate::proj_native::crs_equivalent(src_crs, dst_crs) {
            Some(true) => Ok(None),
            Some(false) => Ok(Some(Reprojector::Native { src_crs, dst_crs })),
            None => bail!(
                "CRS transformation requires the 'gdal' feature for CRS outside WGS84 / WebMercator / WGS84 UTM Zones 1-60 ({src_crs} -> {dst_crs})"
            ),
        }
    }
}

/// Transform a slice of `(xs, ys)` coordinates in-place from `src_crs` to `dst_crs`.
/// Used by conservative spatial extent projection (e.g., GeoParquet row-group pruning).
#[cfg(feature = "geoparquet")]
pub(crate) fn transform_points_in_place(
    src_crs: &str,
    dst_crs: &str,
    xs: &mut [f64],
    ys: &mut [f64],
) -> Result<()> {
    if let Some(reproj) = build_reprojector_if_needed(src_crs, dst_crs, true)? {
        transform_coords_chunk(&reproj, xs, ys)?;
    }
    Ok(())
}

/// Check whether two CRS strings denote the same CRS (using GDAL when available,
/// or native WGS84/WebMercator/UTM equivalence otherwise).
#[cfg(feature = "geoparquet")]
pub(crate) fn crs_equivalent(a: &str, b: &str) -> Option<bool> {
    if a == b || a.eq_ignore_ascii_case(b) {
        return Some(true);
    }
    if let Some(eq) = crate::proj_native::crs_equivalent(a, b) {
        return Some(eq);
    }
    #[cfg(feature = "gdal")]
    {
        if let (Ok(mut sa), Ok(mut sb)) = (
            SpatialRef::from_definition(a),
            SpatialRef::from_definition(b),
        ) {
            sa.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            sb.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            return Some(sa == sb);
        }
    }
    None
}

fn transform_ring(
    ring: &Value,
    reprojector: &Reprojector<'_>,
    count: &mut usize,
    cancel: &AtomicBool,
) -> Result<Value> {
    let values = ring.as_array().context("ring must be array")?;
    ensure!(values.len() >= 4, "closed ring requires >=4 coordinates");
    *count = count
        .checked_add(values.len())
        .context("vertex count overflow")?;
    ensure!(*count <= MAX_VERTICES, "vertex budget exceeded");
    let mut xs = Vec::with_capacity(values.len());
    let mut ys = Vec::with_capacity(values.len());
    for (i, p) in values.iter().enumerate() {
        if i % 1024 == 0 {
            check_cancel(cancel)?;
        }
        let xy = p.as_array().context("coordinate must be array")?;
        ensure!(xy.len() == 2, "only 2D coordinates supported");
        let x = xy[0].as_f64().context("nonfinite coordinate")?;
        let y = xy[1].as_f64().context("nonfinite coordinate")?;
        ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
        xs.push(x);
        ys.push(y);
    }
    ensure!(
        xs.first() == xs.last() && ys.first() == ys.last(),
        "rings must be explicitly closed"
    );
    // Transform interior unique vertices (0..len-1) in bounded chunks and mirror
    // vertex 0 to the closing vertex so closure stays exact after reprojection.
    let unique = xs.len() - 1;
    let mut offset = 0;
    while offset < unique {
        check_cancel(cancel)?;
        let end = (offset + TRANSFORM_CHUNK).min(unique);
        transform_coords_chunk(reprojector, &mut xs[offset..end], &mut ys[offset..end])?;
        offset = end;
    }
    if !xs.is_empty() {
        let last = xs.len() - 1;
        xs[last] = xs[0];
        ys[last] = ys[0];
    }
    let mut out = Vec::with_capacity(xs.len());
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        ensure!(
            x.is_finite() && y.is_finite(),
            "reprojected coordinate is nonfinite"
        );
        out.push(json!([x, y]));
    }
    Ok(Value::Array(out))
}

fn transform_polygon(
    poly: &Value,
    reprojector: &Reprojector<'_>,
    count: &mut usize,
    total_holes: &mut usize,
    cancel: &AtomicBool,
) -> Result<Value> {
    let rings = poly
        .as_array()
        .context("polygon coordinates must be array")?;
    ensure!(
        rings.len() <= MAX_RINGS_PER_POLYGON,
        "hole-count budget exceeded"
    );
    if rings.len() > 1 {
        *total_holes = total_holes
            .checked_add(rings.len() - 1)
            .context("hole-count overflow")?;
        ensure!(
            *total_holes <= MAX_TOTAL_HOLES,
            "total hole-count budget exceeded"
        );
    }
    let mut out = Vec::with_capacity(rings.len());
    for ring in rings {
        out.push(transform_ring(ring, reprojector, count, cancel)?);
    }
    Ok(Value::Array(out))
}

/// Normalize geometry (GeoJSON or WKB) and optionally reproject coordinates
/// from `src_crs` into `dst_crs` when `reproject == true`.
///
/// Returns `(geometry_in_dst_crs, did_reproject)`. When `reproject == false`
/// and `src_crs != dst_crs`, fails closed with an explicit CRS mismatch error.
pub fn prepare_geometry<'a>(
    input: &'a Value,
    src_crs: &str,
    dst_crs: &str,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<(Cow<'a, Value>, bool)> {
    check_cancel(cancel)?;
    let normalized = normalize_geometry(input, cancel)?;
    if src_crs == dst_crs {
        return Ok((normalized, false));
    }
    ensure!(
        reproject,
        "query CRS must exactly match source CRS; reprojection is not implicit (pass reproject=true to explicitly reproject)"
    );
    ensure!(
        !src_crs.trim().is_empty() && !dst_crs.trim().is_empty(),
        "explicit source and target CRS definitions are required for reprojection"
    );
    #[cfg(feature = "gdal")]
    let reprojector = {
        let mut src_sr = SpatialRef::from_definition(src_crs)
            .with_context(|| format!("invalid query CRS for reprojection: {src_crs}"))?;
        let mut dst_sr = SpatialRef::from_definition(dst_crs)
            .with_context(|| format!("invalid source raster CRS for reprojection: {dst_crs}"))?;
        src_sr.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        dst_sr.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
        if src_sr == dst_sr {
            return Ok((normalized, false));
        }
        let transform = CoordTransform::new(&src_sr, &dst_sr).with_context(|| {
            format!("cannot build coordinate transform from {src_crs} to {dst_crs}")
        })?;
        Reprojector::Gdal(transform, std::marker::PhantomData)
    };
    #[cfg(not(feature = "gdal"))]
    let reprojector = match crate::proj_native::crs_equivalent(src_crs, dst_crs) {
        Some(true) => return Ok((normalized, false)),
        Some(false) => Reprojector::Native { src_crs, dst_crs },
        None => {
            bail!(
                "CRS transformation requires the 'gdal' feature for CRS outside WGS84 / WebMercator / WGS84 UTM Zones 1-60 ({src_crs} -> {dst_crs})"
            );
        }
    };
    let mut count = 0usize;
    let mut total_holes = 0usize;
    let reprojected = match normalized.get("type").and_then(Value::as_str) {
        Some("Polygon") => {
            let coords = transform_polygon(
                &normalized["coordinates"],
                &reprojector,
                &mut count,
                &mut total_holes,
                cancel,
            )?;
            json!({"type": "Polygon", "coordinates": coords})
        }
        Some("MultiPolygon") => {
            let parts = normalized["coordinates"]
                .as_array()
                .context("multipolygon coordinates must be array")?;
            ensure!(
                parts.len() <= MAX_COMPONENTS,
                "component-count budget exceeded"
            );
            let mut out = Vec::with_capacity(parts.len());
            for part in parts {
                out.push(transform_polygon(
                    part,
                    &reprojector,
                    &mut count,
                    &mut total_holes,
                    cancel,
                )?);
            }
            json!({"type": "MultiPolygon", "coordinates": out})
        }
        _ => bail!("only GeoJSON/WKB Polygon/MultiPolygon supported"),
    };
    Ok((Cow::Owned(reprojected), true))
}
