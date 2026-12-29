//! Checksummed, credential-free remote metadata header snapshots (`SKHD` v1).
//!
//! Enables zero-RTT cold starts on remote Cloud Optimized GeoTIFFs (COGs) and
//! `.skv` snapshots over HTTP/HTTPS and object-storage buckets (`s3://`, `gs://`,
//! `az://`) without weakening any ETag or fail-closed immutability invariant:
//!
//! - Captures only the bounded raw metadata byte ranges (TIFF IFD / TileOffsets /
//!   TileByteCounts / GeoKeys, or SKV bootstrap + optional directory pages) pinned
//!   to the object's canonical path (no query strings, no credentials), exact byte
//!   length, and strong `ETag`.
//! - Opening a remote source with a verified `SKHD` snapshot constructs the
//!   `RangeSource` locally with 0 HTTP requests, parses metadata directly from the
//!   seeded cache, sends `If-Match: "<etag>"` on every payload `GET`, and runs
//!   mandatory post-query `verify_immutable()`.
//! - If the remote object has changed, the very first `If-Match` data range GET
//!   receives HTTP `412 Precondition Failed` (or post-query `HEAD` detects the
//!   new ETag) and fails closed immediately — stale metadata can never produce a
//!   silent wrong result.

use anyhow::{Context, Result, anyhow, bail, ensure};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

/// File / wire magic bytes for Skarve Header Snapshots.
pub const MAGIC: &[u8; 4] = b"SKHD";
/// Binary format version.
pub const VERSION: u32 = 1;
/// Fixed header size: magic (4) + version (4) + BLAKE3 (32) + uncompressed_len (4).
const FIXED_HEADER_BYTES: usize = 44;
/// Hard ceiling for both compressed snapshot bytes and uncompressed payload bytes (4 MiB).
pub const MAX_HEADER_CACHE_BYTES: usize = 4 * 1024 * 1024;
/// Default export cap (512 KiB uncompressed) for SKV directory + COG header snapshots.
pub const DEFAULT_EXPORT_MAX_BYTES: usize = 512 * 1024;
/// Hard cap on distinct byte ranges inside a single snapshot.
pub const MAX_RANGES: usize = 512;
/// Hard cap on canonical location or validator string lengths.
const MAX_TEXT_BYTES: usize = 4096;

/// Source format recorded inside an `SKHD` v1 snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HeaderFormat {
    Geotiff = 1,
    Skv = 2,
}

impl HeaderFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Geotiff => "geotiff",
            Self::Skv => "skv",
        }
    }

    fn from_u8(tag: u8) -> Result<Self> {
        match tag {
            1 => Ok(Self::Geotiff),
            2 => Ok(Self::Skv),
            other => bail!("corrupt header cache: unknown format tag {other}"),
        }
    }
}

/// Verified, credential-free remote metadata header snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderSnapshot {
    pub format: HeaderFormat,
    /// Canonicalized remote object identifier (scheme + host/bucket + path; NEVER query strings
    /// or credentials).
    pub canonical_location: String,
    pub byte_length: u64,
    pub etag: String,
    pub modified: String,
    /// Strictly sorted, non-overlapping, non-empty raw byte ranges `(offset, bytes)`.
    pub ranges: Vec<(u64, Vec<u8>)>,
}

