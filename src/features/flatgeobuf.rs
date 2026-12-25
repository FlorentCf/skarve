//! Zones in FlatGeobuf files. See <https://flatgeobuf.org/#specification>.
use super::{
    Features, Form, Growth, PIECE, Part, Time, Wanted, check_columns, check_layer, copy_json,
    input::{Bytes, Input},
    places_of, unsupported, write_hex, write_json,
};
use crate::{
    geotiff_crs::described_name, model::check_cancel, parallel, shape::MAX_COLLECTION_DEPTH,
};
use anyhow::{Context, Result, bail, ensure};
use std::{ops::Range, slice, str, sync::atomic::AtomicBool};

/// How much of the file is read at once, or one zone if it has more bytes.
const WINDOW: u64 = 64 << 20;

/// A table of a FlatBuffer, which is what the parts of the file are.
#[derive(Clone, Copy)]
struct Table<'a> {
    bytes: Bytes<'a>,
    at: usize,
    /// Where it says which fields it has, and where.
    fields: usize,
    fields_bytes: usize,
}

impl<'a> Table<'a> {
    fn new(bytes: Bytes<'a>, at: usize) -> Result<Self> {
        let fields = at as i64 - i64::from(bytes.u32(at)? as i32);
        let fields = usize::try_from(fields).context("the file is damaged")?;
        let fields_bytes = usize::from(bytes.u16(fields)?);
        Ok(Self {
            bytes,
            at,
            fields,
            fields_bytes,
        })
    }

    fn root(bytes: &'a [u8]) -> Result<Self> {
        let bytes = Bytes(bytes);
        Self::new(bytes, bytes.u32(0)? as usize)
    }

    /// Where a field is, if the table has it.
    fn field(&self, number: usize) -> Result<Option<usize>> {
        let at = 4 + 2 * number;
        if at + 2 > self.fields_bytes {
            return Ok(None);
        }
        let from = usize::from(self.bytes.u16(self.fields + at)?);
        Ok((from > 0).then_some(self.at + from))
    }

    /// Where something is that a field points to.
    fn target(&self, number: usize) -> Result<Option<usize>> {
        let Some(at) = self.field(number)? else {
            return Ok(None);
        };
        Ok(Some(at.saturating_add(self.bytes.u32(at)? as usize)))
    }

    fn byte(&self, number: usize) -> Result<u8> {
        let at = self.field(number)?;
        at.map_or(Ok(0), |at| Ok(self.bytes.part(at, 1)?[0]))
    }

    /// The bytes of a list with items of this size.
    fn list(&self, number: usize, size: usize) -> Result<Option<&'a [u8]>> {
        let Some(at) = self.target(number)? else {
            return Ok(None);
        };
        let bytes = (self.bytes.u32(at)? as usize).checked_mul(size);
        Ok(Some(self.bytes.part(
            at.saturating_add(4),
            bytes.context("the file is damaged")?,
        )?))
    }

    fn text(&self, number: usize) -> Result<Option<&'a str>> {
        let text = self.list(number, 1)?.map(str::from_utf8);
        Ok(text.transpose()?)
    }

    fn table(&self, number: usize) -> Result<Option<Self>> {
        let at = self.target(number)?;
        at.map(|at| Self::new(self.bytes, at)).transpose()
    }

    fn tables(&self, number: usize) -> Result<Vec<Self>> {
        let Some(list) = self.list(number, 4)? else {
            return Ok(Vec::new());
        };
        let from = self.target(number)?.context("there is a list")? + 4;
        let table = |i: usize| {
            let at = from + 4 * i;
            Self::new(self.bytes, at.saturating_add(self.bytes.u32(at)? as usize))
        };
        (0..list.len() / 4).map(table).collect()
    }
}

struct Column {
    name: String,
    kind: u8,
}

struct Header {
    /// What the layer is called.
    name: String,
    /// Kind of all outlines, or 0 if each says it itself.
    kind: u8,
    columns: Vec<Column>,
    crs: Option<String>,
    /// How many zones there are, or 0 if the file does not say it.
    count: u64,
    /// Where the zones begin.
    from: u64,
}

