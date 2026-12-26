//! The pages of a column. Each of them is compressed on its own.
use super::{
    super::{
        Growth, Piece,
        input::{Input, Nearby},
        unsupported,
    },
    Target,
    footer::{Chunk, Leaf},
    thrift,
    values::{PLAIN, Values, levels, runs},
};
use crate::{
    decompress::{Codec, fill_exactly},
    lz::{lz4, snappy},
};
use anyhow::{Context, Result, bail, ensure};
use flate2::Crc;

/// What a page says about itself.
#[derive(Clone, Debug, Default)]
pub(super) struct Page {
    /// Where it is in the file, and how many bytes it has there and after decompression.
    from: u64,
    packed: usize,
    bytes: usize,
    checksum: Option<u32>,
    /// How many values there are, with those that are missing.
    values: usize,
    encoding: i64,
    /// How many bytes of levels are in front of the values without being compressed. Otherwise
    /// each list of them has its length in front of it.
    levels: Option<[usize; 2]>,
    /// Whether these lists begin with their most important bits, without a length.
    are_old: [bool; 2],
    /// Whether nothing else is compressed, either.
    is_plain: bool,
    kind: i64,
}

const DATA: i64 = 0;
const DICTIONARY: i64 = 2;
const NEWER_DATA: i64 = 3;

/// The pages of a column in a group of rows.
#[derive(Debug, Default)]
pub(super) struct Pages {
    codec: i64,
    /// Different values, to which the pages can refer.
    dictionary: Option<Page>,
    pub data: Vec<Page>,
}

/// What is in a page.
#[derive(Debug, Default)]
pub(super) struct Content {
    /// All values, of which those that are missing are empty.
    pub values: Piece,
    /// Of each value: how much of what it is in is there, and in which list it begins a new item.
    pub defined: Vec<u8>,
    pub repeated: Vec<u8>,
}

impl Page {
    /// Read the description of a page, and return how many bytes that has.
    fn read(bytes: &[u8]) -> Result<(Self, usize)> {
        let mut page = Self::default();
        let size = |number: u64| usize::try_from(number).context("a page is too large");
        let length = thrift::read(bytes, |number, value| {
            match number {
                1 => page.kind = value.int()?,
                2 => page.bytes = size(value.count()?)?,
                3 => page.packed = size(value.count()?)?,
                4 => page.checksum = Some(value.int()? as u32),
                5 | 7 => {
                    let is_data = number == 5;
                    return value.members(|number, value| {
                        match number {
                            1 => page.values = size(value.count()?)?,
                            2 => page.encoding = value.int()?,
                            3 | 4 if is_data => {
                                page.are_old[4 - number as usize] = value.int()? == 4;
                            }
                            _ => value.skip()?,
                        }
                        Ok(())
                    });
                }
                8 => {
                    let (mut defined, mut repeated) = (0, 0);
                    value.members(|number, value| {
                        match number {
                            1 => page.values = size(value.count()?)?,
                            4 => page.encoding = value.int()?,
                            5 => defined = size(value.count()?)?,
                            6 => repeated = size(value.count()?)?,
                            7 => page.is_plain = !value.flag()?,
                            _ => value.skip()?,
                        }
                        Ok(())
                    })?;
                    page.levels = Some([repeated, defined]);
                }
                _ => value.skip()?,
            }
            Ok(())
        })?;
        Ok((page, length))
    }

    /// Get the bytes of the page. They are written to `buffer` if they are compressed.
    fn unpack<'a>(
        &self,
        codec: i64,
        packed: &'a [u8],
        buffer: &'a mut Vec<u8>,
        growth: &Growth,
    ) -> Result<&'a [u8]> {
        if let Some(checksum) = self.checksum {
            let mut found = Crc::new();
            found.update(packed);
            ensure!(
                found.sum() == checksum,
                "the file is damaged: a page has the wrong checksum"
            );
        }
        if codec == 0 || self.is_plain {
            return Ok(packed);
        }
        growth.add(self.bytes as u64)?;
        let [rep, def] = self.levels.unwrap_or_default();
        let levels = rep
            .checked_add(def)
            .context("the file is damaged: a page ends too early")?;
        let (levels, packed) = packed
            .split_at_checked(levels)
            .context("the file is damaged: a page ends too early")?;
        buffer.resize(self.bytes, 0);
        let (first, rest) = buffer
            .split_at_mut_checked(levels.len())
            .context("the file is damaged: a page ends too early")?;
        first.copy_from_slice(levels);
        if !rest.is_empty() {
            decompress(codec, packed, rest)?;
        }
        Ok(buffer)
    }
}

