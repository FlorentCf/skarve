//! Partial results from several workers (`carve_partial`) and their merge (`merge_partials`).
//!
//! Each worker measures one part of a zone: a window of a raster, or one file of a tiled dataset.
//! Merging the parts gives the result of a single run over the whole raster, whatever order they
//! arrive in, up to rounding in the last digit: variance and standard deviation are added up as
//! exact fractions here, and separate files round the covered part of a border cell differently,
//! because each has its own origin.
//!
//! Parts are merged only if they belong together: the same zone, options, bands, pixel grid and
//! dataset, and no pixel measured twice. The checksum catches damaged envelopes. It has no key, so
//! it does not prove who made one: partials must travel over a channel the caller trusts.
use crate::{
    aggregate::{self, Acc, Options},
    coverage::{self, Cell, Plan, Span},
    geometry,
    model::{Grid, MAX_BYTES, Sum, check_cancel},
    reducers::{Categories, CoverageMass, Sample},
    source::WindowSource,
};
use anyhow::{Context, Result, ensure};
use num_bigint::BigUint;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, atomic::AtomicBool},
};

pub const PARTIAL_SCHEMA: &str = "skarve_partial_carve_v2";
const TILE_BYTES: usize = 64 * 1024 * 1024;
const PLAN_BYTES: usize = 256 * 1024 * 1024;
const MAX_PARTIAL_SHARDS: usize = 65_536;
const MAX_DATASET_ID_BYTES: usize = 1024;
/// Far beyond any raster, and small enough for exact arithmetic on pixel positions.
const MAX_PIXEL_OFFSET: f64 = 1e15;

type PackedMoments = (Vec<u8>, Vec<u8>, i8, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HexU64(u64);

impl Serialize for HexU64 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("{:016x}", self.0))
    }
}

