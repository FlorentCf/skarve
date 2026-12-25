//! Tables in SQLite files, as far as GeoPackage needs them. The format is described at
//! <https://www.sqlite.org/fileformat2.html>.
use super::{
    input::{Bytes, Input, Nearby},
    unsupported,
};
use crate::model::check_cancel;
use anyhow::{Context, Result, bail, ensure};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

/// How texts are stored.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Encoding {
    Utf8,
    Utf16Little,
    Utf16Big,
}

/// Changes that are in a file of their own (.gpkg-wal) until they move to the main file.
#[derive(Debug)]
struct Log {
    input: Input,
    /// Where the newest version of each page is.
    places: HashMap<u32, u64>,
}

#[derive(Debug)]
pub(super) struct Database {
    input: Input,
    log: Option<Log>,
    page_bytes: usize,
    /// Bytes of a page that can hold data.
    usable: usize,
    encoding: Encoding,
}

/// A column of a table.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Column {
    pub name: String,
    /// Its type in capital letters, such as `TEXT(20)`.
    pub kind: String,
    /// What rows have that are older than the column.
    default: Default,
}

/// The value of a column that a row does not have.
#[derive(Clone, Debug, PartialEq)]
enum Default {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    /// Something that would have to be calculated.
    Other,
}

#[derive(Clone, Debug)]
pub(super) struct Table {
    pub name: String,
    /// Where its rows are.
    root: u32,
    pub columns: Vec<Column>,
    /// Number of the column that holds the number of the row.
    pub key: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Value<'a> {
    Null,
    Integer(i64),
    Real(f64),
    Text(Cow<'a, str>),
    Blob(&'a [u8]),
}

impl Value<'_> {
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    pub fn integer(&self) -> Option<i64> {
        match self {
            Self::Integer(value) => Some(*value),
            _ => None,
        }
    }
}

/// The pages that hold the rows of a table.
pub(super) struct Leaves {
    pub numbers: Vec<u32>,
    /// Bytes of rows so far that are not on these pages. Together they cannot be more than the
    /// file has, unless it was made to fill the memory.
    elsewhere: AtomicU64,
}

/// Reads pages. Every thread needs its own.
pub(super) struct Pages<'a> {
    database: &'a Database,
    main: Nearby<'a>,
    log: Option<Nearby<'a>>,
}

impl Pages<'_> {
    fn read(&mut self, number: u32) -> Result<&[u8]> {
        let bytes = self.database.page_bytes;
        let at = u64::from(number.checked_sub(1).context("there is no page 0")?) * bytes as u64;
        let log = self.database.log.as_ref();
        let in_log = log.and_then(|log| log.places.get(&number)).copied();
        match (in_log, &mut self.log) {
            (Some(at), Some(log)) => log.read(at, bytes),
            _ => self.main.read(at, bytes),
        }
    }
}

/// A number of variable length at the beginning of some bytes, and what follows it.
fn number(bytes: &[u8]) -> Result<(i64, &[u8])> {
    let mut value = 0_u64;
    for (i, byte) in bytes.iter().enumerate().take(9) {
        if i == 8 {
            return Ok(((value << 8 | u64::from(*byte)) as i64, &bytes[9..]));
        }
        value = value << 7 | u64::from(byte & 0x7f);
        if byte & 0x80 == 0 {
            return Ok((value as i64, &bytes[i + 1..]));
        }
    }
    bail!("the file is damaged: a number ends too early")
}

