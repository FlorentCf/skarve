//! Compressed blocks of a known size, as in TIFF, Zarr and ZIP files.
//!
//! libdeflate and zstd do the work if they are compiled in, with the feature `fast-codecs`. They
//! are 2 to 5 times as fast as the decoders written in Rust. Those remain for builds without the
//! feature, and for blocks that hold more or fewer bytes than expected.

use anyhow::{Context, Result, anyhow, ensure};
use flate2::{Decompress, FlushDecompress, Status, read::MultiGzDecoder};
use ruzstd::decoding::StreamingDecoder;
use std::{cell::RefCell, io::Read};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Codec {
    /// Without anything around it, as in ZIP files.
    Deflate,
    Zlib,
    Gzip,
    Zstd,
}

/// What became of a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Filled {
    pub(crate) bytes: usize,
    /// Whether the compressed data ends there. If not, there is more than fits into the buffer.
    pub(crate) ended: bool,
}

/// Decompress the start of a block, as much as fits into `out`.
pub(crate) fn fill(codec: Codec, input: &[u8], out: &mut [u8]) -> Result<Filled> {
    let damaged = || format!("the {codec:?} data of a block is damaged");
    #[cfg(feature = "fast-codecs")]
    if whole_block::decompress(codec, input, out).with_context(damaged)? {
        return Ok(Filled {
            bytes: out.len(),
            ended: true,
        });
    }
    stream(codec, input, out).with_context(damaged)
}

/// Decompress a block that has as many bytes as `out`.
pub(crate) fn fill_exactly(codec: Codec, input: &[u8], out: &mut [u8]) -> Result<()> {
    let filled = fill(codec, input, out)?;
    ensure!(
        filled.bytes == out.len(),
        "a {codec:?} block has {} bytes instead of {}",
        filled.bytes,
        out.len()
    );
    ensure!(
        filled.ended,
        "a {codec:?} block does not end after the expected {} bytes",
        out.len()
    );
    Ok(())
}

/// Decompress step by step, with the decoders written in Rust.
fn stream(codec: Codec, input: &[u8], out: &mut [u8]) -> Result<Filled> {
    thread_local! {
        static ZLIB: RefCell<Decompress> = RefCell::new(Decompress::new(true));
    }
    match codec {
        Codec::Deflate | Codec::Zlib => ZLIB.with_borrow_mut(|zlib| {
            zlib.reset(codec == Codec::Zlib);
            let status = zlib.decompress(input, out, FlushDecompress::Finish)?;
            Ok(Filled {
                bytes: zlib.total_out() as usize,
                ended: status == Status::StreamEnd,
            })
        }),
        Codec::Gzip => read(&mut MultiGzDecoder::new(input), out),
        Codec::Zstd => {
            let mut zstd = StreamingDecoder::new(input).map_err(|e| anyhow!("{e}"))?;
            let filled = read(&mut zstd, out)?;
            // The decoder leaves it to its user to compare them.
            if filled.ended
                && let Some(checksum) = zstd.decoder.get_checksum_from_data()
            {
                ensure!(
                    zstd.decoder.get_calculated_checksum() == Some(checksum),
                    "the checksum is wrong"
                );
            }
            Ok(filled)
        }
    }
}

fn read(decoder: &mut impl Read, out: &mut [u8]) -> Result<Filled> {
    let mut bytes = 0;
    while bytes < out.len() {
        match decoder.read(&mut out[bytes..])? {
            0 => return Ok(Filled { bytes, ended: true }),
            more => bytes += more,
        }
    }
    let ended = decoder.read(&mut [0])? == 0;
    Ok(Filled { bytes, ended })
}

