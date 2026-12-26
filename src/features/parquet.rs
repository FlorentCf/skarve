//! Zones in Parquet files. See <https://geoparquet.org> and
//! <https://github.com/apache/parquet-format>.
//!
//! The end of a file says which columns it has, and where their values are. Rows that follow each
//! other are a group, in which the values of each column are in pages of their own. Only the
//! columns that are needed are read, by several threads at the same time.
mod footer;
mod nested;
mod outlines;
mod pages;
#[cfg(test)]
mod tests;
mod thrift;
mod values;

use super::{
    Features, Form, Growth, Items, JsonColumn, Piece, Time, Wanted, check_columns, check_layer,
    check_size,
    input::{Input, Partly, Place},
    refusal, unsupported,
};
use crate::parallel;
use anyhow::{Context, Result, bail, ensure};
use footer::{Field, Footer, Group, Leaf, Meaning};
use nested::{Cursor, Node, ROWS, write_rows};
use outlines::{Lists, Outlines};
use pages::{Content, Pages};
use std::{collections::HashMap, sync::atomic::AtomicBool};

/// How much of the end of a file is read before anybody knows how long its description is.
const END: usize = 1 << 18;
/// How many bytes of the file are read at once, unless a single group of rows has more.
const WINDOW: u64 = 256 << 20;

/// What becomes of values.
#[derive(Clone, Copy, Debug)]
enum Target {
    Json,
    /// They are outlines as WKB, which get this form.
    Outlines(Form),
    /// They are coordinates, which stay as they are.
    Coordinates,
}

impl Target {
    fn write(self, leaf: &Leaf, value: &[u8], out: &mut Vec<u8>) -> Result<()> {
        match self {
            Self::Json => values::write(leaf, value, out),
            Self::Outlines(form) => form.write(out, |_, out| Ok(out.extend(value))),
            Self::Coordinates => Ok(out.extend(value)),
        }
    }
}

/// How the rows of a column are made of its values.
#[derive(Debug)]
enum Way {
    /// Each of them is one.
    Same,
    Nested(Node),
    Lists(Lists, Form),
}

/// What to read, and how.
#[derive(Debug)]
struct Column {
    name: String,
    target: Target,
    way: Way,
    /// The columns with values that it consists of.
    leaves: Vec<Leaf>,
}

impl Column {
    fn outlines(outlines: &mut Outlines<'_>, form: Form) -> Self {
        let field = outlines.field;
        let mut leaves: Vec<Leaf> = field.leaves().into_iter().cloned().collect();
        let (target, way) = match outlines.lists.take() {
            None => (Target::Outlines(form), Way::Same),
            Some(lists) => {
                leaves = lists.coordinates(form != Form::Short);
                (Target::Coordinates, Way::Lists(lists, form))
            }
        };
        Self {
            name: field.name.clone(),
            target,
            way,
            leaves,
        }
    }

    fn property(name: &str, field: &Field) -> Result<Self> {
        let leaves: Vec<Leaf> = field.leaves().into_iter().cloned().collect();
        let is_plain = matches!(&field.form, footer::Form::Leaf(leaf) if leaf.most_repeated == 0);
        Ok(Self {
            way: match is_plain {
                true => Way::Same,
                false => Way::Nested(Node::new(field, 0)?),
            },
            name: name.to_owned(),
            target: Target::Json,
            leaves,
        })
    }

    /// Whether its values are dates or times.
    fn time(&self) -> Option<(String, Time)> {
        let kind = match (&self.way, &self.leaves[..]) {
            (Way::Same, [leaf]) => match leaf.meaning {
                Meaning::Date => Time::Date,
                Meaning::Moment(..) | Meaning::OldMoment => Time::DateTime,
                _ => return None,
            },
            _ => return None,
        };
        Some((self.name.clone(), kind))
    }
}

/// Find a column by its name, or a member of one by the names of both with a point in between.
fn find<'a>(fields: &'a [Field], name: &str) -> Option<&'a Field> {
    fields.iter().find(|field| field.name == name).or_else(|| {
        fields.iter().find_map(|field| {
            let rest = name.strip_prefix(&field.name[..])?.strip_prefix('.')?;
            match &field.form {
                footer::Form::Struct(members) if field.repeated.is_none() => find(members, rest),
                _ => None,
            }
        })
    })
}

/// Reads the description at the end of a file, given at least some of that end.
fn read_footer(file: &Partly, end: &[u8], growth: &Growth, cancel: &AtomicBool) -> Result<Footer> {
    let (rest, tail) = end
        .split_last_chunk::<8>()
        .context("it is not a Parquet file")?;
    let (length, mark) = tail.split_at(4);
    match mark {
        b"PAR1" => {}
        b"PARE" => bail!(unsupported("it is encrypted")),
        _ => bail!("it is not a Parquet file, or its end is missing"),
    }
    let length = u32::from_le_bytes(length.try_into()?) as usize;
    if let Some(start) = rest.len().checked_sub(length) {
        return Footer::read(&rest[start..], file.len(), growth);
    }
    let from = (file.len() - 8).checked_sub(length as u64);
    let from = from.context("the file is damaged: its description is longer than the file")?;
    growth.add(length as u64)?;
    file.with(&[(from, length as u64)], cancel, |input| {
        Footer::read(&input.read(from, length)?, file.len(), growth)
    })
}

