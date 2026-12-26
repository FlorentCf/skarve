//! The compact protocol of Thrift, in which a Parquet file describes itself.
use anyhow::{Context, Result, bail, ensure};
use std::str;

/// How deep the parts of a description may be nested. Those of Parquet need less than ten levels.
const MOST_DEPTH: u32 = 32;

const TRUE: u8 = 1;
const FALSE: u8 = 2;
const BYTE: u8 = 3;
const INT_16: u8 = 4;
const INT_64: u8 = 6;
const DOUBLE: u8 = 7;
const BINARY: u8 = 8;
const LIST: u8 = 9;
const SET: u8 = 10;
const MAP: u8 = 11;
const STRUCT: u8 = 12;
const UUID: u8 = 13;

/// Read the members of a structure, and return how many bytes it has. `read` gets the number and
/// the value of each of them.
pub(super) fn read<'a>(
    bytes: &'a [u8],
    read: impl FnMut(i16, Value<'_, 'a>) -> Result<()>,
) -> Result<usize> {
    let mut rest = Rest(bytes);
    let whole = Value {
        kind: STRUCT,
        in_list: false,
        depth: 0,
        rest: &mut rest,
    };
    whole.members(read)?;
    Ok(bytes.len() - rest.0.len())
}

/// The bytes that nobody has read.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rest<'a>(pub &'a [u8]);

impl<'a> Rest<'a> {
    #[inline]
    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let parts = self.0.split_at_checked(count);
        let (taken, rest) = parts.context("the file is damaged: something in it ends too early")?;
        self.0 = rest;
        Ok(taken)
    }

    pub fn byte(&mut self) -> Result<u8> {
        self.take(1).map(|byte| byte[0])
    }

    /// A length that is stored with 4 bytes, and as many bytes as it says.
    #[inline]
    pub fn take_long(&mut self) -> Result<&'a [u8]> {
        let bytes = self.take(4)?.try_into()?;
        self.take(u32::from_le_bytes(bytes) as usize)
    }

    /// A number with 7 bits in each byte.
    pub fn number(&mut self) -> Result<u64> {
        let mut number = 0;
        for shift in (0..64).step_by(7) {
            let byte = self.byte()?;
            ensure!(
                shift < 63 || byte <= 1,
                "the file is damaged: a number in it is too long"
            );
            number |= u64::from(byte & 127) << shift;
            if byte < 128 {
                return Ok(number);
            }
        }
        bail!("the file is damaged: a number in it is too long")
    }

    /// The same for numbers that can be negative.
    pub fn signed(&mut self) -> Result<i64> {
        let number = self.number()?;
        Ok((number >> 1) as i64 ^ -((number & 1) as i64))
    }

    /// How many items follow, if each of them has at least one byte.
    fn count(&self, count: u64) -> Result<usize> {
        let count = usize::try_from(count).ok();
        count
            .filter(|count| *count <= self.0.len())
            .context("the file is damaged: a list in it ends too early")
    }
}

/// A value that has to be read or left out before the next one.
#[must_use]
pub(super) struct Value<'r, 'a> {
    kind: u8,
    in_list: bool,
    depth: u32,
    rest: &'r mut Rest<'a>,
}

impl<'a> Value<'_, 'a> {
    pub fn int(self) -> Result<i64> {
        match self.kind {
            BYTE => Ok(i64::from(self.rest.byte()? as i8)),
            INT_16..=INT_64 => self.rest.signed(),
            _ => self.wrong(),
        }
    }

    /// A number that cannot be negative.
    pub fn count(self) -> Result<u64> {
        let number = self.int()?;
        let number = u64::try_from(number).ok();
        number.context("the file is damaged: a number in a description is negative")
    }

    pub fn flag(self) -> Result<bool> {
        match self.kind {
            TRUE | FALSE if self.in_list => Ok(self.rest.byte()? == TRUE),
            TRUE => Ok(true),
            FALSE => Ok(false),
            _ => self.wrong(),
        }
    }

    pub fn text(self) -> Result<&'a str> {
        if self.kind != BINARY {
            return self.wrong();
        }
        let count = self.rest.number()?;
        let count = self.rest.count(count)?;
        let text = str::from_utf8(self.rest.take(count)?).ok();
        text.context("the file is damaged: a text in its description is not UTF-8")
    }

    pub fn items(self, mut read: impl FnMut(Value<'_, 'a>) -> Result<()>) -> Result<()> {
        if !matches!(self.kind, LIST | SET) {
            return self.wrong();
        }
        let depth = self.deeper()?;
        let first = self.rest.byte()?;
        let count = match first >> 4 {
            15 => self.rest.number()?,
            count => u64::from(count),
        };
        for _ in 0..self.rest.count(count)? {
            read(Value {
                kind: first & 15,
                in_list: true,
                depth,
                rest: self.rest,
            })?;
        }
        Ok(())
    }

    pub fn members(self, mut read: impl FnMut(i16, Value<'_, 'a>) -> Result<()>) -> Result<()> {
        if self.kind != STRUCT {
            return self.wrong();
        }
        let depth = self.deeper()?;
        let mut number = 0_i16;
        loop {
            let first = self.rest.byte()?;
            if first == 0 {
                return Ok(());
            }
            number = match first >> 4 {
                0 => self.rest.signed()? as i16,
                more => number.wrapping_add(i16::from(more)),
            };
            let value = Value {
                kind: first & 15,
                in_list: false,
                depth,
                rest: self.rest,
            };
            read(number, value)?;
        }
    }

    pub fn skip(self) -> Result<()> {
        match self.kind {
            TRUE | FALSE => self.flag().map(drop),
            BYTE..=INT_64 => self.int().map(drop),
            DOUBLE => self.rest.take(8).map(drop),
            UUID => self.rest.take(16).map(drop),
            BINARY => {
                let count = self.rest.number()?;
                let count = self.rest.count(count)?;
                self.rest.take(count).map(drop)
            }
            LIST | SET => self.items(|value| value.skip()),
            STRUCT => self.members(|_, value| value.skip()),
            MAP => {
                let depth = self.deeper()?;
                let count = self.rest.number()?;
                let count = self.rest.count(count)?;
                let kinds = if count > 0 { self.rest.byte()? } else { 0 };
                for _ in 0..count {
                    for kind in [kinds >> 4, kinds & 15] {
                        let rest = &mut *self.rest;
                        let value = Value {
                            kind,
                            in_list: true,
                            depth,
                            rest,
                        };
                        value.skip()?;
                    }
                }
                Ok(())
            }
            _ => self.wrong(),
        }
    }

    fn deeper(&self) -> Result<u32> {
        ensure!(
            self.depth < MOST_DEPTH,
            "the file is damaged: its description is nested too deeply"
        );
        Ok(self.depth + 1)
    }

    fn wrong<T>(&self) -> Result<T> {
        bail!("the file is damaged: something in its description has the wrong type")
    }
}
