//! Zones in shapefiles. A shapefile consists of several files: the outlines (.shp), where each of
//! them begins (.shx), their properties (.dbf), the encoding of these (.cpg), and the CRS (.prj).
use super::{
    Features, Growth, PIECE, Part, Time, Wanted, check_columns, check_layer,
    dbf::{Field, Table},
    encodings::Encoding,
    input::{Bytes, Input, Nearby, Place},
    places_of, rings, unsupported,
};
use crate::{geotiff_crs::described_name, model::check_cancel, parallel};
use anyhow::{Context, Error, Result, bail, ensure};
use geo::Coord;
use std::{
    env,
    ops::Range,
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

/// Bytes at the beginning of the .shp and .shx files.
const HEADER: u64 = 100;
/// Bytes of outlines that are read in one piece of work, or one outline if it has more.
const PIECE_BYTES: u64 = 4 << 20;

/// Where an outline is in the file.
struct Record {
    /// 0 if it is missing.
    from: u64,
    /// How long it is, only to share the work. The file itself says it again.
    bytes: u64,
}

fn find_records(shapes: &Input, index: Option<&Input>, cancel: &AtomicBool) -> Result<Vec<Record>> {
    let header = shapes.read(0, HEADER as usize)?;
    ensure!(
        Bytes(&header).u32_be(0)? == 9994 && Bytes(&header).u32(28)? == 1000,
        "it is not a shapefile"
    );
    let double = |entry: &[u8], at| Ok::<_, Error>(2 * u64::from(Bytes(entry).u32_be(at)?));
    if let Some(index) = index {
        let bytes = index.len().checked_sub(HEADER);
        let bytes = bytes.context("the .shx file ends too early")?;
        let entries = index.read(HEADER, usize::try_from(bytes / 8 * 8)?)?;
        let record = |entry| {
            Ok(Record {
                from: double(entry, 0)?,
                bytes: double(entry, 4)?,
            })
        };
        return entries.chunks_exact(8).map(record).collect();
    }
    // Each says where the next one begins.
    let mut nearby = Nearby::new(shapes);
    let mut records = Vec::new();
    let mut from = HEADER;
    while from < shapes.len() {
        if records.len() % 1024 == 0 {
            check_cancel(cancel)?;
        }
        let entry = nearby.read(from, 8);
        let entry = entry.with_context(|| format!("zone {}", records.len()))?;
        let bytes = double(entry, 4)?;
        records.push(Record { from, bytes });
        from += 8 + bytes;
    }
    Ok(records)
}

/// Groups of outlines that are read together.
fn groups(records: &[Record]) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    let (mut first, mut bytes) = (0, 0);
    for (i, record) in records.iter().enumerate() {
        bytes += record.bytes;
        if bytes >= PIECE_BYTES || i + 1 - first == PIECE || i + 1 == records.len() {
            groups.push(first..i + 1);
            (first, bytes) = (i + 1, 0);
        }
    }
    groups
}

/// The points of an outline, as they are in the file.
struct Points<'a> {
    /// x and y of each point.
    places: &'a [u8],
    /// Its height, if there is one and it is needed.
    heights: Option<&'a [u8]>,
}

impl Points<'_> {
    fn read(&self, points: Range<usize>) -> Vec<Coord<f64>> {
        let number = |bytes: &[u8]| f64::from_le_bytes(bytes.try_into().expect("eight bytes"));
        let places = self.places[points.start * 16..points.end * 16].chunks_exact(16);
        let point = |point: &[u8]| Coord {
            x: number(&point[..8]),
            y: number(&point[8..]),
        };
        places.map(point).collect()
    }

    /// What WKB begins with.
    fn begin(&self, kind: u32, out: &mut Vec<u8>) {
        out.push(1);
        let kind = if self.heights.is_some() {
            1000 + kind
        } else {
            kind
        };
        out.extend(kind.to_le_bytes());
    }

    fn write(&self, points: Range<usize>, out: &mut Vec<u8>) {
        let places = &self.places[points.start * 16..points.end * 16];
        let Some(heights) = self.heights else {
            return out.extend(places);
        };
        let heights = &heights[points.start * 8..points.end * 8];
        for (place, height) in places.chunks_exact(16).zip(heights.chunks_exact(8)) {
            out.extend(place);
            out.extend(height);
        }
    }

    /// Write lists of points, with how many each has.
    fn write_all(&self, lists: &[Range<usize>], out: &mut Vec<u8>) {
        out.extend((lists.len() as u32).to_le_bytes());
        for list in lists {
            out.extend((list.len() as u32).to_le_bytes());
            self.write(list.clone(), out);
        }
    }
}