/// Read which pages are in a log, as far as it was completed.
fn read_log(input: Input, page_bytes: usize, cancel: &AtomicBool) -> Result<Option<Log>> {
    if input.len() < 32 {
        return Ok(None);
    }
    let header = input.read(0, 32)?.into_owned();
    let header = Bytes(&header);
    let is_big = match header.u32_be(0)? {
        0x377f_0682 => false,
        0x377f_0683 => true,
        _ => return Ok(None),
    };
    let add = |sums: [u32; 2], bytes: &[u8]| {
        let word = |bytes: &[u8]| {
            let word = bytes.try_into().expect("four bytes");
            if is_big {
                u32::from_be_bytes(word)
            } else {
                u32::from_le_bytes(word)
            }
        };
        bytes.chunks_exact(8).fold(sums, |[a, b], pair| {
            let a = a.wrapping_add(word(&pair[..4])).wrapping_add(b);
            [a, b.wrapping_add(word(&pair[4..])).wrapping_add(a)]
        })
    };
    let mut sums = add([0, 0], &header.0[..24]);
    // A log that does not belong to this file, or was not begun completely, counts as empty.
    if sums != [header.u32_be(24)?, header.u32_be(28)?] || header.u32_be(8)? != page_bytes as u32 {
        return Ok(None);
    }
    let (mut places, mut new) = (HashMap::new(), Vec::new());
    {
        let mut nearby = Nearby::new(&input);
        let mut at = 32;
        let mut frames = 0usize;
        while at + 24 + page_bytes as u64 <= input.len() {
            if frames & 255 == 0 {
                check_cancel(cancel)?;
            }
            frames += 1;
            let frame = Bytes(nearby.read(at, 24 + page_bytes)?);
            sums = add(add(sums, &frame.0[..8]), &frame.0[24..]);
            let is_valid = frame.0[8..16] == header.0[16..24]
                && sums == [frame.u32_be(16)?, frame.u32_be(20)?];
            if !is_valid {
                break;
            }
            new.push((frame.u32_be(0)?, at + 24));
            // The last page of a transaction says how large the file is then.
            if frame.u32_be(4)? != 0 {
                places.extend(new.drain(..));
            }
            at += 24 + page_bytes as u64;
        }
    }
    Ok(Some(Log { input, places }))
}

impl Database {
    /// Open a file, given another one with changes that it does not have yet.
    pub fn open(input: Input, log: Option<Input>, cancel: &AtomicBool) -> Result<Self> {
        ensure!(input.len() >= 100, "it is not an SQLite file");
        let header = input.read(0, 100)?.into_owned();
        ensure!(
            header.starts_with(b"SQLite format 3\0"),
            "it is not an SQLite file"
        );
        let page_bytes = match Bytes(&header).u16_be(16)? {
            1 => 1 << 16,
            other => usize::from(other),
        };
        let usable = page_bytes.saturating_sub(usize::from(header[20]));
        ensure!(
            page_bytes.is_power_of_two() && page_bytes >= 512 && usable >= 480,
            "its pages have a size that is not possible"
        );
        // Without this mark, what is left of a log means nothing.
        let log = log.filter(|_| header[19] == 2);
        let log = log
            .map(|log| read_log(log, page_bytes, cancel))
            .transpose()?;
        let mut database = Self {
            input,
            log: log.flatten(),
            page_bytes,
            usable,
            encoding: Encoding::Utf8,
        };
        let first = database.pages().read(1)?.to_vec();
        database.encoding = match Bytes(&first).u32_be(56)? {
            0 | 1 => Encoding::Utf8,
            2 => Encoding::Utf16Little,
            3 => Encoding::Utf16Big,
            _ => bail!("its encoding is not possible"),
        };
        Ok(database)
    }