fn read_header(input: &Input) -> Result<Header> {
    let start = input.read(0, 12.min(input.len()) as usize)?;
    ensure!(
        start.len() == 12 && start.starts_with(b"fgb\x03fgb"),
        "it is not a FlatGeobuf file of version 3"
    );
    let bytes = Bytes(&start).u32(8)?;
    let content = input.read(12, bytes as usize)?;
    let header = Table::root(&content)?;
    let columns = header.tables(7)?;
    let mut left = content.len();
    let columns = columns.into_iter().map(|column| {
        let name = column.text(0)?.context("a column has no name")?;
        // Otherwise, many names could be the same bytes, so that a small file fills the memory.
        left =
            (left.checked_sub(name.len())).context("the file is damaged: its columns overlap")?;
        Ok(Column {
            name: name.to_owned(),
            kind: column.byte(1)?,
        })
    });
    let count = header.field(8)?.map(|at| header.bytes.u64(at));
    let node = header.field(9)?.map(|at| header.bytes.u16(at));
    let count = count.transpose()?.unwrap_or(0);
    let node = u64::from(node.transpose()?.unwrap_or(16));
    let mut from = 12 + u64::from(bytes);
    if count > 0 && node > 0 {
        // An index of where the zones lie, in levels. Each entry has 40 bytes.
        ensure!(node > 1, "its index is damaged");
        let most = input.len().saturating_sub(from) / 40;
        ensure!(count <= most, "the file ends too early");
        let (mut level, mut entries) = (count, count);
        while level > 1 || entries == count {
            level = level.div_ceil(node);
            entries += level;
            ensure!(entries <= most, "the file ends too early");
        }
        from += entries * 40;
    }
    Ok(Header {
        count,
        name: header.text(0)?.unwrap_or_default().to_owned(),
        kind: header.byte(2)?,
        columns: columns.collect::<Result<_>>()?,
        crs: header.table(10)?.map(read_crs).transpose()?.flatten(),
        from,
    })
}

fn read_crs(crs: Table<'_>) -> Result<Option<String>> {
    let authority = crs.text(0)?.filter(|name| !name.is_empty());
    let authority = authority.unwrap_or("EPSG").to_ascii_uppercase();
    let code = crs.field(1)?.map(|at| crs.bytes.u32(at)).transpose()?;
    let code = code.map(|code| code as i32).filter(|code| *code > 0);
    let code = code.map(|code| code.to_string());
    let code = match code {
        Some(code) => Some(code),
        None => crs
            .text(5)?
            .filter(|code| !code.is_empty())
            .map(str::to_owned),
    };
    Ok(match code {
        Some(code) => Some(format!("{authority}:{code}")),
        None => {
            (crs.text(4)?.filter(|wkt| !wkt.is_empty())).and_then(|wkt| described_name(wkt, false))
        }
    })
}