/// Append an outline to `out` as WKB. Nothing is written if there is none.
fn write_wkb(
    record: Bytes<'_>,
    have_heights: bool,
    out: &mut Vec<u8>,
    cancel: &AtomicBool,
) -> Result<()> {
    let kind = record.u32(0)?;
    if kind == 0 {
        return Ok(());
    }
    if kind == 31 {
        bail!(unsupported(
            "it has shapes in three dimensions (MultiPatch)"
        ));
    }
    let (plain, dimensions) = (kind % 10, kind / 10);
    ensure!(
        dimensions < 3 && [1, 3, 5, 8].contains(&plain),
        "there is no shape of type {kind}"
    );
    let has_heights = have_heights && dimensions == 1;
    if plain == 1 {
        let points = Points {
            places: record.part(4, 16)?,
            heights: has_heights.then(|| record.part(20, 8)).transpose()?,
        };
        points.begin(1, out);
        points.write(0..1, out);
        return Ok(());
    }
    // Before them are four numbers with the extent.
    let (lists, count, first) = match plain {
        8 => (0, record.u32(36)?, 40),
        _ => (record.u32(36)?, record.u32(40)?, 44),
    };
    let (lists, count) = (usize::try_from(lists)?, usize::try_from(count)?);
    let from = lists.checked_mul(4).context("it has too many parts")?;
    let starts = record.part(first, from)?;
    if count == 0 {
        return Ok(());
    }
    let bytes = count.checked_mul(16).context("it has too many points")?;
    let from = first + from;
    let points = Points {
        places: record.part(from, bytes)?,
        // The smallest and the largest height come first.
        heights: match has_heights {
            true => Some(record.part(from + bytes + 16, bytes / 2)?),
            false => None,
        },
    };
    if plain == 8 {
        points.begin(4, out);
        out.extend((count as u32).to_le_bytes());
        for i in 0..count {
            points.begin(1, out);
            points.write(i..i + 1, out);
        }
        return Ok(());
    }
    let mut starts: Vec<usize> = (0..lists)
        .map(|i| Ok(Bytes(starts).u32(4 * i)? as usize))
        .collect::<Result<_>>()?;
    if starts.is_empty() {
        starts.push(0);
    }
    ensure!(
        starts[0] == 0,
        "its first part does not begin at its first point"
    );
    starts.push(count);
    let mut lists = Vec::with_capacity(starts.len());
    for pair in starts.windows(2) {
        ensure!(
            pair[0] <= pair[1] && pair[1] <= count,
            "its parts are not in order"
        );
        if pair[0] < pair[1] {
            lists.push(pair[0]..pair[1]);
        }
    }
    if plain == 3 && lists.len() == 1 {
        points.begin(2, out);
        out.extend((count as u32).to_le_bytes());
        points.write(0..count, out);
        return Ok(());
    }
    if plain == 3 {
        points.begin(5, out);
        out.extend((lists.len() as u32).to_le_bytes());
        for list in lists {
            points.begin(2, out);
            out.extend((list.len() as u32).to_le_bytes());
            points.write(list, out);
        }
        return Ok(());
    }
    if lists.len() == 1 {
        points.begin(3, out);
        points.write_all(&lists, out);
        return Ok(());
    }
    let all = points.read(0..count);
    let is_finite = all.iter().all(|p| p.x.is_finite() && p.y.is_finite());
    ensure!(is_finite, "nonfinite coordinate");
    let of_rings: Vec<&[Coord<f64>]> = lists.iter().map(|list| &all[list.clone()]).collect();
    let parts = rings::sort(&of_rings, cancel)?;
    let write = |part: &[usize], out: &mut Vec<u8>| {
        let lists: Vec<Range<usize>> = part.iter().map(|ring| lists[*ring].clone()).collect();
        points.begin(3, out);
        points.write_all(&lists, out);
    };
    if let [part] = &parts[..] {
        write(part, out);
        return Ok(());
    }
    points.begin(6, out);
    out.extend((parts.len() as u32).to_le_bytes());
    parts.iter().for_each(|part| write(part, out));
    Ok(())
}

