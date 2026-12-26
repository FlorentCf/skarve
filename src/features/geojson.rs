//! Zones in GeoJSON: a collection, a list, a single one, or one in each line.
//!
//! Parsed in a single pass with zero-copy slicing and parallel chunking (both geometries and
//! properties are decoded concurrently across threads with no second scan of feature text).
use super::{
    Features, Form, Growth, Include, Items, JsonColumn, LONGITUDE_LATITUDE, Outlines, Part, Piece,
    Unsupported, Wanted, check_columns, refusal, unsupported,
};
use crate::{
    model::check_cancel,
    parallel,
    projection::{is_same, title},
    shape::{Shape, is_empty_text},
};
use anyhow::{Result, bail, ensure};
use geo::Coord;
use serde_json::{Value, value::RawValue};
use std::{
    borrow::Cow,
    collections::{HashMap, HashSet},
    fmt,
    sync::atomic::AtomicBool,
};

/// Maximum JSON nesting depth allowed while scanning values (matches `serde_json`).
const MAX_DEPTH: usize = 128;
/// Minimum byte length before spinning up parallel chunking.
const PARALLEL_THRESHOLD: usize = 128 * 1024;
/// Bytes between cooperative cancellation checks inside tight scanning loops.
const CANCEL_STRIDE: usize = 1 << 20;

/// Exact IEEE-754 binary64 powers of ten (`10^0..=10^22`, since `5^22 < 2^53`).
const POW10: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

#[inline(always)]
fn has_byte(word: u64, byte: u8) -> bool {
    let x = word ^ u64::from_ne_bytes([byte; 8]);
    ((x.wrapping_sub(0x0101_0101_0101_0101)) & !x & 0x8080_8080_8080_8080) != 0
}

/// True iff any lane in `word` is `"` (`0x22`), `\` (`0x5C`), or an ASCII control byte (`< 0x20`).
/// Safe for multibyte UTF-8 (`>= 0x80` has MSB=1 so `!word & 0x80 == 0`).
#[inline(always)]
fn has_string_special(word: u64) -> bool {
    let has_ctrl = (word.wrapping_sub(0x2020_2020_2020_2020) & !word & 0x8080_8080_8080_8080) != 0;
    has_ctrl || has_byte(word, b'"') || has_byte(word, b'\\')
}

#[inline(always)]
fn parse_hex4(bytes: &[u8]) -> Option<u16> {
    let mut acc = 0_u16;
    for &b in bytes {
        let d = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            b'A'..=b'F' => b - b'A' + 10,
            _ => return None,
        };
        acc = (acc << 4) | d as u16;
    }
    Some(acc)
}

/// Marker for JSON syntax failures that may be caused by non-standard `NaN`/`Infinity` tokens.
#[derive(Debug)]
struct SyntaxError(String);

impl fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SyntaxError {}

#[inline]
fn syntax(message: impl Into<String>) -> anyhow::Error {
    anyhow::Error::new(SyntaxError(message.into()))
}

/// Strict zero-copy RFC 8259 JSON cursor over UTF-8 text.
struct Cursor<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
    end: usize,
    cancel: &'a AtomicBool,
    next_cancel: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str, start: usize, end: usize, cancel: &'a AtomicBool) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: start,
            end,
            cancel,
            next_cancel: start.saturating_add(CANCEL_STRIDE),
        }
    }

    #[inline(always)]
    fn maybe_cancel(&mut self) -> Result<()> {
        if self.pos >= self.next_cancel {
            check_cancel(self.cancel)?;
            self.next_cancel = self.pos.saturating_add(CANCEL_STRIDE);
        }
        Ok(())
    }

    #[inline(always)]
    fn skip_ws(&mut self) {
        let bytes = self.bytes;
        let end = self.end;
        let mut i = self.pos;
        while i < end {
            match bytes[i] {
                b' ' | b'\n' | b'\r' | b'\t' => i += 1,
                _ => break,
            }
        }
        self.pos = i;
    }

    /// Skip whitespace, GeoJSON text-sequence record separators (`\u{1e}`), and UTF-8 BOMs.
    fn skip_record_sep(&mut self) {
        while self.pos < self.end {
            let b = self.bytes[self.pos];
            if matches!(b, b' ' | b'\n' | b'\r' | b'\t' | 0x1e) {
                self.pos += 1;
            } else if b >= 0x80 {
                let rest = &self.text[self.pos..self.end];
                let trimmed = rest.trim_start_matches(|c: char| {
                    c.is_whitespace() || matches!(c, '\u{1e}' | '\u{feff}')
                });
                let skipped = rest.len() - trimmed.len();
                if skipped == 0 {
                    break;
                }
                self.pos += skipped;
            } else {
                break;
            }
        }
    }

    #[inline(always)]
    fn peek(&self) -> Option<u8> {
        (self.pos < self.end).then(|| self.bytes[self.pos])
    }

    #[inline(always)]
    fn expect(&mut self, expected: u8) -> Result<()> {
        match self.peek() {
            Some(b) if b == expected => {
                self.pos += 1;
                Ok(())
            }
            None => Err(syntax("EOF while parsing a value")),
            Some(_) => Err(syntax(format!(
                "expected `{}` at byte {}",
                expected as char, self.pos
            ))),
        }
    }

    /// Parse a JSON string, borrowing zero-copy when unescaped.
    #[inline]
    fn parse_string(&mut self) -> Result<Cow<'a, str>> {
        if self.peek() != Some(b'"') {
            return Err(match self.peek() {
                None => syntax("EOF while parsing a string"),
                Some(_) => syntax(format!("expected value at byte {}", self.pos)),
            });
        }
        let quote_start = self.pos;
        let bytes = self.bytes;
        let end = self.end;
        let mut i = quote_start + 1;
        while i + 8 <= end {
            let word = u64::from_ne_bytes(bytes[i..i + 8].try_into().unwrap());
            if has_string_special(word) {
                break;
            }
            i += 8;
        }
        while i < end {
            let b = bytes[i];
            if b == b'"' {
                self.pos = i + 1;
                return Ok(Cow::Borrowed(&self.text[quote_start + 1..i]));
            }
            if b == b'\\' {
                let raw = self.finish_escaped_string(quote_start, i)?;
                let decoded: String =
                    serde_json::from_str(raw).map_err(|e| syntax(e.to_string()))?;
                return Ok(Cow::Owned(decoded));
            }
            if b < 0x20 {
                return Err(syntax(format!("control character in string at byte {i}")));
            }
            i += 1;
        }
        Err(syntax("EOF while parsing a string"))
    }

    /// Skip a JSON string strictly validating RFC 8259 syntax in one pass (including escapes and
    /// UTF-16 surrogate pairs) with 64-bit SWAR skipping over plain runs.
    #[inline]
    fn skip_string(&mut self) -> Result<()> {
        let bytes = self.bytes;
        let end = self.end;
        let mut i = self.pos + 1;
        loop {
            while i + 8 <= end {
                let word = u64::from_ne_bytes(bytes[i..i + 8].try_into().unwrap());
                if has_string_special(word) {
                    break;
                }
                i += 8;
            }
            if i >= end {
                return Err(syntax("EOF while parsing a string"));
            }
            let b = bytes[i];
            if b == b'"' {
                self.pos = i + 1;
                return Ok(());
            }
            if b == b'\\' {
                if i + 1 >= end {
                    return Err(syntax("EOF while parsing a string"));
                }
                match bytes[i + 1] {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {
                        i += 2;
                    }
                    b'u' => {
                        if i + 6 > end {
                            return Err(syntax("EOF while parsing a string"));
                        }
                        let Some(code) = parse_hex4(&bytes[i + 2..i + 6]) else {
                            return Err(syntax(format!("invalid unicode escape at byte {i}")));
                        };
                        i += 6;
                        if (0xD800..=0xDBFF).contains(&code) {
                            if i + 6 > end || bytes[i] != b'\\' || bytes[i + 1] != b'u' {
                                return Err(syntax(format!(
                                    "lone leading surrogate in hex escape at byte {i}"
                                )));
                            }
                            let Some(low) = parse_hex4(&bytes[i + 2..i + 6]) else {
                                return Err(syntax(format!("invalid unicode escape at byte {i}")));
                            };
                            if !(0xDC00..=0xDFFF).contains(&low) {
                                return Err(syntax(format!(
                                    "invalid trailing surrogate in hex escape at byte {i}"
                                )));
                            }
                            i += 6;
                        } else if (0xDC00..=0xDFFF).contains(&code) {
                            return Err(syntax(format!(
                                "lone trailing surrogate in hex escape at byte {i}"
                            )));
                        }
                    }
                    _ => return Err(syntax(format!("invalid escape at byte {i}"))),
                }
                continue;
            }
            if b < 0x20 {
                return Err(syntax(format!("control character in string at byte {i}")));
            }
            i += 1;
        }
    }

    /// Locate the closing quote of a string containing escapes and return the full quoted slice.
    #[cold]
    fn finish_escaped_string(&mut self, quote_start: usize, mut i: usize) -> Result<&'a str> {
        let bytes = self.bytes;
        let end = self.end;
        while i < end {
            let b = bytes[i];
            if b == b'"' {
                self.pos = i + 1;
                return Ok(&self.text[quote_start..=i]);
            }
            if b == b'\\' {
                i += 2;
                if i > end {
                    return Err(syntax("EOF while parsing a string"));
                }
                continue;
            }
            if b < 0x20 {
                return Err(syntax(format!("control character in string at byte {i}")));
            }
            i += 1;
        }
        Err(syntax("EOF while parsing a string"))
    }

    /// Validate and consume a strict RFC 8259 JSON number, returning its exact text slice.
    #[inline]
    fn skip_number(&mut self) -> Result<&'a str> {
        let bytes = self.bytes;
        let end = self.end;
        let start = self.pos;
        let mut i = start;
        if i < end && bytes[i] == b'-' {
            i += 1;
        }
        if i >= end {
            return Err(syntax("EOF while parsing a number"));
        }
        match bytes[i] {
            b'0' => i += 1,
            b'1'..=b'9' => {
                i += 1;
                while i < end && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            _ => return Err(syntax(format!("expected value at byte {i}"))),
        }
        if i < end && bytes[i] == b'.' {
            i += 1;
            let frac_start = i;
            while i < end && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == frac_start {
                return Err(if i >= end {
                    syntax("EOF while parsing a number")
                } else {
                    syntax(format!("invalid number at byte {i}"))
                });
            }
        }
        if i < end && matches!(bytes[i], b'e' | b'E') {
            i += 1;
            if i < end && matches!(bytes[i], b'+' | b'-') {
                i += 1;
            }
            let exp_start = i;
            while i < end && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == exp_start {
                return Err(if i >= end {
                    syntax("EOF while parsing a number")
                } else {
                    syntax(format!("invalid number at byte {i}"))
                });
            }
        }
        self.pos = i;
        Ok(&self.text[start..i])
    }

    /// Validate an RFC 8259 JSON number and parse it directly to a finite `f64` in one pass.
    ///
    /// Uses Clinger's exact IEEE-754 fast path (`mantissa < 10^15 < 2^53`, `0 <= frac <= 22`,
    /// no exponent), which performs at most one correctly-rounded hardware division and is
    /// mathematically bit-for-bit identical to `str::parse::<f64>()`. Returns `Ok(None)` if the
    /// number is valid JSON but overflows to `±Inf` (geometric fault, not syntax error).
    #[inline]
    fn parse_f64(&mut self) -> Result<Option<f64>> {
        let bytes = self.bytes;
        let end = self.end;
        let start = self.pos;
        let mut i = start;
        let neg = if i < end && bytes[i] == b'-' {
            i += 1;
            true
        } else {
            false
        };
        if i >= end {
            return Err(syntax("EOF while parsing a number"));
        }
        let mut mantissa = 0_u64;
        let mut sig_digits = 0_u32;
        let mut exact = true;
        match bytes[i] {
            b'0' => i += 1,
            b'1'..=b'9' => {
                mantissa = (bytes[i] - b'0') as u64;
                sig_digits = 1;
                i += 1;
                while i < end {
                    let d = bytes[i].wrapping_sub(b'0');
                    if d > 9 {
                        break;
                    }
                    if sig_digits < 15 {
                        mantissa = mantissa * 10 + d as u64;
                        sig_digits += 1;
                    } else {
                        exact = false;
                    }
                    i += 1;
                }
            }
            _ => return Err(syntax(format!("expected value at byte {i}"))),
        }
        let mut frac_digits = 0_usize;
        if i < end && bytes[i] == b'.' {
            i += 1;
            let frac_start = i;
            while i < end {
                let d = bytes[i].wrapping_sub(b'0');
                if d > 9 {
                    break;
                }
                if mantissa != 0 || d != 0 {
                    if sig_digits < 15 {
                        mantissa = mantissa * 10 + d as u64;
                        sig_digits += 1;
                    } else {
                        exact = false;
                    }
                }
                frac_digits += 1;
                i += 1;
            }
            if i == frac_start {
                return Err(if i >= end {
                    syntax("EOF while parsing a number")
                } else {
                    syntax(format!("invalid number at byte {i}"))
                });
            }
        }
        if i < end && matches!(bytes[i], b'e' | b'E') {
            exact = false;
            i += 1;
            if i < end && matches!(bytes[i], b'+' | b'-') {
                i += 1;
            }
            let exp_start = i;
            while i < end && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i == exp_start {
                return Err(if i >= end {
                    syntax("EOF while parsing a number")
                } else {
                    syntax(format!("invalid number at byte {i}"))
                });
            }
        }
        self.pos = i;
        if exact && frac_digits <= 22 {
            let v = if mantissa == 0 {
                0.0
            } else if frac_digits == 0 {
                mantissa as f64
            } else {
                (mantissa as f64) / POW10[frac_digits]
            };
            return Ok(Some(if neg { -v } else { v }));
        }
        match self.text[start..i].parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(Some(v)),
            _ => Ok(None),
        }
    }

    #[inline]
    fn consume_literal(&mut self, literal: &[u8]) -> Result<()> {
        if self.end - self.pos < literal.len() {
            let prefix = &self.bytes[self.pos..self.end];
            if literal.starts_with(prefix) {
                return Err(syntax("EOF while parsing a value"));
            }
            return Err(syntax(format!("expected value at byte {}", self.pos)));
        }
        if &self.bytes[self.pos..self.pos + literal.len()] == literal {
            self.pos += literal.len();
            Ok(())
        } else {
            Err(syntax(format!("expected value at byte {}", self.pos)))
        }
    }

    /// Skip any valid JSON value and return its exact untouched slice.
    fn skip_value(&mut self, depth: usize) -> Result<&'a str> {
        if depth > MAX_DEPTH {
            return Err(syntax("recursion limit exceeded"));
        }
        self.maybe_cancel()?;
        self.skip_ws();
        let start = self.pos;
        match self.peek() {
            None => return Err(syntax("EOF while parsing a value")),
            Some(b'"') => self.skip_string()?,
            Some(b'-' | b'0'..=b'9') => {
                self.skip_number()?;
            }
            Some(b't') => self.consume_literal(b"true")?,
            Some(b'f') => self.consume_literal(b"false")?,
            Some(b'n') => self.consume_literal(b"null")?,
            Some(b'[') => {
                self.pos += 1;
                self.skip_ws();
                if self.peek() == Some(b']') {
                    self.pos += 1;
                } else {
                    loop {
                        self.skip_value(depth + 1)?;
                        self.skip_ws();
                        match self.peek() {
                            Some(b',') => self.pos += 1,
                            Some(b']') => {
                                self.pos += 1;
                                break;
                            }
                            None => return Err(syntax("EOF while parsing a list")),
                            Some(_) => {
                                return Err(syntax(format!(
                                    "expected `,` or `]` at byte {}",
                                    self.pos
                                )));
                            }
                        }
                    }
                }
            }
            Some(b'{') => {
                self.pos += 1;
                self.skip_ws();
                if self.peek() == Some(b'}') {
                    self.pos += 1;
                } else {
                    loop {
                        self.skip_ws();
                        if self.peek() != Some(b'"') {
                            return Err(match self.peek() {
                                None => syntax("EOF while parsing an object"),
                                Some(_) => {
                                    syntax(format!("expected key string at byte {}", self.pos))
                                }
                            });
                        }
                        self.skip_string()?;
                        self.skip_ws();
                        self.expect(b':')?;
                        self.skip_value(depth + 1)?;
                        self.skip_ws();
                        match self.peek() {
                            Some(b',') => self.pos += 1,
                            Some(b'}') => {
                                self.pos += 1;
                                break;
                            }
                            None => return Err(syntax("EOF while parsing an object")),
                            Some(_) => {
                                return Err(syntax(format!(
                                    "expected `,` or `}}` at byte {}",
                                    self.pos
                                )));
                            }
                        }
                    }
                }
            }
            Some(_) => return Err(syntax(format!("expected value at byte {}", self.pos))),
        }
        Ok(&self.text[start..self.pos])
    }
}

