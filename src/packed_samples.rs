//! Samples of types that the reducers do not have. They are unpacked right after a chunk of a
//! file is decoded.
use crate::source::RawScalarType;
use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Packed {
    /// Unsigned numbers of so many bits without gaps between them, beginning with the highest bit
    /// of the first byte. Every row begins with a new byte.
    Bits(u8),
    /// Floating-point numbers of 16 bits.
    Half,
    Int64,
    UInt64,
}

impl Packed {
    /// The smallest type that holds all values. The reducers know it.
    pub fn unpacked(self) -> RawScalarType {
        match self {
            Self::Bits(..=8) => RawScalarType::Byte,
            Self::Bits(_) => RawScalarType::UInt16,
            Self::Half => RawScalarType::Float32,
            // Numbers that it cannot hold are an error.
            Self::Int64 | Self::UInt64 => RawScalarType::Float64,
        }
    }

    pub fn row_bytes(self, samples: usize) -> usize {
        match self {
            Self::Bits(bits) => (samples * usize::from(bits)).div_ceil(8),
            Self::Half => samples * 2,
            Self::Int64 | Self::UInt64 => samples * 8,
        }
    }

    /// Unpack the first samples of a row, little-endian ones into little-endian ones. `missing`
    /// tells for each sample which whole number marks a missing value. It becomes NaN if a Float64
    /// cannot hold it.
    pub fn unpack_row(
        self,
        stored: &[u8],
        row: &mut [u8],
        missing: impl Fn(usize) -> Option<i128>,
    ) -> Result<()> {
        match self {
            Self::Bits(1) => {
                for (bits, samples) in stored.iter().zip(row.chunks_mut(8)) {
                    for (i, sample) in samples.iter_mut().enumerate() {
                        *sample = bits >> (7 - i) & 1;
                    }
                }
            }
            Self::Bits(bits) => {
                let bits = usize::from(bits);
                let sample = |i: usize| {
                    // At most 16 bits lie in at most 3 bytes.
                    let first = i * bits;
                    let bytes = [0, 1, 2].map(|b| stored.get(first / 8 + b).copied().unwrap_or(0));
                    let window = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], 0]);
                    (window << (first % 8) >> (32 - bits)) as u16
                };
                if bits <= 8 {
                    for (i, value) in row.iter_mut().enumerate() {
                        *value = sample(i) as u8;
                    }
                } else {
                    for (i, value) in row.as_chunks_mut().0.iter_mut().enumerate() {
                        *value = sample(i).to_le_bytes();
                    }
                }
            }
            Self::Half => {
                let halves = stored.as_chunks().0.iter().map(|b| u16::from_le_bytes(*b));
                for (value, half) in row.as_chunks_mut().0.iter_mut().zip(halves) {
                    *value = half_to_float(half).to_le_bytes();
                }
            }
            Self::Int64 | Self::UInt64 => {
                let stored = stored.as_chunks().0.iter().map(|bytes| match self {
                    Self::Int64 => i128::from(i64::from_le_bytes(*bytes)),
                    _ => i128::from(u64::from_le_bytes(*bytes)),
                });
                for (i, (value, number)) in row.as_chunks_mut().0.iter_mut().zip(stored).enumerate()
                {
                    let mut unpacked = number as f64;
                    if unpacked as i128 != number {
                        if missing(i) != Some(number) {
                            bail!(
                                "the raster has the integer {number}, which is too long to be \
                                 represented exactly"
                            );
                        }
                        unpacked = f64::NAN;
                    }
                    *value = unpacked.to_le_bytes();
                }
            }
        }
        Ok(())
    }
}

/// Every such number is also a Float32.
pub(crate) fn half_to_float(half: u16) -> f32 {
    let sign = u32::from(half & 0x8000) << 16;
    let magnitude = u32::from(half & 0x7fff);
    let bits = match magnitude {
        // Tiny numbers are so many times 2^-24.
        0..0x400 => (magnitude as f32 * f32::from_bits(0x3380_0000)).to_bits(),
        // The exponent has another origin.
        0x400..0x7c00 => (magnitude << 13) + ((127 - 15) << 23),
        // Infinity and NaN.
        _ => (magnitude << 13) | 0x7f80_0000,
    };
    f32::from_bits(sign | bits)
}