pub(super) fn read(
    place: &Place<'_>,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    check_layer(wanted.layer, &[place.stem()])?;
    // From a server, or in a ZIP file, each of them takes some time.
    let open = |i: usize| match i {
        0 => place.open(cancel).map(Some),
        _ => {
            let suffix = ["shx", "dbf", "cpg", "prj"][i - 1];
            let input = place.open_next(suffix, cancel);
            input.with_context(|| format!("the .{suffix} file"))
        }
    };
    let mut files = parallel::map_indexed(5, 5, cancel, open)?.into_iter();
    let mut next = || files.next().flatten();
    let shapes = next().context("there is no .shp file")?;
    let (index, table, encoding, crs) = (next(), next(), next(), next());
    let text = |input: Input| -> Result<String> {
        let bytes = input.read(0, input.len().min(1 << 20) as usize)?;
        Ok(Encoding::Unnamed
            .decode(&bytes, false)?
            .trim_matches('\u{feff}')
            .trim()
            .into())
    };
    let crs = crs.map(text).transpose()?.filter(|crs| !crs.is_empty());
    if crs.as_ref().is_some_and(|crs| !crs.contains('[')) {
        bail!(unsupported(
            "the .prj file does not describe the CRS as WKT"
        ));
    }
    let crs = crs.and_then(|crs| described_name(&crs, true));
    // This is how to tell GDAL that a file is wrong about it.
    let encoding = match env::var("SHAPE_ENCODING")
        .ok()
        .filter(|name| !name.is_empty())
    {
        Some(name) => Some(name),
        None => encoding.map(text).transpose()?,
    };
    let encoding = encoding.map(|name| Encoding::named(&name));
    let table = table.map(|input| Table::open(input, encoding));
    let table = table.transpose().context("the .dbf file")?;

    let records = find_records(&shapes, index.as_ref(), cancel)?;
    let all = table.iter().flat_map(|table| &table.fields);
    let all: Vec<&Field> = all.collect();
    let known = || {
        all.iter()
            .map(|field| field.name.clone())
            .collect::<Vec<_>>()
    };
    let names = wanted.include.names(|| Ok(known()))?;
    let places = places_of(all.iter().map(|field| &field.name[..]));
    check_columns(&names, |name| places.contains_key(name), known)?;
    let fields = names.iter().filter_map(|name| places.get(&name[..]));
    let fields: Vec<&Field> = fields.map(|at| all[*at]).collect();
    fields.iter().try_for_each(|field| field.check())?;
    let rows = table.as_ref().map_or(0, |table| table.rows);
    ensure!(
        fields.is_empty() || rows == records.len() as u64,
        "there are {} outlines, but {rows} rows in the .dbf file",
        records.len()
    );
    let groups = groups(&records);
    let all_bytes = AtomicU64::new(0);
    let table_bytes = table.as_ref().map_or(0, Table::bytes);
    let growth = Growth::of(shapes.len() + table_bytes);
    let read = |group: usize| {
        let group = groups[group].clone();
        let mut part = Part::new(fields.len());
        let mut nearby = Nearby::new(&shapes);
        let count = rows
            .min(group.end as u64)
            .saturating_sub(group.start as u64) as usize;
        let table = table.as_ref().filter(|_| count > 0);
        let rows = table.map(|table| table.read(group.start as u64, count));
        let rows = rows.transpose().context("the .dbf file")?;
        for i in group.clone() {
            let row = i - group.start;
            if let Some(rows) = rows.as_ref().filter(|_| row < count) {
                if rows.is_deleted(row) {
                    continue;
                }
                let values = rows.read(row, &fields, &mut part.columns);
                values.with_context(|| format!("zone {i}"))?;
            }
            let mut write = |out: &mut Vec<u8>| {
                let from = records[i].from;
                if from == 0 {
                    return Ok(());
                }
                let bytes = 2 * u64::from(Bytes(nearby.read(from, 8)?).u32_be(4)?);
                let before = all_bytes.fetch_add(bytes, Ordering::Relaxed);
                // Otherwise a small file could fill the memory.
                ensure!(before + bytes <= shapes.len(), "it overlaps with others");
                let record = Bytes(nearby.read(from + 8, usize::try_from(bytes)?)?);
                let write =
                    |have_heights, out: &mut _| write_wkb(record, have_heights, out, cancel);
                wanted.form.write(out, write)
            };
            (part.outlines.push(&mut write)).with_context(|| format!("zone {i}"))?;
            part.count(&growth)?;
        }
        Ok(part)
    };
    let parts = parallel::map_indexed(threads, groups.len(), cancel, read)?;
    shapes.check_unchanged()?;
    (table.as_ref()).map_or(Ok(()), |table| table.check_unchanged())?;
    let dates = fields.iter().filter(|field| field.has_dates());
    Ok(Features {
        crs,
        times: dates
            .map(|field| (field.name.clone(), Time::Date))
            .collect(),
        ..Features::from_parts(names, parts)
    })
}
