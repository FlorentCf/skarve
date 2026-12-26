//! What a Parquet file says about itself at its end: its columns, and where they are.
use super::{
    super::{Growth, unsupported},
    thrift::{self, Value},
};
use anyhow::{Context, Result, ensure};
use std::collections::HashMap;

/// How deep lists and structures may be nested.
const MOST_DEPTH: u8 = 60;

#[derive(Debug, Default)]
pub(super) struct Footer {
    pub rows: u64,
    /// The columns of the table, some of which may consist of others.
    pub fields: Vec<Field>,
    pub groups: Vec<Group>,
    /// What programs have noted, by name.
    pub notes: HashMap<String, String>,
}

/// Some rows that follow each other.
#[derive(Debug, Default)]
pub(super) struct Group {
    pub rows: u64,
    /// The values of these rows in each of the `leaves`.
    pub chunks: Vec<Chunk>,
}

/// The values of a column in a group of rows.
#[derive(Clone, Debug, Default)]
pub(super) struct Chunk {
    /// How they are compressed.
    pub codec: i64,
    /// How many there are, with those that are missing.
    pub values: u64,
    /// Where they are in the file.
    pub from: u64,
    pub bytes: u64,
}

/// A column, or a part of one.
#[derive(Clone, Debug)]
pub(super) struct Field {
    pub name: String,
    /// The definition level from which on it is there.
    pub defined: u8,
    /// If it can be there several times: the repetition level of all but the first.
    pub repeated: Option<u8>,
    pub form: Form,
}

#[derive(Clone, Debug)]
pub(super) enum Form {
    Leaf(Leaf),
    Struct(Vec<Field>),
    /// The member can be there several times. It may have the item as its only member.
    List(Box<Field>),
    /// The same, with a key and a value.
    Map(Box<Field>),
}

/// A column with values.
#[derive(Clone, Debug)]
pub(super) struct Leaf {
    /// Its place among all of them.
    pub number: usize,
    pub physical: Physical,
    pub meaning: Meaning,
    /// The highest definition and repetition level.
    pub most_defined: u8,
    pub most_repeated: u8,
}

/// How values are stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Physical {
    /// One bit.
    Flag,
    /// A number with so many bytes, the least important first.
    Number(usize),
    /// So many bytes.
    Fixed(usize),
    /// Any number of bytes.
    Bytes,
}

/// What values mean.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Meaning {
    Flag,
    Signed,
    Unsigned,
    Float,
    /// A whole number, and how many of its digits are behind the point.
    Decimal(u32),
    Text,
    Json,
    /// Days since 1970.
    Date,
    /// The time of a day, and its unit.
    Time(Unit),
    /// Time since 1970, and whether it is that of UTC.
    Moment(Unit, bool),
    /// Nanoseconds of a day, and the number of the day.
    OldMoment,
    Uuid,
    /// An outline as WKB, and what is said about its CRS.
    Outline(Option<String>, Edges),
    /// Anything else.
    Bytes,
}

/// What is between two corners of an outline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Edges {
    /// Straight lines on the map.
    #[default]
    Planar,
    /// The shortest way on the globe.
    Spherical,
}

/// Parts of a second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unit {
    Millis,
    Micros,
    Nanos,
}

/// An entry in the list of columns.
#[derive(Default)]
struct Element {
    name: String,
    physical: Option<i64>,
    length: usize,
    repetition: i64,
    children: u64,
    converted: Option<i64>,
    scale: u32,
    logical: Option<Logical>,
}

/// The newer way to say what values mean.
enum Logical {
    List,
    Map,
    /// If the older way says the same.
    Known,
    Is(Meaning),
}

impl Leaf {
    pub fn is_double(&self) -> bool {
        self.physical == Physical::Number(8) && self.meaning == Meaning::Float
    }
}