/// Decompress a page that has as many bytes as `out`.
pub(super) fn decompress(codec: i64, packed: &[u8], out: &mut [u8]) -> Result<()> {
    let written = match codec {
        1 => snappy(packed, out)?,
        2 => return fill_exactly(Codec::Gzip, packed, out),
        // Hadoop writes how many bytes there are in front of each block.
        5 => match lz4_blocks(packed, out) {
            Ok(written) if written == out.len() => written,
            _ => lz4(packed, out)?,
        },
        6 => return fill_exactly(Codec::Zstd, packed, out),
        7 => lz4(packed, out)?,
        3 => bail!(unsupported(
            "it is compressed with LZO, which is not known here"
        )),
        4 => bail!(unsupported(
            "it is compressed with Brotli, which is not known here"
        )),
        other => bail!(unsupported(format!(
            "it is compressed in the way {other}, which is not known here"
        ))),
    };
    ensure!(
        written == out.len(),
        "the file is damaged: a page has {written} bytes instead of {}",
        out.len()
    );
    Ok(())
}

fn lz4_blocks(packed: &[u8], out: &mut [u8]) -> Result<usize> {
    let mut rest = thrift::Rest(packed);
    let size = |rest: &mut thrift::Rest<'_>| -> Result<usize> {
        Ok(u32::from_be_bytes(rest.take(4)?.try_into()?) as usize)
    };
    let mut written = 0;
    while !rest.0.is_empty() {
        let bytes = size(&mut rest)?;
        let block = out.get_mut(written..).and_then(|out| out.get_mut(..bytes));
        let block = block.context("a block has more bytes than expected")?;
        let mut done = 0;
        while done < bytes {
            let packed = size(&mut rest)?;
            let more = lz4(rest.take(packed)?, &mut block[done..])?;
            ensure!(more > 0, "a block has fewer bytes than expected");
            done += more;
        }
        written += bytes;
    }
    Ok(written)
}

impl Pages {
    /// Find the pages of a column.
    pub fn find(input: &Input, chunk: &Chunk, growth: &Growth) -> Result<Self> {
        let mut found = Self {
            codec: chunk.codec,
            ..Self::default()
        };
        let end = chunk.from.saturating_add(chunk.bytes);
        let mut nearby = Nearby::new(input);
        let (mut at, mut values) = (chunk.from, 0);
        while values < chunk.values {
            ensure!(at < end, "the file is damaged: a column has too few values");
            // Most descriptions are short, but there can be long values in them.
            let mut size = 1_u64 << 8;
            let (mut page, length) = loop {
                let want = usize::try_from(size.min(end - at)).context("a page is too large")?;
                let page = Page::read(nearby.read(at, want)?);
                match page {
                    Ok(page) => break page,
                    Err(error)
                        if size >= end - at || !error.to_string().contains("ends too early") =>
                    {
                        return Err(error);
                    }
                    Err(_) => {
                        let next = size.saturating_mul(16).min(end - at);
                        growth.add(next - size)?;
                        size = next;
                    }
                }
            };
            // There can be nothing in it.
            growth.add((size_of::<Page>() + size_of::<Content>()) as u64)?;
            page.from = at + length as u64;
            at = page.from.saturating_add(page.packed as u64);
            ensure!(at <= end, "the file is damaged: a page ends too late");
            match page.kind {
                DATA | NEWER_DATA => {
                    values += page.values as u64;
                    found.data.push(page);
                }
                DICTIONARY => found.dictionary = Some(page),
                // Such as an index.
                _ => {}
            }
        }
        ensure!(
            values == chunk.values,
            "the file is damaged: a column has too many values"
        );
        Ok(found)
    }