/// The libraries written in C, which take a whole block at once.
#[cfg(feature = "fast-codecs")]
mod whole_block {
    use super::Codec;
    use anyhow::{Context, Result, anyhow};
    use libdeflate_sys::{
        libdeflate_alloc_decompressor, libdeflate_decompressor, libdeflate_deflate_decompress,
        libdeflate_free_decompressor, libdeflate_gzip_decompress, libdeflate_result,
        libdeflate_result_LIBDEFLATE_SUCCESS as SUCCESS, libdeflate_zlib_decompress,
    };
    use std::{cell::RefCell, ffi::c_void, ptr::NonNull};
    use zstd_safe::{
        DCtx, find_frame_compressed_size, get_error_name,
        zstd_sys::ZSTD_ErrorCode::ZSTD_error_dstSize_tooSmall,
    };

    /// Whether `out` holds the whole block now. Otherwise the block has more or fewer bytes, or
    /// is damaged, which the other decoders can tell apart.
    pub(super) fn decompress(codec: Codec, input: &[u8], out: &mut [u8]) -> Result<bool> {
        match codec {
            Codec::Deflate => inflate(libdeflate_deflate_decompress, input, out),
            Codec::Zlib => inflate(libdeflate_zlib_decompress, input, out),
            Codec::Gzip => inflate(libdeflate_gzip_decompress, input, out),
            Codec::Zstd => zstd(input, out),
        }
    }

    struct Decompressor(NonNull<libdeflate_decompressor>);
    impl Drop for Decompressor {
        fn drop(&mut self) {
            // SAFETY: libdeflate made it, and nothing uses it any more.
            unsafe { libdeflate_free_decompressor(self.0.as_ptr()) }
        }
    }

    /// A function of libdeflate. They all have the same form.
    type Inflate = unsafe extern "C" fn(
        *mut libdeflate_decompressor,
        *const c_void,
        usize,
        *mut c_void,
        usize,
        *mut usize,
    ) -> libdeflate_result;

    fn inflate(function: Inflate, input: &[u8], out: &mut [u8]) -> Result<bool> {
        thread_local! {
            static KEPT: RefCell<Option<Decompressor>> = const { RefCell::new(None) };
        }
        KEPT.with_borrow_mut(|kept| {
            let decompressor = match kept {
                Some(decompressor) => decompressor,
                // SAFETY: the function has no conditions, and returns null without memory.
                none => none.insert(Decompressor(
                    NonNull::new(unsafe { libdeflate_alloc_decompressor() })
                        .context("no memory for a decompressor")?,
                )),
            };
            let mut bytes = 0;
            // SAFETY: the pointers and lengths are those of two slices that do not overlap, and
            // only this thread has the decompressor.
            let result = unsafe {
                function(
                    decompressor.0.as_ptr(),
                    input.as_ptr().cast(),
                    input.len(),
                    out.as_mut_ptr().cast(),
                    out.len(),
                    &mut bytes,
                )
            };
            Ok(result == SUCCESS && bytes == out.len())
        })
    }

