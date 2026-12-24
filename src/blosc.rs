//! Chunks that C-Blosc 1 compressed, as in many Zarr files.
//!
//! A chunk has a header, the place of each block, and the blocks. A block can consist of one
//! stream for each byte of a number, and its bytes or bits can be sorted by their place in the
//! numbers ("shuffled").

use crate::{
    decompress::{Codec, fill_exactly},
    io::geotiff_native::{unshuffle_2_planes, unshuffle_4_planes},
    vectors::wide_vectors,
};
use anyhow::{Context, Result, bail, ensure};
use std::ops::Range;

const HEADER: usize = 16;

// What the flags in the header say.
const BYTES_ARE_SORTED: u8 = 1;
const NOT_COMPRESSED: u8 = 1 << 1;
const BITS_ARE_SORTED: u8 = 1 << 2;
const DIFFERENCES: u8 = 1 << 3;
const ONE_STREAM: u8 = 1 << 4;

/// How many bytes a chunk has after decompression.
pub(crate) fn size(input: &[u8]) -> Result<usize> {
    Ok(number(input, 4)?)
}

/// Decompress a chunk that has as many bytes as `out`.
pub(crate) fn decompress(input: &[u8], out: &mut [u8]) -> Result<()> {
    ensure!(
        input.len() >= HEADER,
        "the header of a Blosc chunk is cut off"
    );
    let (version, flags, item) = (input[0], input[2], input[3] as usize);
    let (block_bytes, end) = (number(input, 8)?, number(input, 12)?);
    ensure!(
        matches!(version, 1 | 2),
        "Blosc format {version} is not supported"
    );
    ensure!(
        size(input)? == out.len(),
        "a Blosc chunk has {} bytes instead of {}",
        size(input)?,
        out.len()
    );
    let input = input
        .get(..end)
        .filter(|input| input.len() >= HEADER)
        .context("a Blosc chunk is cut off")?;
    ensure!(
        flags & DIFFERENCES == 0,
        "Blosc's delta filter is not supported"
    );
    if out.is_empty() {
        return Ok(());
    }
    if flags & NOT_COMPRESSED != 0 {
        let bytes = input[HEADER..].get(..out.len());
        out.copy_from_slice(bytes.context("a Blosc chunk is cut off")?);
        return Ok(());
    }
    ensure!(
        block_bytes > 0 && item > 0,
        "the header of a Blosc chunk is damaged"
    );
    let (by_byte, by_bit) = (flags & BYTES_ARE_SORTED != 0, flags & BITS_ARE_SORTED != 0);
    ensure!(
        !(by_byte && by_bit),
        "the header of a Blosc chunk is damaged"
    );
    let by_byte = by_byte && item > 1;
    let mut sorted = vec![
        0;
        if by_byte || by_bit {
            block_bytes.min(out.len())
        } else {
            0
        }
    ];
    for (i, block) in out.chunks_mut(block_bytes).enumerate() {
        let start = number(input, HEADER + 4 * i)?;
        let streams = input.get(start..).context("a Blosc chunk is cut off")?;
        // C-Blosc does not split small blocks, not even if the flag is missing.
        let split = flags & ONE_STREAM == 0
            && item <= 16
            && block.len() / item >= 128
            && block.len() == block_bytes;
        let parts = if split { item } else { 1 };
        if by_byte || by_bit {
            let sorted = &mut sorted[..block.len()];
            decompress_block(flags >> 5, streams, parts, sorted)?;
            if by_byte {
                join_bytes(item, sorted, block);
            } else {
                join_bits(item, sorted, block);
            }
        } else {
            decompress_block(flags >> 5, streams, parts, block)?;
        }
    }
    Ok(())
}

