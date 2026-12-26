//! Columns that consist of others, such as lists and structures, as JSON.
use super::{
    super::{Growth, Piece, write_json},
    footer::{Field, Form},
    pages::{Content, count, flush},
};
use anyhow::{Context, Result, bail, ensure};
use std::ops::Range;

/// Rows that are put together in one piece of work.
pub(super) const ROWS: usize = 4096;

/// A place in the values of a column in a group of rows.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cursor<'a> {
    pages: &'a [Content],
    /// How many values of the first page are behind it.
    at: usize,
}

impl<'a> Cursor<'a> {
    /// Where every [`ROWS`]th row begins, and how many rows there are.
    pub fn starts(pages: &'a [Content]) -> Result<(Vec<Self>, usize)> {
        let (mut starts, mut rows) = (Vec::new(), 0);
        for (page, content) in pages.iter().enumerate() {
            let pages = &pages[page..];
            for at in 0..content.values.ends.len() {
                if content.repeated.get(at).is_none_or(|level| *level == 0) {
                    if rows % ROWS == 0 {
                        starts.push(Self { pages, at });
                    }
                    rows += 1;
                }
                ensure!(
                    rows > 0,
                    "the file is damaged: a column begins within a list"
                );
            }
        }
        Ok((starts, rows))
    }

    /// The page with the next value, if there is one.
    fn page(&mut self) -> Option<&'a Content> {
        while let [first, rest @ ..] = self.pages {
            if self.at < first.values.ends.len() {
                return Some(first);
            }
            (self.pages, self.at) = (rest, 0);
        }
        None
    }

    /// Whether this cursor now stands at `expected` (or at the end if `None`).
    fn is_at(&mut self, expected: Option<Self>) -> bool {
        let _ = self.page();
        match expected {
            Some(mut other) => {
                let _ = other.page();
                self.pages.len() == other.pages.len() && self.at == other.at
            }
            None => self.pages.is_empty(),
        }
    }

    /// How much of what it is in is there for the next value.
    pub fn defined(&mut self) -> Result<u8> {
        let page = self.page();
        let page = page.context("the file is damaged: a column ends too early")?;
        Ok(page.defined.get(self.at).copied().unwrap_or(0))
    }

    /// In which list the next value begins a new item, or 0 if it is in the next row.
    pub fn repeated(&mut self) -> u8 {
        let page = self.page();
        let level = page.and_then(|page| page.repeated.get(self.at));
        level.copied().unwrap_or(0)
    }

    /// Go to the next value, and return this one. It is empty if it is missing.
    pub fn next(&mut self) -> Result<&'a [u8]> {
        let page = self.page();
        let page = page.context("the file is damaged: a column ends too early")?;
        self.at += 1;
        page.values.get(self.at - 1).context("there is a value")
    }
}