    pub fn pages(&self) -> Pages<'_> {
        Pages {
            database: self,
            main: Nearby::new(&self.input),
            log: self.log.as_ref().map(|log| Nearby::new(&log.input)),
        }
    }

    pub fn check_unchanged(&self) -> Result<()> {
        self.input.check_unchanged()?;
        let log = self.log.as_ref();
        log.map_or(Ok(()), |log| log.input.check_unchanged())
    }

    /// Find the pages that hold the rows of a table, in the order of the rows.
    pub fn leaves(&self, table: &Table, cancel: &AtomicBool) -> Result<Leaves> {
        let mut pages = self.pages();
        let mut level = vec![table.root];
        let mut known = HashSet::from([table.root]);
        // All leaves have the same distance from the root.
        while let Some(first) = level.first() {
            let page = pages.read(*first)?;
            let is_leaf = match page[if *first == 1 { 100 } else { 0 }] {
                5 => false,
                13 => true,
                2 | 10 => bail!(unsupported(format!(
                    "the table {} has no numbers for its rows",
                    table.name
                ))),
                _ => bail!("the file is damaged: page {first} is not part of a table"),
            };
            if is_leaf {
                break;
            }
            let mut next = Vec::new();
            for number in level {
                check_cancel(cancel)?;
                let page = pages.read(number)?;
                let start = if number == 1 { 100 } else { 0 };
                let page = Bytes(page);
                ensure!(
                    page.0[start] == 5,
                    "the file is damaged: page {number} is not part of a table"
                );
                let count = usize::from(page.u16_be(start + 3)?);
                let mut add = |number: u32| {
                    let is_new = known.insert(number);
                    ensure!(is_new, "the file is damaged: page {number} is used twice");
                    next.push(number);
                    Ok(())
                };
                for i in 0..count {
                    let cell = usize::from(page.u16_be(start + 12 + 2 * i)?);
                    add(page.u32_be(cell)?)?;
                }
                add(page.u32_be(start + 8)?)?;
            }
            level = next;
        }
        Ok(Leaves {
            numbers: level,
            elsewhere: AtomicU64::new(0),
        })
    }

    /// Call a function with the number and the content of each row on one of the pages.
    pub fn read_rows(
        &self,
        pages: &mut Pages<'_>,
        leaves: &Leaves,
        index: usize,
        cancel: &AtomicBool,
        mut each: impl FnMut(i64, &[u8]) -> Result<()>,
    ) -> Result<()> {
        let leaf = leaves.numbers[index];
        let page = pages.read(leaf)?.to_vec();
        let start = if leaf == 1 { 100 } else { 0 };
        let page = Bytes(&page);
        ensure!(
            page.0[start] == 13,
            "the file is damaged: page {leaf} has no rows"
        );
        let usable = &page.0[..self.usable];
        let mut joined = Vec::new();
        let mut local_bytes = 0usize;
        for i in 0..usize::from(page.u16_be(start + 3)?) {
            if i & 255 == 0 {
                check_cancel(cancel)?;
            }
            let cell = usize::from(page.u16_be(start + 8 + 2 * i)?);
            let cell = usable
                .get(cell..)
                .context("the file is damaged: a row lies outside")?;
            let (bytes, cell) = number(cell)?;
            let (row, cell) = number(cell)?;
            let bytes = usize::try_from(bytes).context("the file is damaged: a row has no size")?;
            let most = self.usable - 35;
            if bytes <= most {
                // Distinct local cells on a valid B-tree leaf page occupy disjoint byte ranges,
                // so their cumulative payload cannot exceed the usable page size.
                local_bytes = local_bytes
                    .checked_add(bytes)
                    .filter(|&sum| sum <= self.usable)
                    .with_context(|| format!("the file is damaged: rows on page {leaf} overlap"))?;
                each(row, Bytes(cell).part(0, bytes)?)?;
                continue;
            }
            // The rest of a long row is on pages of its own.
            let before = leaves.elsewhere.fetch_add(bytes as u64, Ordering::Relaxed);
            let is_possible = before.checked_add(bytes as u64);
            ensure!(
                is_possible.is_some_and(|bytes| bytes <= 2 * (self.input.len() + self.log_bytes())),
                "the file is damaged: its rows are longer than the file"
            );
            let least = (self.usable - 12) * 32 / 255 - 23;
            let here = least + (bytes - least) % (self.usable - 4);
            let here = if here <= most { here } else { least };
            local_bytes = local_bytes
                .checked_add(here)
                .filter(|&sum| sum <= self.usable)
                .with_context(|| format!("the file is damaged: rows on page {leaf} overlap"))?;
            joined.clear();
            joined.extend(Bytes(cell).part(0, here)?);
            let mut next = Bytes(cell).u32_be(here)?;
            let mut hops = 0usize;
            while joined.len() < bytes {
                if hops & 63 == 0 {
                    check_cancel(cancel)?;
                }
                hops += 1;
                let page = Bytes(pages.read(next)?);
                let more = (bytes - joined.len()).min(self.usable - 4);
                joined.extend(page.part(4, more)?);
                next = page.u32_be(0)?;
            }
            each(row, &joined)?;
        }
        Ok(())
    }

    fn log_bytes(&self) -> u64 {
        self.log.as_ref().map_or(0, |log| log.input.len())
    }

    /// The values of some columns of a row, given its number and its content.
    pub fn values<'a>(
        &self,
        table: &'a Table,
        columns: &[usize],
        row: i64,
        content: &'a [u8],
    ) -> Result<Vec<Value<'a>>> {
        let (header, rest) = number(content)?;
        let header = usize::try_from(header).ok().filter(|n| *n <= content.len());
        let header = header.context("the file is damaged: a row is shorter than its header")?;
        let mut kinds = (content.get(content.len() - rest.len()..header))
            .context("the file is damaged: a row is shorter than its header")?;
        let mut places = Vec::with_capacity(table.columns.len());
        let mut from = header;
        while !kinds.is_empty() {
            let (kind, rest) = number(kinds)?;
            kinds = rest;
            let bytes = match kind {
                0 | 8 | 9 => 0,
                1..=4 => kind as usize,
                5 => 6,
                6 | 7 => 8,
                12.. => usize::try_from((kind - 12) / 2).context("the file is damaged")?,
                _ => bail!("the file is damaged: a value has no type"),
            };
            places.push((kind, from, bytes));
            from = from.checked_add(bytes).context("the file is damaged")?;
        }
        let value = |column: &usize| -> Result<Value<'a>> {
            let Some((kind, from, bytes)) = places.get(*column).copied() else {
                return table.columns[*column].default.value();
            };
            let bytes = Bytes(content).part(from, bytes)?;
            Ok(match kind {
                0 if table.key == Some(*column) => Value::Integer(row),
                0 => Value::Null,
                7 => Value::Real(f64::from_be_bytes(bytes.try_into()?)),
                8 => Value::Integer(0),
                9 => Value::Integer(1),
                1..=6 => {
                    // The first bit of the first byte is the sign.
                    let start = i64::from(bytes[0] as i8);
                    let add = |value: i64, byte: &u8| value << 8 | i64::from(*byte);
                    Value::Integer(bytes[1..].iter().fold(start, add))
                }
                _ if kind % 2 == 0 => Value::Blob(bytes),
                _ => Value::Text(self.text(bytes)),
            })
        };
        columns.iter().map(value).collect()
    }

    fn text<'a>(&self, bytes: &'a [u8]) -> Cow<'a, str> {
        let read = match self.encoding {
            Encoding::Utf8 => return String::from_utf8_lossy(bytes),
            Encoding::Utf16Little => u16::from_le_bytes,
            Encoding::Utf16Big => u16::from_be_bytes,
        };
        let units = bytes.chunks_exact(2).map(|unit| read([unit[0], unit[1]]));
        let text = char::decode_utf16(units);
        text.map(|c| c.unwrap_or('\u{fffd}'))
            .collect::<String>()
            .into()
    }

    /// All rows of a small table, with the values of the columns that have these names. If the table
    /// does not have a column, all values are null.
    pub fn small(
        &self,
        table: &Table,
        names: &[&str],
        cancel: &AtomicBool,
        mut each: impl FnMut(&[Value<'_>]) -> Result<()>,
    ) -> Result<()> {
        let find = |name: &&str| {
            let is_it = |column: &Column| column.name.eq_ignore_ascii_case(name);
            table.columns.iter().position(is_it)
        };
        let places: Vec<Option<usize>> = names.iter().map(find).collect();
        let columns: Vec<usize> = places.iter().flatten().copied().collect();
        let mut pages = self.pages();
        let leaves = self.leaves(table, cancel)?;
        for i in 0..leaves.numbers.len() {
            check_cancel(cancel)?;
            self.read_rows(&mut pages, &leaves, i, cancel, |row, content| {
                let mut values = self.values(table, &columns, row, content)?.into_iter();
                let mut value = |place: &Option<usize>| match place {
                    Some(_) => values.next().unwrap_or(Value::Null),
                    None => Value::Null,
                };
                each(&places.iter().map(&mut value).collect::<Vec<_>>())
            })?;
        }
        Ok(())
    }

    /// The tables with some names. A view, which is made of others, is an error.
    pub fn tables(&self, wanted: &[&str], cancel: &AtomicBool) -> Result<Vec<Option<Table>>> {
        let schema = Table {
            name: "sqlite_schema".into(),
            root: 1,
            columns: ["type", "name", "tbl_name", "rootpage", "sql"]
                .map(|name| Column {
                    name: name.into(),
                    kind: String::new(),
                    default: Default::Null,
                })
                .to_vec(),
            key: None,
        };
        let mut found = vec![None; wanted.len()];
        self.small(
            &schema,
            &["type", "name", "rootpage", "sql"],
            cancel,
            |row| {
                let [kind, name, root, sql] = row else {
                    return Ok(());
                };
                let name = name.text().unwrap_or_default();
                let kind = kind.text().unwrap_or_default();
                let at = wanted
                    .iter()
                    .position(|other| other.eq_ignore_ascii_case(name));
                let Some(at) = at.filter(|_| ["table", "view"].contains(&kind)) else {
                    return Ok(());
                };
                if kind == "view" {
                    bail!(unsupported(format!("{name} is a view and not a table")));
                }
                let (columns, key) = read_definition(sql.text().unwrap_or_default())
                    .with_context(|| format!("cannot read how the table {name} was made"))?;
                found[at] = Some(Table {
                    name: name.to_owned(),
                    root: root.integer().and_then(|n| n.try_into().ok()).unwrap_or(0),
                    columns,
                    key,
                });
                Ok(())
            },
        )?;
        Ok(found)
    }
}

impl Default {
    fn value(&self) -> Result<Value<'_>> {
        Ok(match self {
            Self::Null => Value::Null,
            Self::Integer(value) => Value::Integer(*value),
            Self::Real(value) => Value::Real(*value),
            Self::Text(text) => Value::Text(text.into()),
            Self::Other => bail!(unsupported("a column was added whose value is calculated")),
        })
    }
}

