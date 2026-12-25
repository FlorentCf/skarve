//! Properties of zones in dBase files (.dbf), which belong to shapefiles.
use super::{
    Piece,
    encodings::Encoding,
    input::{Bytes, Input},
    unsupported, write_json,
};
use anyhow::{Context, Result, bail, ensure};
use std::{borrow::Cow, str};

/// Types of columns with numbers and times that are not written as text, or whose values are in
/// another file.
const NOT_TEXT: &[u8] = b"IOBYT@+MGPWVQ0";

/// One column.
#[derive(Debug)]
pub(super) struct Field {
    pub name: String,
    kind: u8,
    /// Where it is in a row.
    from: usize,
    bytes: usize,
    decimals: u8,
}

/// A file with one row for each zone.
#[derive(Debug)]
pub(super) struct Table {
    input: Input,
    /// Where the first row begins.
    from: u64,
    row_bytes: usize,
    pub rows: u64,
    pub fields: Vec<Field>,
    encoding: Encoding,
}

impl Table {
    /// The `encoding` is that in the file with the suffix `.cpg`, if there is one.
    pub fn open(input: Input, encoding: Option<Encoding>) -> Result<Self> {
        let header = input.read(0, 32)?;
        let header = Bytes(&header);
        let rows = u64::from(header.u32(4)?);
        let [from, row_bytes] = [8, 10].map(|at| header.u16(at));
        let (from, row_bytes) = (usize::from(from?), usize::from(row_bytes?));
        ensure!(from > 32 && row_bytes > 0, "its header is damaged");
        let encoding = encoding.unwrap_or_else(|| Encoding::of_dbase(header.0[29]));
        let header = input.read(0, from)?;
        let mut fields: Vec<Field> = Vec::new();
        // The first byte of a row says whether it was deleted.
        let mut start = 1;
        for field in header[32..].chunks_exact(32) {
            if field[0] == b'\r' {
                break;
            }
            let name = field[..11].split(|byte| *byte == 0).next();
            let name = name.unwrap_or_default().trim_ascii();
            let name = encoding.decode(name, name.len() >= 10)?;
            let bytes = usize::from(field[16]);
            fields.push(Field {
                name: name.into_owned(),
                kind: field[11],
                from: start,
                bytes,
                decimals: field[17],
            });
            start += bytes;
        }
        ensure!(
            start <= row_bytes,
            "its rows are shorter than their columns together"
        );
        Ok(Self {
            from: from as u64,
            row_bytes,
            rows,
            fields,
            encoding,
            input,
        })
    }

    /// Some of the rows, as they are in the file.
    pub fn read(&self, first: u64, count: usize) -> Result<Rows<'_>> {
        let bytes = count.checked_mul(self.row_bytes).context("too many rows")?;
        let from = self.from + first * self.row_bytes as u64;
        Ok(Rows {
            table: self,
            bytes: self.input.read(from, bytes)?,
        })
    }

    pub fn check_unchanged(&self) -> Result<()> {
        self.input.check_unchanged()
    }

    /// How large the file is.
    pub fn bytes(&self) -> u64 {
        self.input.len()
    }
}

pub(super) struct Rows<'a> {
    table: &'a Table,
    bytes: Cow<'a, [u8]>,
}

impl Rows<'_> {
    fn row(&self, index: usize) -> &[u8] {
        &self.bytes[index * self.table.row_bytes..][..self.table.row_bytes]
    }

    /// Rows are only marked at first when they are deleted.
    pub fn is_deleted(&self, index: usize) -> bool {
        self.row(index)[0] == b'*'
    }

    /// Append the values of some columns.
    pub fn read(&self, index: usize, fields: &[&Field], columns: &mut [Piece]) -> Result<()> {
        let row = self.row(index);
        for (field, column) in fields.iter().zip(columns) {
            let value = &row[field.from..][..field.bytes];
            let written = column.push(|out| field.write(value, &self.table.encoding, out));
            written.with_context(|| format!("the column {}", field.name))?;
        }
        Ok(())
    }
}

impl Field {
    pub fn has_dates(&self) -> bool {
        self.kind == b'D'
    }

    /// Whether the values can be read. For those that cannot, other programs such as GDAL give wrong
    /// ones without saying it.
    pub fn check(&self) -> Result<()> {
        ensure!(
            !NOT_TEXT.contains(&self.kind),
            "the column {} has values of type {}, which cannot be read here; `include` can name the \
             others",
            self.name,
            char::from(self.kind)
        );
        Ok(())
    }

    /// Write a value as JSON, or nothing if it is missing.
    fn write(&self, bytes: &[u8], encoding: &Encoding, out: &mut Vec<u8>) -> Result<()> {
        let text = bytes.split(|byte| *byte == 0).next().unwrap_or_default();
        // Only spaces fill the rest of a column.
        let start = text.iter().position(|byte| *byte != b' ');
        let end = text.iter().rposition(|byte| *byte != b' ');
        let (Some(start), Some(end)) = (start, end) else {
            return Ok(());
        };
        let is_full = end + 1 == self.bytes;
        let bytes = &text[start..=end];
        let text = str::from_utf8(bytes).ok();
        match self.kind {
            // A number that did not fit was replaced by these.
            b'N' | b'F' if bytes[0] == b'*' => return Ok(()),
            b'N' | b'F' => {
                // Longer ones are not exact in most programs, which store them as if they had
                // decimals.
                let can_be_whole = self.decimals == 0 && self.bytes < 19;
                let whole = text.filter(|_| can_be_whole);
                if let Some(whole) = whole.and_then(|text| text.parse::<i64>().ok()) {
                    return write_json(whole, out);
                }
                if let Some(number) = text.and_then(|text| text.parse::<f64>().ok()) {
                    let number = Some(number).filter(|number| number.is_finite());
                    return number.map_or(Ok(()), |number| write_json(number, out));
                }
            }
            b'L' => match bytes {
                [b'T' | b't' | b'Y' | b'y'] => return write_json(true, out),
                [b'F' | b'f' | b'N' | b'n'] => return write_json(false, out),
                [b'?'] => return Ok(()),
                _ => {}
            },
            b'D' if bytes.iter().all(|byte| *byte == b'0') => return Ok(()),
            b'D' => {
                let is_date = bytes.len() == 8 && bytes.iter().all(u8::is_ascii_digit);
                if let Some(text) = text.filter(|_| is_date) {
                    let date = format!("{}-{}-{}", &text[..4], &text[4..6], &text[6..]);
                    return write_json(date, out);
                }
            }
            b'C' => {}
            other => bail!(unsupported(format!(
                "a type that is not known here ({:?})",
                char::from(other)
            ))),
        }
        // What has not the form that it should have stays as it is.
        write_json(encoding.decode(bytes, is_full)?, out)
    }
}