    /// Read the different values that pages refer to.
    pub fn read_dictionary(
        &self,
        input: &Input,
        leaf: &Leaf,
        target: Target,
        growth: &Growth,
    ) -> Result<Option<Piece>> {
        let Some(page) = &self.dictionary else {
            return Ok(None);
        };
        growth.add((page.values as u64).saturating_mul(8))?;
        let (packed, mut buffer) = (input.read(page.from, page.packed)?, Vec::new());
        let bytes = page.unpack(self.codec, &packed, &mut buffer, growth)?;
        let mut values = Values::new(PLAIN, leaf.physical, bytes, page.values, growth)?;
        let mut piece = Piece::default();
        let mut counted = 0;
        for _ in 0..page.values {
            piece.push(|out| target.write(leaf, values.next()?, out))?;
            count(&piece, &mut counted, growth)?;
        }
        flush(&piece, &mut counted, growth)?;
        Ok(Some(piece))
    }

    /// Read one of the pages. `buffer` is only here so that its memory can be used again.
    pub fn read(
        &self,
        number: usize,
        input: &Input,
        leaf: &Leaf,
        dictionary: Option<&Piece>,
        target: Target,
        growth: &Growth,
        buffer: &mut Vec<u8>,
    ) -> Result<Content> {
        let page = &self.data[number];
        growth.add((page.values as u64).saturating_mul(8))?;
        let packed = input.read(page.from, page.packed)?;
        let mut rest = thrift::Rest(page.unpack(self.codec, &packed, buffer, growth)?);
        let mut read_levels = |most: u8, place: usize| -> Result<Vec<u8>> {
            ensure!(
                most == 0 || !page.are_old[place],
                unsupported("its lists are stored in an old way")
            );
            let bytes = match page.levels {
                Some(lengths) => rest.take(lengths[place])?,
                None if most > 0 => rest.take_long()?,
                None => &[],
            };
            match most {
                0 => Ok(Vec::new()),
                _ => levels(bytes, most, page.values, growth),
            }
        };
        let repeated = read_levels(leaf.most_repeated, 0)?;
        let defined = read_levels(leaf.most_defined, 1)?;
        let is_there = |level: &&u8| **level == leaf.most_defined;
        let there = match leaf.most_defined {
            0 => page.values,
            _ => defined.iter().filter(is_there).count(),
        };
        let mut values = Piece::default();
        values.ends.reserve_exact(page.values);
        let mut counted = 0;
        let mut add_all = |next: &mut dyn FnMut(&mut Vec<u8>) -> Result<()>| -> Result<()> {
            for i in 0..page.values {
                if there == page.values || defined[i] == leaf.most_defined {
                    values.push(&mut *next)?;
                    count(&values, &mut counted, growth)?;
                } else {
                    values.ends.push(values.bytes.len());
                }
            }
            flush(&values, &mut counted, growth)?;
            Ok(())
        };
        if matches!(page.encoding, 2 | 8) {
            let dictionary = dictionary
                .context("the file is damaged: a column has no list of its different values")?;
            growth.add((there as u64).saturating_mul(size_of::<u32>() as u64))?;
            let mut places = Vec::with_capacity(there);
            if there > 0 {
                let width = usize::from(rest.byte()?);
                runs(rest, width, there, |place, times| {
                    match times {
                        1 => places.push(place),
                        _ => places.resize(places.len() + times, place),
                    }
                    Ok(())
                })?;
            }
            let mut places = places.into_iter();
            add_all(&mut |out| {
                let place = places.next().map(|place| place as usize);
                let value = place.and_then(|place| dictionary.get(place));
                out.extend(value.context("the file is damaged: a value is not in the list")?);
                Ok(())
            })?;
        } else {
            let mut plain = Values::new(page.encoding, leaf.physical, rest.0, there, growth)?;
            add_all(&mut |out| target.write(leaf, plain.next()?, out))?;
        }
        values.bytes.shrink_to_fit();
        Ok(Content {
            values,
            defined,
            repeated,
        })
    }
}

/// Count what has become more, as soon as it is worth it.
pub(super) fn count(piece: &Piece, counted: &mut usize, growth: &Growth) -> Result<()> {
    let more = piece.bytes.len() - *counted;
    if more >= 1 << 16 {
        growth.add(more as u64)?;
        *counted = piece.bytes.len();
    }
    Ok(())
}

/// Count whatever remained below the threshold at the end of a page or piece.
pub(super) fn flush(piece: &Piece, counted: &mut usize, growth: &Growth) -> Result<()> {
    let more = piece.bytes.len() - *counted;
    if more > 0 {
        growth.add(more as u64)?;
        *counted = piece.bytes.len();
    }
    Ok(())
}