/// Derive the canonical, credential-free cache key for a remote URL or bucket address.
///
/// - For `http://` / `https://`: keeps lowercased scheme + host + optional non-default port +
///   exact path, explicitly stripping username, password, query parameters (such as presigned
///   S3/R2 signatures), and fragments.
/// - For `s3://`, `gs://`, `az://`: keeps lowercased scheme + bucket + key, stripping any query
///   or fragment. Credentials are never present and never emitted.
pub fn canonical_cache_key(location: &str) -> Result<String> {
    if let Some((scheme, rest)) = location.split_once("://") {
        let scheme_lower = scheme.to_ascii_lowercase();
        if matches!(scheme_lower.as_str(), "s3" | "gs" | "az") {
            let without_frag = rest.split('#').next().unwrap_or(rest);
            let without_query = without_frag.split('?').next().unwrap_or(without_frag);
            ensure!(
                !without_query.is_empty() && !without_query.contains('@'),
                "invalid remote bucket location"
            );
            let key = format!("{scheme_lower}://{without_query}");
            ensure!(
                key.len() <= MAX_TEXT_BYTES,
                "remote location exceeds header cache key length limit"
            );
            return Ok(key);
        }
    }
    let url = reqwest::Url::parse(location).context("invalid remote URL for header cache")?;
    ensure!(
        matches!(url.scheme(), "http" | "https"),
        "header cache only supports http://, https://, s3://, gs://, and az:// locations"
    );
    let host = url
        .host_str()
        .filter(|h| !h.is_empty())
        .context("remote URL missing host")?;
    let mut key = format!("{}://{}", url.scheme(), host);
    if let Some(port) = url.port() {
        use std::fmt::Write as _;
        let _ = write!(key, ":{port}");
    }
    key.push_str(url.path());
    ensure!(
        key.len() <= MAX_TEXT_BYTES,
        "remote URL path exceeds header cache key length limit"
    );
    Ok(key)
}

/// Merge overlapping or close `(offset, length)` intervals into sorted, disjoint intervals.
pub fn coalesce_intervals(intervals: &[(u64, u64)], max_gap: u64) -> Vec<(u64, u64)> {
    let mut spans: Vec<(u64, u64)> = intervals
        .iter()
        .filter_map(|&(off, len)| {
            if len == 0 {
                None
            } else {
                Some((off, off.saturating_add(len)))
            }
        })
        .collect();
    if spans.is_empty() {
        return Vec::new();
    }
    spans.sort_unstable_by_key(|&(start, end)| (start, end));
    let mut merged: Vec<(u64, u64)> = Vec::with_capacity(spans.len());
    for (start, end) in spans {
        if let Some(last) = merged.last_mut()
            && start <= last.1.saturating_add(max_gap)
        {
            last.1 = last.1.max(end);
            continue;
        }
        merged.push((start, end));
    }
    merged
        .into_iter()
        .map(|(start, end)| (start, end - start))
        .collect()
}

impl HeaderSnapshot {
    /// Total raw data bytes stored across all ranges.
    pub fn total_range_bytes(&self) -> usize {
        self.ranges.iter().map(|(_, b)| b.len()).sum()
    }