/// Write [`ROWS`] rows, or as many as there are, given a function that writes one.
pub(super) fn write_rows<'a>(
    mut columns: Vec<Cursor<'a>>,
    ends: &[Option<Cursor<'a>>],
    rows: usize,
    growth: &Growth,
    mut write: impl FnMut(&mut [Cursor<'a>], &mut Vec<u8>) -> Result<()>,
) -> Result<Piece> {
    let (mut piece, mut counted) = (Piece::default(), 0);
    growth.add(8 * rows as u64)?;
    for _ in 0..rows {
        piece.push(|out| write(&mut columns, out))?;
        ensure!(
            columns.iter_mut().all(|column| column.repeated() == 0),
            "the file is damaged: lists that belong together have different lengths"
        );
        count(&piece, &mut counted, growth)?;
    }
    ensure!(
        columns
            .iter_mut()
            .zip(ends)
            .all(|(column, end)| column.is_at(*end)),
        "the file is damaged: lists that belong together have different lengths"
    );
    flush(&piece, &mut counted, growth)?;
    piece.bytes.shrink_to_fit();
    Ok(piece)
}

/// Leave out what belongs to something that is not there.
pub(super) fn skip(columns: &mut [Cursor<'_>]) -> Result<()> {
    columns
        .iter_mut()
        .try_for_each(|column| column.next().map(drop))
}

/// A column, or a part of one.
#[derive(Debug)]
pub(super) struct Node {
    /// Its name, and what follows it in JSON.
    key: Vec<u8>,
    /// The definition level from which on it is there.
    defined: u8,
    /// Which of the columns with values belong to it.
    columns: Range<usize>,
    kind: Kind,
}

#[derive(Debug)]
enum Kind {
    Value,
    Struct(Vec<Node>),
    List(Items),
    /// The items are structures with a key and a value.
    Map(Items),
}

#[derive(Debug)]
struct Items {
    /// The definition level from which on there is one.
    defined: u8,
    /// The repetition level of all but the first.
    repeated: u8,
    item: Box<Node>,
}

impl Node {
    /// The columns with values are numbered from `first` on.
    pub fn new(field: &Field, first: usize) -> Result<Self> {
        let once = Self::once(field, first)?;
        let Some(repeated) = field.repeated else {
            return Ok(once);
        };
        // A list with nothing around it.
        Ok(Self {
            key: once.key.clone(),
            defined: field.defined - 1,
            columns: once.columns.clone(),
            kind: Kind::List(Items {
                defined: field.defined,
                repeated,
                item: once.into(),
            }),
        })
    }

    /// The same for one item, if the field is repeated.
    fn once(field: &Field, first: usize) -> Result<Self> {
        let mut key = Vec::new();
        write_json(&field.name, &mut key)?;
        key.push(b':');
        let items = |repeated: &Field, item: Self| Items {
            defined: repeated.defined,
            repeated: repeated.repeated.unwrap_or(1),
            item: item.into(),
        };
        let mut end = first;
        let kind = match &field.form {
            Form::Leaf(_) => {
                end += 1;
                Kind::Value
            }
            Form::Struct(members) => {
                let mut nodes = Vec::new();
                for member in members {
                    let node = Self::new(member, end)?;
                    end = node.columns.end;
                    nodes.push(node);
                }
                Kind::Struct(nodes)
            }
            Form::List(repeated) => {
                // Some old files have no structure around an item, which is only there so that
                // the item can be missing.
                let is_old = |name: &str| {
                    name == "array" || name.strip_suffix("_tuple") == Some(&field.name)
                };
                let item = match &repeated.form {
                    Form::Struct(members) if !is_old(&repeated.name) && members.len() == 1 => {
                        Self::new(&members[0], first)?
                    }
                    _ => Self::once(repeated, first)?,
                };
                end = item.columns.end;
                Kind::List(items(repeated, item))
            }
            Form::Map(repeated) => {
                let item = Self::once(repeated, first)?;
                end = item.columns.end;
                match &item.kind {
                    Kind::Struct(members) if members.len() == 2 => Kind::Map(items(repeated, item)),
                    _ => Kind::List(items(repeated, item)),
                }
            }
        };
        ensure!(end > first, "it has a structure with nothing in it");
        Ok(Self {
            key,
            defined: field.defined,
            columns: first..end,
            kind,
        })
    }

    /// Write what a row has of a column, or nothing if it is missing.
    pub fn write_row(&self, columns: &mut [Cursor<'_>], out: &mut Vec<u8>) -> Result<()> {
        let start = out.len();
        self.write(columns, out)?;
        if &out[start..] == b"null" {
            out.truncate(start);
        }
        Ok(())
    }

    fn write(&self, columns: &mut [Cursor<'_>], out: &mut Vec<u8>) -> Result<()> {
        let first = self.columns.start;
        let defined = columns[first].defined()?;
        if defined < self.defined {
            out.extend(b"null");
            return skip(&mut columns[self.columns.clone()]);
        }
        let mut write_items =
            |items: &Items, out: &mut Vec<u8>, write: fn(&Self, &mut _, &mut _) -> _| {
                if defined < items.defined {
                    return skip(&mut columns[self.columns.clone()]);
                }
                loop {
                    write(&items.item, columns, out)?;
                    let next = columns[first].repeated();
                    ensure!(
                        columns[self.columns.clone()]
                            .iter_mut()
                            .all(|column| column.repeated() == next),
                        "the file is damaged: lists that belong together have different lengths"
                    );
                    if next != items.repeated {
                        return Ok(());
                    }
                    out.push(b',');
                }
            };
        match &self.kind {
            Kind::Value => {
                let value = columns[first].next()?;
                out.extend(if value.is_empty() { b"null" } else { value });
            }
            Kind::Struct(members) => {
                out.push(b'{');
                for (i, member) in members.iter().enumerate() {
                    if i > 0 {
                        out.push(b',');
                    }
                    out.extend(&member.key);
                    member.write(columns, out)?;
                }
                out.push(b'}');
            }
            Kind::List(items) => {
                out.push(b'[');
                write_items(items, out, Self::write)?;
                out.push(b']');
            }
            Kind::Map(items) => {
                out.push(b'{');
                write_items(items, out, Self::write_pair)?;
                out.push(b'}');
            }
        }
        Ok(())
    }

    /// Write an item of a map as a member of an object. Its name has to be a text.
    fn write_pair(&self, columns: &mut [Cursor<'_>], out: &mut Vec<u8>) -> Result<()> {
        let Kind::Struct(members) = &self.kind else {
            bail!("an item of a map has a key and a value");
        };
        let start = out.len();
        members[0].write(columns, out)?;
        if out.get(start) != Some(&b'"') {
            let key = String::from_utf8(out.split_off(start))?;
            write_json(key, out)?;
        }
        out.push(b':');
        members[1].write(columns, out)
    }
}
