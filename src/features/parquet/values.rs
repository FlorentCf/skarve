//! The values in the pages of a column, and how they are written as JSON.
use super::{
    super::{Growth, copy_json, unsupported, write_hex, write_json},
    footer::{Leaf, Meaning, Physical, Unit},
    thrift::Rest,
};
use crate::{blosc::join_bytes, calendar, packed_samples::half_to_float};
use anyhow::{Context, Result, bail, ensure};
use num_bigint::BigInt;
use std::{borrow::Cow, io::Write, vec::IntoIter};

/// How values can be stored one after the other.
pub(super) const PLAIN: i64 = 0;

/// The number with `width` bits, up to 64, that begins with the bit `at`. What is behind the end
/// counts as 0.
#[inline(always)]
fn bits(bytes: &[u8], at: u64, width: usize) -> u64 {
    let mut window = [0; 16];
    if let Ok(from) = usize::try_from(at / 8) {
        if let Some(all) = bytes.get(from..from + 16) {
            window.copy_from_slice(all);
        } else if let Some(rest) = bytes.get(from..) {
            window[..rest.len()].copy_from_slice(rest);
        }
    }
    let number = u128::from_le_bytes(window) >> (at % 8);
    number as u64 & u64::MAX.checked_shr(64 - width as u32).unwrap_or(0)
}

/// Read `count` small numbers. Those that follow each other are stored as one number if they are
/// the same, or otherwise with `width` bits each. `add` gets a number, and how often to add it.
pub(super) fn runs(
    mut rest: Rest<'_>,
    width: usize,
    count: usize,
    mut add: impl FnMut(u32, usize) -> Result<()>,
) -> Result<()> {
    ensure!(
        width <= 32,
        "the file is damaged: a number has too many bits"
    );
    if width == 0 {
        return add(0, count);
    }
    let mut left = count;
    while left > 0 {
        let head = rest.number()?;
        let times = usize::try_from(head >> 1)?;
        if head & 1 == 0 {
            let mut bytes = [0; 4];
            let size = width.div_ceil(8);
            bytes[..size].copy_from_slice(rest.take(size)?);
            let times = times.min(left);
            add(u32::from_le_bytes(bytes), times)?;
            left -= times;
            continue;
        }
        // Eight numbers each, of which the last ones may be too many.
        let times = times.saturating_mul(8).min(left);
        let whole = (head >> 1).saturating_mul(width as u64);
        let packed = rest.take(whole.min(rest.0.len() as u64) as usize)?;
        ensure!(
            (times as u64 * width as u64).div_ceil(8) <= packed.len() as u64,
            "the file is damaged: something in it ends too early"
        );
        for i in 0..times {
            add(bits(packed, (i as u64) * (width as u64), width) as u32, 1)?;
        }
        left -= times;
    }
    Ok(())
}

/// Read `count` levels, of which none is higher than `most`.
pub(super) fn levels(bytes: &[u8], most: u8, count: usize, growth: &Growth) -> Result<Vec<u8>> {
    let width = 8 - most.leading_zeros() as usize;
    growth.add(count as u64)?;
    let mut levels = Vec::with_capacity(count);
    runs(Rest(bytes), width, count, |level, times| {
        ensure!(
            level <= u32::from(most),
            "the file is damaged: a level is too high"
        );
        match times {
            1 => levels.push(level as u8),
            _ => levels.resize(levels.len() + times, level as u8),
        }
        Ok(())
    })?;
    Ok(levels)
}