/// Result of attempting to stream geometry coordinates directly during single-pass parsing.
enum CoordParse {
    /// Coordinates were valid JSON and valid geometry; written directly.
    Ok,
    /// Valid JSON, but geometrically unsupported/invalid (e.g. unclosed ring, nonfinite `1e999`).
    /// The cursor has already been rewound and advanced past the value strictly validating JSON.
    GeomFault,
}

/// Stream a `Polygon` (`[[[x,y],...]]`) directly from `cursor` into `shape`.
fn stream_short_polygon(
    cursor: &mut Cursor<'_>,
    shape: &mut Shape,
    part: &mut u32,
    depth: usize,
) -> Result<CoordParse> {
    if depth + 3 > MAX_DEPTH {
        return Err(syntax("recursion limit exceeded"));
    }
    cursor.skip_ws();
    if cursor.peek() != Some(b'[') {
        cursor.skip_value(depth)?;
        return Ok(CoordParse::GeomFault);
    }
    let poly_start = cursor.pos;
    cursor.pos += 1;
    cursor.skip_ws();
    if cursor.peek() == Some(b']') {
        cursor.pos += 1;
        *part += 1;
        return Ok(CoordParse::Ok);
    }
    let mut is_hole = false;
    loop {
        check_cancel(cursor.cancel)?;
        cursor.skip_ws();
        if cursor.peek() != Some(b'[') {
            cursor.pos = poly_start;
            cursor.skip_value(depth)?;
            return Ok(CoordParse::GeomFault);
        }
        cursor.pos += 1;
        cursor.skip_ws();
        let ring_start = shape.points.len();
        if cursor.peek() == Some(b']') {
            // Empty ring has < 4 points -> geometric fault, validate rest of polygon JSON.
            cursor.pos = poly_start;
            cursor.skip_value(depth)?;
            return Ok(CoordParse::GeomFault);
        }
        loop {
            cursor.skip_ws();
            if cursor.peek() != Some(b'[') {
                cursor.pos = poly_start;
                cursor.skip_value(depth)?;
                return Ok(CoordParse::GeomFault);
            }
            cursor.pos += 1;
            let mut position = [0.0_f64; 2];
            let mut count = 0usize;
            cursor.skip_ws();
            if cursor.peek() == Some(b']') {
                cursor.pos = poly_start;
                cursor.skip_value(depth)?;
                return Ok(CoordParse::GeomFault);
            }
            loop {
                cursor.skip_ws();
                let ok = match cursor.peek() {
                    Some(b'-' | b'0'..=b'9') => {
                        if count < 2 {
                            match cursor.parse_f64()? {
                                Some(v) => {
                                    position[count] = v;
                                    true
                                }
                                None => false,
                            }
                        } else {
                            cursor.skip_number()?;
                            true
                        }
                    }
                    Some(b'n') if count >= 2 => {
                        cursor.consume_literal(b"null")?;
                        true
                    }
                    _ => false,
                };
                if !ok {
                    cursor.pos = poly_start;
                    cursor.skip_value(depth)?;
                    return Ok(CoordParse::GeomFault);
                }
                count += 1;
                cursor.skip_ws();
                match cursor.peek() {
                    Some(b',') => cursor.pos += 1,
                    Some(b']') => {
                        cursor.pos += 1;
                        break;
                    }
                    None => return Err(syntax("EOF while parsing a coordinate")),
                    Some(_) => {
                        return Err(syntax(format!(
                            "expected `,` or `]` at byte {}",
                            cursor.pos
                        )));
                    }
                }
            }
            if !(2..=4).contains(&count) {
                cursor.pos = poly_start;
                cursor.skip_value(depth)?;
                return Ok(CoordParse::GeomFault);
            }
            if shape.points.len() == shape.points.capacity() && shape.reserve(1).is_err() {
                cursor.pos = poly_start;
                cursor.skip_value(depth)?;
                return Ok(CoordParse::GeomFault);
            }
            shape.points.push(Coord {
                x: position[0],
                y: position[1],
            });
            cursor.skip_ws();
            match cursor.peek() {
                Some(b',') => cursor.pos += 1,
                Some(b']') => {
                    cursor.pos += 1;
                    break;
                }
                None => return Err(syntax("EOF while parsing a ring")),
                Some(_) => {
                    return Err(syntax(format!(
                        "expected `,` or `]` at byte {}",
                        cursor.pos
                    )));
                }
            }
        }
        if shape.points.len() - ring_start < 4
            || shape.reserve(0).is_err()
            || shape.finish_ring(ring_start, *part, is_hole).is_err()
        {
            cursor.pos = poly_start;
            cursor.skip_value(depth)?;
            return Ok(CoordParse::GeomFault);
        }
        is_hole = true;
        cursor.skip_ws();
        match cursor.peek() {
            Some(b',') => cursor.pos += 1,
            Some(b']') => {
                cursor.pos += 1;
                break;
            }
            None => return Err(syntax("EOF while parsing a polygon")),
            Some(_) => {
                return Err(syntax(format!(
                    "expected `,` or `]` at byte {}",
                    cursor.pos
                )));
            }
        }
    }
    *part += 1;
    Ok(CoordParse::Ok)
}

