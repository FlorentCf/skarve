//! How zones arrive: GeoJSON or WKB in a request, and opt-in reprojection to the CRS of a raster.
//!
//! Zones must be in the CRS of the raster unless a caller passes `reproject: true`. Then
//! [`crate::reproject`] moves them.
use crate::{
    model::{Grid, check_cancel},
    reproject::Reprojector,
    shape::Shape,
    shape_check::Checker,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{borrow::Cow, sync::atomic::AtomicBool};

/// Largest WKB of one zone: `MAX_VERTICES` vertices with Z and M values, or 512 MiB.
pub const MAX_WKB_BYTES: usize = 512 << 20;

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

/// Move a zone to the CRS of a raster if it has another one, which `reproject` must allow.
///
/// Returns the zone and whether it was moved. Of parts far away from the raster only the size is
/// right.
pub fn prepare_geometry<'a>(
    input: &'a Value,
    crs: &str,
    grid: &Grid,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<(Cow<'a, Value>, bool)> {
    move_zone(input, crs, grid, reproject, false, cancel)
}

/// Like [`prepare_geometry`], but also move parts far away from the raster if they have a place
/// on its map. For a raster that is one of several with the same CRS and pixel size.
pub(crate) fn prepare_whole_geometry<'a>(
    input: &'a Value,
    crs: &str,
    grid: &Grid,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<(Cow<'a, Value>, bool)> {
    move_zone(input, crs, grid, reproject, true, cancel)
}

fn move_zone<'a>(
    input: &'a Value,
    crs: &str,
    grid: &Grid,
    reproject: bool,
    all_parts: bool,
    cancel: &AtomicBool,
) -> Result<(Cow<'a, Value>, bool)> {
    check_cancel(cancel)?;
    if crs == grid.crs {
        return Ok((Cow::Borrowed(input), false));
    }
    ensure!(
        reproject,
        "query CRS must exactly match source CRS; reprojection is not implicit (pass reproject=true to explicitly reproject)"
    );
    let moved = Reprojector::with(crs, grid, |reprojector| {
        let mut shape = Shape::from_value(input, cancel)?;
        if let Err(fault) = Checker::default().check(&shape, cancel)? {
            bail!("invalid polygon: {fault}");
        }
        let faults = reprojector.apply(std::slice::from_mut(&mut shape), all_parts, cancel)?;
        if let Some(fault) = faults.into_iter().flatten().next() {
            return Err(fault);
        }
        Ok(wkb_to_value(&shape.to_wkb()))
    })?;
    Ok(match moved {
        Some(zone) => (Cow::Owned(zone), true),
        None => (Cow::Borrowed(input), false),
    })
}

/// Check whether two CRS definitions denote the same CRS using Skarve's pure-Rust
/// CRS engine (falling back to GDAL or the caller projection callback when needed).
#[cfg(feature = "geoparquet")]
pub(crate) fn crs_equivalent(a: &str, b: &str) -> Option<bool> {
    if a == b || a.eq_ignore_ascii_case(b) {
        return Some(true);
    }
    crate::projection::is_same(a, b).ok()
}

/// Transform slices of `(xs, ys)` coordinates in-place from `src_crs` to `dst_crs`.
/// Used by conservative spatial extent projection and GeoParquet vector filter reprojection.
#[cfg(feature = "geoparquet")]
pub(crate) fn transform_points_in_place(
    src_crs: &str,
    dst_crs: &str,
    xs: &mut [f64],
    ys: &mut [f64],
) -> Result<()> {
    ensure!(xs.len() == ys.len(), "coordinate slice length mismatch");
    let Some(mut proj) = crate::projection::Projection::new(src_crs, dst_crs)? else {
        return Ok(());
    };
    let mut coords: Vec<geo::Coord<f64>> = xs
        .iter()
        .zip(ys.iter())
        .map(|(&x, &y)| geo::Coord { x, y })
        .collect();
    proj.apply(&mut coords)?;
    for ((dst_x, dst_y), c) in xs.iter_mut().zip(ys.iter_mut()).zip(coords) {
        ensure!(
            c.x.is_finite() && c.y.is_finite(),
            "CRS coordinate reprojection produced non-finite coordinate ({src_crs} -> {dst_crs})"
        );
        *dst_x = c.x;
        *dst_y = c.y;
    }
    Ok(())
}