/// Append an outline to `out` as WKB, until that has more than `most` bytes. Several parts could
/// have the same points, so that a small file fills the memory.
fn write_wkb(
    outline: Table<'_>,
    kind: u8,
    have_heights: bool,
    depth: usize,
    most: usize,
    out: &mut Vec<u8>,
) -> Result<()> {
    ensure!(out.len() <= most, "the parts of an outline overlap");
    ensure!(
        depth <= MAX_COLLECTION_DEPTH,
        "too many nested geometry collections"
    );
    let kind = if kind == 0 { outline.byte(6)? } else { kind };
    let places = outline.list(1, 8)?.unwrap_or_default();
    let count = places.len() / 16;
    ensure!(
        places.len() % 16 == 0,
        "a point of an outline has only one coordinate"
    );
    let heights = outline.list(2, 8)?.filter(|_| have_heights);
    ensure!(
        heights.is_none_or(|heights| heights.len() == count * 8),
        "an outline does not have as many heights as points"
    );
    let begin = |kind: u8, out: &mut Vec<u8>| {
        out.push(1);
        let kind = u32::from(kind) + if heights.is_some() { 1000 } else { 0 };
        out.extend(kind.to_le_bytes());
    };
    let write = |points: Range<usize>, out: &mut Vec<u8>| {
        let some = &places[points.start * 16..points.end * 16];
        let Some(heights) = heights else {
            return out.extend(some);
        };
        let heights = &heights[points.start * 8..points.end * 8];
        for (place, height) in some.chunks_exact(16).zip(heights.chunks_exact(8)) {
            out.extend(place);
            out.extend(height);
        }
    };
    let add_count = |count: usize, out: &mut Vec<u8>| out.extend((count as u32).to_le_bytes());
    // Where each ring or line ends. Without this list, there is only one.
    let lists = || -> Result<Vec<Range<usize>>> {
        let ends = outline.list(0, 4)?.unwrap_or_default();
        let mut from = 0;
        let mut lists = Vec::with_capacity(1 + ends.len() / 4);
        for at in (0..ends.len()).step_by(4) {
            let end = Bytes(ends).u32(at)? as usize;
            ensure!(
                from <= end && end <= count,
                "the parts of an outline are not in order"
            );
            lists.push(from..end);
            from = end;
        }
        if lists.is_empty() && count > 0 {
            lists.push(0..count);
        }
        Ok(lists)
    };
    match kind {
        1 => {
            ensure!(count < 2, "a point has {count} places");
            begin(1, out);
            write(0..count, out);
            if count == 0 {
                // This is how WKB says that it has none.
                let dimensions = if heights.is_some() { 3 } else { 2 };
                out.extend([f64::NAN.to_le_bytes(); 3][..dimensions].as_flattened());
            }
        }
        2 => {
            begin(2, out);
            add_count(count, out);
            write(0..count, out);
        }
        3 => {
            let lists = lists()?;
            begin(3, out);
            add_count(lists.len(), out);
            for list in lists {
                add_count(list.len(), out);
                write(list, out);
            }
        }
        4 => {
            begin(4, out);
            add_count(count, out);
            for i in 0..count {
                begin(1, out);
                write(i..i + 1, out);
            }
        }
        5 => {
            let lists = lists()?;
            begin(5, out);
            add_count(lists.len(), out);
            for list in lists {
                begin(2, out);
                add_count(list.len(), out);
                write(list, out);
            }
        }
        6 | 7 => {
            let parts = outline.tables(7)?;
            // Each part says itself whether it has heights.
            out.push(1);
            let has_heights = have_heights
                && parts
                    .iter()
                    .any(|part| part.list(2, 8).is_ok_and(|list| list.is_some()));
            let kind_out = u32::from(kind) + if has_heights { 1000 } else { 0 };
            out.extend(kind_out.to_le_bytes());
            add_count(parts.len(), out);
            for part in parts {
                let kind = if kind == 6 { 3 } else { 0 };
                write_wkb(part, kind, have_heights, depth + 1, most, out)?;
            }
        }
        0 => bail!("an outline does not say what it is"),
        other => bail!(unsupported(format!("it has geometries of type {other}"))),
    }
    Ok(())
}