    /// Cache charge matching `RangeSource::keep` (`sum(bytes.len() + 128)`).
    pub fn cache_charge_bytes(&self) -> usize {
        self.ranges.iter().fold(0usize, |acc, (_, b)| {
            acc.saturating_add(b.len().saturating_add(128))
        })
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            !self.canonical_location.is_empty() && self.canonical_location.len() <= MAX_TEXT_BYTES,
            "invalid header cache canonical location"
        );
        ensure!(
            self.byte_length > 0 && self.byte_length <= i64::MAX as u64,
            "invalid header cache byte length"
        );
        ensure!(
            !self.etag.is_empty() && self.etag.len() <= MAX_TEXT_BYTES,
            "header cache requires a non-empty validator/ETag"
        );
        ensure!(
            self.modified.len() <= MAX_TEXT_BYTES,
            "header cache modified timestamp exceeds limit"
        );
        ensure!(
            !self.ranges.is_empty() && self.ranges.len() <= MAX_RANGES,
            "header cache range count must be 1..={MAX_RANGES}"
        );
        let mut prev_end: Option<u64> = None;
        let mut total_bytes = 0usize;
        for (offset, data) in &self.ranges {
            ensure!(!data.is_empty(), "header cache contains empty byte range");
            let len = data.len() as u64;
            let end = offset
                .checked_add(len)
                .context("header cache range offset overflow")?;
            ensure!(
                end <= self.byte_length,
                "header cache range [{offset}..{end}) exceeds object length {}",
                self.byte_length
            );
            if let Some(prev) = prev_end {
                ensure!(
                    *offset >= prev,
                    "header cache ranges must be strictly sorted and non-overlapping"
                );
            }
            prev_end = Some(end);
            total_bytes = total_bytes.saturating_add(data.len());
            ensure!(
                total_bytes <= MAX_HEADER_CACHE_BYTES,
                "header cache payload exceeds {MAX_HEADER_CACHE_BYTES} byte limit"
            );
        }
        Ok(())
    }

    /// Serialize and zlib-compress into a self-verifying `SKHD` v1 binary blob.
    pub fn encode(&self) -> Result<Vec<u8>> {
        self.validate()?;
        let mut payload = Vec::with_capacity(
            64 + self.canonical_location.len()
                + self.etag.len()
                + self.modified.len()
                + self.total_range_bytes()
                + self.ranges.len() * 12,
        );
        payload.push(self.format as u8);
        write_str(&mut payload, &self.canonical_location)?;
        payload.extend_from_slice(&self.byte_length.to_le_bytes());
        write_str(&mut payload, &self.etag)?;
        write_str(&mut payload, &self.modified)?;
        payload.extend_from_slice(&(self.ranges.len() as u32).to_le_bytes());
        for (offset, data) in &self.ranges {
            payload.extend_from_slice(&offset.to_le_bytes());
            let len = u32::try_from(data.len()).context("header cache range too large")?;
            payload.extend_from_slice(&len.to_le_bytes());
            payload.extend_from_slice(data);
        }
        ensure!(
            payload.len() <= MAX_HEADER_CACHE_BYTES,
            "header cache payload ({} bytes) exceeds {MAX_HEADER_CACHE_BYTES} byte limit",
            payload.len()
        );
        let uncompressed_len =
            u32::try_from(payload.len()).context("header cache payload exceeds u32 length")?;

        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder
            .write_all(&payload)
            .context("failed compressing header cache")?;
        let compressed = encoder
            .finish()
            .context("failed finishing header cache compression")?;

        let total_out = FIXED_HEADER_BYTES
            .checked_add(compressed.len())
            .context("header cache output overflow")?;
        ensure!(
            total_out <= MAX_HEADER_CACHE_BYTES,
            "compressed header cache ({total_out} bytes) exceeds {MAX_HEADER_CACHE_BYTES} byte limit"
        );

        let mut out = Vec::with_capacity(total_out);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&[0u8; 32]); // BLAKE3 placeholder
        out.extend_from_slice(&uncompressed_len.to_le_bytes());
        out.extend_from_slice(&compressed);

        let digest = blake3::hash(&out[40..]);
        out[8..40].copy_from_slice(digest.as_bytes());
        Ok(out)
    }

    /// Strictly verify magic, version, BLAKE3 checksum, bounds, and decode an `SKHD` v1 blob.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() >= FIXED_HEADER_BYTES,
            "corrupt header cache: truncated header"
        );
        ensure!(
            bytes.len() <= MAX_HEADER_CACHE_BYTES,
            "header cache exceeds {MAX_HEADER_CACHE_BYTES} byte limit"
        );
        ensure!(&bytes[0..4] == MAGIC, "corrupt header cache: invalid magic");
        let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        ensure!(
            version == VERSION,
            "unsupported header cache version {version} (expected {VERSION})"
        );
        let stored_digest = &bytes[8..40];
        let computed = blake3::hash(&bytes[40..]);
        ensure!(
            stored_digest == computed.as_bytes(),
            "corrupt header cache: BLAKE3 checksum mismatch"
        );
        let uncompressed_len = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
        ensure!(
            uncompressed_len > 0 && uncompressed_len <= MAX_HEADER_CACHE_BYTES,
            "corrupt header cache: payload length {uncompressed_len} outside 1..={MAX_HEADER_CACHE_BYTES}"
        );

        // Strictly bounded inflation: read at most `uncompressed_len + 1` bytes so a crafted stream
        // cannot allocate beyond the validated header bound.
        let mut decoder = ZlibDecoder::new(&bytes[44..]);
        let mut payload = Vec::with_capacity(uncompressed_len);
        decoder
            .by_ref()
            .take((uncompressed_len as u64).saturating_add(1))
            .read_to_end(&mut payload)
            .context("corrupt header cache: zlib decompression failed")?;
        ensure!(
            payload.len() == uncompressed_len,
            "corrupt header cache: decompressed payload length mismatch"
        );
        // Reject trailing bytes after the zlib stream end.
        ensure!(
            decoder.total_in() as usize == bytes[44..].len(),
            "corrupt header cache: trailing bytes after compressed payload"
        );

        let mut cur = Cursor::new(&payload);
        let format = HeaderFormat::from_u8(cur.u8()?)?;
        let canonical_location = cur.string(MAX_TEXT_BYTES)?;
        let byte_length = cur.u64()?;
        let etag = cur.string(MAX_TEXT_BYTES)?;
        let modified = cur.string(MAX_TEXT_BYTES)?;
        let range_count = cur.u32()? as usize;
        ensure!(
            (1..=MAX_RANGES).contains(&range_count),
            "corrupt header cache: range count {range_count} outside 1..={MAX_RANGES}"
        );
        let mut ranges = Vec::with_capacity(range_count);
        for _ in 0..range_count {
            let offset = cur.u64()?;
            let len = cur.u32()? as usize;
            let data = cur.take(len)?.to_vec();
            ranges.push((offset, data));
        }
        ensure!(
            cur.remaining() == 0,
            "corrupt header cache: trailing bytes in payload"
        );
        let snap = Self {
            format,
            canonical_location,
            byte_length,
            etag,
            modified,
            ranges,
        };
        snap.validate()?;
        Ok(snap)
    }

    /// Load and strictly validate an `SKHD` v1 file from disk under the hard size ceiling.
    pub fn load_from_path(path: &Path) -> Result<Self> {
        let meta = fs::metadata(path)
            .with_context(|| format!("cannot stat header cache {}", path.display()))?;
        ensure!(meta.is_file(), "header cache path is not a regular file");
        ensure!(
            meta.len() >= FIXED_HEADER_BYTES as u64 && meta.len() <= MAX_HEADER_CACHE_BYTES as u64,
            "header cache file size ({} bytes) outside {FIXED_HEADER_BYTES}..={MAX_HEADER_CACHE_BYTES}",
            meta.len()
        );
        let bytes = fs::read(path)
            .with_context(|| format!("cannot read header cache {}", path.display()))?;
        Self::decode(&bytes)
    }

    /// Atomically encode and write an `SKHD` v1 snapshot to `path`, returning `(bytes, blake3_hex)`.
    pub fn save_to_path(&self, path: &Path) -> Result<(usize, String)> {
        static NEXT_TMP: AtomicU64 = AtomicU64::new(1);
        let encoded = self.encode()?;
        let blake3_hex = blake3::hash(&encoded).to_hex().to_string();
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        ensure!(
            parent.exists(),
            "header cache directory does not exist: {}",
            parent.display()
        );
        let tmp_name = format!(
            ".skarve-skhd-{}-{}.tmp",
            std::process::id(),
            NEXT_TMP.fetch_add(1, Ordering::Relaxed)
        );
        let tmp_path = parent.join(tmp_name);
        let write_result = (|| -> Result<()> {
            let mut file = fs::File::create(&tmp_path)?;
            file.write_all(&encoded)?;
            file.sync_all()?;
            drop(file);
            if cfg!(windows) && path.exists() {
                let _ = fs::remove_file(path);
            }
            fs::rename(&tmp_path, path)?;
            Ok(())
        })();
        if let Err(err) = write_result {
            let _ = fs::remove_file(&tmp_path);
            return Err(err)
                .with_context(|| format!("cannot write header cache {}", path.display()));
        }
        Ok((encoded.len(), blake3_hex))
    }
}