/// Stream a `MultiPolygon` (`[[[[x,y],...]]]`) directly from `cursor` into `shape`.
fn stream_short_multipolygon(
    cursor: &mut Cursor<'_>,
    shape: &mut Shape,
    depth: usize,
) -> Result<CoordParse> {
    if depth + 4 > MAX_DEPTH {
        return Err(syntax("recursion limit exceeded"));
    }
    cursor.skip_ws();
    if cursor.peek() != Some(b'[') {
        cursor.skip_value(depth)?;
        return Ok(CoordParse::GeomFault);
    }
    let mp_start = cursor.pos;
    cursor.pos += 1;
    cursor.skip_ws();
    if cursor.peek() == Some(b']') {
        cursor.pos += 1;
        return Ok(CoordParse::Ok);
    }
    let mut part = 0_u32;
    loop {
        if matches!(
            stream_short_polygon(cursor, shape, &mut part, depth + 1)?,
            CoordParse::GeomFault
        ) {
            cursor.pos = mp_start;
            cursor.skip_value(depth)?;
            return Ok(CoordParse::GeomFault);
        }
        cursor.skip_ws();
        match cursor.peek() {
            Some(b',') => cursor.pos += 1,
            Some(b']') => {
                cursor.pos += 1;
                break;
            }
            None => return Err(syntax("EOF while parsing a multipolygon")),
            Some(_) => {
                return Err(syntax(format!(
                    "expected `,` or `]` at byte {}",
                    cursor.pos
                )));
            }
        }
    }
    Ok(CoordParse::Ok)
}

/// Peek whether the first coordinate array at `slice` has >= 3 numbers (height Z), matching `wkb.rs`.
fn peek_wkb_has_heights(slice: &str) -> bool {
    let first = slice.split(']').next().unwrap_or_default();
    let first = first.rsplit('[').next().unwrap_or_default();
    first.split(',').count() > 2
}

#[inline]
fn wkb_begin(kind: u32, has_heights: bool, out: &mut Vec<u8>) {
    out.push(1);
    let code = if has_heights { 1000 + kind } else { kind };
    out.extend_from_slice(&code.to_le_bytes());
}

fn stream_wkb_point(cursor: &mut Cursor<'_>, has_heights: bool, out: &mut Vec<u8>) -> Result<bool> {
    cursor.skip_ws();
    if cursor.peek() != Some(b'[') {
        return Ok(false);
    }
    cursor.pos += 1;
    cursor.skip_ws();
    if cursor.peek() == Some(b']') {
        return Ok(false);
    }
    let mut count = 0usize;
    loop {
        cursor.skip_ws();
        match cursor.peek() {
            Some(b'-' | b'0'..=b'9') => {
                if count < 2 || (count == 2 && has_heights) {
                    let Some(v) = cursor.parse_f64()? else {
                        return Ok(false);
                    };
                    out.extend_from_slice(&v.to_le_bytes());
                } else {
                    cursor.skip_number()?;
                }
            }
            Some(b'n') if count >= 3 || (count == 2 && !has_heights) => {
                cursor.consume_literal(b"null")?;
            }
            _ => return Ok(false),
        }
        count += 1;
        cursor.skip_ws();
        match cursor.peek() {
            Some(b',') => cursor.pos += 1,
            Some(b']') => {
                cursor.pos += 1;
                break;
            }
            None => return Err(syntax("EOF while parsing a point")),
            Some(_) => {
                return Err(syntax(format!(
                    "expected `,` or `]` at byte {}",
                    cursor.pos
                )));
            }
        }
    }
    let ok = if has_heights {
        (3..=4).contains(&count)
    } else {
        count == 2
    };
    Ok(ok)
}

fn stream_wkb_list(
    cursor: &mut Cursor<'_>,
    out: &mut Vec<u8>,
    mut item: impl FnMut(&mut Cursor<'_>, &mut Vec<u8>) -> Result<bool>,
) -> Result<bool> {
    cursor.skip_ws();
    if cursor.peek() != Some(b'[') {
        return Ok(false);
    }
    cursor.pos += 1;
    let count_at = out.len();
    out.extend_from_slice(&[0; 4]);
    let mut count = 0_u32;
    cursor.skip_ws();
    if cursor.peek() == Some(b']') {
        cursor.pos += 1;
        return Ok(true);
    }
    loop {
        if !item(cursor, out)? {
            return Ok(false);
        }
        count = match count.checked_add(1) {
            Some(c) => c,
            None => return Ok(false),
        };
        cursor.skip_ws();
        match cursor.peek() {
            Some(b',') => cursor.pos += 1,
            Some(b']') => {
                cursor.pos += 1;
                break;
            }
            None => return Err(syntax("EOF while parsing a coordinate list")),
            Some(_) => {
                return Err(syntax(format!(
                    "expected `,` or `]` at byte {}",
                    cursor.pos
                )));
            }
        }
    }
    out[count_at..count_at + 4].copy_from_slice(&count.to_le_bytes());
    Ok(true)
}

fn stream_wkb_geom(
    cursor: &mut Cursor<'_>,
    kind: u32,
    has_heights: bool,
    out: &mut Vec<u8>,
) -> Result<bool> {
    wkb_begin(kind, has_heights, out);
    match kind {
        1 => stream_wkb_point(cursor, has_heights, out),
        2 => stream_wkb_list(cursor, out, |c, o| stream_wkb_point(c, has_heights, o)),
        3 => stream_wkb_list(cursor, out, |c, o| {
            check_cancel(c.cancel)?;
            stream_wkb_list(c, o, |c2, o2| stream_wkb_point(c2, has_heights, o2))
        }),
        4..=6 => stream_wkb_list(cursor, out, |c, o| {
            stream_wkb_geom(c, kind - 3, has_heights, o)
        }),
        _ => Ok(false),
    }
}

/// Stream WKB coordinates directly for `kind in 1..=6`. On geometric fault, rewinds and strictly
/// validates JSON syntax so caller can fall back to storing the untouched GeoJSON text.
fn stream_wkb_coords(
    cursor: &mut Cursor<'_>,
    kind: u32,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<CoordParse> {
    if depth + 4 > MAX_DEPTH {
        return Err(syntax("recursion limit exceeded"));
    }
    cursor.skip_ws();
    let coords_start = cursor.pos;
    let out_start = out.len();
    let has_heights = peek_wkb_has_heights(&cursor.text[coords_start..cursor.end]);
    if stream_wkb_geom(cursor, kind, has_heights, out)? {
        Ok(CoordParse::Ok)
    } else {
        out.truncate(out_start);
        cursor.pos = coords_start;
        cursor.skip_value(depth)?;
        Ok(CoordParse::GeomFault)
    }
}

fn wkb_kind_of(name: &str) -> Option<u32> {
    match name {
        "Point" => Some(1),
        "LineString" => Some(2),
        "Polygon" => Some(3),
        "MultiPoint" => Some(4),
        "MultiLineString" => Some(5),
        "MultiPolygon" => Some(6),
        _ => None,
    }
}

/// Convert a raw GeoJSON geometry text slice on the cold fallback path (rare cases such as
/// `GeometryCollection`, `WKB`, empty `Point`, or `"coordinates"` preceding `"type"`).
#[cold]
fn convert_raw_geometry(
    raw: &str,
    form: Form,
    shape: &mut Shape,
    out: &mut Vec<u8>,
    cancel: &AtomicBool,
) -> Result<()> {
    if form == Form::GeoJson {
        out.extend_from_slice(raw.as_bytes());
        return Ok(());
    }
    let raw_val: &RawValue = serde_json::from_str(raw).map_err(|e| syntax(e.to_string()))?;
    form.convert(raw_val, shape, out, cancel)
}

/// Parse a GeoJSON `"geometry"` object (`{...}`) in a single pass, streaming directly into `out`
/// for `Form::Short` and `Form::Wkb`, extracting `"crs"` along the way.
fn parse_geometry_object<'a>(
    cursor: &mut Cursor<'a>,
    form: Form,
    shape: &mut Shape,
    out: &mut Vec<u8>,
    depth: usize,
) -> Result<Option<&'a str>> {
    if depth > MAX_DEPTH {
        return Err(syntax("recursion limit exceeded"));
    }
    let geom_start = cursor.pos;
    let out_start = out.len();
    cursor.pos += 1; // consume '{'
    cursor.skip_ws();

    let mut kind: Option<Cow<'a, str>> = None;
    let mut crs: Option<&'a str> = None;
    let mut saw_type = false;
    let mut saw_crs = false;
    let mut saw_coords = false;
    let mut saw_geoms = false;
    let mut wrote_coords = false;
    let mut geom_fault = false;
    let mut has_coords_or_geoms = false;

    if cursor.peek() == Some(b'}') {
        cursor.pos += 1;
    } else {
        loop {
            cursor.skip_ws();
            let key = cursor.parse_string()?;
            cursor.skip_ws();
            cursor.expect(b':')?;
            cursor.skip_ws();
            match &*key {
                "type" => {
                    if saw_type {
                        return Err(syntax("duplicate field `type`"));
                    }
                    saw_type = true;
                    if cursor.peek() == Some(b'"') {
                        kind = Some(cursor.parse_string()?);
                    } else {
                        cursor.skip_value(depth + 1)?;
                        geom_fault = true;
                    }
                }
                "crs" => {
                    if saw_crs {
                        return Err(syntax("duplicate field `crs`"));
                    }
                    saw_crs = true;
                    let raw = cursor.skip_value(depth + 1)?;
                    crs = (raw != "null").then_some(raw);
                }
                "coordinates" => {
                    if saw_coords {
                        return Err(syntax("duplicate field `coordinates`"));
                    }
                    saw_coords = true;
                    has_coords_or_geoms = true;
                    if !geom_fault && !wrote_coords && form != Form::GeoJson {
                        match (form, kind.as_deref()) {
                            (Form::Short, Some("Polygon")) => {
                                shape.clear();
                                let mut part = 0_u32;
                                match stream_short_polygon(cursor, shape, &mut part, depth + 1)? {
                                    CoordParse::Ok => {
                                        shape.write_wkb(out);
                                        wrote_coords = true;
                                    }
                                    CoordParse::GeomFault => geom_fault = true,
                                }
                            }
                            (Form::Short, Some("MultiPolygon")) => {
                                shape.clear();
                                match stream_short_multipolygon(cursor, shape, depth + 1)? {
                                    CoordParse::Ok => {
                                        shape.write_wkb(out);
                                        wrote_coords = true;
                                    }
                                    CoordParse::GeomFault => geom_fault = true,
                                }
                            }
                            (
                                Form::Short,
                                Some("Point" | "MultiPoint" | "LineString" | "MultiLineString"),
                            ) => {
                                let raw = cursor.skip_value(depth + 1)?;
                                if is_empty_text(raw) {
                                    shape.clear();
                                    shape.write_wkb(out);
                                    wrote_coords = true;
                                } else {
                                    geom_fault = true;
                                }
                            }
                            (Form::Wkb, Some(k)) if wkb_kind_of(k).is_some() => {
                                match stream_wkb_coords(
                                    cursor,
                                    wkb_kind_of(k).unwrap(),
                                    out,
                                    depth + 1,
                                )? {
                                    CoordParse::Ok => wrote_coords = true,
                                    CoordParse::GeomFault => geom_fault = true,
                                }
                            }
                            _ => {
                                cursor.skip_value(depth + 1)?;
                            }
                        }
                    } else {
                        cursor.skip_value(depth + 1)?;
                    }
                }
                "geometries" => {
                    if saw_geoms {
                        return Err(syntax("duplicate field `geometries`"));
                    }
                    saw_geoms = true;
                    has_coords_or_geoms = true;
                    cursor.skip_value(depth + 1)?;
                }
                _ => {
                    cursor.skip_value(depth + 1)?;
                }
            }
            cursor.skip_ws();
            match cursor.peek() {
                Some(b',') => cursor.pos += 1,
                Some(b'}') => {
                    cursor.pos += 1;
                    break;
                }
                None => return Err(syntax("EOF while parsing a geometry")),
                Some(_) => {
                    return Err(syntax(format!(
                        "expected `,` or `}}` at byte {}",
                        cursor.pos
                    )));
                }
            }
        }
    }

    let raw_geom = &cursor.text[geom_start..cursor.pos];
    if form == Form::GeoJson {
        out.extend_from_slice(raw_geom.as_bytes());
    } else if geom_fault {
        out.truncate(out_start);
        out.extend_from_slice(raw_geom.as_bytes());
    } else if !wrote_coords {
        out.truncate(out_start);
        if has_coords_or_geoms || kind.as_deref() == Some("WKB") {
            convert_raw_geometry(raw_geom, form, shape, out, cursor.cancel)?;
        } else {
            out.extend_from_slice(raw_geom.as_bytes());
        }
    }
    Ok(crs)
}

