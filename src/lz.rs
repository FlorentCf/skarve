//! Data in which some bytes stand for others before them: LZ4, Snappy, and Blosc's own format.
use anyhow::{Context, Result, ensure};
use std::ops::Range;

/// Decompress LZ4 data, and return the number of bytes.
pub(crate) fn lz4(input: &[u8], out: &mut [u8]) -> Result<usize> {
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

/// Decompress Snappy data, and return the number of bytes.
pub(crate) fn snappy(input: &[u8], out: &mut [u8]) -> Result<usize> {
    let cut_off = "Snappy data is cut off";
    let number = |from: usize, bytes: usize| -> Result<usize> {
        let mut number = [0; 4];
        let source = input.get(from..from + bytes).context(cut_off)?;
        number[..bytes].copy_from_slice(source);
        Ok(u32::from_le_bytes(number) as usize)
    };
    // First, it says how many bytes there are, with 7 bits in each byte.
    let (mut from, mut to, mut total) = (0usize, 0usize, 0u32);
    loop {
        let byte = number(from, 1)? as u32;
        ensure!(from < 4 || byte < 16, "Snappy data is damaged");
        total |= (byte & 127) << (7 * from);
        from += 1;
        if byte < 128 {
            break;
        }
        ensure!(from < 5, "Snappy data is damaged");
    }
    let total = usize::try_from(total).context("Snappy data is damaged")?;
    ensure!(
        total == out.len(),
        "a block has {total} bytes instead of {}",
        out.len()
    );
    while from < input.len() {
        let token = input[from] as usize;
        from += 1;
        if token & 3 == 0 {
            let mut literals = token >> 2;
            if literals >= 60 {
                let bytes = literals - 59;
                literals = number(from, bytes)?;
                from += bytes;
            }
            literals = literals.checked_add(1).context("Snappy data is damaged")?;
            copy(input, from..from.saturating_add(literals), out, to)?;
            (from, to) = (from + literals, to + literals);
            continue;
        }
        let (length, distance, bytes) = match token & 3 {
            1 => (4 + (token >> 2 & 7), token >> 5 << 8 | number(from, 1)?, 1),
            2 => (1 + (token >> 2), number(from, 2)?, 2),
            _ => (1 + (token >> 2), number(from, 4)?, 4),
        };
        from += bytes;
        repeat(out, to, distance, length)?;
        to += length;
    }
    Ok(to)
}

/// Decompress data of Blosc's own format, and return the number of bytes.
pub(crate) fn blosclz(input: &[u8], out: &mut [u8]) -> Result<usize> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coverage::tests::Random;

    /// A random number that is less than `end`.
    fn below(end: u64, random: &mut Random) -> u64 {
        random.next() % end
    }

    #[test]
    fn snappy_can_say_everything_in_several_ways() {
        let mut random = Random(6);
        for _ in 0..2000 {
            let (mut packed, mut out) = (Vec::new(), Vec::new());
            for _ in 0..below(12, &mut random) {
                if out.is_empty() || below(3, &mut random) == 0 {
                    let count = 1 + below(
                        [60, 300, 70_000][below(3, &mut random) as usize],
                        &mut random,
                    ) as usize;
                    let literals: Vec<u8> =
                        (0..count).map(|_| below(256, &mut random) as u8).collect();
                    let less = count - 1;
                    // Short lengths can be written like long ones, too.
                    let bytes = (1..4).find(|bytes| less >> (8 * bytes) == 0).unwrap();
                    match less < 60 && below(2, &mut random) == 0 {
                        true => packed.push((less << 2) as u8),
                        false => {
                            packed.push(((59 + bytes) << 2) as u8);
                            packed.extend(&less.to_le_bytes()[..bytes]);
                        }
                    }
                    packed.extend(&literals);
                    out.extend(literals);
                    continue;
                }
                let distance = 1 + below(out.len() as u64, &mut random) as usize;
                let length = 1 + below(64, &mut random) as usize;
                if (4..12).contains(&length) && distance < 1 << 11 && below(2, &mut random) == 0 {
                    packed.push((distance >> 8 << 5 | (length - 4) << 2 | 1) as u8);
                    packed.push(distance as u8);
                } else if distance < 1 << 16 && below(2, &mut random) == 0 {
                    packed.push(((length - 1) << 2 | 2) as u8);
                    packed.extend(&distance.to_le_bytes()[..2]);
                } else {
                    packed.push(((length - 1) << 2 | 3) as u8);
                    packed.extend(&distance.to_le_bytes()[..4]);
                }
                for _ in 0..length {
                    out.push(out[out.len() - distance]);
                }
            }
            let (mut total, mut whole) = (out.len(), Vec::new());
            while total > 127 {
                whole.push(total as u8 | 128);
                total >>= 7;
            }
            whole.push(total as u8);
            whole.extend(packed);
            let mut found = vec![0; out.len()];
            assert_eq!(snappy(&whole, &mut found).unwrap(), out.len());
            assert!(found == out);
            assert!(snappy(&whole, &mut vec![0; out.len() + 1]).is_err());
            if out.len() > 1 {
                let cut = snappy(&whole[..whole.len() - 1], &mut found);
                assert!(cut.is_err() || cut.is_ok_and(|count| count < out.len()));
            }
        }
        assert!(snappy(&[], &mut []).is_err());
        assert!(snappy(&[255; 9], &mut []).is_err());
        // Something before the start is repeated.
        assert!(snappy(&[1, 2, 1, 0], &mut [0]).is_err());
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