pub(super) fn read(
    place: &Place<'_>,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let (file, end) = place.open_partly(END, cancel)?;
    read_file(&file, &end, wanted, threads, cancel)
}

/// Read a file, given at least some of its end.
fn read_file(
    file: &Partly,
    end: &[u8],
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let growth = Growth::of(file.len());
    let footer = read_footer(file, end, &growth, cancel)?;
    check_layer(wanted.layer, &[])?;
    let mut outlines = Outlines::find(&footer)?;
    let own = &outlines.field.name;
    let all = || {
        let is_own = |name: &String| name == own || Some(name) == outlines.boxes.as_ref();
        let names = footer.fields.iter().map(|field| field.name.clone());
        names.filter(|name| !is_own(name)).collect::<Vec<_>>()
    };
    let names = wanted.include.names(|| Ok(all()))?;
    let mut fields: HashMap<&str, Vec<&Field>> = HashMap::new();
    for field in &footer.fields {
        fields.entry(&field.name).or_default().push(field);
    }
    let field = |name: &str| match fields.get(name) {
        Some(fields) => Some(fields[0]).filter(|_| name != own),
        None => find(&footer.fields, name),
    };
    check_columns(&names, |name| field(name).is_some(), all)?;
    let is_twice = |name: &&String| fields.get(&name[..]).is_some_and(|fields| fields.len() > 1);
    if let Some(name) = names.iter().find(is_twice) {
        let reason = format!("the zones have several columns with the name {name}");
        bail!(refusal(reason));
    }
    let properties = names.iter().filter_map(|name| {
        let column = Column::property(name, field(name)?);
        Some(column.with_context(|| format!("the column {name}")))
    });
    let properties = properties.collect::<Result<Vec<_>>>()?;
    let mut columns = vec![Column::outlines(&mut outlines, wanted.form)];
    let times = properties.iter().filter_map(Column::time).collect();
    if wanted.values {
        columns.extend(properties);
    }

    let mut found: Vec<Vec<Piece>> = columns.iter().map(|_| Vec::new()).collect();
    // Where the values of a group of rows are.
    let places = |group: &Group| -> Vec<(u64, u64)> {
        let leaves = columns.iter().flat_map(|column| &column.leaves);
        let chunks = leaves.map(|leaf| &group.chunks[leaf.number]);
        chunks.map(|chunk| (chunk.from, chunk.bytes)).collect()
    };
    let bytes = |group: &Group| {
        places(group)
            .iter()
            .fold(0_u64, |sum, &(_, bytes)| sum.saturating_add(bytes))
    };
    let total = footer
        .groups
        .iter()
        .fold(0_u64, |sum, group| sum.saturating_add(bytes(group)));
    check_size(total)?;
    let mut groups = &footer.groups[..];
    while !groups.is_empty() {
        let mut so_far = 0_u64;
        let fits = |group: &&Group| {
            so_far = so_far.saturating_add(bytes(group));
            so_far <= WINDOW
        };
        let count = groups.iter().take_while(fits).count().max(1);
        let (some, rest) = groups.split_at(count);
        groups = rest;
        let places: Vec<_> = some.iter().flat_map(places).collect();
        let pieces = file.with(&places, cancel, |input| {
            let reading = Reading {
                input,
                groups: some,
                columns: &columns,
                growth: &growth,
                threads,
                cancel,
            };
            reading.read()
        })?;
        for (found, pieces) in found.iter_mut().zip(pieces) {
            found.extend(pieces);
        }
    }
    file.check_unchanged()?;
    let mut found = found.into_iter().map(Items::new);
    let mut next = || found.next().unwrap_or_default();
    Ok(Features {
        outlines: super::Outlines(next()),
        crs: outlines.crs,
        implied_crs: None,
        columns: names
            .into_iter()
            .map(|name| (name, JsonColumn(next())))
            .collect(),
        times,
        warnings: outlines.warnings,
    })
}

/// Reads some groups of rows.
struct Reading<'a> {
    input: &'a Input,
    groups: &'a [Group],
    columns: &'a [Column],
    growth: &'a Growth,
    threads: usize,
    cancel: &'a AtomicBool,
}

/// A column with values in a group of rows.
struct Part<'a> {
    column: &'a Column,
    leaf: &'a Leaf,
    group: &'a Group,
}

impl Part<'_> {
    fn name(&self) -> String {
        format!("the column {}", self.column.name)
    }
}