/// The text with `null` for NaN and infinity, if it has them outside of names and texts. JSON does
/// not know them, but for example Python writes them.
fn without_nan(text: &str, cancel: &AtomicBool) -> Result<Option<String>> {
    let mut found = String::new();
    let mut done = 0;
    let mut at = 0;
    let mut is_in_text = false;
    let mut next_check = 0;
    let bytes = text.as_bytes();
    while let Some(&byte) = bytes.get(at) {
        if at >= next_check {
            check_cancel(cancel)?;
            next_check = at + CANCEL_STRIDE;
        }
        let word = match byte {
            b'"' => {
                is_in_text = !is_in_text;
                None
            }
            b'\\' if is_in_text => {
                at += 1;
                None
            }
            b'N' | b'I' | b'-' if !is_in_text => {
                let words = ["NaN", "Infinity", "-Infinity"];
                words
                    .into_iter()
                    .find(|word| bytes[at..].starts_with(word.as_bytes()))
            }
            _ => None,
        };
        if let Some(word) = word {
            found.push_str(&text[done..at]);
            found.push_str("null");
            done = at + word.len();
        }
        at += word.map_or(1, str::len);
    }
    Ok((done > 0).then(|| found + &text[done..]))
}

/// The CRS in the member that GeoJSON had for it until 2016, and that programs still write. If it is
/// not known, the error is what the member says.
fn name_of(crs: &str) -> Result<String, String> {
    let read: Value = serde_json::from_str(crs).unwrap_or_default();
    let about = &read["properties"];
    let name = [&read, &about["name"], &about["urn"]].map(Value::as_str);
    if let Some(name) = name.into_iter().flatten().find(|name| !name.is_empty()) {
        return Ok(name.to_owned());
    }
    let kind = read["type"].as_str().unwrap_or_default();
    match &about["code"] {
        Value::Number(code) if kind.eq_ignore_ascii_case("EPSG") => Ok(format!("EPSG:{code}")),
        Value::String(code) if kind.eq_ignore_ascii_case("EPSG") => Ok(format!("EPSG:{code}")),
        _ => Err(crs.chars().take(100).collect()),
    }
}

/// Zones, and what is said about their CRS. Of those that follow each other and say the same, only
/// the first.
#[derive(Default)]
struct NamedCrs<'a>(Vec<(usize, Option<&'a str>)>);

impl<'a> NamedCrs<'a> {
    fn add(&mut self, zone: usize, crs: Option<&'a str>) {
        let is_known = self.0.last().is_some_and(|last| last.1 == crs);
        if !is_known {
            self.0.push((zone, crs));
        }
    }

    /// Apply a collection-level CRS (discovered after `"features"`) to entries that had none.
    fn fill_default(&mut self, default: Option<&'a str>) {
        if let Some(default) = default {
            let mut merged: Vec<(usize, Option<&'a str>)> = Vec::with_capacity(self.0.len());
            for (zone, crs) in self.0.drain(..) {
                let effective = crs.or(Some(default));
                if merged.last().is_some_and(|last| last.1 == effective) {
                    continue;
                }
                merged.push((zone, effective));
            }
            self.0 = merged;
        }
    }

    /// What is said about all zones, which others have looked at in parts. Fails if that is not the
    /// same CRS.
    fn common(parts: Vec<(usize, Self)>) -> Result<Option<Option<&'a str>>> {
        let mut all = Self::default();
        for (offset, part) in parts {
            for (local_zone, crs) in part.0 {
                all.add(offset + local_zone, crs);
            }
        }
        let name = |crs: Option<&str>| match crs.map(name_of) {
            None => LONGITUDE_LATITUDE.to_owned(),
            Some(name) => name.unwrap_or_else(|text| text),
        };
        let mut all = all.0.into_iter();
        let Some((first, crs)) = all.next() else {
            return Ok(None);
        };
        for (zone, other) in all {
            let says = |crs: Option<&str>| match crs {
                None => "names no CRS".to_owned(),
                Some(_) => format!("is in {}", title(&name(crs))),
            };
            ensure!(
                is_same(&name(crs), &name(other)).unwrap_or(false),
                refusal(format!(
                    "zone {first} {}, but zone {zone} {}",
                    says(crs),
                    says(other)
                ))
            );
        }
        Ok(Some(crs))
    }
}

/// Property extraction mode for a chunk worker.
enum ColumnMode<'m> {
    Nothing,
    These {
        names: &'m [String],
        places: &'m HashMap<&'m str, usize>,
        was_found: Vec<bool>,
    },
    All {
        names: Vec<String>,
        map: HashMap<String, usize>,
    },
}

/// Single-pass chunk accumulator for outlines, properties, and CRS tracking.
struct Chunk<'a, 'm> {
    part: Part,
    shape: Shape,
    row: Vec<Option<&'a str>>,
    mode: ColumnMode<'m>,
    form: Form,
    growth: &'m Growth,
    crs: NamedCrs<'a>,
    first_collection_crs: Option<&'a str>,
}

impl<'a, 'm> Chunk<'a, 'm> {
    fn new(
        include: &'m Include,
        fixed_names: &'m [String],
        fixed_places: &'m HashMap<&'m str, usize>,
        form: Form,
        growth: &'m Growth,
    ) -> Self {
        let (mode, cols) = match include {
            Include::Nothing => (ColumnMode::Nothing, 0),
            Include::These(_) => {
                let n = fixed_names.len();
                (
                    ColumnMode::These {
                        names: fixed_names,
                        places: fixed_places,
                        was_found: vec![false; n],
                    },
                    n,
                )
            }
            Include::Everything => (
                ColumnMode::All {
                    names: Vec::new(),
                    map: HashMap::new(),
                },
                0,
            ),
        };
        Self {
            part: Part::new(cols),
            shape: Shape::default(),
            row: vec![None; cols],
            mode,
            form,
            growth,
            crs: NamedCrs::default(),
            first_collection_crs: None,
        }
    }

    #[inline]
    fn zone_count(&self) -> usize {
        self.part.outlines.ends.len()
    }

