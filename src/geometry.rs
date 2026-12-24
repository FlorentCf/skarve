//! How zones arrive: GeoJSON or WKB in a request, and opt-in reprojection to the CRS of a raster.
//!
//! Zones must be in the CRS of the raster unless a caller passes `reproject: true`. That uses
//! GDAL/PROJ, or `proj_native` in builds without GDAL, with `(x, y)` / `(lon, lat)` axis order.
use crate::{
    model::check_cancel,
    shape::Shape,
    shape_check::{Checker, repair},
};
use anyhow::{Context, Result, bail, ensure};
#[cfg(feature = "gdal")]
use gdal::spatial_ref::{AxisMappingStrategy, CoordTransform, SpatialRef};
use serde_json::{Value, json};
use std::{borrow::Cow, sync::atomic::AtomicBool};

/// Largest WKB of one zone: `MAX_VERTICES` vertices with Z and M values, or 512 MiB.
pub const MAX_WKB_BYTES: usize = 512 << 20;
const TRANSFORM_CHUNK: usize = 4096;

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
        "WKB payload exceeds the {MAX_WKB_BYTES}-byte budget"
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

pub(crate) fn decode_base64(input: &str, cancel: &AtomicBool) -> Result<Vec<u8>> {
    let raw = input.as_bytes();
    ensure!(
        !raw.is_empty() && raw.len() % 4 == 0,
        "WKB base64 must be nonempty and a multiple of 4 characters"
    );
    let max_out = (raw.len() / 4) * 3;
    ensure!(
        max_out <= MAX_WKB_BYTES + 2,
        "WKB payload exceeds the {MAX_WKB_BYTES}-byte budget"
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
        "WKB payload must have 1..={MAX_WKB_BYTES} bytes"
    );
    Ok(out)
}

/// The payload of a `{"type": "WKB", "hex" or "base64": "..."}` object, or `None` for GeoJSON.
pub(crate) fn decode_wkb_object(input: &Value, cancel: &AtomicBool) -> Result<Option<Vec<u8>>> {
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

/// Read WKB or EWKB as a GeoJSON `Polygon` or `MultiPolygon`.
pub fn wkb_bytes_to_geojson(bytes: &[u8], cancel: &AtomicBool) -> Result<Value> {
    ensure!(
        !bytes.is_empty() && bytes.len() <= MAX_WKB_BYTES,
        "WKB payload must have 1..={MAX_WKB_BYTES} bytes"
    );
    let mut shape = Shape::default();
    shape.read_wkb(bytes, cancel)?;
    Ok(shape.to_geojson(!Shape::is_wkb_polygon(bytes)?))
}

/// Return GeoJSON as it is, and decode a `{"type": "WKB", ...}` object to GeoJSON.
pub fn normalize_geometry<'a>(input: &'a Value, cancel: &AtomicBool) -> Result<Cow<'a, Value>> {
    if let Some(bytes) = decode_wkb_object(input, cancel)? {
        return Ok(Cow::Owned(wkb_bytes_to_geojson(&bytes, cancel)?));
    }
    Ok(Cow::Borrowed(input))
}

/// Moves zones from one CRS to another.
pub(crate) struct Reprojector {
    #[cfg(not(feature = "gdal"))]
    crs: [String; 2],
    #[cfg(feature = "gdal")]
    transform: CoordTransform,
    checker: Checker,
}