impl<'de> Deserialize<'de> for HexU64 {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        if s.len() != 16 {
            return Err(serde::de::Error::custom("expected 16-char hex u64"));
        }
        u64::from_str_radix(&s, 16)
            .map(HexU64)
            .map_err(serde::de::Error::custom)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialCategoryEntry {
    whole_hi: HexU64,
    whole_lo: HexU64,
    frac_le: Vec<u8>,
}

const B64_ENC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_encode(bytes: &[u8]) -> String {
    let mut out = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut chunks = bytes.chunks_exact(3);
    for c in &mut chunks {
        let n = ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | (c[2] as u32);
        out.push(B64_ENC[((n >> 18) & 63) as usize]);
        out.push(B64_ENC[((n >> 12) & 63) as usize]);
        out.push(B64_ENC[((n >> 6) & 63) as usize]);
        out.push(B64_ENC[(n & 63) as usize]);
    }
    let rem = chunks.remainder();
    if rem.len() == 1 {
        let n = (rem[0] as u32) << 16;
        out.push(B64_ENC[((n >> 18) & 63) as usize]);
        out.push(B64_ENC[((n >> 12) & 63) as usize]);
        out.push(b'=');
        out.push(b'=');
    } else if rem.len() == 2 {
        let n = ((rem[0] as u32) << 16) | ((rem[1] as u32) << 8);
        out.push(B64_ENC[((n >> 18) & 63) as usize]);
        out.push(B64_ENC[((n >> 12) & 63) as usize]);
        out.push(B64_ENC[((n >> 6) & 63) as usize]);
        out.push(b'=');
    }
    String::from_utf8(out).expect("ASCII base64")
}

#[inline]
fn b64_val(b: u8) -> Result<u8> {
    match b {
        b'A'..=b'Z' => Ok(b - b'A'),
        b'a'..=b'z' => Ok(b - b'a' + 26),
        b'0'..=b'9' => Ok(b - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        _ => anyhow::bail!("invalid base64 byte in partial quantile buffer"),
    }
}

fn b64_decode(s: &str, max_bytes: usize) -> Result<Vec<u8>> {
    let raw = s.as_bytes();
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    ensure!(
        raw.len() % 4 == 0,
        "invalid base64 length in partial quantile buffer"
    );
    let est = (raw.len() / 4) * 3;
    ensure!(
        est <= max_bytes.saturating_add(3),
        "partial quantile compressed buffer exceeds budget"
    );
    let mut out = Vec::with_capacity(est);
    for (idx, chunk) in raw.chunks_exact(4).enumerate() {
        let last = idx + 1 == raw.len() / 4;
        let a = b64_val(chunk[0])? as u32;
        let b = b64_val(chunk[1])? as u32;
        if last && chunk[2] == b'=' && chunk[3] == b'=' {
            let n = (a << 18) | (b << 12);
            out.push(((n >> 16) & 0xff) as u8);
        } else if last && chunk[3] == b'=' {
            let c = b64_val(chunk[2])? as u32;
            let n = (a << 18) | (b << 12) | (c << 6);
            out.push(((n >> 16) & 0xff) as u8);
            out.push(((n >> 8) & 0xff) as u8);
        } else {
            let c = b64_val(chunk[2])? as u32;
            let d = b64_val(chunk[3])? as u32;
            let n = (a << 18) | (b << 12) | (c << 6) | d;
            out.push(((n >> 16) & 0xff) as u8);
            out.push(((n >> 8) & 0xff) as u8);
            out.push((n & 0xff) as u8);
        }
    }
    ensure!(
        out.len() <= max_bytes,
        "partial quantile compressed buffer exceeds budget"
    );
    Ok(out)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialExtensionPayload {
    moments_exact: Option<PackedMoments>,
    weighted_moments_exact: Option<PackedMoments>,
    categories: Option<Vec<PartialCategoryEntry>>,
    samples_count: usize,
    samples_has_weights: bool,
    samples_z_b64: String,
    explicit_sample_count: usize,
    error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialBandPayload {
    band_index: usize,
    unit: Option<String>,
    sum_parts_bits: [HexU64; 2],
    valid_parts_bits: [HexU64; 2],
    count: usize,
    min_bits: HexU64,
    max_bits: HexU64,
    hist_parts_bits: Vec<[HexU64; 2]>,
    under_parts_bits: [HexU64; 2],
    over_parts_bits: [HexU64; 2],
    weighted_parts_bits: [HexU64; 2],
    weights_parts_bits: [HexU64; 2],
    weighted_valid_parts_bits: [HexU64; 2],
    extensions: Option<PartialExtensionPayload>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialCarveBody {
    schema: String,
    /// Digest of the zone's vertices in the raster's CRS.
    zone_digest: String,
    /// The raster as this worker opened it. Copies of one file have different identities.
    source_id: String,
    /// The caller's name for the dataset, the same for all its files and copies.
    dataset_id: Option<String>,
    shard_grid: Grid,
    /// Optional sub-window `[x, y, width, height]` inside `shard_grid`.
    shard_window: [usize; 4],
    options: Options,
    band_indices: Vec<usize>,
    selected_parts_bits: [HexU64; 2],
    polygon_area_bits: HexU64,
    /// Cells that the zone touches in the window.
    intersecting: usize,
    /// Cells that the zone touches in the whole raster.
    source_intersecting: usize,
    bands: Vec<PartialBandPayload>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialCarveEnvelope {
    #[serde(flatten)]
    body: PartialCarveBody,
    blake3_checksum: String,
}

#[inline]
fn encode_sum_bits(s: Sum) -> [HexU64; 2] {
    let p = s.parts();
    [HexU64(p[0].to_bits()), HexU64(p[1].to_bits())]
}

#[inline]
fn decode_sum_bits(bits: [HexU64; 2]) -> Result<Sum> {
    Sum::from_parts([f64::from_bits(bits[0].0), f64::from_bits(bits[1].0)])
}

fn hash_str(h: &mut blake3::Hasher, s: &str) {
    h.update(&(s.len() as u64).to_le_bytes());
    h.update(s.as_bytes());
}

fn hash_bytes(h: &mut blake3::Hasher, b: &[u8]) {
    h.update(&(b.len() as u64).to_le_bytes());
    h.update(b);
}

fn hash_packed_moments(h: &mut blake3::Hasher, m: &Option<PackedMoments>) {
    match m {
        None => {
            h.update(&[0u8]);
        }
        Some((wn, wd, sign, mn, md, qn, qd)) => {
            h.update(&[1u8, *sign as u8]);
            for buf in [wn, wd, mn, md, qn, qd] {
                hash_bytes(h, buf);
            }
        }
    }
}

/// Digest of the zone's vertices, the same for GeoJSON and WKB input and for a `Polygon` and a
/// `MultiPolygon` with that one part.
fn zone_digest(geometry: &Value) -> Result<String> {
    fn add(h: &mut blake3::Hasher, value: &Value) -> Result<()> {
        if let Some(items) = value.as_array() {
            h.update(&(items.len() as u64).to_le_bytes());
            return items.iter().try_for_each(|item| add(h, item));
        }
        let number = value.as_f64().context("invalid zone coordinate")? + 0.0; // -0 becomes 0
        h.update(&number.to_bits().to_le_bytes());
        Ok(())
    }
    let mut h = blake3::Hasher::new();
    h.update(b"skarve_zone_v1:");
    if geometry["type"] == "Polygon" {
        h.update(&1u64.to_le_bytes());
    }
    add(&mut h, &geometry["coordinates"])?;
    Ok(h.finalize().to_hex().to_string())
}

/// Checksum over every field. The structs are taken apart without `..`, so a field added later
/// does not compile until it is part of the checksum.
fn body_checksum(body: &PartialCarveBody) -> Result<String> {
    let PartialCarveBody {
        schema,
        zone_digest,
        source_id,
        dataset_id,
        shard_grid,
        shard_window,
        options,
        band_indices,
        selected_parts_bits,
        polygon_area_bits,
        intersecting,
        source_intersecting,
        bands,
    } = body;
    let mut h = blake3::Hasher::new();
    let pair = |h: &mut blake3::Hasher, bits: &[HexU64; 2]| {
        h.update(&bits[0].0.to_le_bytes());
        h.update(&bits[1].0.to_le_bytes());
    };
    let optional = |h: &mut blake3::Hasher, text: &Option<String>| match text {
        None => {
            h.update(&[0u8]);
        }
        Some(text) => {
            h.update(&[1u8]);
            hash_str(h, text);
        }
    };
    hash_str(&mut h, schema);
    hash_str(&mut h, zone_digest);
    hash_str(&mut h, source_id);
    optional(&mut h, dataset_id);
    h.update(&(shard_grid.width as u64).to_le_bytes());
    h.update(&(shard_grid.height as u64).to_le_bytes());
    for &t in &shard_grid.transform {
        let canon = if t == 0.0 { 0.0_f64 } else { t };
        h.update(&canon.to_bits().to_le_bytes());
    }
    hash_str(&mut h, &shard_grid.crs);
    for &w in shard_window {
        h.update(&(w as u64).to_le_bytes());
    }
    hash_bytes(&mut h, &serde_json::to_vec(options)?);
    h.update(&(band_indices.len() as u64).to_le_bytes());
    for &bi in band_indices {
        h.update(&(bi as u64).to_le_bytes());
    }
    pair(&mut h, selected_parts_bits);
    h.update(&polygon_area_bits.0.to_le_bytes());
    h.update(&(*intersecting as u64).to_le_bytes());
    h.update(&(*source_intersecting as u64).to_le_bytes());
    h.update(&(bands.len() as u64).to_le_bytes());
    for band in bands {
        let PartialBandPayload {
            band_index,
            unit,
            sum_parts_bits,
            valid_parts_bits,
            count,
            min_bits,
            max_bits,
            hist_parts_bits,
            under_parts_bits,
            over_parts_bits,
            weighted_parts_bits,
            weights_parts_bits,
            weighted_valid_parts_bits,
            extensions,
        } = band;
        h.update(&(*band_index as u64).to_le_bytes());
        optional(&mut h, unit);
        for bits in [
            sum_parts_bits,
            valid_parts_bits,
            under_parts_bits,
            over_parts_bits,
            weighted_parts_bits,
            weights_parts_bits,
            weighted_valid_parts_bits,
        ] {
            pair(&mut h, bits);
        }
        h.update(&(*count as u64).to_le_bytes());
        h.update(&min_bits.0.to_le_bytes());
        h.update(&max_bits.0.to_le_bytes());
        h.update(&(hist_parts_bits.len() as u64).to_le_bytes());
        for bits in hist_parts_bits {
            pair(&mut h, bits);
        }
        let Some(extensions) = extensions else {
            h.update(&[0u8]);
            continue;
        };
        h.update(&[1u8]);
        let PartialExtensionPayload {
            moments_exact,
            weighted_moments_exact,
            categories,
            samples_count,
            samples_has_weights,
            samples_z_b64,
            explicit_sample_count,
            error,
        } = extensions;
        hash_packed_moments(&mut h, moments_exact);
        hash_packed_moments(&mut h, weighted_moments_exact);
        match categories {
            None => {
                h.update(&[0u8]);
            }
            Some(categories) => {
                h.update(&[1u8]);
                h.update(&(categories.len() as u64).to_le_bytes());
                for entry in categories {
                    let PartialCategoryEntry {
                        whole_hi,
                        whole_lo,
                        frac_le,
                    } = entry;
                    h.update(&whole_hi.0.to_le_bytes());
                    h.update(&whole_lo.0.to_le_bytes());
                    hash_bytes(&mut h, frac_le);
                }
            }
        }
        h.update(&(*samples_count as u64).to_le_bytes());
        h.update(&[u8::from(*samples_has_weights)]);
        hash_str(&mut h, samples_z_b64);
        h.update(&(*explicit_sample_count as u64).to_le_bytes());
        optional(&mut h, error);
    }
    Ok(h.finalize().to_hex().to_string())
}

fn export_acc(
    acc: &mut Acc,
    band_index: usize,
    unit: Option<String>,
    has_weights: bool,
) -> Result<PartialBandPayload> {
    let extensions = if let Some(ext) = &mut acc.extensions {
        ext.check_error()?;
        ensure!(
            ext.uncertain_spans.is_empty(),
            "partial accumulators cannot export pruned quantile state"
        );
        if !has_weights {
            ext.compact_unweighted_samples();
        }
        let (moments_exact, weighted_moments_exact) = ext.export_moments_exact()?;
        let categories = ext.categories.as_ref().map(|cats| {
            cats.support
                .iter()
                .map(|m| PartialCategoryEntry {
                    whole_hi: HexU64((m.whole >> 64) as u64),
                    whole_lo: HexU64(m.whole as u64),
                    frac_le: m.frac.to_bytes_le(),
                })
                .collect()
        });
        let samples_count = ext.samples.len();
        let samples_z_b64 = if samples_count == 0 {
            String::new()
        } else {
            use std::io::Write;
            let stride = if has_weights { 24 } else { 16 };
            let mut raw = Vec::with_capacity(samples_count * stride);
            for s in &ext.samples {
                raw.extend_from_slice(&s.value.to_bits().to_le_bytes());
                raw.extend_from_slice(&s.coverage.to_bits().to_le_bytes());
                if has_weights {
                    raw.extend_from_slice(&s.weight.to_bits().to_le_bytes());
                }
            }
            let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
            enc.write_all(&raw)?;
            let compressed = enc.finish()?;
            b64_encode(&compressed)
        };
        Some(PartialExtensionPayload {
            moments_exact,
            weighted_moments_exact,
            categories,
            samples_count,
            samples_has_weights: has_weights,
            samples_z_b64,
            explicit_sample_count: ext.explicit_sample_count,
            error: ext.error.clone(),
        })
    } else {
        None
    };

    Ok(PartialBandPayload {
        band_index,
        unit,
        sum_parts_bits: encode_sum_bits(acc.sum),
        valid_parts_bits: encode_sum_bits(acc.valid),
        count: acc.count,
        min_bits: HexU64(acc.min.to_bits()),
        max_bits: HexU64(acc.max.to_bits()),
        hist_parts_bits: acc.hist.iter().copied().map(encode_sum_bits).collect(),
        under_parts_bits: encode_sum_bits(acc.under),
        over_parts_bits: encode_sum_bits(acc.over),
        weighted_parts_bits: encode_sum_bits(acc.weighted),
        weights_parts_bits: encode_sum_bits(acc.weights),
        weighted_valid_parts_bits: encode_sum_bits(acc.weighted_valid),
        extensions,
    })
}

fn import_acc(
    payload: &PartialBandPayload,
    tile_options: &Options,
    merge_key: &Arc<str>,
) -> Result<Acc> {
    let bins = tile_options
        .histogram_edges
        .as_ref()
        .map_or(0, |e| e.len().saturating_sub(1));
    ensure!(
        payload.hist_parts_bits.len() == bins,
        "partial accumulator histogram bin count mismatch"
    );
    let mut acc = Acc::new_shared(bins, tile_options, Arc::clone(merge_key));
    acc.sum = decode_sum_bits(payload.sum_parts_bits)?;
    acc.valid = decode_sum_bits(payload.valid_parts_bits)?;
    acc.count = payload.count;
    let min = f64::from_bits(payload.min_bits.0);
    let max = f64::from_bits(payload.max_bits.0);
    if payload.count > 0 && tile_options.needs_min() {
        ensure!(min.is_finite(), "nonfinite partial min");
    }
    if payload.count > 0 && tile_options.needs_max() {
        ensure!(max.is_finite(), "nonfinite partial max");
    }
    acc.min = min;
    acc.max = max;
    for (dst, &bits) in acc.hist.iter_mut().zip(&payload.hist_parts_bits) {
        *dst = decode_sum_bits(bits)?;
    }
    acc.under = decode_sum_bits(payload.under_parts_bits)?;
    acc.over = decode_sum_bits(payload.over_parts_bits)?;
    acc.weighted = decode_sum_bits(payload.weighted_parts_bits)?;
    acc.weights = decode_sum_bits(payload.weights_parts_bits)?;
    acc.weighted_valid = decode_sum_bits(payload.weighted_valid_parts_bits)?;

    match (&mut acc.extensions, &payload.extensions) {
        (Some(ext), Some(p_ext)) => {
            if let Some(err) = &p_ext.error {
                anyhow::bail!("{err}");
            }
            ext.import_moments_exact(
                p_ext.moments_exact.clone(),
                p_ext.weighted_moments_exact.clone(),
            )?;
            if let (Some(cats), Some(p_cats)) = (&mut ext.categories, &p_ext.categories) {
                ensure!(
                    cats.domain.len() == p_cats.len(),
                    "partial categorical domain length mismatch"
                );
                let mut rebuilt = Vec::with_capacity(p_cats.len());
                for entry in p_cats {
                    let whole = ((entry.whole_hi.0 as u128) << 64) | (entry.whole_lo.0 as u128);
                    let frac = BigUint::from_bytes_le(&entry.frac_le);
                    ensure!(frac.bits() <= 1153, "partial categorical fraction overflow");
                    rebuilt.push(CoverageMass { whole, frac });
                }
                *cats = Categories {
                    domain: cats.domain.clone(),
                    support: rebuilt,
                };
            }
            if p_ext.samples_count > 0 {
                use std::io::Read;
                ensure!(
                    tile_options.needs_quantiles(),
                    "unexpected quantile samples in partial accumulator"
                );
                let expect_weights = tile_options.wants_new("weighted_median")
                    || tile_options.wants_new("weighted_quantiles");
                ensure!(
                    p_ext.samples_has_weights == expect_weights,
                    "partial quantile weight mode mismatch"
                );
                if let Some(limit) = tile_options.quantile_max_samples {
                    ensure!(
                        p_ext.explicit_sample_count <= limit && p_ext.samples_count <= limit,
                        "partial quantile sample count exceeds quantile_max_samples"
                    );
                }
                let stride = if p_ext.samples_has_weights {
                    24usize
                } else {
                    16usize
                };
                let expected_bytes = p_ext
                    .samples_count
                    .checked_mul(stride)
                    .context("partial quantile byte size overflow")?;
                ensure!(
                    expected_bytes <= MAX_BYTES / 2,
                    "partial quantile sample buffer exceeds memory budget"
                );
                let compressed =
                    b64_decode(&p_ext.samples_z_b64, expected_bytes.saturating_add(4096))?;
                let mut raw = Vec::new();
                raw.try_reserve_exact(expected_bytes)?;
                let mut dec = flate2::read::ZlibDecoder::new(compressed.as_slice())
                    .take((expected_bytes as u64) + 1);
                dec.read_to_end(&mut raw)?;
                ensure!(
                    raw.len() == expected_bytes,
                    "partial quantile decompressed length mismatch"
                );
                ext.explicit_sample_count = p_ext.explicit_sample_count;
                ext.samples.try_reserve_exact(p_ext.samples_count)?;
                for chunk in raw.chunks_exact(stride) {
                    let value = f64::from_bits(u64::from_le_bytes(chunk[0..8].try_into().unwrap()));
                    let coverage =
                        f64::from_bits(u64::from_le_bytes(chunk[8..16].try_into().unwrap()));
                    let weight = if p_ext.samples_has_weights {
                        let w =
                            f64::from_bits(u64::from_le_bytes(chunk[16..24].try_into().unwrap()));
                        ensure!(w.is_finite() && w >= 0., "invalid partial quantile weight");
                        w
                    } else {
                        1.0
                    };
                    ensure!(
                        value.is_finite() && coverage.is_finite() && coverage > 0.,
                        "invalid partial quantile sample"
                    );
                    ext.samples.push(Sample {
                        value,
                        coverage,
                        weight,
                    });
                }
            } else {
                ensure!(
                    p_ext.samples_z_b64.is_empty(),
                    "non-empty sample buffer with zero sample count"
                );
            }
        }
        (None, None) => {}
        _ => anyhow::bail!("partial accumulator extension presence mismatch"),
    }
    Ok(acc)
}

/// Measure one part of a zone on `source`, for [`merge_partials`]: the pixels in
/// `shard_window = Some([x, y, width, height])`, or the whole raster.
///
/// `dataset_id` names the dataset. Workers that read their own copies of a raster must give the
/// same one, because nothing else shows that the copies hold the same data.
pub fn carve_partial_source(
    source: &dyn WindowSource,
    geometry: &Value,
    crs: &str,
    options: &Options,
    shard_window: Option<[usize; 4]>,
    dataset_id: Option<&str>,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<Value> {
    check_cancel(cancel)?;
    ensure!(
        dataset_id.is_none_or(|id| !id.trim().is_empty() && id.len() <= MAX_DATASET_ID_BYTES),
        "dataset_id must have 1..={MAX_DATASET_ID_BYTES} bytes"
    );
    source.verify_before_query()?;
    let meta = source.metadata();
    options.validate(meta.bands.len())?;
    let grid = &meta.grid;
    let win = shard_window.unwrap_or([0, 0, grid.width, grid.height]);
    ensure!(
        win[2] > 0
            && win[3] > 0
            && win[0]
                .checked_add(win[2])
                .is_some_and(|x1| x1 <= grid.width)
            && win[1]
                .checked_add(win[3])
                .is_some_and(|y1| y1 <= grid.height),
        "partial shard_window lies outside source grid"
    );
    let band_indices = crate::stored_summary::selected_bands(options, meta.bands.len())?;
    ensure!(
        band_indices.iter().all(|&b| b < meta.bands.len()),
        "band index out of range"
    );
    ensure!(
        band_indices
            .iter()
            .enumerate()
            .all(|(i, b)| !band_indices[..i].contains(b)),
        "duplicate bands not supported"
    );
    if let Some(wb) = options.weight_band {
        ensure!(wb < meta.bands.len(), "weight band out of range");
    }

    let (prepared_geom, _did_reproject) =
        geometry::prepare_geometry(geometry, crs, &grid.crs, reproject, cancel)?;
    let (active_geom, active_crs): (&Value, &str) = (prepared_geom.as_ref(), grid.crs.as_str());

    let mut read_bands = band_indices.clone();
    if let Some(wb) = options.weight_band {
        if !read_bands.contains(&wb) {
            read_bands.push(wb);
        }
    }
    let tile_options = Options {
        statistics: options.statistics.clone(),
        category_values: options.category_values.clone(),
        quantiles: options.quantiles.clone(),
        quantile_max_samples: options.quantile_max_samples,
        bands: (0..band_indices.len()).collect(),
        histogram_edges: options.histogram_edges.clone(),
        weight_band: options
            .weight_band
            .map(|wb| read_bands.iter().position(|&b| b == wb).unwrap()),
    };

    let full_plan = coverage::compile_with_budget(
        grid,
        active_geom,
        active_crs,
        "scanline",
        cancel,
        PLAN_BYTES,
    )?;

    let source_intersecting = full_plan.intersecting;
    let (wx0, wy0, wx1, wy1) = (win[0], win[1], win[0] + win[2], win[1] + win[3]);
    let mut spans = Vec::new();
    let mut cells = Vec::new();
    let mut selected_sum = Sum::default();
    let mut intersecting = 0usize;

    if shard_window.is_none() {
        spans = full_plan.spans;
        cells = full_plan.cells;
        for s in &spans {
            selected_sum.add((s.end - s.start) as f64);
        }
        for c in &cells {
            selected_sum.add(c.fraction);
        }
        intersecting = full_plan.intersecting;
    } else {
        for s in &full_plan.spans {
            if s.row >= wy0 && s.row < wy1 {
                let a = s.start.max(wx0);
                let b = s.end.min(wx1);
                if a < b {
                    spans.push(Span {
                        row: s.row,
                        start: a,
                        end: b,
                    });
                    selected_sum.add((b - a) as f64);
                    intersecting += b - a;
                }
            }
        }
        for c in &full_plan.cells {
            if c.row >= wy0 && c.row < wy1 && c.col >= wx0 && c.col < wx1 {
                cells.push(c.clone());
                selected_sum.add(c.fraction);
                intersecting += 1;
            }
        }
    }

    let bins = tile_options
        .histogram_edges
        .as_ref()
        .map_or(0, |e| e.len().saturating_sub(1));
    let merge_key: Arc<str> = Arc::from(tile_options.reducer_identity());
    let mut accumulators: Vec<Acc> = band_indices
        .iter()
        .map(|_| Acc::new_shared(bins, &tile_options, Arc::clone(&merge_key)))
        .collect();

    if intersecting > 0 {
        let mut used_native = false;
        if let Some((tile_w, tile_h)) = source.native_tile_grid() {
            let mut map: std::collections::BTreeMap<(usize, usize), crate::source::NativeTileTask> =
                std::collections::BTreeMap::new();
            for s in &spans {
                let ty = s.row / tile_h;
                let lrow = s.row - ty * tile_h;
                let mut col = s.start;
                while col < s.end {
                    let tx = col / tile_w;
                    let tx0 = tx * tile_w;
                    let end = s.end.min(tx0 + tile_w);
                    let task = map.entry((ty, tx)).or_insert_with(|| {
                        let x = tx * tile_w;
                        let y = ty * tile_h;
                        crate::source::NativeTileTask {
                            tile_y: ty,
                            tile_x: tx,
                            x,
                            y,
                            width: tile_w.min(grid.width - x),
                            height: tile_h.min(grid.height - y),
                            spans: Vec::new(),
                            cells: Vec::new(),
                        }
                    });
                    task.spans.push(Span {
                        row: lrow,
                        start: col - tx0,
                        end: end - tx0,
                    });
                    col = end;
                }
            }
            for c in &cells {
                let ty = c.row / tile_h;
                let tx = c.col / tile_w;
                let task = map.entry((ty, tx)).or_insert_with(|| {
                    let x = tx * tile_w;
                    let y = ty * tile_h;
                    crate::source::NativeTileTask {
                        tile_y: ty,
                        tile_x: tx,
                        x,
                        y,
                        width: tile_w.min(grid.width - x),
                        height: tile_h.min(grid.height - y),
                        spans: Vec::new(),
                        cells: Vec::new(),
                    }
                });
                task.cells.push(Cell {
                    row: c.row - ty * tile_h,
                    col: c.col - tx * tile_w,
                    fraction: c.fraction,
                });
            }
            let tasks: Vec<_> = map.into_values().collect();
            let threads = crate::parallel::effective_threads(None);
            if let Some(reduction) = source.reduce_native_tiles(
                &tasks,
                &band_indices,
                options.weight_band,
                &tile_options,
                TILE_BYTES,
                0,
                threads,
                cancel,
            )? {
                accumulators = reduction.accumulators;
                used_native = true;
            }
        }
        if !used_native {
            let edge = 256usize;
            let mut map: std::collections::BTreeMap<
                (usize, usize),
                (Vec<Span>, Vec<Cell>, Sum, usize),
            > = std::collections::BTreeMap::new();
            for s in &spans {
                let ty = s.row / edge;
                let mut col = s.start;
                while col < s.end {
                    let tx = col / edge;
                    let tx0 = tx * edge;
                    let end = s.end.min(tx0 + edge);
                    let entry = map.entry((ty, tx)).or_default();
                    entry.0.push(Span {
                        row: s.row % edge,
                        start: col - tx0,
                        end: end - tx0,
                    });
                    entry.2.add((end - col) as f64);
                    entry.3 += end - col;
                    col = end;
                }
            }
            for c in &cells {
                let ty = c.row / edge;
                let tx = c.col / edge;
                let entry = map.entry((ty, tx)).or_default();
                entry.1.push(Cell {
                    row: c.row % edge,
                    col: c.col % edge,
                    fraction: c.fraction,
                });
                entry.2.add(c.fraction);
                entry.3 += 1;
            }
            for ((ty, tx), (tspans, tcells, tsel, tint)) in map {
                check_cancel(cancel)?;
                let x = tx * edge;
                let y = ty * edge;
                let w = edge.min(grid.width - x);
                let h = edge.min(grid.height - y);
                let (raster, _) = source.read_selected_window_cancellable(
                    x,
                    y,
                    w,
                    h,
                    &read_bands,
                    TILE_BYTES,
                    cancel,
                )?;
                let tile_plan = Plan {
                    grid_id: raster.grid.identity(),
                    grid: raster.grid.clone(),
                    identity: format!("partial:{ty}:{tx}"),
                    spans: tspans,
                    cells: tcells,
                    selected: tsel.value(),
                    polygon_area: tsel.value(),
                    intersecting: tint,
                    strategy: "scanline_partial".into(),
                    validation_ms: 0.0,
                    compilation_ms: 0.0,
                };
                let states =
                    aggregate::measure_states(&raster, &tile_plan, &tile_options, None, cancel)?;
                for (acc, st) in accumulators.iter_mut().zip(states) {
                    acc.merge_acc(st)?;
                }
            }
        }
    }
    source.verify_immutable()?;

    let has_weights =
        tile_options.wants_new("weighted_median") || tile_options.wants_new("weighted_quantiles");
    let mut band_payloads = Vec::with_capacity(band_indices.len());
    for (acc, &bi) in accumulators.iter_mut().zip(&band_indices) {
        band_payloads.push(export_acc(
            acc,
            bi,
            meta.bands[bi].unit.clone(),
            has_weights,
        )?);
    }

    let mut options = options.clone();
    for values in [
        &mut options.histogram_edges,
        &mut options.category_values,
        &mut options.quantiles,
    ] {
        // JavaScript writes -0 as 0, which would change the checksum on the way.
        values.iter_mut().flatten().for_each(|value| *value += 0.0);
    }
    let body = PartialCarveBody {
        schema: PARTIAL_SCHEMA.to_string(),
        zone_digest: zone_digest(active_geom)?,
        source_id: meta.source_id.clone(),
        dataset_id: dataset_id.map(str::to_owned),
        shard_grid: grid.clone(),
        shard_window: win,
        options,
        band_indices,
        selected_parts_bits: encode_sum_bits(selected_sum),
        polygon_area_bits: HexU64(full_plan.polygon_area.to_bits()),
        intersecting,
        source_intersecting,
        bands: band_payloads,
    };
    let blake3_checksum = body_checksum(&body)?;
    Ok(serde_json::to_value(PartialCarveEnvelope {
        body,
        blake3_checksum,
    })?)
}

fn crs_compatible(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    if let Some(eq) = crate::proj_native::crs_equivalent(a, b) {
        return eq;
    }
    false
}

/// One envelope, and where its window and its whole raster lie as `[row0, col0, row1, col1]` in
/// the pixel grid of the first shard.
struct Shard {
    window: [i64; 4],
    raster: [i64; 4],
    body: PartialCarveBody,
}

/// Find two rectangles `[row0, col0, row1, col1]` that share a pixel, given in order of `row0`.
fn first_overlap(
    rects: impl Iterator<Item = [i64; 4]>,
    cancel: &AtomicBool,
) -> Result<Option<([i64; 4], [i64; 4])>> {
    // The latest rectangle over each range of columns, by first column. The ranges never
    // overlap, so to the left of a new rectangle only the nearest one can reach into it.
    let mut open: BTreeMap<i64, [i64; 4]> = BTreeMap::new();
    for (idx, rect) in rects.enumerate() {
        if idx & 1023 == 0 {
            check_cancel(cancel)?;
        }
        let [row0, col0, _, col1] = rect;
        let left = open.range(..col0).next_back();
        let touching: Vec<i64> = left
            .filter(|(_, other)| other[3] > col0)
            .into_iter()
            .chain(open.range(col0..col1))
            .map(|(&column, _)| column)
            .collect();
        for column in touching {
            let other = open.remove(&column).expect("listed above");
            if other[2] > row0 {
                return Ok(Some((other, rect)));
            }
        }
        open.insert(col0, rect);
    }
    Ok(None)
}

/// Merge `1..=65,536` partial results of one zone into its measurement, whatever order they
/// arrive in.
///
/// Shards of another zone, dataset or pixel grid are refused, and so are overlapping windows.
/// Different sources need a common `dataset_id`, unless their rasters lie side by side.
///
/// `complete` in the result says whether the whole zone was measured: `false` if the zone touches
/// pixels of these rasters that no shard covers, and `null` if part of it lies outside all of
/// them, which is either the edge of the dataset or a file that is missing.
pub fn merge_partials(partials: &[Value], cancel: &AtomicBool) -> Result<Value> {
    check_cancel(cancel)?;
    ensure!(
        !partials.is_empty() && partials.len() <= MAX_PARTIAL_SHARDS,
        "merge_partials requires 1..=65536 partial envelopes"
    );

    let mut parsed: Vec<Shard> = Vec::with_capacity(partials.len());
    let mut anchor_grid: Option<Grid> = None;
    let mut anchor_options_id: Option<String> = None;

    for (idx, val) in partials.iter().enumerate() {
        if idx & 63 == 0 {
            check_cancel(cancel)?;
        }
        ensure!(
            val["schema"] == PARTIAL_SCHEMA,
            "unsupported partial carve schema {}: this version merges {PARTIAL_SCHEMA}, so carve the shards again",
            val["schema"]
        );
        let env =
            PartialCarveEnvelope::deserialize(val).context("invalid partial carve envelope")?;
        ensure!(
            body_checksum(&env.body)? == env.blake3_checksum,
            "partial carve integrity checksum mismatch: this envelope was damaged or edited"
        );
        env.body.shard_grid.validate_planar()?;
        let win = env.body.shard_window;
        ensure!(
            win[2] > 0
                && win[3] > 0
                && win[0]
                    .checked_add(win[2])
                    .is_some_and(|x1| x1 <= env.body.shard_grid.width)
                && win[1]
                    .checked_add(win[3])
                    .is_some_and(|y1| y1 <= env.body.shard_grid.height),
            "invalid partial shard_window"
        );

        let ref_grid = anchor_grid.get_or_insert_with(|| env.body.shard_grid.clone());
        ensure!(
            crs_compatible(&ref_grid.crs, &env.body.shard_grid.crs),
            "partial shard CRS mismatch: '{}' vs '{}'",
            ref_grid.crs,
            env.body.shard_grid.crs
        );
        for k in [1usize, 2, 4, 5] {
            let a = ref_grid.transform[k];
            let b = env.body.shard_grid.transform[k];
            let scale = a.abs().max(b.abs()).max(1.0);
            ensure!(
                (a - b).abs() <= 1e-12 * scale,
                "partial shard affine pixel vector mismatch at index {k}"
            );
        }
        let (wx, wy) = env
            .body
            .shard_grid
            .pixel_to_world(win[0] as f64, win[1] as f64);
        let (px_f, py_f) = ref_grid.world_to_pixel(wx, wy);
        let col0 = px_f.round();
        let row0 = py_f.round();
        ensure!(
            (px_f - col0).abs() <= 1e-7 && (py_f - row0).abs() <= 1e-7,
            "partial shard origin is not integer phase-aligned to reference grid: ({px_f}, {py_f})"
        );
        ensure!(
            col0.abs() <= MAX_PIXEL_OFFSET && row0.abs() <= MAX_PIXEL_OFFSET,
            "partial shards lie too far apart"
        );
        let c0 = col0 as i64;
        let r0 = row0 as i64;
        let window = [r0, c0, r0 + win[3] as i64, c0 + win[2] as i64];
        let (left, top) = (c0 - win[0] as i64, r0 - win[1] as i64);
        let raster = [
            top,
            left,
            top + env.body.shard_grid.height as i64,
            left + env.body.shard_grid.width as i64,
        ];

        let options_id = env.body.options.reducer_identity();
        ensure!(
            anchor_options_id.get_or_insert_with(|| options_id.clone()) == &options_id,
            "partial shard reducer options differ"
        );
        if let Some(Shard { body: first, .. }) = parsed.first() {
            ensure!(
                first.zone_digest == env.body.zone_digest,
                "partial shards measure different zones: every worker needs the same vertices (if the workers reproject the zone themselves, a different PROJ version can also cause this)"
            );
            let name =
                |id: &Option<String>| id.as_ref().map_or("missing".into(), |id| format!("{id:?}"));
            ensure!(
                first.dataset_id == env.body.dataset_id,
                "partial shards belong to different datasets: the dataset_id is {} in one and {} in another",
                name(&first.dataset_id),
                name(&env.body.dataset_id)
            );
            ensure!(
                first.band_indices == env.body.band_indices,
                "partial shard selected band indices differ"
            );
        }
        ensure!(
            env.body.bands.len() == env.body.band_indices.len(),
            "partial shard band payload count mismatch"
        );
        parsed.push(Shard {
            window,
            raster,
            body: env.body,
        });
    }

    // One order of merging, whatever order the workers finished in.
    parsed.sort_unstable_by_key(|shard| shard.window);

    // A pixel in two windows would count twice.
    if let Some((a, b)) = first_overlap(parsed.iter().map(|shard| shard.window), cancel)? {
        anyhow::bail!(
            "overlapping distributed shard windows: rows {}..{}, columns {}..{} and rows {}..{}, columns {}..{}",
            a[0],
            a[2],
            a[1],
            a[3],
            b[0],
            b[2],
            b[1],
            b[3]
        );
    }

    // For each raster, the cells that the zone touches: how many were measured, and how many
    // there are. Copies of one raster share a place.
    let mut rasters: BTreeMap<[i64; 4], (usize, usize)> = BTreeMap::new();
    let mut sources: BTreeSet<([i64; 4], &str)> = BTreeSet::new();
    for shard in &parsed {
        let (measured, touched) = rasters.entry(shard.raster).or_default();
        *measured = measured.saturating_add(shard.body.intersecting);
        *touched = shard.body.source_intersecting;
        sources.insert((shard.raster, &shard.body.source_id));
    }
    let side_by_side = first_overlap(rasters.keys().copied(), cancel)?.is_none();
    ensure!(
        parsed[0].body.dataset_id.is_some() || (side_by_side && sources.len() == rasters.len()),
        "partial shards come from different rasters that cover the same pixels: if these are copies of one dataset, pass the same dataset_id to every carve_partial"
    );

    let first_body = &parsed[0].body;
    let user_options = first_body.options.clone();
    let band_indices = first_body.band_indices.clone();
    let max_band_index = band_indices
        .iter()
        .copied()
        .chain(user_options.weight_band)
        .max()
        .unwrap_or(0);
    user_options.validate(max_band_index + 1)?;
    let mut read_bands = band_indices.clone();
    if let Some(wb) = user_options.weight_band {
        if !read_bands.contains(&wb) {
            read_bands.push(wb);
        }
    }
    let tile_options = Options {
        statistics: user_options.statistics.clone(),
        category_values: user_options.category_values.clone(),
        quantiles: user_options.quantiles.clone(),
        quantile_max_samples: user_options.quantile_max_samples,
        bands: (0..band_indices.len()).collect(),
        histogram_edges: user_options.histogram_edges.clone(),
        weight_band: user_options
            .weight_band
            .map(|wb| read_bands.iter().position(|&b| b == wb).unwrap()),
    };
    let reducer_bytes = Acc::retained_bytes(&tile_options)?
        .checked_mul(band_indices.len() * 2)
        .and_then(|n| n.checked_add(Acc::transient_bytes(&tile_options)))
        .context("distributed merge reducer memory overflow")?;
    ensure!(
        reducer_bytes <= MAX_BYTES,
        "distributed merge reducer memory budget exceeded"
    );

    let bins = tile_options
        .histogram_edges
        .as_ref()
        .map_or(0, |e| e.len().saturating_sub(1));
    let merge_key: Arc<str> = Arc::from(tile_options.reducer_identity());
    let mut accumulators: Vec<Acc> = band_indices
        .iter()
        .map(|_| Acc::new_shared(bins, &tile_options, Arc::clone(&merge_key)))
        .collect();
    let mut band_units: Vec<Option<String>> =
        first_body.bands.iter().map(|b| b.unit.clone()).collect();

    let mut total_selected = Sum::default();
    let mut total_intersecting = 0usize;
    let polygon_area = f64::from_bits(first_body.polygon_area_bits.0);
    ensure!(
        polygon_area.is_finite() && polygon_area >= 0.0,
        "nonfinite partial polygon_area"
    );
    let min_r = parsed.iter().map(|p| p.window[0]).min().unwrap_or(0);
    let min_c = parsed.iter().map(|p| p.window[1]).min().unwrap_or(0);
    let max_r = parsed.iter().map(|p| p.window[2]).max().unwrap_or(1);
    let max_c = parsed.iter().map(|p| p.window[3]).max().unwrap_or(1);
    let ref_grid = anchor_grid.expect("at least one shard");
    let merged_grid = ref_grid.shifted_window_offset(
        min_c as f64,
        min_r as f64,
        (max_c - min_c).max(1) as usize,
        (max_r - min_r).max(1) as usize,
    );

    for (idx, Shard { body, .. }) in parsed.iter().enumerate() {
        if idx & 31 == 0 {
            check_cancel(cancel)?;
        }
        total_selected.merge(decode_sum_bits(body.selected_parts_bits)?);
        total_intersecting = total_intersecting
            .checked_add(body.intersecting)
            .context("intersecting cell count overflow")?;
        for (pos, payload) in body.bands.iter().enumerate() {
            if let Some(unit) = &payload.unit {
                let known = band_units[pos].get_or_insert_with(|| unit.clone());
                ensure!(
                    known == unit,
                    "partial shards give band {} in different units: {known:?} and {unit:?}",
                    payload.band_index
                );
            }
            let part_acc = import_acc(payload, &tile_options, &merge_key)?;
            accumulators[pos].merge_acc(part_acc)?;
        }
    }

    let selected_val = total_selected.value();
    let unmeasured = rasters
        .values()
        .any(|(measured, touched)| measured < touched);
    let covers_zone = polygon_area - selected_val <= 1e-9_f64.max(polygon_area * 1e-12);
    let complete = if side_by_side && unmeasured {
        Some(false)
    } else if covers_zone || rasters.len() == 1 {
        Some(true)
    } else {
        None
    };
    let mut bands_out = Vec::with_capacity(band_indices.len());
    for ((acc, &bi), unit) in accumulators
        .into_iter()
        .zip(&band_indices)
        .zip(band_units.into_iter())
    {
        bands_out.push(acc.finish_cancellable(
            bi,
            selected_val,
            polygon_area,
            total_intersecting,
            unit,
            &tile_options,
            cancel,
        )?);
    }

    let mut result = json!({
        "bands": bands_out,
        "grid": merged_grid,
        "mode": "native_grid_planar_distributed",
        "precision": "f64_compensated",
        "strategy": "distributed_exact_partial_merge",
        "shards_merged": parsed.len(),
        "complete": complete,
    });
    user_options.project(&mut result);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_overlap_agrees_with_comparing_every_pair() {
        let cancel = AtomicBool::new(false);
        let mut state = 7u64;
        let mut random = |n: i64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 33) as i64).rem_euclid(n)
        };
        let mut found = [0usize; 2];
        for round in 0..20_000 {
            let mut rects: Vec<[i64; 4]> = (0..2 + round % 9)
                .map(|_| {
                    let (row, col) = (random(12) - 6, random(12) - 6);
                    [row, col, row + 1 + random(4), col + 1 + random(4)]
                })
                .collect();
            rects.sort_unstable();
            let share = |a: &[i64; 4], b: &[i64; 4]| {
                a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
            };
            let expected = rects
                .iter()
                .enumerate()
                .any(|(i, a)| rects[i + 1..].iter().any(|b| share(a, b)));
            let actual = first_overlap(rects.iter().copied(), &cancel).unwrap();
            assert_eq!(actual.is_some(), expected, "{rects:?}");
            if let Some((a, b)) = actual {
                assert!(share(&a, &b), "{a:?} {b:?}");
            }
            found[usize::from(expected)] += 1;
        }
        assert!(found.iter().all(|&n| n > 2_000), "{found:?}");
    }

    #[test]
    fn the_most_shards_side_by_side_are_checked_quickly() {
        let cancel = AtomicBool::new(false);
        let strips = |last: i64| (0..65_536i64).map(move |c| [0, 10 * c, 1000, 10 * c + last]);
        let begin = std::time::Instant::now();
        assert!(first_overlap(strips(10), &cancel).unwrap().is_none());
        assert!(first_overlap(strips(11), &cancel).unwrap().is_some());
        // Comparing every pair takes minutes in a debug build.
        assert!(begin.elapsed().as_secs() < 5, "{:?}", begin.elapsed());
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(first_overlap(strips(10), &cancel).is_err());
    }
}