/// Put the types and bytes of the properties of a zone into `row`, at the places in `wanted`.
fn read_properties<'a>(
    mut bytes: Bytes<'a>,
    columns: &[Column],
    wanted: &[Option<usize>],
    row: &mut [Option<(u8, &'a [u8])>],
) -> Result<()> {
    while !bytes.0.is_empty() {
        let number = usize::from(bytes.u16(0)?);
        let column = columns
            .get(number)
            .context("a value belongs to no column")?;
        let (from, length) = match column.kind {
            0..=2 => (2, 1),
            3 | 4 => (2, 2),
            5 | 6 | 9 => (2, 4),
            7 | 8 | 10 => (2, 8),
            11..=14 => (6, bytes.u32(2)? as usize),
            other => bail!(unsupported(format!(
                "the column {} has the type {other}, which is not known here",
                column.name
            ))),
        };
        let value = bytes.part(from, length)?;
        if let Some(at) = wanted[number] {
            row[at] = Some((column.kind, value));
        }
        bytes = Bytes(&bytes.0[from + length..]);
    }
    Ok(())
}

/// Write a value as JSON, or nothing if it is missing.
fn write_value(kind: u8, value: &[u8], out: &mut Vec<u8>) -> Result<()> {
    let bytes = Bytes(value);
    match kind {
        0 => write_json(value[0] as i8, out),
        1 => write_json(value[0], out),
        2 => write_json(value[0] != 0, out),
        3 => write_json(bytes.u16(0)? as i16, out),
        4 => write_json(bytes.u16(0)?, out),
        5 => write_json(bytes.u32(0)? as i32, out),
        6 => write_json(bytes.u32(0)?, out),
        7 => write_json(bytes.u64(0)? as i64, out),
        8 => write_json(bytes.u64(0)?, out),
        // Such as 0.1 and not 0.10000000149011612.
        9 => match f32::from_bits(bytes.u32(0)?) {
            number if number.is_finite() => write_json(number, out),
            _ => Ok(()),
        },
        10 => match f64::from_bits(bytes.u64(0)?) {
            number if number.is_finite() => write_json(number, out),
            _ => Ok(()),
        },
        12 => copy_json(&String::from_utf8_lossy(value), out),
        14 => write_hex(value, out),
        _ => write_json(String::from_utf8_lossy(value), out),
    }
}

/// What to read of each zone.
struct Reader<'a> {
    header: &'a Header,
    /// Which property each column is, if it is wanted.
    places: Vec<Option<usize>>,
    form: Form,
}

impl Reader<'_> {
    /// Add a zone to `part`. The memory of `row` is used again for each of them.
    fn add<'a>(
        &self,
        zone: &'a [u8],
        row: &mut [Option<(u8, &'a [u8])>],
        part: &mut Part,
    ) -> Result<()> {
        let feature = Table::root(zone)?;
        if feature.field(2)?.is_some() {
            bail!(unsupported("its zones have columns of their own"));
        }
        if !row.is_empty() {
            row.fill(None);
            let properties = Bytes(feature.list(1, 1)?.unwrap_or_default());
            read_properties(properties, &self.header.columns, &self.places, row)?;
        }
        for (column, value) in part.columns.iter_mut().zip(row) {
            column.push(|out| match *value {
                Some((kind, value)) => write_value(kind, value, out),
                None => Ok(()),
            })?;
        }
        let Some(outline) = feature.table(0)? else {
            return part.outlines.push(|_| Ok(()));
        };
        let write = |have_heights, out: &mut Vec<u8>| {
            let most = out.len() + 64 + 2 * zone.len();
            write_wkb(outline, self.header.kind, have_heights, 0, most, out)
        };
        part.outlines.push(|out| self.form.write(out, write))
    }
}