/// Decompress a block that consists of a number of streams of the same size.
fn decompress_block(codec: u8, mut input: &[u8], streams: usize, block: &mut [u8]) -> Result<()> {
    ensure!(
        block.len() % streams == 0,
        "the header of a Blosc chunk is damaged"
    );
    for out in block.chunks_exact_mut(block.len() / streams) {
        let bytes = number(input, 0)?;
        let stream = input[4..]
            .get(..bytes)
            .context("a Blosc chunk is cut off")?;
        input = &input[4 + bytes..];
        if bytes == out.len() {
            // It could not become smaller.
            out.copy_from_slice(stream);
            continue;
        }
        let written = match codec {
            0 => blosclz(stream, out)?,
            1 => lz4(stream, out)?,
            2 => bail!("Snappy inside of Blosc is not supported"),
            3 => fill_exactly(Codec::Zlib, stream, out).map(|()| out.len())?,
            4 => fill_exactly(Codec::Zstd, stream, out).map(|()| out.len())?,
            other => bail!("codec {other} inside of Blosc is not known"),
        };
        ensure!(
            written == out.len(),
            "a Blosc block has {written} bytes instead of {}",
            out.len()
        );
    }
    Ok(())
}

/// The whole number of 4 bytes at a place.
fn number(input: &[u8], at: usize) -> Result<usize> {
    let bytes = input.get(at..at + 4).context("a Blosc chunk is cut off")?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
}

/// Decompress LZ4 data, and return the number of bytes.
fn lz4(input: &[u8], out: &mut [u8]) -> Result<usize> {
    let (mut from, mut to) = (0, 0);
    loop {
        let token = *input.get(from).context("LZ4 data is cut off")? as usize;
        from += 1;
        let literals = longer(input, &mut from, token >> 4, 15)?;
        copy(input, from..from.saturating_add(literals), out, to)?;
        (from, to) = (from + literals, to + literals);
        if from == input.len() {
            return Ok(to);
        }
        let distance = input.get(from..from + 2).context("LZ4 data is cut off")?;
        let distance = u16::from_le_bytes([distance[0], distance[1]]) as usize;
        from += 2;
        let length = longer(input, &mut from, token & 15, 15)?.saturating_add(4);
        repeat(out, to, distance, length)?;
        to += length;
    }
}

/// Decompress data of Blosc's own format, and return the number of bytes.
fn blosclz(input: &[u8], out: &mut [u8]) -> Result<usize> {
    let next = |from: &mut usize| -> Result<usize> {
        let byte = *input.get(*from).context("BloscLZ data is cut off")?;
        *from += 1;
        Ok(byte as usize)
    };
    let (mut from, mut to) = (0, 0);
    // The first token is always about literals.
    let mut token = next(&mut from)? & 31;
    loop {
        if token < 32 {
            let literals = token + 1;
            copy(input, from..from + literals, out, to)?;
            (from, to) = (from + literals, to + literals);
        } else {
            let length = longer(input, &mut from, (token >> 5) - 1, 6)?.saturating_add(3);
            let (high, low) = (token & 31, next(&mut from)?);
            let mut distance = (high << 8) + low + 1;
            if (high, low) == (31, 255) {
                distance += (next(&mut from)? << 8) + next(&mut from)?;
            }
            repeat(out, to, distance, length)?;
            to += length;
        }
        if from == input.len() {
            return Ok(to);
        }
        token = next(&mut from)?;
    }
}

/// A length, to which the next bytes belong if it has its greatest value. The last one of them
/// is less than 255.
#[inline(always)]
fn longer(input: &[u8], from: &mut usize, mut length: usize, greatest: usize) -> Result<usize> {
    if length == greatest {
        loop {
            let more = *input.get(*from).context("compressed data is cut off")?;
            *from += 1;
            length = length.saturating_add(more as usize);
            if more != 255 {
                break;
            }
        }
    }
    Ok(length)
}

/// Copy bytes from the input.
#[inline(always)]
fn copy(input: &[u8], from: Range<usize>, out: &mut [u8], to: usize) -> Result<()> {
    if from.len() <= 16
        && let Some(source) = input.get(from.start..from.start + 16)
        && let Some(target) = out.get_mut(to..to + 16)
    {
        // Usually there are only a few. A copy of a fixed size is faster, even if it is larger.
        target.copy_from_slice(source);
        return Ok(());
    }
    let bytes = from.len();
    let source = input.get(from).context("compressed data is cut off")?;
    let target = out[to..].get_mut(..bytes);
    target
        .context("a block has more bytes than expected")?
        .copy_from_slice(source);
    Ok(())
}