impl Reprojector {
    /// `None` if both names mean the same CRS.
    pub fn new(from: &str, to: &str) -> Result<Option<Self>> {
        if from == to {
            return Ok(None);
        }
        ensure!(
            !from.trim().is_empty() && !to.trim().is_empty(),
            "explicit source and target CRS definitions are required for reprojection"
        );
        #[cfg(feature = "gdal")]
        {
            let mut source = SpatialRef::from_definition(from)
                .with_context(|| format!("invalid query CRS for reprojection: {from}"))?;
            let mut target = SpatialRef::from_definition(to)
                .with_context(|| format!("invalid source raster CRS for reprojection: {to}"))?;
            // Without a mapping of the axes, the order of longitude and latitude makes no
            // difference. Coordinates always have x first here.
            if source == target {
                return Ok(None);
            }
            source.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            target.set_axis_mapping_strategy(AxisMappingStrategy::TraditionalGisOrder);
            let transform = CoordTransform::new(&source, &target).with_context(|| {
                format!("cannot build coordinate transform from {from} to {to}")
            })?;
            Ok(Some(Self {
                transform,
                checker: Checker::default(),
            }))
        }
        #[cfg(not(feature = "gdal"))]
        match crate::proj_native::crs_equivalent(from, to) {
            Some(true) => Ok(None),
            Some(false) => Ok(Some(Self {
                crs: [from.to_owned(), to.to_owned()],
                checker: Checker::default(),
            })),
            None => bail!(
                "CRS transformation requires the 'gdal' feature for CRS outside WGS84 / WebMercator / WGS84 UTM Zones 1-60 ({from} -> {to})"
            ),
        }
    }

    fn transform(&self, xs: &mut [f64], ys: &mut [f64]) -> Result<()> {
        #[cfg(feature = "gdal")]
        let moved = self.transform.transform_coords(xs, ys, &mut []);
        #[cfg(not(feature = "gdal"))]
        let moved =
            crate::proj_native::transform_coords_in_place(&self.crs[0], &self.crs[1], xs, ys);
        moved.context("CRS coordinate reprojection failed")
    }

    /// Reproject the corners of a zone. Its edges stay straight, in the new CRS.
    ///
    /// The zone must be clear in its own CRS. If moving the corners makes two edges cross that
    /// did not cross before, the overlap is resolved.
    pub fn apply(&mut self, shape: &mut Shape, cancel: &AtomicBool) -> Result<()> {
        if let Err(fault) = self.checker.check(shape, cancel)? {
            bail!("invalid polygon: {fault}");
        }
        self.move_corners(shape, cancel)
    }

    /// Like [`apply`](Self::apply), for a zone that was checked before.
    pub fn move_corners(&mut self, shape: &mut Shape, cancel: &AtomicBool) -> Result<()> {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for points in shape.points.chunks_mut(TRANSFORM_CHUNK) {
            check_cancel(cancel)?;
            xs.clear();
            ys.clear();
            xs.extend(points.iter().map(|p| p.x));
            ys.extend(points.iter().map(|p| p.y));
            self.transform(&mut xs, &mut ys)?;
            for ((p, &x), &y) in points.iter_mut().zip(&xs).zip(&ys) {
                ensure!(
                    x.is_finite() && y.is_finite(),
                    "reprojected coordinate is nonfinite"
                );
                (p.x, p.y) = (x, y);
            }
        }
        for ring in &shape.rings {
            shape.points[ring.end - 1] = shape.points[ring.start];
        }
        if self.checker.check(shape, cancel)?.is_err() {
            *shape = repair(shape, &mut self.checker, cancel)?;
        }
        Ok(())
    }
}

/// Reproject a zone from `src_crs` to `dst_crs` if they differ, which `reproject` must allow.
///
/// Returns the zone and whether it was reprojected.
pub fn prepare_geometry<'a>(
    input: &'a Value,
    src_crs: &str,
    dst_crs: &str,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<(Cow<'a, Value>, bool)> {
    check_cancel(cancel)?;
    if src_crs == dst_crs {
        return Ok((Cow::Borrowed(input), false));
    }
    ensure!(
        reproject,
        "query CRS must exactly match source CRS; reprojection is not implicit (pass reproject=true to explicitly reproject)"
    );
    let Some(mut reprojector) = Reprojector::new(src_crs, dst_crs)? else {
        return Ok((Cow::Borrowed(input), false));
    };
    let mut shape = Shape::from_value(input, cancel)?;
    reprojector.apply(&mut shape, cancel)?;
    Ok((Cow::Owned(wkb_to_value(&shape.to_wkb())), true))
}