    /// Parse a `"properties": { ... }` object directly into `self.row`.
    fn parse_properties_object(&mut self, cursor: &mut Cursor<'a>, depth: usize) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(syntax("recursion limit exceeded"));
        }
        cursor.pos += 1; // consume '{'
        cursor.skip_ws();
        if cursor.peek() == Some(b'}') {
            cursor.pos += 1;
            return Ok(());
        }
        let prior_zones = self.zone_count();
        let mut hint = 0_usize;
        loop {
            cursor.skip_ws();
            let key = cursor.parse_string()?;
            cursor.skip_ws();
            cursor.expect(b':')?;
            let raw = cursor.skip_value(depth + 1)?;
            let value = (raw != "null").then_some(raw);
            match &mut self.mode {
                ColumnMode::Nothing => {}
                ColumnMode::These {
                    names,
                    places,
                    was_found,
                } => {
                    let found_col = if names.len() <= 8 {
                        let kb = key.as_bytes();
                        names.iter().position(|n| n.as_bytes() == kb)
                    } else if names.get(hint).is_some_and(|n| n.as_str() == &*key) {
                        Some(hint)
                    } else {
                        places.get(&*key).copied()
                    };
                    if let Some(col) = found_col {
                        was_found[col] = true;
                        self.row[col] = value;
                        hint = col + 1;
                    }
                }
                ColumnMode::All { names, map } => {
                    let col = if names.get(hint).is_some_and(|n| n.as_str() == &*key) {
                        hint
                    } else if let Some(&col) = map.get(&*key) {
                        col
                    } else {
                        let col = names.len();
                        let owned = key.into_owned();
                        let backfill_bytes =
                            (size_of::<Piece>() + prior_zones * size_of::<usize>()) as u64;
                        self.growth.add(backfill_bytes)?;
                        self.part.counted = self.part.counted.saturating_add(backfill_bytes);
                        self.part.columns.push(Piece {
                            bytes: Vec::new(),
                            ends: vec![0; prior_zones],
                        });
                        self.row.push(None);
                        map.insert(owned.clone(), col);
                        names.push(owned);
                        col
                    };
                    hint = col + 1;
                    self.row[col] = value;
                }
            }
            cursor.skip_ws();
            match cursor.peek() {
                Some(b',') => cursor.pos += 1,
                Some(b'}') => {
                    cursor.pos += 1;
                    break;
                }
                None => return Err(syntax("EOF while parsing properties")),
                Some(_) => {
                    return Err(syntax(format!(
                        "expected `,` or `}}` at byte {}",
                        cursor.pos
                    )));
                }
            }
        }
        Ok(())
    }

    fn push_empty_columns(&mut self) {
        for col in &mut self.part.columns {
            col.ends.push(col.bytes.len());
        }
    }

    fn push_row_columns(&mut self) {
        for (col, slot) in self.part.columns.iter_mut().zip(self.row.iter_mut()) {
            if let Some(raw) = slot.take() {
                col.bytes.extend_from_slice(raw.as_bytes());
            }
            col.ends.push(col.bytes.len());
        }
    }

    /// Parse a single zone item (`Feature`, bare `Geometry`, `null`, or other JSON value).
    fn parse_item(
        &mut self,
        cursor: &mut Cursor<'a>,
        collection_crs: Option<&'a str>,
    ) -> Result<()> {
        cursor.maybe_cancel()?;
        cursor.skip_ws();
        let zone_idx = self.zone_count();
        match cursor.peek() {
            None => return Err(syntax("EOF while parsing a value")),
            Some(b'n') => {
                cursor.consume_literal(b"null")?;
                self.part.outlines.ends.push(self.part.outlines.bytes.len());
                self.push_empty_columns();
                self.part.count(self.growth)?;
                return Ok(());
            }
            Some(b'{') => self.parse_object_item(cursor, collection_crs, zone_idx),
            Some(_) => {
                let raw = cursor.skip_value(0)?;
                self.part.outlines.bytes.extend_from_slice(raw.as_bytes());
                self.part.outlines.ends.push(self.part.outlines.bytes.len());
                self.push_empty_columns();
                self.crs.add(zone_idx, collection_crs);
                self.part.count(self.growth)?;
                Ok(())
            }
        }
    }

    /// Parse a JSON object as either a GeoJSON `Feature` or a bare `Geometry` in one pass.
    fn parse_object_item(
        &mut self,
        cursor: &mut Cursor<'a>,
        collection_crs: Option<&'a str>,
        zone_idx: usize,
    ) -> Result<()> {
        let item_start = cursor.pos;
        let out_start = self.part.outlines.bytes.len();
        cursor.pos += 1; // consume '{'
        cursor.skip_ws();

        let mut kind: Option<Cow<'a, str>> = None;
        let mut own_crs: Option<&'a str> = None;
        let mut geom_crs: Option<&'a str> = None;
        let mut saw_type = false;
        let mut saw_crs = false;
        let mut saw_geometry = false;
        let mut saw_properties = false;
        let mut saw_coords = false;
        let mut saw_geoms = false;
        let mut has_nonnull_geometry = false;
        let mut bare_wrote_coords = false;
        let mut bare_geom_fault = false;
        let mut bare_has_coords_or_geoms = false;
        let mut deferred_props: Option<&'a str> = None;
        let mut props_bad_type = false;

        self.row.fill(None);

        if cursor.peek() == Some(b'}') {
            cursor.pos += 1;
        } else {
            loop {
                cursor.skip_ws();
                let key = cursor.parse_string()?;
                cursor.skip_ws();
                cursor.expect(b':')?;
                cursor.skip_ws();
                match &*key {
                    "type" => {
                        if saw_type {
                            return Err(syntax("duplicate field `type`"));
                        }
                        saw_type = true;
                        if cursor.peek() == Some(b'"') {
                            kind = Some(cursor.parse_string()?);
                        } else {
                            cursor.skip_value(1)?;
                            bare_geom_fault = true;
                        }
                    }
                    "crs" => {
                        if saw_crs {
                            return Err(syntax("duplicate field `crs`"));
                        }
                        saw_crs = true;
                        let raw = cursor.skip_value(1)?;
                        own_crs = (raw != "null").then_some(raw);
                    }
                    "geometry" => {
                        if saw_geometry {
                            return Err(syntax("duplicate field `geometry`"));
                        }
                        saw_geometry = true;
                        if cursor.peek() == Some(b'n') {
                            cursor.consume_literal(b"null")?;
                            self.part.outlines.bytes.truncate(out_start);
                            has_nonnull_geometry = false;
                            geom_crs = None;
                        } else {
                            self.part.outlines.bytes.truncate(out_start);
                            has_nonnull_geometry = true;
                            if cursor.peek() == Some(b'{') {
                                geom_crs = parse_geometry_object(
                                    cursor,
                                    self.form,
                                    &mut self.shape,
                                    &mut self.part.outlines.bytes,
                                    1,
                                )?;
                            } else {
                                let raw = cursor.skip_value(1)?;
                                self.part.outlines.bytes.extend_from_slice(raw.as_bytes());
                                geom_crs = None;
                            }
                        }
                    }
                    "properties" => {
                        if saw_properties {
                            return Err(syntax("duplicate field `properties`"));
                        }
                        saw_properties = true;
                        if cursor.peek() == Some(b'n') {
                            cursor.consume_literal(b"null")?;
                            deferred_props = None;
                            props_bad_type = false;
                        } else if matches!(self.mode, ColumnMode::Nothing) {
                            cursor.skip_value(1)?;
                        } else if cursor.peek() == Some(b'{') {
                            props_bad_type = false;
                            if kind.as_deref() == Some("Feature") || has_nonnull_geometry {
                                // Fast path (>99.9%): parse properties directly in one pass!
                                self.parse_properties_object(cursor, 1)?;
                                deferred_props = None;
                            } else {
                                // `"properties"` appeared before `"type"`/`"geometry"`: defer
                                // until `}` confirms `is_feature` so we never pollute columns.
                                deferred_props = Some(cursor.skip_value(1)?);
                            }
                        } else {
                            cursor.skip_value(1)?;
                            props_bad_type = true;
                            deferred_props = None;
                        }
                    }
                    "coordinates" => {
                        if saw_coords {
                            return Err(syntax("duplicate field `coordinates`"));
                        }
                        saw_coords = true;
                        bare_has_coords_or_geoms = true;
                        if !has_nonnull_geometry
                            && !bare_geom_fault
                            && !bare_wrote_coords
                            && self.form != Form::GeoJson
                        {
                            match (self.form, kind.as_deref()) {
                                (Form::Short, Some("Polygon")) => {
                                    self.shape.clear();
                                    let mut part = 0_u32;
                                    match stream_short_polygon(
                                        cursor,
                                        &mut self.shape,
                                        &mut part,
                                        1,
                                    )? {
                                        CoordParse::Ok => {
                                            self.shape.write_wkb(&mut self.part.outlines.bytes);
                                            bare_wrote_coords = true;
                                        }
                                        CoordParse::GeomFault => bare_geom_fault = true,
                                    }
                                }
                                (Form::Short, Some("MultiPolygon")) => {
                                    self.shape.clear();
                                    match stream_short_multipolygon(cursor, &mut self.shape, 1)? {
                                        CoordParse::Ok => {
                                            self.shape.write_wkb(&mut self.part.outlines.bytes);
                                            bare_wrote_coords = true;
                                        }
                                        CoordParse::GeomFault => bare_geom_fault = true,
                                    }
                                }
                                (
                                    Form::Short,
                                    Some("Point" | "MultiPoint" | "LineString" | "MultiLineString"),
                                ) => {
                                    let raw = cursor.skip_value(1)?;
                                    if is_empty_text(raw) {
                                        self.shape.clear();
                                        self.shape.write_wkb(&mut self.part.outlines.bytes);
                                        bare_wrote_coords = true;
                                    } else {
                                        bare_geom_fault = true;
                                    }
                                }
                                (Form::Wkb, Some(k)) if wkb_kind_of(k).is_some() => {
                                    match stream_wkb_coords(
                                        cursor,
                                        wkb_kind_of(k).unwrap(),
                                        &mut self.part.outlines.bytes,
                                        1,
                                    )? {
                                        CoordParse::Ok => bare_wrote_coords = true,
                                        CoordParse::GeomFault => bare_geom_fault = true,
                                    }
                                }
                                _ => {
                                    cursor.skip_value(1)?;
                                }
                            }
                        } else {
                            cursor.skip_value(1)?;
                        }
                    }
                    "geometries" => {
                        if saw_geoms {
                            return Err(syntax("duplicate field `geometries`"));
                        }
                        saw_geoms = true;
                        bare_has_coords_or_geoms = true;
                        cursor.skip_value(1)?;
                    }
                    _ => {
                        cursor.skip_value(1)?;
                    }
                }
                cursor.skip_ws();
                match cursor.peek() {
                    Some(b',') => cursor.pos += 1,
                    Some(b'}') => {
                        cursor.pos += 1;
                        break;
                    }
                    None => return Err(syntax("EOF while parsing an object")),
                    Some(_) => {
                        return Err(syntax(format!(
                            "expected `,` or `}}` at byte {}",
                            cursor.pos
                        )));
                    }
                }
            }
        }

        let is_feature = kind.as_deref() == Some("Feature") || has_nonnull_geometry;
        if is_feature {
            if props_bad_type {
                bail!("invalid properties: expected the properties of a zone");
            }
            if let Some(raw_props) = deferred_props {
                let mut sub = Cursor::new(raw_props, 0, raw_props.len(), cursor.cancel);
                self.parse_properties_object(&mut sub, 1)?;
            }
            if !has_nonnull_geometry {
                self.part.outlines.bytes.truncate(out_start);
            } else {
                self.crs
                    .add(zone_idx, geom_crs.or(own_crs).or(collection_crs));
            }
            self.part.outlines.ends.push(self.part.outlines.bytes.len());
            self.push_row_columns();
        } else {
            let raw_item = &cursor.text[item_start..cursor.pos];
            if self.form == Form::GeoJson {
                self.part.outlines.bytes.truncate(out_start);
                self.part
                    .outlines
                    .bytes
                    .extend_from_slice(raw_item.as_bytes());
            } else if bare_geom_fault {
                self.part.outlines.bytes.truncate(out_start);
                self.part
                    .outlines
                    .bytes
                    .extend_from_slice(raw_item.as_bytes());
            } else if !bare_wrote_coords {
                self.part.outlines.bytes.truncate(out_start);
                if bare_has_coords_or_geoms || kind.as_deref() == Some("WKB") {
                    convert_raw_geometry(
                        raw_item,
                        self.form,
                        &mut self.shape,
                        &mut self.part.outlines.bytes,
                        cursor.cancel,
                    )?;
                } else {
                    self.part
                        .outlines
                        .bytes
                        .extend_from_slice(raw_item.as_bytes());
                }
            }
            self.part.outlines.ends.push(self.part.outlines.bytes.len());
            self.push_empty_columns();
            self.crs.add(zone_idx, own_crs.or(collection_crs));
        }
        self.part.count(self.growth)?;
        Ok(())
    }

    /// Parse an entire JSON array `[ ... ]` sequentially.
    fn parse_array_sequential(
        &mut self,
        cursor: &mut Cursor<'a>,
        collection_crs: Option<&'a str>,
    ) -> Result<()> {
        cursor.expect(b'[')?;
        cursor.skip_ws();
        if cursor.peek() == Some(b']') {
            cursor.pos += 1;
            return Ok(());
        }
        loop {
            self.parse_item(cursor, collection_crs)?;
            cursor.skip_ws();
            match cursor.peek() {
                Some(b',') => cursor.pos += 1,
                Some(b']') => {
                    cursor.pos += 1;
                    break;
                }
                None => return Err(syntax("EOF while parsing a list")),
                Some(_) => {
                    return Err(syntax(format!(
                        "expected `,` or `]` at byte {}",
                        cursor.pos
                    )));
                }
            }
        }
        Ok(())
    }
}

#[inline(always)]
fn skip_ascii_ws(bytes: &[u8], mut i: usize, end: usize) -> usize {
    while i < end && matches!(bytes[i], b' ' | b'\n' | b'\r' | b'\t') {
        i += 1;
    }
    i
}