/// Repeat the bytes that are some distance before `to`. They may reach beyond it.
#[inline(always)]
fn repeat(out: &mut [u8], to: usize, distance: usize, length: usize) -> Result<()> {
    ensure!((1..=to).contains(&distance), "compressed data is damaged");
    ensure!(
        length <= out.len() - to,
        "a block has more bytes than expected"
    );
    let (from, end) = (to - distance, to + length);
    if distance >= 16 && end + 16 <= out.len() {
        // As above.
        let mut done = 0;
        while done < length {
            out.copy_within(from + done..from + done + 16, to + done);
            done += 16;
        }
    } else if length <= 64 && end + 16 <= out.len() {
        repeat_pattern(out, to, distance, end);
    } else {
        // Each copy makes the pattern longer.
        let mut to = to;
        while to < end {
            let bytes = (to - from).min(end - to);
            out.copy_within(from..from + bytes, to);
            to += bytes;
        }
    }
    Ok(())
}

/// Repeat the bytes from a distance of less than 16. This may write up to 16 bytes too many.
fn repeat_pattern(out: &mut [u8], mut to: usize, distance: usize, end: usize) {
    let bytes: [u8; 16] = out[to - distance..][..16].try_into().unwrap();
    let mut pattern = u128::from_le_bytes(bytes) & !(u128::MAX << (8 * distance));
    let mut known = distance;
    while known < 16 {
        pattern |= pattern << (8 * known);
        known *= 2;
    }
    const WHOLE_PATTERNS: [usize; 16] =
        [0, 16, 16, 15, 16, 15, 12, 14, 16, 9, 10, 11, 12, 13, 14, 15];
    while to < end {
        out[to..to + 16].copy_from_slice(&pattern.to_le_bytes());
        to += WHOLE_PATTERNS[distance];
    }
}

/// Join the first, second, … bytes of all numbers to numbers of `item` bytes.
pub(crate) fn join_bytes(item: usize, sorted: &[u8], out: &mut [u8]) {
    let count = sorted.len() / item;
    let (sorted, rest) = sorted.split_at(count * item);
    let (out, end) = out.split_at_mut(count * item);
    end.copy_from_slice(rest);
    let place = |i: usize| &sorted[i * count..][..count];
    match item {
        1 => out.copy_from_slice(sorted),
        2 => unshuffle_2_planes(place(0), place(1), out),
        4 => unshuffle_4_planes(place(0), place(1), place(2), place(3), out),
        8 => join_8_bytes(sorted, out),
        _ => {
            for (i, number) in out.chunks_exact_mut(item).enumerate() {
                for (at, byte) in number.iter_mut().enumerate() {
                    *byte = sorted[at * count + i];
                }
            }
        }
    }
}

/// Join the first, second, … bits of all numbers to numbers of `item` bytes.
fn join_bits(item: usize, sorted: &[u8], out: &mut [u8]) {
    let count = sorted.len() / item;
    if count == 0 || count % 8 != 0 {
        // Then C-Blosc does not sort them.
        out.copy_from_slice(sorted);
        return;
    }
    if item == 1 {
        join_8_bits(sorted, out);
        return;
    }
    let mut bytes = vec![0; sorted.len()];
    let (whole, rest) = sorted.split_at(count * item);
    for (bits, bytes) in whole.chunks_exact(count).zip(bytes.chunks_exact_mut(count)) {
        join_8_bits(bits, bytes);
    }
    bytes[whole.len()..].copy_from_slice(rest);
    join_bytes(item, &bytes, out);
}