    fn zstd(input: &[u8], out: &mut [u8]) -> Result<bool> {
        thread_local! {
            static KEPT: RefCell<Option<DCtx<'static>>> = const { RefCell::new(None) };
        }
        const TOO_SMALL: usize = (ZSTD_error_dstSize_tooSmall as usize).wrapping_neg();
        let error = |code| anyhow!(get_error_name(code));
        // Whatever follows the first frame does not belong to the block.
        let end = find_frame_compressed_size(input).map_err(error)?;
        KEPT.with_borrow_mut(|kept| {
            let context = match kept {
                Some(context) => context,
                none => none.insert(DCtx::try_create().context("no memory for a decompressor")?),
            };
            match context.decompress(out, &input[..end]) {
                Ok(bytes) => Ok(bytes == out.len()),
                Err(TOO_SMALL) => Ok(false),
                Err(code) => Err(error(code)),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{
        Compression,
        write::{DeflateEncoder, GzEncoder, ZlibEncoder},
    };
    use ruzstd::encoding::{CompressionLevel, compress_to_vec};
    use std::io::Write;

    const CODECS: [Codec; 4] = [Codec::Deflate, Codec::Zlib, Codec::Gzip, Codec::Zstd];

    fn compress(codec: Codec, bytes: &[u8]) -> Vec<u8> {
        let level = Compression::new(6);
        match codec {
            Codec::Deflate => {
                let mut deflate = DeflateEncoder::new(Vec::new(), level);
                deflate.write_all(bytes).unwrap();
                deflate.finish().unwrap()
            }
            Codec::Zlib => {
                let mut zlib = ZlibEncoder::new(Vec::new(), level);
                zlib.write_all(bytes).unwrap();
                zlib.finish().unwrap()
            }
            Codec::Gzip => {
                let mut gzip = GzEncoder::new(Vec::new(), level);
                gzip.write_all(bytes).unwrap();
                gzip.finish().unwrap()
            }
            Codec::Zstd => compress_to_vec(bytes, CompressionLevel::Fastest),
        }
    }

    /// Bytes with repetitions, but not only those.
    fn sample(bytes: usize) -> Vec<u8> {
        let mut state = 1u32;
        (0..bytes)
            .map(|i| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if i / 64 % 3 == 0 {
                    (state >> 24) as u8
                } else {
                    (i / 1000) as u8
                }
            })
            .collect()
    }

    #[test]
    fn blocks_that_fit_and_blocks_that_do_not() {
        for codec in CODECS {
            for bytes in [1, 100, 65_536, 300_007] {
                let expected = sample(bytes);
                let input = compress(codec, &expected);
                for room in [bytes, bytes - 1, bytes / 2, bytes + 1, bytes * 2] {
                    let whole = Filled {
                        bytes: bytes.min(room),
                        ended: room >= bytes,
                    };
                    let (mut out, mut other) = (vec![0; room], vec![0; room]);
                    if room > 0 {
                        assert_eq!(fill(codec, &input, &mut out).unwrap(), whole);
                        assert_eq!(stream(codec, &input, &mut other).unwrap(), whole);
                    }
                    assert!(out[..whole.bytes] == expected[..whole.bytes]);
                    assert!(other[..whole.bytes] == expected[..whole.bytes]);
                    let exactly = fill_exactly(codec, &input, &mut out);
                    assert_eq!(exactly.is_ok(), room == bytes, "{codec:?}: {exactly:?}");
                }
            }
        }
    }

    #[test]
    fn damage_never_changes_a_value() {
        let expected = sample(1_500);
        // Deflate has no checksum of its own.
        for codec in [Codec::Zlib, Codec::Gzip, Codec::Zstd] {
            let input = compress(codec, &expected);
            let (mut same, mut out) = (0, vec![0; expected.len()]);
            for bit in 0..input.len() * 8 {
                let mut damaged = input.clone();
                damaged[bit / 8] ^= 1 << (bit % 8);
                if fill_exactly(codec, &damaged, &mut out).is_ok() {
                    assert!(out == expected, "{codec:?}: bit {bit}");
                    same += 1;
                }
            }
            // Such as the time that gzip writes down.
            assert!(same < 100, "{codec:?}: {same}");
            for end in 0..input.len() {
                assert!(fill_exactly(codec, &input[..end], &mut out).is_err());
            }
        }
    }

    #[test]
    fn what_follows_a_block() {
        let expected = sample(1_500);
        let mut out = vec![0; expected.len()];
        for codec in [Codec::Deflate, Codec::Zlib, Codec::Zstd] {
            let mut input = compress(codec, &expected);
            input.extend([0; 7]);
            fill_exactly(codec, &input, &mut out).unwrap();
            assert_eq!(out, expected);
        }
        // Several files in one are one file for gzip.
        let (one, other) = expected.split_at(600);
        let input = [compress(Codec::Gzip, one), compress(Codec::Gzip, other)].concat();
        out.fill(0);
        fill_exactly(Codec::Gzip, &input, &mut out).unwrap();
        assert_eq!(out, expected);
    }
}