/// Take `count` whole numbers that are stored as their differences.
fn differences(rest: &mut Rest<'_>, count: usize, growth: &Growth) -> Result<Vec<i64>> {
    let damaged = "the file is damaged: a list of differences is not possible";
    let block = usize::try_from(rest.number()?)?;
    let parts = usize::try_from(rest.number()?)?;
    let total = usize::try_from(rest.number()?)?;
    let first = rest.signed()?;
    ensure!(total == count, damaged);
    growth.add((count as u64).saturating_mul(size_of::<i64>() as u64))?;
    let mut values = Vec::with_capacity(count);
    if count == 0 {
        return Ok(values);
    }
    ensure!(
        parts > 0 && block > 0 && block % parts == 0 && block / parts % 8 == 0,
        damaged
    );
    let size = block / parts;
    values.push(first);
    let mut value = first;
    while values.len() < count {
        let smallest = rest.signed()?;
        for width in rest.take(parts)? {
            let left = count - values.len();
            if left == 0 {
                break;
            }
            let width = usize::from(*width);
            ensure!(width <= 64, damaged);
            let packed = rest.take((size / 8).checked_mul(width).context(damaged)?)?;
            for i in 0..size.min(left) {
                let more = bits(packed, (i as u64) * (width as u64), width) as i64;
                value = value.wrapping_add(smallest).wrapping_add(more);
                values.push(value);
            }
        }
    }
    Ok(values)
}