/// A part of an SQL statement.
#[derive(Clone, Debug, PartialEq)]
enum Token {
    /// A keyword, a name or a number.
    Word(String),
    /// A name in quotes.
    Name(String),
    /// A text in single quotes.
    Text(String),
    Sign(char),
}

impl Token {
    fn is(&self, keyword: &str) -> bool {
        matches!(self, Self::Word(word) if word.eq_ignore_ascii_case(keyword))
    }
}

fn split(sql: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let mut rest = sql;
    while let Some(first) = rest.chars().next() {
        let after = &rest[first.len_utf8()..];
        if first.is_whitespace() {
            rest = after;
        } else if rest.starts_with("--") {
            rest = rest.split_once('\n').map_or("", |(_, rest)| rest);
        } else if rest.starts_with("/*") {
            rest = rest[2..].split_once("*/").map_or("", |(_, rest)| rest);
        } else if let Some(end) = match first {
            '"' | '`' | '\'' => Some(first),
            '[' => Some(']'),
            _ => None,
        } {
            let mut text = String::new();
            rest = after;
            loop {
                let (part, after) = rest.split_once(end).context("a quote does not end")?;
                text.push_str(part);
                rest = after;
                // Two of them mean one in the text.
                match rest.strip_prefix(end).filter(|_| end != ']') {
                    Some(after) => rest = after,
                    None => break,
                }
                text.push(end);
            }
            tokens.push(match end {
                '\'' => Token::Text(text),
                _ => Token::Name(text),
            });
        } else {
            let is_word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '$');
            let end = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
            let (word, after_word) = rest.split_at(end);
            (rest, _) = match word {
                "" => (after, tokens.push(Token::Sign(first))),
                _ => (after_word, tokens.push(Token::Word(word.to_owned()))),
            };
        }
    }
    Ok(tokens)
}