/// The value that a number gets if it is stored with 16 bits. Numbers that are too large for that
/// stay the same.
pub(crate) fn nearest_half(number: f64) -> f64 {
    // The distance between neighbors is a power of two. The smallest numbers have the same one.
    let exponent = (number.abs().max(2_f64.powi(-14)).log2().floor()) as i32;
    let step = 2_f64.powi(exponent - 10);
    let nearest = (number / step).round_ties_even() * step;
    if nearest.abs() <= 65504. {
        nearest
    } else {
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unpack(packed: Packed, stored: &[u8], samples: usize) -> Vec<f64> {
        let width = packed.unpacked().byte_width();
        let mut row = vec![0; samples * width];
        packed.unpack_row(stored, &mut row, |_| Some(-7)).unwrap();
        let value = |bytes: &[u8]| match packed.unpacked() {
            RawScalarType::Byte => f64::from(bytes[0]),
            RawScalarType::UInt16 => f64::from(u16::from_le_bytes(bytes.try_into().unwrap())),
            RawScalarType::Float32 => f64::from(f32::from_le_bytes(bytes.try_into().unwrap())),
            _ => f64::from_le_bytes(bytes.try_into().unwrap()),
        };
        row.chunks(width).map(value).collect()
    }

    #[test]
    fn bits_are_unpacked_from_the_highest_one_on() {
        for bits in 1..=16_u8 {
            let largest = u32::MAX >> (32 - bits);
            let numbers: Vec<u32> = (0..21).map(|i| (i * 7919 + i * i) & largest).collect();
            let text: String = (numbers.iter())
                .map(|n| format!("{n:0width$b}", width = usize::from(bits)))
                .collect();
            let bytes = text.as_bytes().chunks(8).map(|bits| {
                let bits = std::str::from_utf8(bits).unwrap();
                u8::from_str_radix(&format!("{bits:0<8}"), 2).unwrap()
            });
            let stored: Vec<u8> = bytes.collect();
            let packed = Packed::Bits(bits);
            assert_eq!(stored.len(), packed.row_bytes(numbers.len()));
            let expected: Vec<f64> = numbers.iter().map(|&n| f64::from(n)).collect();
            assert_eq!(
                unpack(packed, &stored, numbers.len()),
                expected,
                "{bits} bits"
            );
        }
    }

    #[test]
    fn halves_become_the_same_number() {
        for (half, float) in [
            (0x0000, 0.),
            (0x0001, 2_f64.powi(-24)),
            (0x03ff, 1023. * 2_f64.powi(-24)),
            (0x0400, 2_f64.powi(-14)),
            (0x3555, 0.333_251_953_125),
            (0x3c00, 1.),
            (0xc000, -2.),
            (0x7bff, 65504.),
            (0xfc00, f64::NEG_INFINITY),
        ] {
            assert_eq!(f64::from(half_to_float(half)), float);
        }
        assert!(half_to_float(0x7e00).is_nan() && half_to_float(0xfc01).is_nan());
        assert!(half_to_float(0x8000).is_sign_negative());
        // They grow with their bits.
        assert!((0..0x7c00).map(half_to_float).is_sorted_by(|a, b| a < b));
    }

    #[test]
    fn numbers_are_rounded_to_halves() {
        for (one, next) in (0..0x7c00)
            .map(|half| (half, half + 1))
            .filter(|p| p.1 < 0x7c00)
        {
            let [one, next] = [one, next].map(|half| f64::from(half_to_float(half)));
            assert_eq!(nearest_half(one), one);
            let step = next - one;
            assert_eq!(nearest_half(-one - 0.499 * step), -one);
            assert_eq!(nearest_half(one + 0.501 * step), next);
        }
        assert_eq!(nearest_half(-9999.), -10_000.);
        assert_eq!(nearest_half(2049.), 2048.);
        for other in [1e6, -65535., f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(nearest_half(other), other);
        }
        assert!(nearest_half(f64::NAN).is_nan());
    }

    #[test]
    fn whole_numbers_of_64_bits_are_exact_or_an_error() {
        let bytes =
            |numbers: &[i64]| -> Vec<u8> { numbers.iter().flat_map(|n| n.to_le_bytes()).collect() };
        let numbers = [0, -1, 1 << 53, -(1 << 53), -7, i64::MIN];
        let values = unpack(Packed::Int64, &bytes(&numbers), 6);
        assert_eq!(values, numbers.map(|number| number as f64));
        let mut row = [0; 8];
        for (packed, number) in [
            (Packed::Int64, (1 << 53) + 1),
            (Packed::Int64, i64::MAX),
            (Packed::UInt64, -1),
        ] {
            let stored = bytes(&[number]);
            let error = packed.unpack_row(&stored, &mut row, |_| Some(5));
            let error = error.unwrap_err().to_string();
            assert!(error.contains("too long to be represented"), "{error}");
        }
        let stored = bytes(&[-1]);
        let missing = |_| Some(i128::from(u64::MAX));
        (Packed::UInt64.unpack_row(&stored, &mut row, missing)).unwrap();
        assert!(f64::from_le_bytes(row).is_nan());
    }
}