impl Footer {
    /// Read the description of a file that has so many bytes.
    pub fn read(bytes: &[u8], file: u64, growth: &Growth) -> Result<Self> {
        let mut footer = Self::default();
        let mut elements = Vec::new();
        thrift::read(bytes, |number, value| match number {
            2 => value.items(|value| {
                growth.add(size_of::<Element>() as u64)?;
                elements.push(Element::read(value)?);
                Ok(())
            }),
            3 => {
                footer.rows = value.count()?;
                Ok(())
            }
            4 => value.items(|value| {
                let group = Group::read(value, growth)?;
                growth.add(size_of::<Group>() as u64)?;
                footer.groups.push(group);
                Ok(())
            }),
            5 => value.items(|value| {
                let (mut key, mut note) = (String::new(), String::new());
                value.members(|number, value| {
                    match number {
                        1 => key = value.text()?.to_owned(),
                        2 => note = value.text()?.to_owned(),
                        _ => value.skip()?,
                    }
                    Ok(())
                })?;
                growth.add((size_of::<(String, String)>() + key.len() + note.len()) as u64)?;
                footer.notes.insert(key, note);
                Ok(())
            }),
            8 => Err(unsupported("it is encrypted")),
            _ => value.skip(),
        })?;
        let mut elements = elements.into_iter();
        let root = elements
            .next()
            .context("the file is damaged: it has no columns")?;
        let mut leaves = 0;
        for _ in 0..root.children {
            let field = Field::read(&mut elements, 0, 0, 0, &mut leaves)?;
            footer.fields.push(field);
        }
        let is_whole = |group: &Group| group.chunks.len() == leaves;
        ensure!(
            footer.groups.iter().all(is_whole),
            "the file is damaged: a group of rows does not have all columns"
        );
        let (mut rows, mut bytes) = (0_u64, 0_u64);
        for group in &footer.groups {
            rows = rows.saturating_add(group.rows);
            for chunk in &group.chunks {
                bytes = bytes.saturating_add(chunk.bytes);
            }
        }
        // Otherwise, a small file could take very long.
        ensure!(bytes <= file, "the file is damaged: its columns overlap");
        ensure!(
            rows == footer.rows,
            "the file is damaged: it has {rows} rows instead of {}",
            footer.rows
        );
        Ok(footer)
    }
}

impl Group {
    fn read(value: Value<'_, '_>, growth: &Growth) -> Result<Self> {
        let mut group = Self::default();
        value.members(|number, value| match number {
            1 => value.items(|value| {
                growth.add(size_of::<Chunk>() as u64)?;
                group.chunks.push(Chunk::read(value)?);
                Ok(())
            }),
            3 => {
                group.rows = value.count()?;
                Ok(())
            }
            _ => value.skip(),
        })?;
        Ok(group)
    }
}

impl Chunk {
    fn read(value: Value<'_, '_>) -> Result<Self> {
        let mut chunk = Self::default();
        let mut dictionary = 0;
        let mut is_known = false;
        value.members(|number, value| {
            match number {
                1 => {
                    let path = value.text()?;
                    if !path.is_empty() {
                        return Err(unsupported("its columns are in other files"));
                    }
                }
                3 => {
                    is_known = true;
                    return value.members(|number, value| {
                        match number {
                            4 => chunk.codec = value.int()?,
                            5 => chunk.values = value.count()?,
                            7 => chunk.bytes = value.count()?,
                            9 => chunk.from = value.count()?,
                            11 => dictionary = value.count()?,
                            _ => value.skip()?,
                        }
                        Ok(())
                    });
                }
                8 | 9 => return Err(unsupported("it is encrypted")),
                _ => value.skip()?,
            }
            Ok(())
        })?;
        ensure!(
            is_known,
            "the file is damaged: a column says nothing about itself"
        );
        // Some writers say that it is at the start of the file if there is none.
        if dictionary > 0 {
            chunk.from = chunk.from.min(dictionary);
        }
        Ok(chunk)
    }
}

impl Element {
    fn read(value: Value<'_, '_>) -> Result<Self> {
        let mut element = Self::default();
        value.members(|number, value| {
            match number {
                1 => element.physical = Some(value.int()?),
                2 => element.length = usize::try_from(value.count()?)?,
                3 => element.repetition = value.int()?,
                4 => element.name = value.text()?.to_owned(),
                5 => element.children = value.count()?,
                6 => element.converted = Some(value.int()?),
                7 => element.scale = u32::try_from(value.count()?)?,
                10 => element.logical = Some(Logical::read(value)?),
                _ => value.skip()?,
            }
            Ok(())
        })?;
        Ok(element)
    }

    fn physical(&self) -> Result<Physical> {
        Ok(match self.physical.context("a column has no type")? {
            0 => Physical::Flag,
            1 | 4 => Physical::Number(4),
            2 | 5 => Physical::Number(8),
            3 => Physical::Fixed(12),
            6 => Physical::Bytes,
            7 => Physical::Fixed(self.length),
            other => {
                return Err(unsupported(format!(
                    "a column has the unknown type {other}"
                )));
            }
        })
    }

    fn meaning(&self) -> Meaning {
        if let Some(Logical::Is(meaning)) = &self.logical {
            return meaning.clone();
        }
        match (self.converted, self.physical) {
            (Some(0 | 4), _) => Meaning::Text,
            (Some(5), _) => Meaning::Decimal(self.scale),
            (Some(6), _) => Meaning::Date,
            (Some(7), _) => Meaning::Time(Unit::Millis),
            (Some(8), _) => Meaning::Time(Unit::Micros),
            (Some(9), _) => Meaning::Moment(Unit::Millis, true),
            (Some(10), _) => Meaning::Moment(Unit::Micros, true),
            (Some(11..=14), _) => Meaning::Unsigned,
            (Some(19), _) => Meaning::Json,
            (_, Some(0)) => Meaning::Flag,
            (_, Some(1 | 2)) => Meaning::Signed,
            (_, Some(3)) => Meaning::OldMoment,
            (_, Some(4 | 5)) => Meaning::Float,
            _ => Meaning::Bytes,
        }
    }
}