/// Probe `target..limit` in O(1) expected bytes to find a candidate depth-0 feature comma `,`
/// between `}` and `{` without scanning the whole file.
///
/// Any false split (e.g. inside a string or nested object array) is detected and discarded with
/// mathematical certainty during stitching because worker `k - 1` parses strictly from verified
/// state and only commits worker `k` when its cursor lands at the exact comma offset.
fn probe_array_comma(bytes: &[u8], target: usize, limit: usize) -> Option<usize> {
    let mut i = target;
    let mut fallback: Option<usize> = None;
    let preferred_limit = (target + 32 * 1024).min(limit);
    while i < limit {
        let rel = bytes[i..limit].iter().position(|&b| b == b'}')?;
        i += rel + 1;
        let ws = skip_ascii_ws(bytes, i, limit);
        if ws >= limit || bytes[ws] != b',' {
            continue;
        }
        let comma_pos = ws;
        let after_comma = skip_ascii_ws(bytes, comma_pos + 1, limit);
        if after_comma >= limit || bytes[after_comma] != b'{' {
            continue;
        }
        let inside = skip_ascii_ws(bytes, after_comma + 1, limit);
        let rest = &bytes[inside..limit];
        if rest.starts_with(b"\"type\"")
            || rest.starts_with(b"\"id\"")
            || rest.starts_with(b"\"geometry\"")
            || rest.starts_with(b"\"properties\"")
            || rest.starts_with(b"\"bbox\"")
            || rest.starts_with(b"\"crs\"")
            || rest.starts_with(b"\"coordinates\"")
        {
            return Some(comma_pos);
        }
        if fallback.is_none() {
            fallback = Some(comma_pos);
        }
        if i >= preferred_limit {
            return fallback;
        }
    }
    fallback
}

/// Choose up to `num_chunks - 1` strictly increasing candidate comma positions inside `body_start..end`.
fn find_array_cuts(bytes: &[u8], body_start: usize, end: usize, threads: usize) -> Vec<usize> {
    let remaining = end.saturating_sub(body_start);
    let num_chunks = (threads * 2).min(remaining / (64 * 1024)).max(1);
    if num_chunks <= 1 {
        return Vec::new();
    }
    let mut cuts = Vec::with_capacity(num_chunks - 1);
    for c in 1..num_chunks {
        let target = body_start + (remaining as u128 * c as u128 / num_chunks as u128) as usize;
        let limit =
            body_start + (remaining as u128 * (c + 1) as u128 / num_chunks as u128) as usize;
        if let Some(comma) = probe_array_comma(bytes, target, limit.min(end)) {
            if cuts.last().is_none_or(|&prev| comma > prev) {
                cuts.push(comma);
            }
        }
    }
    cuts
}

/// Outcome of one worker parsing a speculative slice of a JSON array `[...]`.
enum ArrayOutcome<'a, 'm> {
    MatchedCut {
        chunk: Chunk<'a, 'm>,
        next_idx: usize,
    },
    ReachedEnd {
        chunk: Chunk<'a, 'm>,
        after: usize,
    },
    Err {
        err: anyhow::Error,
        counted: u64,
    },
}

/// Parse a large JSON array `[ ... ]` in a single pass across `threads` workers with zero full-file
/// pre-scan: each worker parses strictly from its candidate cut, and stitching only commits workers
/// whose starting comma is reached at exact depth-0 outside-string state by the verified predecessor.
#[allow(clippy::too_many_arguments)]
fn parse_array_parallel<'a, 'm>(
    text: &'a str,
    body_start: usize,
    end: usize,
    wanted: &'m Wanted<'_>,
    fixed_names: &'m [String],
    fixed_places: &'m HashMap<&'m str, usize>,
    growth: &'m Growth,
    initial_crs: Option<&'a str>,
    threads: usize,
    cancel: &'a AtomicBool,
) -> Result<(Vec<Chunk<'a, 'm>>, usize)> {
    let bytes = text.as_bytes();
    let first = skip_ascii_ws(bytes, body_start, end);
    if first < end && bytes[first] == b']' {
        return Ok((Vec::new(), first + 1));
    }

    let cuts = find_array_cuts(bytes, body_start, end, threads);
    if cuts.is_empty() {
        let mut cursor = Cursor::new(text, body_start - 1, end, cancel);
        let mut chunk = Chunk::new(
            wanted.include,
            fixed_names,
            fixed_places,
            wanted.form,
            growth,
        );
        chunk.parse_array_sequential(&mut cursor, initial_crs)?;
        chunk.part.flush(growth)?;
        return Ok((vec![chunk], cursor.pos));
    }

    let num_workers = cuts.len() + 1;
    let outcomes = parallel::map_indexed(threads, num_workers, cancel, |w| {
        let start_pos = if w == 0 { body_start } else { cuts[w - 1] + 1 };
        let mut next_cut_idx = w;
        let mut chunk = Chunk::new(
            wanted.include,
            fixed_names,
            fixed_places,
            wanted.form,
            growth,
        );
        let mut cursor = Cursor::new(text, start_pos, end, cancel);
        loop {
            if let Err(err) = chunk.parse_item(&mut cursor, initial_crs) {
                return Ok(ArrayOutcome::Err {
                    err,
                    counted: chunk.part.counted,
                });
            }
            cursor.skip_ws();
            match cursor.peek() {
                Some(b']') => {
                    cursor.pos += 1;
                    if let Err(err) = chunk.part.flush(growth) {
                        return Ok(ArrayOutcome::Err {
                            err,
                            counted: chunk.part.counted,
                        });
                    }
                    return Ok(ArrayOutcome::ReachedEnd {
                        chunk,
                        after: cursor.pos,
                    });
                }
                Some(b',') => {
                    while let Some(&cut_pos) = cuts.get(next_cut_idx) {
                        if cut_pos < cursor.pos {
                            next_cut_idx += 1;
                        } else {
                            break;
                        }
                    }
                    if cuts.get(next_cut_idx) == Some(&cursor.pos) {
                        if let Err(err) = chunk.part.flush(growth) {
                            return Ok(ArrayOutcome::Err {
                                err,
                                counted: chunk.part.counted,
                            });
                        }
                        return Ok(ArrayOutcome::MatchedCut {
                            chunk,
                            next_idx: next_cut_idx + 1,
                        });
                    }
                    cursor.pos += 1;
                }
                None => {
                    return Ok(ArrayOutcome::Err {
                        err: syntax("EOF while parsing a list"),
                        counted: chunk.part.counted,
                    });
                }
                Some(_) => {
                    return Ok(ArrayOutcome::Err {
                        err: syntax(format!("expected `,` or `]` at byte {}", cursor.pos)),
                        counted: chunk.part.counted,
                    });
                }
            }
        }
    })?;

    check_cancel(cancel)?;

    let mut slots: Vec<Option<ArrayOutcome<'a, 'm>>> = outcomes.into_iter().map(Some).collect();
    let mut committed = Vec::with_capacity(num_workers);
    let mut idx = 0;
    let result = loop {
        match slots[idx].take().unwrap() {
            ArrayOutcome::Err { err, counted } => {
                growth.release(counted);
                break Err(err);
            }
            ArrayOutcome::ReachedEnd { chunk, after } => {
                committed.push(chunk);
                break Ok(after);
            }
            ArrayOutcome::MatchedCut { chunk, next_idx } => {
                committed.push(chunk);
                idx = next_idx;
            }
        }
    };

    // Release memory accounting for any unreached speculative workers (only on false splits).
    for unused in slots.into_iter().flatten() {
        let counted = match unused {
            ArrayOutcome::MatchedCut { chunk, .. } | ArrayOutcome::ReachedEnd { chunk, .. } => {
                chunk.part.counted
            }
            ArrayOutcome::Err { counted, .. } => counted,
        };
        growth.release(counted);
    }

    let after = result?;
    Ok((committed, after))
}

/// Probe `target..limit` in O(1) expected bytes to find a candidate top-level NDJSON / GeoJSONSeq
/// record boundary (the byte offset of `{` after a newline or `0x1e` record separator).
fn probe_ndjson_cut(text: &str, target: usize, limit: usize, cancel: &AtomicBool) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = target;
    while i < limit {
        let rel = bytes[i..limit]
            .iter()
            .position(|&b| b == b'\n' || b == 0x1e)?;
        i += rel + 1;
        let mut probe = Cursor::new(text, i, limit, cancel);
        probe.skip_record_sep();
        if probe.pos < limit && bytes[probe.pos] == b'{' {
            return Some(probe.pos);
        }
        i = probe.pos.max(i);
    }
    None
}

fn find_ndjson_cuts(
    text: &str,
    start: usize,
    end: usize,
    threads: usize,
    cancel: &AtomicBool,
) -> Vec<usize> {
    let remaining = end.saturating_sub(start);
    let num_chunks = (threads * 2).min(remaining / (64 * 1024)).max(1);
    if num_chunks <= 1 {
        return Vec::new();
    }
    let mut cuts = Vec::with_capacity(num_chunks - 1);
    for c in 1..num_chunks {
        let target = start + (remaining as u128 * c as u128 / num_chunks as u128) as usize;
        let limit = start + (remaining as u128 * (c + 1) as u128 / num_chunks as u128) as usize;
        if let Some(pos) = probe_ndjson_cut(text, target, limit.min(end), cancel) {
            if cuts.last().is_none_or(|&prev| pos > prev) {
                cuts.push(pos);
            }
        }
    }
    cuts
}

enum NdjsonOutcome<'a, 'm> {
    MatchedCut {
        chunks: Vec<Chunk<'a, 'm>>,
        next_idx: usize,
    },
    ReachedEnd {
        chunks: Vec<Chunk<'a, 'm>>,
    },
    Err {
        err: anyhow::Error,
        counted: u64,
    },
}