/// The values of a page.
pub(super) enum Values<'a> {
    /// Each has its length in front of it.
    Long(Rest<'a>),
    /// All have so many bytes.
    Same(usize, Cow<'a, [u8]>, usize),
    /// Their lengths, and all of them.
    Listed(IntoIter<i64>, Rest<'a>),
    /// Each begins with some bytes of the one before. This is how many, and how many follow.
    Alike(
        IntoIter<i64>,
        IntoIter<i64>,
        Rest<'a>,
        Vec<u8>,
        Option<usize>,
    ),
}

impl<'a> Values<'a> {
    /// For `count` values.
    pub fn new(
        encoding: i64,
        physical: Physical,
        bytes: &'a [u8],
        count: usize,
        growth: &Growth,
    ) -> Result<Self> {
        let mut rest = Rest(bytes);
        let whole = |size: usize| {
            let whole = size.checked_mul(count).and_then(|whole| bytes.get(..whole));
            whole.context("the file is damaged: a column has too few values")
        };
        let is_supported = matches!(
            (encoding, physical),
            (
                PLAIN,
                Physical::Bytes | Physical::Number(_) | Physical::Fixed(_) | Physical::Flag
            ) | (3, Physical::Flag)
                | (5, Physical::Number(_))
                | (6, Physical::Bytes)
                | (7, Physical::Bytes | Physical::Fixed(_))
                | (9, Physical::Number(1..) | Physical::Fixed(1..))
        );
        if !is_supported {
            bail!(unsupported(format!(
                "a column is stored in the way {encoding}, which is not known here"
            )));
        }
        // Valid all-null pages may have no value bytes at all.
        if count == 0 && bytes.is_empty() {
            return Ok(Self::Same(0, Cow::Borrowed(&[]), 0));
        }
        Ok(match (encoding, physical) {
            (PLAIN, Physical::Bytes) => Self::Long(rest),
            (PLAIN, Physical::Number(size) | Physical::Fixed(size)) => {
                Self::Same(size, whole(size)?.into(), 0)
            }
            (PLAIN, Physical::Flag) => {
                ensure!(
                    count.div_ceil(8) <= bytes.len(),
                    "the file is damaged: a column has too few values"
                );
                growth.add(count as u64)?;
                let flag = |i: usize| bytes[i / 8] >> (i % 8) & 1;
                Self::Same(1, (0..count).map(flag).collect(), 0)
            }
            (3, Physical::Flag) => {
                growth.add(count as u64)?;
                let mut flags = Vec::with_capacity(count);
                runs(Rest(rest.take_long()?), 1, count, |flag, times| {
                    flags.resize(flags.len() + times, flag as u8);
                    Ok(())
                })?;
                Self::Same(1, flags.into(), 0)
            }
            (5, Physical::Number(size)) => {
                let total = (count as u64).saturating_mul(size as u64);
                growth.add(total)?;
                let mut bytes = Vec::with_capacity(
                    count
                        .checked_mul(size)
                        .context("the file is damaged: a column has too many values")?,
                );
                for value in differences(&mut rest, count, growth)? {
                    bytes.extend(&value.to_le_bytes()[..size]);
                }
                Self::Same(size, bytes.into(), 0)
            }
            (6, Physical::Bytes) => {
                let lengths = differences(&mut rest, count, growth)?;
                Self::Listed(lengths.into_iter(), rest)
            }
            (7, Physical::Bytes | Physical::Fixed(_)) => {
                let fixed = match physical {
                    Physical::Fixed(size) => Some(size),
                    _ => None,
                };
                let shared = differences(&mut rest, count, growth)?.into_iter();
                let lengths = differences(&mut rest, count, growth)?.into_iter();
                Self::Alike(shared, lengths, rest, Vec::new(), fixed)
            }
            (9, Physical::Number(size) | Physical::Fixed(size)) if size > 0 => {
                let sorted = whole(size)?;
                growth.add(sorted.len() as u64)?;
                let mut joined = vec![0; sorted.len()];
                join_bytes(size, sorted, &mut joined);
                Self::Same(size, joined.into(), 0)
            }
            _ => unreachable!("checked above"),
        })
    }

    #[inline]
    pub fn next(&mut self) -> Result<&[u8]> {
        let few = "the file is damaged: a column has too few values";
        let length = |lengths: &mut IntoIter<i64>| -> Result<usize> {
            let length = usize::try_from(lengths.next().context(few)?).ok();
            length.context("the file is damaged: a length is negative")
        };
        match self {
            Self::Long(rest) => rest.take_long(),
            Self::Same(size, values, from) => {
                let value = values.get(*from..*from + *size).context(few)?;
                *from += *size;
                Ok(value)
            }
            Self::Listed(lengths, rest) => rest.take(length(lengths)?),
            Self::Alike(shared, lengths, rest, value, fixed) => {
                let shared = length(shared)?;
                ensure!(
                    shared <= value.len(),
                    "the file is damaged: a value begins with more bytes than there are"
                );
                value.truncate(shared);
                value.extend(rest.take(length(lengths)?)?);
                if let Some(size) = *fixed {
                    ensure!(
                        value.len() == size,
                        "the file is damaged: a value has the wrong length"
                    );
                }
                Ok(value)
            }
        }
    }
}

/// Write a value as JSON, or nothing if it is missing.
pub(super) fn write(leaf: &Leaf, value: &[u8], out: &mut Vec<u8>) -> Result<()> {
    let wrong = "the values of a column do not have the type that it should have";
    let signed = || -> Result<i64> {
        Ok(match value.len() {
            4 => i64::from(i32::from_le_bytes(value.try_into()?)),
            8 => i64::from_le_bytes(value.try_into()?),
            _ => bail!(wrong),
        })
    };
    let time_of = |unit: Unit, number: i64| {
        // Whole seconds, and the rest in nanoseconds.
        let per_second = unit.per_second();
        let rest = number.rem_euclid(per_second) * (1_000_000_000 / per_second);
        (number.div_euclid(per_second), rest)
    };
    match &leaf.meaning {
        Meaning::Flag => write_json(value == [1], out),
        Meaning::Signed => write_json(signed()?, out),
        Meaning::Unsigned => match value.len() {
            4 => write_json(signed()? as u32, out),
            _ => write_json(signed()? as u64, out),
        },
        Meaning::Float => {
            // Such as 0.1 and not 0.10000000149011612.
            let single = match value.len() {
                2 => half_to_float(u16::from_le_bytes(value.try_into()?)),
                4 => f32::from_le_bytes(value.try_into()?),
                8 => match f64::from_le_bytes(value.try_into()?) {
                    number if number.is_finite() => return write_json(number, out),
                    _ => return Ok(()),
                },
                _ => bail!(wrong),
            };
            match single.is_finite() {
                true => write_json(single, out),
                false => Ok(()),
            }
        }
        Meaning::Decimal(scale) => {
            // Longer ones would take too long.
            ensure!(
                value.len() <= 1024 && *scale <= 1000,
                unsupported("a column has numbers with too many digits")
            );
            let number = match leaf.physical {
                Physical::Number(_) => signed()?.into(),
                _ => BigInt::from_signed_bytes_be(value),
            };
            write_decimal(&number, *scale as usize, out);
            Ok(())
        }
        Meaning::Text => write_json(String::from_utf8_lossy(value), out),
        Meaning::Json => copy_json(&String::from_utf8_lossy(value), out),
        Meaning::Date => {
            out.push(b'"');
            write_date(signed()?, out)?;
            out.push(b'"');
            Ok(())
        }
        Meaning::Time(unit) => {
            let (second, rest) = time_of(*unit, signed()?);
            out.push(b'"');
            write_time(second, rest, out)?;
            out.push(b'"');
            Ok(())
        }
        Meaning::Moment(unit, is_utc) => {
            let (second, rest) = time_of(*unit, signed()?);
            write_moment(second, rest, *is_utc, out)
        }
        Meaning::OldMoment => {
            let (nanos, day) = value.split_at_checked(8).context(wrong)?;
            let nanos = i64::from_le_bytes(nanos.try_into()?);
            let day = i64::from(i32::from_le_bytes(day.try_into()?));
            // The first day of 1970 has this number.
            let second = (day - 2_440_588) * 86_400 + nanos.div_euclid(1_000_000_000);
            write_moment(second, nanos.rem_euclid(1_000_000_000), false, out)
        }
        Meaning::Uuid if value.len() == 16 => {
            out.push(b'"');
            for (at, byte) in value.iter().enumerate() {
                let dash = if matches!(at, 4 | 6 | 8 | 10) {
                    "-"
                } else {
                    ""
                };
                write!(out, "{dash}{byte:02x}")?;
            }
            out.push(b'"');
            Ok(())
        }
        Meaning::Uuid | Meaning::Outline(..) | Meaning::Bytes => write_hex(value, out),
    }
}

impl Unit {
    fn per_second(self) -> i64 {
        match self {
            Self::Millis => 1_000,
            Self::Micros => 1_000_000,
            Self::Nanos => 1_000_000_000,
        }
    }
}

/// Write a number, of which some digits are behind the point.
fn write_decimal(number: &BigInt, scale: usize, out: &mut Vec<u8>) {
    let text = number.to_string();
    let (sign, digits) = match text.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", &text[..]),
    };
    let digits = format!("{digits:0>width$}", width = scale + 1);
    let (whole, rest) = digits.split_at(digits.len() - scale);
    out.extend([sign, whole].concat().as_bytes());
    if !rest.is_empty() {
        out.push(b'.');
        out.extend(rest.as_bytes());
    }
}

/// Write a number of days since 1970 as a date.
fn write_date(days: i64, out: &mut Vec<u8>) -> Result<()> {
    let [year, month, day] = calendar::date(days);
    let sign = if year < 0 { "-" } else { "" };
    let year = year.unsigned_abs();
    Ok(write!(out, "{sign}{year:04}-{month:02}-{day:02}")?)
}

/// Write the time of a day, with as many digits behind the seconds as they need.
fn write_time(second: i64, nanos: i64, out: &mut Vec<u8>) -> Result<()> {
    let (hour, minute, second) = (second / 3600, second / 60 % 60, second % 60);
    write!(out, "{hour:02}:{minute:02}:{second:02}")?;
    match (nanos % 1_000_000, nanos % 1_000) {
        _ if nanos == 0 => {}
        (0, _) => write!(out, ".{:03}", nanos / 1_000_000)?,
        (_, 0) => write!(out, ".{:06}", nanos / 1_000)?,
        _ => write!(out, ".{nanos:09}")?,
    }
    Ok(())
}

/// Write seconds since 1970 as a date and time.
fn write_moment(second: i64, nanos: i64, is_utc: bool, out: &mut Vec<u8>) -> Result<()> {
    out.push(b'"');
    write_date(second.div_euclid(86_400), out)?;
    out.push(b'T');
    write_time(second.rem_euclid(86_400), nanos, out)?;
    out.extend(if is_utc { &b"Z\""[..] } else { b"\"" });
    Ok(())
}