impl Logical {
    fn read(value: Value<'_, '_>) -> Result<Self> {
        let mut logical = Self::Known;
        value.members(|number, value| {
            logical = match number {
                1 | 4 => Self::Is(Meaning::Text),
                2 => Self::Map,
                3 => Self::List,
                5 => {
                    let mut scale = 0;
                    value.members(|number, value| {
                        match number {
                            1 => scale = u32::try_from(value.count()?)?,
                            _ => value.skip()?,
                        }
                        Ok(())
                    })?;
                    logical = Self::Is(Meaning::Decimal(scale));
                    return Ok(());
                }
                6 => Self::Is(Meaning::Date),
                7 | 8 => {
                    let (mut is_utc, mut unit) = (false, Unit::Millis);
                    value.members(|number, value| match number {
                        1 => {
                            is_utc = value.flag()?;
                            Ok(())
                        }
                        2 => value.members(|number, value| {
                            unit = match number {
                                1 => Unit::Millis,
                                2 => Unit::Micros,
                                _ => Unit::Nanos,
                            };
                            value.skip()
                        }),
                        _ => value.skip(),
                    })?;
                    logical = Self::Is(match number {
                        7 => Meaning::Time(unit),
                        _ => Meaning::Moment(unit, is_utc),
                    });
                    return Ok(());
                }
                10 => {
                    let mut is_signed = true;
                    value.members(|number, value| {
                        match number {
                            2 => is_signed = value.flag()?,
                            _ => value.skip()?,
                        }
                        Ok(())
                    })?;
                    logical = Self::Is(match is_signed {
                        true => Meaning::Signed,
                        false => Meaning::Unsigned,
                    });
                    return Ok(());
                }
                12 => Self::Is(Meaning::Json),
                14 => Self::Is(Meaning::Uuid),
                15 => Self::Is(Meaning::Float),
                17 | 18 => {
                    let mut crs = None;
                    let mut edges = match number {
                        17 => Edges::Planar,
                        _ => Edges::Spherical,
                    };
                    value.members(|number, value| {
                        match number {
                            1 => crs = Some(value.text()?.to_owned()),
                            2 => {
                                value.skip()?;
                                edges = Edges::Spherical;
                            }
                            _ => value.skip()?,
                        }
                        Ok(())
                    })?;
                    logical = Self::Is(Meaning::Outline(crs, edges));
                    return Ok(());
                }
                _ => Self::Known,
            };
            value.skip()
        })?;
        Ok(logical)
    }
}

impl Field {
    /// Read a column and those that it consists of.
    fn read(
        elements: &mut impl Iterator<Item = Element>,
        mut defined: u8,
        mut repeated: u8,
        depth: u8,
        leaves: &mut usize,
    ) -> Result<Self> {
        ensure!(depth < MOST_DEPTH, "its columns are nested too deeply");
        let element = elements
            .next()
            .context("the file is damaged: a column is missing")?;
        let is_repeated = element.repetition == 2;
        defined += u8::from(element.repetition != 0);
        repeated += u8::from(is_repeated);
        let form = if element.children == 0 && element.physical.is_some() {
            *leaves += 1;
            Form::Leaf(Leaf {
                number: *leaves - 1,
                physical: element.physical()?,
                meaning: element.meaning(),
                most_defined: defined,
                most_repeated: repeated,
            })
        } else {
            let mut members = Vec::new();
            for _ in 0..element.children {
                let member = Self::read(elements, defined, repeated, depth + 1, leaves)?;
                members.push(member);
            }
            let has_items = matches!(&members[..], [only] if only.repeated.is_some());
            let mut only = || Box::new(members.remove(0));
            match (&element.logical, element.converted) {
                (Some(Logical::Map), _) | (_, Some(1 | 2)) if has_items => Form::Map(only()),
                (Some(Logical::List), _) | (_, Some(3)) if has_items => Form::List(only()),
                _ => Form::Struct(members),
            }
        };
        Ok(Self {
            name: element.name,
            defined,
            repeated: is_repeated.then_some(repeated),
            form,
        })
    }

    /// All columns with values in it.
    pub fn leaves(&self) -> Vec<&Leaf> {
        match &self.form {
            Form::Leaf(leaf) => vec![leaf],
            Form::Struct(members) => members.iter().flat_map(Self::leaves).collect(),
            Form::List(member) | Form::Map(member) => member.leaves(),
        }
    }
}