fn write_str(out: &mut Vec<u8>, text: &str) -> Result<()> {
    let len = u32::try_from(text.len()).context("header cache text length overflow")?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(text.as_bytes());
    Ok(())
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| anyhow!("corrupt header cache: offset overflow"))?;
        ensure!(
            end <= self.data.len(),
            "corrupt header cache: unexpected EOF"
        );
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn string(&mut self, max_len: usize) -> Result<String> {
        let len = self.u32()? as usize;
        ensure!(
            len <= max_len,
            "corrupt header cache: text length {len} exceeds limit {max_len}"
        );
        let raw = self.take(len)?;
        std::str::from_utf8(raw)
            .map(str::to_owned)
            .map_err(|_| anyhow!("corrupt header cache: invalid UTF-8"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_snapshot() -> HeaderSnapshot {
        HeaderSnapshot {
            format: HeaderFormat::Geotiff,
            canonical_location: "https://r2.example.com/dem/belgium.tif".to_owned(),
            byte_length: 1_048_576,
            etag: "\"abc123def456\"".to_owned(),
            modified: String::new(),
            ranges: vec![
                (0, vec![0x49, 0x49, 0x2A, 0x00, 0x08, 0x00, 0x00, 0x00]),
                (4096, vec![7u8; 64]),
            ],
        }
    }

    #[test]
    fn canonical_cache_key_strips_queries_fragments_and_credentials() {
        let presigned_a = "https://user:secret@pub.r2.dev:443/data/pop.tif?X-Amz-Signature=AAA&X-Amz-Expires=900#frag";
        let presigned_b = "HTTPS://PUB.R2.DEV/data/pop.tif?X-Amz-Signature=BBB";
        assert_eq!(
            canonical_cache_key(presigned_a).unwrap(),
            "https://pub.r2.dev/data/pop.tif"
        );
        assert_eq!(
            canonical_cache_key(presigned_a).unwrap(),
            canonical_cache_key(presigned_b).unwrap()
        );
        assert_eq!(
            canonical_cache_key("http://127.0.0.1:8080/a.tif?token=secret").unwrap(),
            "http://127.0.0.1:8080/a.tif"
        );
        assert_eq!(
            canonical_cache_key("S3://my-bucket/dir/file.skv?versionId=123").unwrap(),
            "s3://my-bucket/dir/file.skv"
        );
        assert!(canonical_cache_key("/local/file.tif").is_err());
    }

    #[test]
    fn encode_decode_roundtrip_and_tamper_rejection() {
        let snap = sample_snapshot();
        let encoded = snap.encode().unwrap();
        assert_eq!(&encoded[0..4], MAGIC);
        assert_eq!(HeaderSnapshot::decode(&encoded).unwrap(), snap);

        // Single-bit flip anywhere in header or payload must fail closed.
        for idx in [0, 4, 8, 39, 40, 44, encoded.len() - 1] {
            let mut bad = encoded.clone();
            bad[idx] ^= 0x01;
            assert!(
                HeaderSnapshot::decode(&bad).is_err(),
                "bit flip at byte {idx} was not rejected"
            );
        }

        // Trailing garbage (even with recomputed checksum) must fail closed.
        let mut trailing = encoded.clone();
        trailing.push(0);
        assert!(HeaderSnapshot::decode(&trailing).is_err());
        let trailing_digest = blake3::hash(&trailing[40..]);
        trailing[8..40].copy_from_slice(trailing_digest.as_bytes());
        assert!(HeaderSnapshot::decode(&trailing).is_err());

        // Overlapping or out-of-bounds ranges are rejected on encode.
        let mut overlap = snap.clone();
        overlap.ranges = vec![(0, vec![1; 10]), (5, vec![2; 10])];
        assert!(overlap.encode().is_err());

        let mut oob = snap.clone();
        oob.ranges = vec![(snap.byte_length - 4, vec![1; 8])];
        assert!(oob.encode().is_err());
    }

    #[test]
    fn save_and_load_from_disk_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cog.skhd");
        let snap = sample_snapshot();
        let (written, hex) = snap.save_to_path(&path).unwrap();
        assert!(written >= FIXED_HEADER_BYTES);
        assert_eq!(hex.len(), 64);
        let loaded = HeaderSnapshot::load_from_path(&path).unwrap();
        assert_eq!(loaded, snap);
    }

    #[test]
    fn coalesce_intervals_merges_overlapping_and_adjacent() {
        assert_eq!(
            coalesce_intervals(&[(100, 50), (0, 64), (64, 40), (500, 10), (520, 5)], 0),
            vec![(0, 150), (500, 10), (520, 5)]
        );
        assert_eq!(
            coalesce_intervals(&[(500, 10), (520, 5)], 16),
            vec![(500, 25)]
        );
    }
}