/// What can follow the type of a column.
const CONSTRAINTS: [&str; 11] = [
    "CONSTRAINT",
    "PRIMARY",
    "NOT",
    "NULL",
    "UNIQUE",
    "CHECK",
    "DEFAULT",
    "COLLATE",
    "REFERENCES",
    "GENERATED",
    "AS",
];

/// The columns of a table, and which of them is the number of the row, from the statement that has
/// made the table.
fn read_definition(sql: &str) -> Result<(Vec<Column>, Option<usize>)> {
    let tokens = split(sql)?;
    if tokens.iter().take(2).any(|token| token.is("VIRTUAL")) {
        bail!(unsupported("it is a virtual table"));
    }
    let start = tokens.iter().position(|token| *token == Token::Sign('('));
    let start = start.context("it has no columns")?;
    let mut parts: Vec<Vec<Token>> = vec![Vec::new()];
    let mut depth = 1;
    for token in &tokens[start + 1..] {
        match token {
            Token::Sign('(') => depth += 1,
            Token::Sign(')') => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            break;
        }
        match token {
            Token::Sign(',') if depth == 1 => parts.push(Vec::new()),
            _ => parts
                .last_mut()
                .context("there is a part")?
                .push(token.clone()),
        }
    }
    ensure!(depth == 0, "its columns do not end");
    let mut columns: Vec<Column> = Vec::new();
    let mut key = None;
    for part in parts {
        let Some((first, rest)) = part.split_first() else {
            continue;
        };
        let is_constraint = ["CONSTRAINT", "PRIMARY", "UNIQUE", "CHECK", "FOREIGN"];
        if is_constraint.iter().any(|word| first.is(word)) {
            // Such as PRIMARY KEY ("fid" AUTOINCREMENT).
            let at = part.iter().position(|token| token.is("PRIMARY"));
            let of = at.map_or(&[][..], |at| &part[at..]);
            if let [
                _,
                _,
                Token::Sign('('),
                Token::Word(name) | Token::Name(name),
                rest @ ..,
            ] = of
                && !rest.contains(&Token::Sign(','))
            {
                let is_it = |column: &Column| column.name.eq_ignore_ascii_case(name);
                key = columns
                    .iter()
                    .position(is_it)
                    .filter(|at| columns[*at].kind == "INTEGER");
            }
            continue;
        }
        let name = match first {
            Token::Word(name) | Token::Name(name) | Token::Text(name) => name.clone(),
            Token::Sign(sign) => bail!("there is a {sign} instead of a column"),
        };
        let is_end = |token: &Token| CONSTRAINTS.iter().any(|word| token.is(word));
        let end = rest.iter().position(is_end).unwrap_or(rest.len());
        let (kind, rest) = rest.split_at(end);
        // What is in parentheses, such as in a CHECK, does not matter.
        let mut depth = 0;
        let is_outside = |token: &&Token| {
            let before = depth;
            depth += match token {
                Token::Sign('(') => 1,
                Token::Sign(')') => -1,
                _ => 0,
            };
            before == 0
        };
        let rest: Vec<Token> = rest.iter().filter(is_outside).cloned().collect();
        let mut text = String::new();
        for token in kind {
            match token {
                Token::Sign(sign) => text.push(*sign),
                Token::Word(word) | Token::Name(word) | Token::Text(word) => {
                    let follows = text.ends_with(|c: char| c.is_alphanumeric());
                    text.push_str(if follows { " " } else { "" });
                    text.push_str(&word.to_uppercase());
                }
            }
        }
        if rest
            .iter()
            .any(|token| token.is("GENERATED") || token.is("AS"))
        {
            bail!(unsupported(format!(
                "the column {name} is calculated from others"
            )));
        }
        let has_key = rest
            .windows(2)
            .any(|pair| pair[0].is("PRIMARY") && pair[1].is("KEY"));
        // In descending order, the key is no longer the number of the row.
        let is_down = rest
            .windows(2)
            .any(|pair| pair[0].is("KEY") && pair[1].is("DESC"));
        if has_key && text == "INTEGER" && !is_down {
            key = Some(columns.len());
        }
        let default = rest.iter().position(|token| token.is("DEFAULT"));
        let default = default.map_or(Default::Null, |at| read_default(&rest[at + 1..]));
        columns.push(Column {
            name,
            kind: text,
            default,
        });
    }
    let ends_without = tokens.windows(2).rev().take(4);
    let mut ends_without = ends_without.filter(|pair| pair[0].is("WITHOUT") && pair[1].is("ROWID"));
    if ends_without.next().is_some() {
        bail!(unsupported("its rows have no numbers"));
    }
    Ok((columns, key))
}

