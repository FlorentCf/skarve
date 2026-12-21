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
/// while `{"type": "WKB", "hex": "..."}` is decoded into GeoJSON.
pub fn normalize_geometry<'a>(input: &'a Value, cancel: &AtomicBool) -> Result<Cow<'a, Value>> {
    if input.get("type").and_then(Value::as_str) == Some("WKB") {
        let obj = input
            .as_object()
            .context("WKB geometry must be a JSON object")?;
        ensure!(
            obj.keys().all(|k| k == "type" || k == "hex"),
            "WKB geometry accepts only 'type' and 'hex' fields"
        );
        let hex = obj
            .get("hex")
            .and_then(Value::as_str)
            .context("WKB geometry requires a hexadecimal 'hex' string")?;
        let bytes = decode_hex(hex, cancel)?;
        return Ok(Cow::Owned(wkb_bytes_to_geojson(&bytes, cancel)?));
    }
    Ok(Cow::Borrowed(input))
}

fn transform_ring(
    ring: &Value,
    transform: &CoordTransform,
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
        transform
            .transform_coords(&mut xs[offset..end], &mut ys[offset..end], &mut [])
            .context("CRS coordinate reprojection failed")?;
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
    transform: &CoordTransform,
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
        out.push(transform_ring(ring, transform, count, cancel)?);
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
    let mut count = 0usize;
    let mut total_holes = 0usize;
    let reprojected = match normalized.get("type").and_then(Value::as_str) {
        Some("Polygon") => {
            let coords = transform_polygon(
                &normalized["coordinates"],
                &transform,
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
                    &transform,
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