pub(super) fn read(
    input: &Input,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let header = read_header(input)?;
    check_layer(wanted.layer, slice::from_ref(&header.name))?;
    let all = || {
        header
            .columns
            .iter()
            .map(|column| column.name.clone())
            .collect::<Vec<_>>()
    };
    let names = wanted.include.names(|| Ok(all()))?;
    let known = places_of(header.columns.iter().map(|column| &column.name[..]));
    check_columns(&names, |name| known.contains_key(name), all)?;
    let places = places_of(names.iter().map(|name| &name[..]));
    let place = |column: &Column| places.get(&column.name[..]).copied();
    let reader = Reader {
        header: &header,
        places: header.columns.iter().map(place).collect(),
        form: wanted.form,
    };
    let growth = Growth::of(input.len());
    let mut parts = Vec::new();
    let mut from = header.from;
    let mut before = 0;
    // What follows the last zone means nothing.
    let count = match header.count {
        0 => usize::MAX,
        count => usize::try_from(count)?,
    };
    while from < input.len() && before < count {
        check_cancel(cancel)?;
        // The zones in a part of the file. Each has its length in front of it.
        let mut window = input.read(from, WINDOW.min(input.len() - from) as usize)?;
        let mut zones: Vec<Range<usize>> = Vec::new();
        let mut at = 0;
        while at + 4 <= window.len() && zones.len() < count - before {
            let end = (at + 4).saturating_add(Bytes(&window).u32(at)? as usize);
            if end > window.len() {
                if !zones.is_empty() {
                    break;
                }
                window = input.read(from, end)?;
            }
            zones.push(at + 4..end);
            at = end;
        }
        ensure!(!zones.is_empty(), "the file ends too early");
        let read = |i: usize| {
            let mut part = Part::new(names.len());
            let mut row = vec![None; names.len()];
            for (at, zone) in zones.iter().enumerate().skip(i * PIECE).take(PIECE) {
                let added = reader.add(&window[zone.clone()], &mut row, &mut part);
                added.with_context(|| format!("zone {}", before + at))?;
                part.count(&growth)?;
            }
            Ok(part)
        };
        let pieces = zones.len().div_ceil(PIECE);
        parts.extend(parallel::map_indexed(threads, pieces, cancel, read)?);
        before += zones.len();
        from += at as u64;
    }
    ensure!(
        before as u64 >= header.count,
        "the file ends too early: it has {before} of its {} zones",
        header.count
    );
    input.check_unchanged()?;
    let times = header.columns.iter().zip(&reader.places);
    let times = times.filter(|(column, place)| column.kind == 13 && place.is_some());
    Ok(Features {
        times: times
            .map(|(column, _)| (column.name.clone(), Time::DateTime))
            .collect(),
        crs: header.crs,
        ..Features::from_parts(names, parts)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file without zones, whose header says that there are `zones` of them, and has the same
    /// column several times.
    fn file(zones: u64, columns: u32, name: &str) -> Vec<u8> {
        let mut header = Vec::new();
        let mut add = |bytes: &[u8]| header.extend(bytes);
        // First where the header itself is, and then where its members are: the columns (number 7)
        // after 4 bytes, and the number of zones after 8.
        add(&28_u32.to_le_bytes());
        for place in [22_u16, 16, 0, 0, 0, 0, 0, 0, 0, 4, 8, 0] {
            add(&place.to_le_bytes());
        }
        add(&24_i32.to_le_bytes());
        add(&12_u32.to_le_bytes());
        add(&zones.to_le_bytes());
        add(&columns.to_le_bytes());
        for i in 0..columns {
            add(&(4 * (columns - i)).to_le_bytes());
        }
        // The column, where its name is, and the name.
        add(&(-8_i32).to_le_bytes());
        add(&12_u32.to_le_bytes());
        for place in [6_u16, 8, 4, 0] {
            add(&place.to_le_bytes());
        }
        add(&(name.len() as u32).to_le_bytes());
        add(name.as_bytes());
        add(&[0]);
        let length = (header.len() as u32).to_le_bytes();
        [b"fgb\x03fgb\x00", &length[..], &header].concat()
    }

    fn header(file: Vec<u8>) -> Result<Header> {
        read_header(&Input::Bytes(file))
    }

    #[test]
    fn a_damaged_header_is_an_error() {
        let found = header(file(0, 1, "name")).unwrap();
        assert_eq!(found.columns.len(), 1);
        assert_eq!(found.columns[0].name, "name");
        let error = |file| header(file).err().unwrap().to_string();
        let long = "name".repeat(100);
        assert!(header(file(0, 1, &long)).is_ok());
        let overlap = "the file is damaged: its columns overlap";
        assert_eq!(error(file(0, 1000, &long)), overlap);
        // The index would have more entries than can be counted.
        for zones in [1, 1000, u64::MAX / 3, u64::MAX] {
            assert_eq!(error(file(zones, 1, "name")), "the file ends too early");
        }
    }
}