#[allow(clippy::too_many_arguments)]
fn parse_ndjson_parallel<'a, 'm>(
    text: &'a str,
    start: usize,
    end: usize,
    wanted: &'m Wanted<'_>,
    fixed_names: &'m [String],
    fixed_places: &'m HashMap<&'m str, usize>,
    growth: &'m Growth,
    threads: usize,
    cancel: &'a AtomicBool,
) -> Result<Vec<Chunk<'a, 'm>>> {
    let cuts = find_ndjson_cuts(text, start, end, threads, cancel);
    if cuts.is_empty() {
        return parse_stream(
            text,
            start,
            end,
            wanted,
            fixed_names,
            fixed_places,
            growth,
            1,
            false,
            cancel,
        );
    }

    let num_workers = cuts.len() + 1;
    let outcomes = parallel::map_indexed(threads, num_workers, cancel, |w| {
        let start_pos = if w == 0 { start } else { cuts[w - 1] };
        let mut next_cut_idx = w;
        let mut cursor = Cursor::new(text, start_pos, end, cancel);
        let mut local_chunks: Vec<Chunk<'a, 'm>> = Vec::new();
        let mut current: Option<Chunk<'a, 'm>> = None;

        let counted_of = |chunks: &[Chunk<'_, '_>], cur: &Option<Chunk<'_, '_>>| -> u64 {
            chunks
                .iter()
                .map(|c| c.part.counted)
                .sum::<u64>()
                .saturating_add(cur.as_ref().map_or(0, |c| c.part.counted))
        };

        cursor.skip_record_sep();
        while cursor.pos < end {
            if let Err(err) = check_cancel(cancel) {
                return Ok(NdjsonOutcome::Err {
                    err,
                    counted: counted_of(&local_chunks, &current),
                });
            }
            let item_start = cursor.pos;
            let step = match cursor.peek() {
                Some(b'[') => {
                    let chunk = current.get_or_insert_with(|| {
                        Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        )
                    });
                    chunk.parse_array_sequential(&mut cursor, None)
                }
                Some(b'{') => match try_parse_top_object(
                    &mut cursor,
                    wanted,
                    fixed_names,
                    fixed_places,
                    growth,
                    1,
                    false,
                    &mut current,
                    &mut local_chunks,
                ) {
                    Ok(true) => Ok(()),
                    Ok(false) => {
                        cursor.pos = item_start;
                        let chunk = current.get_or_insert_with(|| {
                            Chunk::new(
                                wanted.include,
                                fixed_names,
                                fixed_places,
                                wanted.form,
                                growth,
                            )
                        });
                        chunk.parse_item(&mut cursor, None)
                    }
                    Err(err) => Err(err),
                },
                Some(_) => {
                    let chunk = current.get_or_insert_with(|| {
                        Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        )
                    });
                    chunk.parse_item(&mut cursor, None)
                }
                None => break,
            };
            if let Err(err) = step {
                return Ok(NdjsonOutcome::Err {
                    err,
                    counted: counted_of(&local_chunks, &current),
                });
            }
            cursor.skip_record_sep();
            while let Some(&cut_pos) = cuts.get(next_cut_idx) {
                if cut_pos < cursor.pos {
                    next_cut_idx += 1;
                } else {
                    break;
                }
            }
            if cuts.get(next_cut_idx) == Some(&cursor.pos) {
                if let Some(mut c) = current.take() {
                    if let Err(err) = c.part.flush(growth) {
                        return Ok(NdjsonOutcome::Err {
                            err,
                            counted: counted_of(&local_chunks, &None) + c.part.counted,
                        });
                    }
                    local_chunks.push(c);
                }
                return Ok(NdjsonOutcome::MatchedCut {
                    chunks: local_chunks,
                    next_idx: next_cut_idx + 1,
                });
            }
        }

        if let Some(mut c) = current.take() {
            if let Err(err) = c.part.flush(growth) {
                return Ok(NdjsonOutcome::Err {
                    err,
                    counted: counted_of(&local_chunks, &None) + c.part.counted,
                });
            }
            local_chunks.push(c);
        }
        Ok(NdjsonOutcome::ReachedEnd {
            chunks: local_chunks,
        })
    })?;

    check_cancel(cancel)?;

    let mut slots: Vec<Option<NdjsonOutcome<'a, 'm>>> = outcomes.into_iter().map(Some).collect();
    let mut committed = Vec::with_capacity(num_workers);
    let mut idx = 0;
    let result = loop {
        match slots[idx].take().unwrap() {
            NdjsonOutcome::Err { err, counted } => {
                growth.release(counted);
                break Err(err);
            }
            NdjsonOutcome::ReachedEnd { mut chunks } => {
                committed.append(&mut chunks);
                break Ok(());
            }
            NdjsonOutcome::MatchedCut {
                mut chunks,
                next_idx,
            } => {
                committed.append(&mut chunks);
                idx = next_idx;
            }
        }
    };

    for unused in slots.into_iter().flatten() {
        let counted: u64 = match unused {
            NdjsonOutcome::MatchedCut { chunks, .. } | NdjsonOutcome::ReachedEnd { chunks } => {
                chunks.iter().map(|c| c.part.counted).sum()
            }
            NdjsonOutcome::Err { counted, .. } => counted,
        };
        growth.release(counted);
    }

    result?;
    Ok(committed)
}

/// Parse a top-level stream (one or more GeoJSON objects/arrays/FeatureCollections/NDJSON lines).
/// When `allow_parallel` is true and input is large with `threads > 1`, parallelizes both
/// `FeatureCollection`/`[...]` arrays and multi-object NDJSON streams in a single pass.
#[allow(clippy::too_many_arguments)]
fn parse_stream<'a, 'm>(
    text: &'a str,
    start: usize,
    end: usize,
    wanted: &'m Wanted<'_>,
    fixed_names: &'m [String],
    fixed_places: &'m HashMap<&'m str, usize>,
    growth: &'m Growth,
    threads: usize,
    allow_parallel: bool,
    cancel: &'a AtomicBool,
) -> Result<Vec<Chunk<'a, 'm>>> {
    let mut cursor = Cursor::new(text, start, end, cancel);
    let mut chunks: Vec<Chunk<'a, 'm>> = Vec::new();
    let mut current: Option<Chunk<'a, 'm>> = None;

    cursor.skip_record_sep();
    while cursor.pos < end {
        check_cancel(cancel)?;
        let item_start = cursor.pos;
        match cursor.peek() {
            Some(b'[') => {
                let remaining = end - cursor.pos;
                if allow_parallel && threads > 1 && remaining >= PARALLEL_THRESHOLD {
                    if let Some(mut c) = current.take() {
                        c.part.flush(growth)?;
                        chunks.push(c);
                    }
                    let body_start = cursor.pos + 1;
                    let (mut built, after) = parse_array_parallel(
                        text,
                        body_start,
                        end,
                        wanted,
                        fixed_names,
                        fixed_places,
                        growth,
                        None,
                        threads,
                        cancel,
                    )?;
                    chunks.append(&mut built);
                    cursor.pos = after;
                } else {
                    let chunk = current.get_or_insert_with(|| {
                        Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        )
                    });
                    chunk.parse_array_sequential(&mut cursor, None)?;
                }
            }
            Some(b'{') => {
                // Parse top-level object: could be FeatureCollection, Topology, ArcGIS JSON,
                // Feature, or bare Geometry.
                let parsed_fc = try_parse_top_object(
                    &mut cursor,
                    wanted,
                    fixed_names,
                    fixed_places,
                    growth,
                    threads,
                    allow_parallel,
                    &mut current,
                    &mut chunks,
                )?;
                if !parsed_fc {
                    // Not a FeatureCollection: reset to object start and parse as a normal zone item.
                    cursor.pos = item_start;
                    let chunk = current.get_or_insert_with(|| {
                        Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        )
                    });
                    chunk.parse_item(&mut cursor, None)?;
                }
            }
            Some(_) => {
                let chunk = current.get_or_insert_with(|| {
                    Chunk::new(
                        wanted.include,
                        fixed_names,
                        fixed_places,
                        wanted.form,
                        growth,
                    )
                });
                chunk.parse_item(&mut cursor, None)?;
            }
            None => break,
        }
        cursor.skip_record_sep();

        // If we just parsed one top-level object and there is a large NDJSON / GeoJSONSeq tail
        // remaining, split the rest across all threads with zero pre-scan!
        if allow_parallel
            && threads > 1
            && cursor.pos < end
            && (end - cursor.pos) >= PARALLEL_THRESHOLD
        {
            if let Some(mut c) = current.take() {
                c.part.flush(growth)?;
                chunks.push(c);
            }
            let mut built = parse_ndjson_parallel(
                text,
                cursor.pos,
                end,
                wanted,
                fixed_names,
                fixed_places,
                growth,
                threads,
                cancel,
            )?;
            chunks.append(&mut built);
            break;
        }
    }

    if let Some(mut c) = current.take() {
        c.part.flush(growth)?;
        chunks.push(c);
    }
    Ok(chunks)
}