/// The 8 parts of a slice, and the results as numbers of 8 bytes.
#[inline(always)]
fn eighths<'a>(sorted: &'a [u8], out: &'a mut [u8]) -> ([&'a [u8]; 8], &'a mut [[u8; 8]]) {
    let count = sorted.len() / 8;
    let parts = std::array::from_fn(|i| &sorted[i * count..][..count]);
    (parts, &mut out.as_chunks_mut().0[..count])
}

wide_vectors! {
    /// Join numbers of 8 bytes.
    fn join_8_bytes(sorted: &[u8], out: &mut [u8]) {
        let ([a, b, c, d, e, f, g, h], out) = eighths(sorted, out);
        for (i, out) in out.iter_mut().enumerate() {
            *out = u64::from_le_bytes([a[i], b[i], c[i], d[i], e[i], f[i], g[i], h[i]]).to_le_bytes();
        }
    }
}

wide_vectors! {
    /// Join the first, second, … bits of all bytes to bytes.
    fn join_8_bits(sorted: &[u8], out: &mut [u8]) {
        let (parts, out) = eighths(sorted, out);
        for (i, out) in out.iter_mut().enumerate() {
            // The bits of a byte are those in the same place of 8 bytes: a matrix to transpose.
            let mut bits = 0;
            for (part, at) in parts.iter().zip(0..) {
                bits |= u64::from(part[i]) << (8 * at);
            }
            for (step, mask) in [(7, 0x00AA_00AA_00AA_00AA), (14, 0x0000_CCCC_0000_CCCC), (28, 0xF0F0_F0F0)] {
                let change = (bits ^ (bits >> step)) & mask;
                bits ^= change ^ (change << step);
            }
            *out = bits.to_le_bytes();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chunks that C-Blosc 1.21.7 wrote, and what they contain.
    fn chunks() -> Vec<(&'static str, Vec<u8>, Vec<u8>)> {
        let numbers = |count: usize, times: usize| -> Vec<u8> {
            let value = |i: usize| (i as f32 * 1.5 - 10.0).to_le_bytes();
            (0..count * times).flat_map(|i| value(i / times)).collect()
        };
        let text = [
            b"abcabcabcabcabcd".repeat(20),
            (0..60).collect(),
            b"xyxyxyxyxyxyxy".repeat(9),
            b"0".repeat(300),
        ];
        let few = numbers(64, 1);
        let many = numbers(20, 10);
        [
            (
                "LZ4, bytes",
                few.clone(),
                "0201310400010000000100007d00000014000000650000001f0001006cf7422008e0b0802080000060a0d0\
                 0018304860788894a0acb8c4d0dce8f400060c12181e242a30363c42484e545a60666c72787e8285888b8e\
                 9194979a9da0a3a6a9c1c1c0c0c0c0bf3f40404040414141414105001f4201000b504242424242",
            ),
            (
                "LZ4, bits",
                few,
                "0201340400010000000100008a00000014000000720000001f00010072f02fa8aa000000a0aaaa66660000\
                 a86a66664a4b02a066464b4b738c08684a8b738c830f2d46730c7cf003f0048a830f80ff03005c0cfc0f00\
                 00fcffc3f0ff0fc300c3c00000f0ffffffffc0000000100001020011c00600060800f0013fffffffffffff\
                 ff7f00000000000000",
            ),
            (
                "LZ4, bytes in streams",
                many.clone(),
                "020121042003000020030000af000000140000000b0000001f000100af5000000000000b0000001f000100\
                 af50000000000053000000152001001508010015e0010015b0010015800100053100152013002f80000100\
                 001560010015a0010015d00100063100151801001530010015480100054500256078010015880100a09494\
                 9494949494949494220000001fc10100001fc001001415bf0100153f01001f400100141f41010037504141\
                 414141",
            ),
            (
                "BloscLZ, bytes in streams",
                many,
                "020101042003000020030000c9000000140000000c0000002300000000e0b803020000000c000000230000\
                 0000e0b8030200000065000000232020202080030008e0000000e0e0000000b0e000000080e00000802d03\
                 20202020e00012018000e00a000060e0000000a0e0000000d0e00000e001300018e000000030e000000048\
                 e00000e00044016078e000000088e0000009949494949494949494942800000023c1c1c1c1e0060301c1c0\
                 e01d0001c0bfc00001bf3fc000013f40e01d00014041e0430002414141",
            ),
            (
                "BloscLZ, not sorted",
                text.concat(),
                "0201000126030000260300007b000000140000006300000025616263616263c005016364c0098012e0ff19\
                 0f1f64000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1e1f20212223242526\
                 2728292a2b2c2d2e2f303132333435363738393a3b7879e07201017930e0ff200002303030",
            ),
        ]
        .map(|(name, content, hex)| {
            let digits: Vec<u8> = hex.bytes().filter(u8::is_ascii_hexdigit).collect();
            let byte = |two: &[u8]| {
                u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap()
            };
            (name, content, digits.chunks(2).map(byte).collect())
        })
        .to_vec()
    }

    #[test]
    fn chunks_of_c_blosc() {
        for (name, content, chunk) in chunks() {
            assert_eq!(size(&chunk).unwrap(), content.len(), "{name}");
            let mut out = vec![0; content.len()];
            decompress(&chunk, &mut out).expect(name);
            assert!(out == content, "{name}");
            assert!(decompress(&chunk, &mut vec![0; content.len() + 1]).is_err());
        }
    }

    #[test]
    fn damaged_chunks_are_errors_or_other_values() {
        for (name, content, chunk) in chunks() {
            let mut out = vec![0; content.len()];
            for end in 0..chunk.len() {
                assert!(
                    decompress(&chunk[..end], &mut out).is_err(),
                    "{name}: {end}"
                );
            }
            for bit in 0..chunk.len() * 8 {
                let mut damaged = chunk.clone();
                damaged[bit / 8] ^= 1 << (bit % 8);
                let _ = decompress(&damaged, &mut out);
                let _ = decompress(&damaged[..bit / 8], &mut out);
            }
        }
    }

    #[test]
    fn sorted_bytes_and_bits_of_numbers() {
        for item in (1..=9).chain([16, 17]) {
            for bytes in (0..3 * item).chain([64 * item, 72 * item + 1, 331 * item, 400 * item]) {
                let numbers: Vec<u8> = (0..bytes).map(|i| (i * i / 7 + i) as u8).collect();
                let count = bytes / item;
                let (mut by_byte, mut by_bit) = (numbers.clone(), numbers.clone());
                for i in 0..count * item {
                    by_byte[i % item * count + i / item] = numbers[i];
                }
                if count % 8 == 0 {
                    by_bit[..count * item].fill(0);
                    for i in 0..count * item * 8 {
                        let (byte, bit) = (i / 8, i % 8);
                        let place = (byte % item * 8 + bit) * count + byte / item;
                        by_bit[place / 8] |= (numbers[byte] >> bit & 1) << (place % 8);
                    }
                }
                let mut out = vec![0; bytes];
                join_bytes(item, &by_byte, &mut out);
                assert!(out == numbers, "{bytes} bytes of {item}");
                out.fill(0);
                join_bits(item, &by_bit, &mut out);
                assert!(out == numbers, "the bits of {bytes} bytes of {item}");
            }
        }
    }

    #[test]
    fn repetitions_of_any_distance_and_length() {
        let start: Vec<u8> = (0..60).map(|i| (i * 7 + 1) as u8).collect();
        for distance in 1..=60 {
            for length in 0..150 {
                for room in [0, 1, 15, 16, 17, 40] {
                    let mut out = start.clone();
                    out.resize(60 + length + room, 0);
                    repeat(&mut out, 60, distance, length).unwrap();
                    for i in 0..length {
                        assert_eq!(out[60 + i], out[60 + i - distance]);
                    }
                    assert_eq!(out[..60], start);
                    assert!(repeat(&mut out, 60, distance, length + room + 1).is_err());
                }
            }
        }
        assert!(repeat(&mut [0; 100], 60, 61, 1).is_err());
        assert!(repeat(&mut [0; 100], 60, 0, 1).is_err());
    }
}