impl Reading<'_> {
    /// The rows of each column.
    fn read(&self) -> Result<Vec<Vec<Piece>>> {
        let mut parts = Vec::new();
        for column in self.columns {
            for group in self.groups {
                let part = |leaf| Part {
                    column,
                    leaf,
                    group,
                };
                parts.extend(column.leaves.iter().map(part));
            }
        }
        let mut contents = self.read_pages(&parts)?.into_iter();
        let mut parts = &parts[..];
        let mut found = Vec::new();
        for column in self.columns {
            let count = column.leaves.len() * self.groups.len();
            let (own, rest) = parts.split_at(count);
            parts = rest;
            let own: Vec<_> = own.iter().zip(contents.by_ref().take(count)).collect();
            let rows = match &column.way {
                Way::Same => self.same_rows(own),
                way => self.nested_rows(way, &own),
            };
            found.push(rows.with_context(|| format!("the column {}", column.name))?);
        }
        Ok(found)
    }

    /// The pages of each part.
    fn read_pages(&self, parts: &[Part<'_>]) -> Result<Vec<Vec<Content>>> {
        let Self {
            input,
            growth,
            threads,
            cancel,
            ..
        } = *self;
        let find = |i: usize| {
            let part = &parts[i];
            let find = || {
                let pages = Pages::find(input, &part.group.chunks[part.leaf.number], growth)?;
                let dictionary =
                    pages.read_dictionary(input, part.leaf, part.column.target, growth)?;
                anyhow::Ok((pages, dictionary))
            };
            find().with_context(|| part.name())
        };
        let found = parallel::map_indexed(threads, parts.len(), cancel, find)?;
        let numbers = |(i, (pages, _)): (usize, &(Pages, _))| {
            (0..pages.data.len()).map(move |page| (i, page))
        };
        let numbers: Vec<(usize, usize)> = found.iter().enumerate().flat_map(numbers).collect();
        let read = |buffer: &mut Vec<u8>, i: usize| {
            let (part, page) = numbers[i];
            let ((pages, dictionary), part) = (&found[part], &parts[part]);
            pages
                .read(
                    page,
                    input,
                    part.leaf,
                    dictionary.as_ref(),
                    part.column.target,
                    growth,
                    buffer,
                )
                .with_context(|| part.name())
        };
        let buffer = || Ok(Vec::new());
        let contents = parallel::map_with(threads, numbers.len(), cancel, buffer, read)?;
        let mut contents = contents.into_iter();
        let of_part = |(pages, _): &(Pages, _)| contents.by_ref().take(pages.data.len()).collect();
        Ok(found.iter().map(of_part).collect())
    }

    /// The rows of a column that has one value in each.
    fn same_rows(&self, parts: Vec<(&Part<'_>, Vec<Content>)>) -> Result<Vec<Piece>> {
        let mut pieces = Vec::new();
        for (part, contents) in parts {
            let rows = contents
                .iter()
                .map(|content| content.values.ends.len())
                .sum();
            check_rows(part.group, rows)?;
            pieces.extend(contents.into_iter().map(|content| content.values));
        }
        Ok(pieces)
    }

    /// The rows of a column that consists of several with values, or has lists.
    fn nested_rows(&self, way: &Way, parts: &[(&Part<'_>, Vec<Content>)]) -> Result<Vec<Piece>> {
        let starts = |i: usize| {
            let (part, contents) = &parts[i];
            let (starts, rows) = Cursor::starts(contents)?;
            check_rows(part.group, rows)?;
            Ok(starts)
        };
        let starts = parallel::map_indexed(self.threads, parts.len(), self.cancel, starts)?;
        let leaves = parts[0].0.column.leaves.len();
        // Each piece of work begins at the same row of all columns with values.
        let mut pieces = Vec::new();
        for (parts, starts) in parts.chunks(leaves).zip(starts.chunks(leaves)) {
            let rows = parts[0].0.group.rows as usize;
            for i in 0..starts[0].len() {
                let columns: Vec<Cursor<'_>> = starts.iter().map(|starts| starts[i]).collect();
                let ends: Vec<Option<Cursor<'_>>> = starts
                    .iter()
                    .map(|starts| starts.get(i + 1).copied())
                    .collect();
                pieces.push((columns, ends, ROWS.min(rows - i * ROWS)));
            }
        }
        parallel::map_indexed(self.threads, pieces.len(), self.cancel, |i| {
            let (columns, ends, rows) = &pieces[i];
            write_rows(
                columns.clone(),
                ends,
                *rows,
                self.growth,
                |columns, out| match way {
                    Way::Lists(lists, form) => {
                        form.write(out, |_, out| lists.write_row(columns, out))
                    }
                    Way::Nested(node) => node.write_row(columns, out),
                    Way::Same => bail!("this column has no lists"),
                },
            )
        })
    }
}

fn check_rows(group: &Group, rows: usize) -> Result<()> {
    ensure!(
        rows as u64 == group.rows,
        "the file is damaged: a column has {rows} rows instead of {}",
        group.rows
    );
    Ok(())
}
