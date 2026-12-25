//! WKB as GeoJSON.
use crate::{
    shape::{MAX_COLLECTION_DEPTH, WkbHeader, WkbReader, wkb_name},
    zonal::table::number,
};
use anyhow::{Result, bail, ensure};
use std::io::Write;

/// Append a geometry to `out` as GeoJSON. Heights stay, and other values of a point (M) do not,
/// because GeoJSON has no place for them.
pub(super) fn to_geojson(wkb: &[u8], out: &mut Vec<u8>) -> Result<()> {
    let mut reader = WkbReader { bytes: wkb };
    write_geometry(&mut reader, 0, out)?;
    ensure!(
        reader.bytes.is_empty(),
        "unexpected trailing bytes in WKB payload"
    );
    Ok(())
}

fn write_geometry(reader: &mut WkbReader<'_>, depth: usize, out: &mut Vec<u8>) -> Result<()> {
    ensure!(
        depth <= MAX_COLLECTION_DEPTH,
        "too many nested geometry collections"
    );
    let header = reader.header()?;
    let name = wkb_name(header.kind);
    write!(out, "{{\"type\":\"{name}\",")?;
    if header.kind == 7 {
        out.extend(b"\"geometries\":");
        let count = reader.count(header.little, 5)?;
        write_list(count, out, |out| write_geometry(reader, depth + 1, out))?;
    } else {
        out.extend(b"\"coordinates\":");
        write_coordinates(reader, &header, out)?;
    }
    out.push(b'}');
    Ok(())
}

fn write_coordinates(
    reader: &mut WkbReader<'_>,
    header: &WkbHeader,
    out: &mut Vec<u8>,
) -> Result<()> {
    let positions = |reader: &mut WkbReader<'_>, out: &mut Vec<u8>| {
        let count = reader.count(header.little, header.dimensions * 8)?;
        write_list(count, out, |out| write_position(reader, header, out))
    };
    match header.kind {
        1 => write_position(reader, header, out),
        2 => positions(reader, out),
        3 => {
            let count = reader.count(header.little, 4)?;
            write_list(count, out, |out| positions(reader, out))
        }
        4..=6 => {
            let count = reader.count(header.little, 5)?;
            write_list(count, out, |out| {
                let member = reader.header()?;
                let (one, many) = (wkb_name(member.kind), wkb_name(header.kind));
                ensure!(
                    member.kind == header.kind - 3,
                    "a WKB {many} cannot contain a {one}"
                );
                write_coordinates(reader, &member, out)
            })
        }
        kind => bail!("GeoJSON has no {}", wkb_name(kind)),
    }
}

fn write_position(reader: &mut WkbReader<'_>, header: &WkbHeader, out: &mut Vec<u8>) -> Result<()> {
    let mut point = [0.; 4];
    for value in &mut point[..header.dimensions] {
        *value = reader.double(header.little)?;
    }
    let [x, y, height, _] = point;
    if header.kind == 1 && x.is_nan() && y.is_nan() {
        // This is how a point without a place is stored.
        out.extend(b"[]");
        return Ok(());
    }
    ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
    write!(out, "[{},{}", number(x), number(y))?;
    if header.has_height && height.is_finite() {
        write!(out, ",{}", number(height))?;
    }
    out.push(b']');
    Ok(())
}

/// Write a list, given a function that writes one item.
fn write_list(
    count: usize,
    out: &mut Vec<u8>,
    mut write: impl FnMut(&mut Vec<u8>) -> Result<()>,
) -> Result<()> {
    out.push(b'[');
    for i in 0..count {
        if i > 0 {
            out.push(b',');
        }
        write(out)?;
    }
    out.push(b']');
    Ok(())
}