fn read_default(tokens: &[Token]) -> Default {
    let (is_negative, tokens) = match tokens {
        [Token::Sign('-'), rest @ ..] => (true, rest),
        [Token::Sign('+'), rest @ ..] => (false, rest),
        _ => (false, tokens),
    };
    match tokens.first() {
        Some(Token::Text(text) | Token::Name(text)) => Default::Text(text.clone()),
        Some(word) if word.is("NULL") => Default::Null,
        Some(word) if word.is("TRUE") => Default::Integer(1),
        Some(word) if word.is("FALSE") => Default::Integer(0),
        Some(Token::Word(word)) => {
            let sign = if is_negative { "-" } else { "" };
            let text = format!("{sign}{word}");
            let whole = text.parse().map(Default::Integer);
            let number = whole.or_else(|_| text.parse().map(Default::Real));
            number.unwrap_or(Default::Other)
        }
        _ => Default::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_say_which_columns_there_are() {
        let read = |sql: &str| {
            let (columns, key) = read_definition(sql).unwrap();
            let columns = columns.into_iter().map(|c| (c.name, c.kind, c.default));
            (columns.collect::<Vec<_>>(), key)
        };
        let column = |name: &str, kind: &str, default| (name.to_owned(), kind.to_owned(), default);
        let sql = r#"CREATE TABLE "a ""table""" ( "fid" INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
            geom MULTIPOLYGON, -- a comment, with a comma
            [my name] TEXT(20) DEFAULT 'it''s, (a) text', `x` DOUBLE DEFAULT -1.5e3 /* , */,
            n mediumint not null default 7,
            "PRIMARY" unsigned big int(4, 2) CHECK (n > 0 AND CAST(x AS TEXT) <> 'default'),
            day DATETIME DEFAULT (strftime('%Y')), yes BOOLEAN DEFAULT TRUE, plain,
            CONSTRAINT c UNIQUE (n, x), CHECK (n < 8))"#;
        let expected = vec![
            column("fid", "INTEGER", Default::Null),
            column("geom", "MULTIPOLYGON", Default::Null),
            column(
                "my name",
                "TEXT(20)",
                Default::Text("it's, (a) text".into()),
            ),
            column("x", "DOUBLE", Default::Real(-1500.)),
            column("n", "MEDIUMINT", Default::Integer(7)),
            column("PRIMARY", "UNSIGNED BIG INT(4,2)", Default::Null),
            column("day", "DATETIME", Default::Other),
            column("yes", "BOOLEAN", Default::Integer(1)),
            column("plain", "", Default::Null),
        ];
        assert_eq!(read(sql), (expected, Some(0)));
        let key = |sql: &str| read(sql).1;
        assert_eq!(
            key("create table t(a text, id integer, primary key (ID))"),
            Some(1)
        );
        assert_eq!(key("create table t(a text, id int primary key)"), None);
        assert_eq!(
            key("create table t(a integer, id integer, primary key (a, id))"),
            None
        );
        assert_eq!(key("create table t(id integer primary key desc)"), None);
        for sql in [
            "create table t(id integer primary key) without rowid",
            "create virtual table t using rtree(a, b)",
            "create table t(a int, b int generated always as (a + 1))",
            "create table t(a int, b int as (a + 1) stored)",
        ] {
            let error = read_definition(sql).unwrap_err();
            assert!(error.is::<super::super::Unsupported>(), "{sql}: {error}");
        }
        for sql in [
            "",
            "create table t",
            "create table t(a, b",
            "create table t('a",
        ] {
            assert!(read_definition(sql).is_err(), "{sql}");
        }
    }

    #[test]
    fn numbers_have_up_to_nine_bytes() {
        let read = |bytes: &[u8]| number(bytes).map(|(value, rest)| (value, rest.len())).ok();
        assert_eq!(read(&[0x05, 1]), Some((5, 1)));
        assert_eq!(read(&[0x81, 0x00]), Some((128, 0)));
        assert_eq!(read(&[0xff; 9]), Some((-1, 0)));
        assert_eq!(read(&[0xff, 0xff, 0xff]), None);
        assert_eq!(read(&[]), None);
    }
}