/// Inspect a top-level `{...}` object. If it is a `FeatureCollection` (or unsupported TopoJSON /
/// ArcGIS JSON), handle it in a single pass (parallelizing `"features"` when large) and return
/// `Ok(true)`. Otherwise return `Ok(false)` so caller parses the object as a single zone item.
#[allow(clippy::too_many_arguments)]
fn try_parse_top_object<'a, 'm>(
    cursor: &mut Cursor<'a>,
    wanted: &'m Wanted<'_>,
    fixed_names: &'m [String],
    fixed_places: &'m HashMap<&'m str, usize>,
    growth: &'m Growth,
    threads: usize,
    allow_parallel: bool,
    current: &mut Option<Chunk<'a, 'm>>,
    chunks: &mut Vec<Chunk<'a, 'm>>,
) -> Result<bool> {
    let obj_start = cursor.pos;
    cursor.pos += 1; // consume '{'
    cursor.skip_ws();
    if cursor.peek() == Some(b'}') {
        cursor.pos = obj_start;
        return Ok(false);
    }

    let mut kind: Option<Cow<'a, str>> = None;
    let mut col_crs: Option<&'a str> = None;
    let mut saw_type = false;
    let mut saw_crs = false;
    let mut had_features_key = false;
    let mut features_were_null = false;
    let mut features_bad_type = false;
    let mut fc_chunks_start: Option<usize> = None;
    let mut parsed_features_into_current = false;

    loop {
        cursor.skip_ws();
        let key = cursor.parse_string()?;
        cursor.skip_ws();
        cursor.expect(b':')?;
        cursor.skip_ws();
        match &*key {
            "type" => {
                if saw_type {
                    return Err(syntax("duplicate field `type`"));
                }
                saw_type = true;
                if cursor.peek() == Some(b'"') {
                    let parsed = cursor.parse_string()?;
                    match &*parsed {
                        "Topology" => bail!(unsupported("it is TopoJSON, and not GeoJSON")),
                        "FeatureCollection" => kind = Some(parsed),
                        _ if !had_features_key => {
                            // Fast exit for Feature / Polygon / MultiPolygon at top level!
                            cursor.pos = obj_start;
                            return Ok(false);
                        }
                        _ => kind = Some(parsed),
                    }
                } else {
                    cursor.skip_value(1)?;
                    if !had_features_key {
                        cursor.pos = obj_start;
                        return Ok(false);
                    }
                }
            }
            "crs" => {
                if saw_crs {
                    return Err(syntax("duplicate field `crs`"));
                }
                saw_crs = true;
                let raw = cursor.skip_value(1)?;
                col_crs = (raw != "null").then_some(raw);
            }
            "features" => {
                if had_features_key {
                    return Err(syntax("duplicate field `features`"));
                }
                had_features_key = true;
                if cursor.peek() == Some(b'n') {
                    cursor.consume_literal(b"null")?;
                    features_were_null = true;
                    features_bad_type = false;
                } else if cursor.peek() == Some(b'[') {
                    features_were_null = false;
                    features_bad_type = false;
                    // Stream/parallelize right now in one pass!
                    let remaining = cursor.end - cursor.pos;
                    if allow_parallel && threads > 1 && remaining >= PARALLEL_THRESHOLD {
                        if let Some(mut c) = current.take() {
                            c.part.flush(growth)?;
                            chunks.push(c);
                        }
                        let start_idx = chunks.len();
                        fc_chunks_start = Some(start_idx);
                        let body_start = cursor.pos + 1;
                        let (mut built, after) = parse_array_parallel(
                            cursor.text,
                            body_start,
                            cursor.end,
                            wanted,
                            fixed_names,
                            fixed_places,
                            growth,
                            col_crs,
                            threads,
                            cursor.cancel,
                        )?;
                        chunks.append(&mut built);
                        cursor.pos = after;
                    } else {
                        if let Some(mut c) = current.take() {
                            c.part.flush(growth)?;
                            chunks.push(c);
                        }
                        let chunk = current.get_or_insert_with(|| {
                            Chunk::new(
                                wanted.include,
                                fixed_names,
                                fixed_places,
                                wanted.form,
                                growth,
                            )
                        });
                        parsed_features_into_current = true;
                        chunk.parse_array_sequential(cursor, col_crs)?;
                    }
                } else {
                    // `"features"` is neither null nor array -> syntax/type error if FeatureCollection.
                    cursor.skip_value(1)?;
                    features_were_null = false;
                    features_bad_type = true;
                    if kind.as_deref() == Some("FeatureCollection") {
                        return Err(syntax("expected a features array"));
                    }
                }
            }
            "geometry" | "coordinates" | "geometries" if kind.is_none() && !had_features_key => {
                // Definitely a Feature or Geometry, not a FeatureCollection.
                cursor.pos = obj_start;
                return Ok(false);
            }
            _ => {
                cursor.skip_value(1)?;
            }
        }
        cursor.skip_ws();
        match cursor.peek() {
            Some(b',') => cursor.pos += 1,
            Some(b'}') => {
                cursor.pos += 1;
                break;
            }
            None => return Err(syntax("EOF while parsing an object")),
            Some(_) => {
                return Err(syntax(format!(
                    "expected `,` or `}}` at byte {}",
                    cursor.pos
                )));
            }
        }
    }

    match kind.as_deref() {
        Some("FeatureCollection") => {
            if features_bad_type {
                return Err(syntax("expected a features array"));
            }
            ensure!(
                had_features_key && !features_were_null,
                "the collection has no features"
            );
            // If `"crs"` appeared after `"features"`, backfill collection CRS on zones without one.
            if let Some(col_crs) = col_crs {
                if let Some(start_idx) = fc_chunks_start {
                    for chunk in &mut chunks[start_idx..] {
                        chunk.crs.fill_default(Some(col_crs));
                    }
                    if let Some(first) = chunks.get_mut(start_idx) {
                        first.first_collection_crs = first.first_collection_crs.or(Some(col_crs));
                    } else {
                        let mut empty = Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        );
                        empty.first_collection_crs = Some(col_crs);
                        chunks.push(empty);
                    }
                } else if parsed_features_into_current {
                    if let Some(chunk) = current.as_mut() {
                        chunk.crs.fill_default(Some(col_crs));
                        chunk.first_collection_crs = chunk.first_collection_crs.or(Some(col_crs));
                    }
                } else {
                    let chunk = current.get_or_insert_with(|| {
                        Chunk::new(
                            wanted.include,
                            fixed_names,
                            fixed_places,
                            wanted.form,
                            growth,
                        )
                    });
                    chunk.first_collection_crs = chunk.first_collection_crs.or(Some(col_crs));
                }
            }
            Ok(true)
        }
        Some("Topology") => bail!(unsupported("it is TopoJSON, and not GeoJSON")),
        None | Some("") if features_bad_type => Err(syntax("expected a features array")),
        None | Some("") if had_features_key && !features_were_null => {
            bail!(unsupported("it is the JSON of ArcGIS, and not GeoJSON"))
        }
        _ => {
            // Rare object that wasn't a FeatureCollection (e.g. a Feature with an unrelated
            // `"features"` field): roll back anything parsed into chunks/current and reparse.
            if let Some(start_idx) = fc_chunks_start {
                for removed in chunks.drain(start_idx..) {
                    growth.release(removed.part.counted);
                }
            }
            if parsed_features_into_current {
                if let Some(removed) = current.take() {
                    growth.release(removed.part.counted);
                }
            }
            cursor.pos = obj_start;
            Ok(false)
        }
    }
}

/// Merge chunks produced in parallel into `Features` without copying any property/outline bytes.
fn merge_chunks<'a, 'm>(
    chunks: Vec<Chunk<'a, 'm>>,
    wanted: &Wanted<'_>,
    fixed_names: &[String],
    fixed_places: &HashMap<&str, usize>,
    growth: &Growth,
    text: &str,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let mut total_zones = 0_usize;
    let mut crs_parts = Vec::with_capacity(chunks.len());
    let mut first_collection_crs: Option<&'a str> = None;
    for chunk in &chunks {
        first_collection_crs = first_collection_crs.or(chunk.first_collection_crs);
    }

    match wanted.include {
        Include::Nothing => {
            let mut outlines = Vec::with_capacity(chunks.len());
            for chunk in chunks {
                let n = chunk.zone_count();
                crs_parts.push((total_zones, chunk.crs));
                total_zones += n;
                outlines.push(chunk.part.outlines);
            }
            let (crs, warning) = resolve_crs(crs_parts, first_collection_crs)?;
            Ok(Features {
                outlines: Outlines(Items::new(outlines)),
                crs,
                implied_crs: warning.is_none().then_some(LONGITUDE_LATITUDE),
                warnings: warning.into_iter().collect(),
                ..Features::default()
            })
        }
        Include::These(_) => {
            let mut parts = Vec::with_capacity(chunks.len());
            let mut found_any = vec![false; fixed_names.len()];
            for chunk in chunks {
                let n = chunk.zone_count();
                crs_parts.push((total_zones, chunk.crs));
                total_zones += n;
                if let ColumnMode::These { was_found, .. } = chunk.mode {
                    for (dst, src) in found_any.iter_mut().zip(was_found) {
                        *dst |= src;
                    }
                }
                parts.push(chunk.part);
            }
            let (crs, warning) = resolve_crs(crs_parts, first_collection_crs)?;
            if total_zones > 0 && found_any.iter().any(|&f| !f) {
                let has = |name: &str| found_any[fixed_places[name]];
                let known = || discover_all_names(text, threads, cancel).unwrap_or_default();
                check_columns(fixed_names, has, known)?;
            }
            Ok(Features {
                crs,
                implied_crs: warning.is_none().then_some(LONGITUDE_LATITUDE),
                warnings: warning.into_iter().collect(),
                ..Features::from_parts(fixed_names.to_vec(), parts)
            })
        }
        Include::Everything => {
            // Merge column names in exact first-appearance order across chunks.
            let mut global_names: Vec<String> = Vec::new();
            let mut global_map: HashMap<String, usize> = HashMap::new();
            for chunk in &chunks {
                if let ColumnMode::All { names, .. } = &chunk.mode {
                    for name in names {
                        if !global_map.contains_key(name) {
                            let idx = global_names.len();
                            global_map.insert(name.clone(), idx);
                            global_names.push(name.clone());
                        }
                    }
                }
            }

            let mut columns: Vec<Vec<Piece>> = (0..global_names.len())
                .map(|_| Vec::with_capacity(chunks.len()))
                .collect();
            let mut outlines = Vec::with_capacity(chunks.len());

            for mut chunk in chunks {
                let n = chunk.zone_count();
                crs_parts.push((total_zones, chunk.crs));
                total_zones += n;
                outlines.push(chunk.part.outlines);
                if n == 0 {
                    continue;
                }
                let local_map = match chunk.mode {
                    ColumnMode::All { map, .. } => map,
                    _ => HashMap::new(),
                };
                // Move local column pieces into their global slots without copying bytes.
                let mut local_cols: Vec<Option<Piece>> =
                    chunk.part.columns.drain(..).map(Some).collect();
                for (g_idx, g_name) in global_names.iter().enumerate() {
                    if let Some(&l_idx) = local_map.get(g_name) {
                        columns[g_idx].push(local_cols[l_idx].take().unwrap());
                    } else {
                        let empty_bytes = (size_of::<Piece>() + n * size_of::<usize>()) as u64;
                        growth.add(empty_bytes)?;
                        columns[g_idx].push(Piece {
                            bytes: Vec::new(),
                            ends: vec![0; n],
                        });
                    }
                }
            }

            let (crs, warning) = resolve_crs(crs_parts, first_collection_crs)?;
            let columns = columns
                .into_iter()
                .map(|pieces| JsonColumn(Items::new(pieces)));
            Ok(Features {
                outlines: Outlines(Items::new(outlines)),
                crs,
                implied_crs: warning.is_none().then_some(LONGITUDE_LATITUDE),
                columns: global_names.into_iter().zip(columns).collect(),
                warnings: warning.into_iter().collect(),
                ..Features::default()
            })
        }
    }
}

fn resolve_crs<'a>(
    crs_parts: Vec<(usize, NamedCrs<'a>)>,
    first_collection_crs: Option<&'a str>,
) -> Result<(Option<String>, Option<String>)> {
    let crs = NamedCrs::common(crs_parts)?.unwrap_or(first_collection_crs);
    Ok(match crs.map(name_of).transpose() {
        Ok(crs) => (crs, None),
        Err(text) => (
            None,
            Some(format!("the zones name a CRS that is not known: {text}")),
        ),
    })
}

/// Cold error-path helper to list all available property column names when a requested column in
/// `Include::These` is missing.
#[cold]
fn discover_all_names(text: &str, threads: usize, cancel: &AtomicBool) -> Result<Vec<String>> {
    let wanted = Wanted {
        path: "",
        layer: None,
        include: &Include::Everything,
        values: false,
        form: Form::GeoJson,
    };
    let features = read_once(text, &wanted, threads, cancel)?;
    Ok(features.columns.into_iter().map(|(name, _)| name).collect())
}

fn read_once(
    text: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    let mut probe = Cursor::new(text, 0, text.len(), cancel);
    probe.skip_record_sep();
    ensure!(probe.pos < text.len(), "there is nothing in it");

    let fixed_names: Vec<String> = match wanted.include {
        Include::These(names) => {
            let mut seen = HashSet::new();
            names
                .iter()
                .filter(|name| seen.insert((*name).clone()))
                .cloned()
                .collect()
        }
        _ => Vec::new(),
    };
    let fixed_places: HashMap<&str, usize> =
        fixed_names.iter().map(String::as_str).zip(0..).collect();
    let growth = Growth::of(text.len() as u64);

    let chunks = parse_stream(
        text,
        probe.pos,
        text.len(),
        wanted,
        &fixed_names,
        &fixed_places,
        &growth,
        threads.max(1),
        true,
        cancel,
    )?;

    merge_chunks(
        chunks,
        wanted,
        &fixed_names,
        &fixed_places,
        &growth,
        text,
        threads.max(1),
        cancel,
    )
}

/// Read the zones in a text.
pub(super) fn read(
    text: &str,
    wanted: &Wanted<'_>,
    threads: usize,
    cancel: &AtomicBool,
) -> Result<Features> {
    match read_once(text, wanted, threads, cancel) {
        Ok(found) => Ok(found),
        Err(error) if error.is::<Unsupported>() => Err(error),
        Err(error) if error.is::<SyntaxError>() => {
            check_cancel(cancel)?;
            let Some(changed) = without_nan(text, cancel)? else {
                return Err(error);
            };
            read_once(&changed, wanted, threads, cancel)
        }
        Err(error) => Err(error),
    }
}
