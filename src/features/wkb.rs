//! WKB as GeoJSON, and GeoJSON as WKB.
use crate::{
    shape::{GeometryText, MAX_COLLECTION_DEPTH, Numbers, WkbHeader, WkbReader, wkb_name},
    zonal::table::number,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::value::RawValue;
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
        write_list(count, out, |out| {
            write_position(reader, header, false, out)?;
            Ok(())
        })
    };
    match header.kind {
        1 => {
            write_position(reader, header, false, out)?;
            Ok(())
        }
        2 => positions(reader, out),
        3 => {
            let count = reader.count(header.little, 4)?;
            write_list(count, out, |out| positions(reader, out))
        }
        4 => {
            // In WKB, empty points inside a MultiPoint are stored as (NaN, NaN), which GeoJSON
            // omits from the coordinate list rather than emitting `[[]]`.
            let count = reader.count(header.little, 5)?;
            out.push(b'[');
            let mut wrote = false;
            for _ in 0..count {
                let member = reader.header()?;
                ensure!(
                    member.kind == 1,
                    "a WKB MultiPoint cannot contain a {}",
                    wkb_name(member.kind)
                );
                let before = out.len();
                if wrote {
                    out.push(b',');
                }
                if write_position(reader, &member, true, out)? {
                    wrote = true;
                } else {
                    out.truncate(before);
                }
            }
            out.push(b']');
            Ok(())
        }
        5..=6 => {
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

fn write_position(
    reader: &mut WkbReader<'_>,
    header: &WkbHeader,
    in_multipoint: bool,
    out: &mut Vec<u8>,
) -> Result<bool> {
    let mut point = [0.; 4];
    for value in &mut point[..header.dimensions] {
        *value = reader.double(header.little)?;
    }
    let [x, y, height, _] = point;
    if header.kind == 1 && x.is_nan() && y.is_nan() {
        // This is how a point without a place is stored.
        if in_multipoint {
            return Ok(false);
        }
        out.extend(b"[]");
        return Ok(true);
    }
    ensure!(x.is_finite() && y.is_finite(), "nonfinite coordinate");
    write!(out, "[{},{}", number(x), number(y))?;
    if header.has_height && height.is_finite() {
        write!(out, ",{}", number(height))?;
    }
    out.push(b']');
    Ok(true)
}

/// Append a geometry in GeoJSON to `out` as WKB, with its heights. Fails if it has a fault, and also
/// if only some of its points have a height, which WKB has no place for.
pub(super) fn from_geojson(text: &RawValue, out: &mut Vec<u8>) -> Result<()> {
    write_text(text, 0, out)
}

fn write_text(text: &RawValue, depth: usize, out: &mut Vec<u8>) -> Result<()> {
    let geometry = GeometryText::read(text)?;
    let kind = (1..=7).find(|kind| wkb_name(*kind) == geometry.kind);
    let kind = kind.context("unknown geometry type")?;
    if kind == 7 {
        ensure!(
            depth < MAX_COLLECTION_DEPTH,
            "too many nested geometry collections"
        );
        let members = geometry.geometries.context("a collection has no list")?;
        begin(kind, false, out);
        out.extend((members.len() as u32).to_le_bytes());
        return (members.into_iter()).try_for_each(|member| write_text(member, depth + 1, out));
    }
    let coordinates = geometry.coordinates.map_or("", RawValue::get);
    // The first point is the first list that ends.
    let first = coordinates.split(']').next().unwrap_or_default();
    let first = first.rsplit('[').next().unwrap_or_default();
    let mut coordinates = Coordinates {
        numbers: Numbers::new(coordinates),
        have_heights: first.split(',').count() > 2,
    };
    coordinates.write(kind, out)
}

/// What the WKB of a geometry begins with.
fn begin(kind: u32, has_heights: bool, out: &mut Vec<u8>) {
    out.push(1);
    let kind = if has_heights { 1000 + kind } else { kind };
    out.extend(kind.to_le_bytes());
}

/// The coordinates of a geometry in GeoJSON.
struct Coordinates<'a> {
    numbers: Numbers<'a>,
    have_heights: bool,
}

impl Coordinates<'_> {
    fn write(&mut self, kind: u32, out: &mut Vec<u8>) -> Result<()> {
        begin(kind, self.have_heights, out);
        match kind {
            1 => self.write_point(out),
            2 => self.write_list(Self::write_point, out),
            3 => self.write_list(|rings, out| rings.write_list(Self::write_point, out), out),
            _ => self.write_list(|members, out| members.write(kind - 3, out), out),
        }
    }

    /// Write how many items a list has, and then each of them.
    fn write_list(
        &mut self,
        write: impl Fn(&mut Self, &mut Vec<u8>) -> Result<()>,
        out: &mut Vec<u8>,
    ) -> Result<()> {
        self.numbers.begin("there is no list")?;
        let start = out.len();
        out.extend([0; 4]);
        let mut count = 0_u32;
        while self.numbers.has_more() {
            write(self, out)?;
            count += 1;
        }
        out[start..start + 4].copy_from_slice(&count.to_le_bytes());
        Ok(())
    }

    fn write_point(&mut self, out: &mut Vec<u8>) -> Result<()> {
        self.numbers.begin("a point is no list")?;
        let mut count = 0;
        while self.numbers.has_more() {
            match count {
                0 | 1 => out.extend(self.numbers.next()?.to_le_bytes()),
                2 if self.have_heights => out.extend(self.numbers.next()?.to_le_bytes()),
                // There is no name for what follows.
                _ => self.numbers.skip()?,
            }
            count += 1;
        }
        ensure!(
            if self.have_heights {
                (3..=4).contains(&count)
            } else {
                count == 2
            },
            "the points have different numbers of coordinates"
        );
        Ok(())
    }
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
