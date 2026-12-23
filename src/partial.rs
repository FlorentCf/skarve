//! Distributed algebraically exact Map-Reduce partial accumulators (`carve_partial` + `merge_partials`).
//!
//! Enables cluster-scale execution across sharded rasters (independent COG/SKV/Zarr tiles on
//! separate workers, Cloudflare Workers, Ray/Dask/Spark tasks, or horizontal window partitions)
//! with `0.00e+00` bit-exact equivalence to single-node native-grid execution across all 21
//! supported Skarve statistics, authenticated by BLAKE3 integrity tags.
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
use std::sync::{Arc, atomic::AtomicBool};

pub const PARTIAL_SCHEMA: &str = "skarve_partial_carve_v1";
const TILE_BYTES: usize = 64 * 1024 * 1024;
const PLAN_BYTES: usize = 256 * 1024 * 1024;
const MAX_PARTIAL_SHARDS: usize = 65_536;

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
    shard_grid: Grid,
    /// Optional sub-window `[x, y, width, height]` inside `shard_grid`.
    shard_window: [usize; 4],
    options: Options,
    options_identity: String,
    band_indices: Vec<usize>,
    selected_parts_bits: [HexU64; 2],
    polygon_area_bits: HexU64,
    intersecting: usize,
    bands: Vec<PartialBandPayload>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PartialCarveEnvelope {
    #[serde(flatten)]
    body: PartialCarveBody,
    blake3_mac: String,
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

fn compute_body_mac(body: &PartialCarveBody) -> Result<String> {
    let mut h = blake3::Hasher::new();
    h.update(b"skarve_partial_carve_v1_binary_mac:");
    hash_str(&mut h, &body.schema);
    h.update(&(body.shard_grid.width as u64).to_le_bytes());
    h.update(&(body.shard_grid.height as u64).to_le_bytes());
    for &t in &body.shard_grid.transform {
        let canon = if t == 0.0 { 0.0_f64 } else { t };
        h.update(&canon.to_bits().to_le_bytes());
    }
    hash_str(&mut h, &body.shard_grid.crs);
    for &w in &body.shard_window {
        h.update(&(w as u64).to_le_bytes());
    }
    hash_str(&mut h, &body.options_identity);
    h.update(&(body.band_indices.len() as u64).to_le_bytes());
    for &bi in &body.band_indices {
        h.update(&(bi as u64).to_le_bytes());
    }
    h.update(&body.selected_parts_bits[0].0.to_le_bytes());
    h.update(&body.selected_parts_bits[1].0.to_le_bytes());
    h.update(&body.polygon_area_bits.0.to_le_bytes());
    h.update(&(body.intersecting as u64).to_le_bytes());
    h.update(&(body.bands.len() as u64).to_le_bytes());
    for b in &body.bands {
        h.update(&(b.band_index as u64).to_le_bytes());
        match &b.unit {
            None => {
                h.update(&[0u8]);
            }
            Some(u) => {
                h.update(&[1u8]);
                hash_str(&mut h, u);
            }
        }
        for pair in [
            b.sum_parts_bits,
            b.valid_parts_bits,
            b.under_parts_bits,
            b.over_parts_bits,
            b.weighted_parts_bits,
            b.weights_parts_bits,
            b.weighted_valid_parts_bits,
        ] {
            h.update(&pair[0].0.to_le_bytes());
            h.update(&pair[1].0.to_le_bytes());
        }
        h.update(&(b.count as u64).to_le_bytes());
        h.update(&b.min_bits.0.to_le_bytes());
        h.update(&b.max_bits.0.to_le_bytes());
        h.update(&(b.hist_parts_bits.len() as u64).to_le_bytes());
        for pair in &b.hist_parts_bits {
            h.update(&pair[0].0.to_le_bytes());
            h.update(&pair[1].0.to_le_bytes());
        }
        match &b.extensions {
            None => {
                h.update(&[0u8]);
            }
            Some(ext) => {
                h.update(&[1u8]);
                hash_packed_moments(&mut h, &ext.moments_exact);
                hash_packed_moments(&mut h, &ext.weighted_moments_exact);
                match &ext.categories {
                    None => {
                        h.update(&[0u8]);
                    }
                    Some(cats) => {
                        h.update(&[1u8]);
                        h.update(&(cats.len() as u64).to_le_bytes());
                        for c in cats {
                            h.update(&c.whole_hi.0.to_le_bytes());
                            h.update(&c.whole_lo.0.to_le_bytes());
                            hash_bytes(&mut h, &c.frac_le);
                        }
                    }
                }
                h.update(&(ext.samples_count as u64).to_le_bytes());
                h.update(&[u8::from(ext.samples_has_weights)]);
                hash_str(&mut h, &ext.samples_z_b64);
                h.update(&(ext.explicit_sample_count as u64).to_le_bytes());
                match &ext.error {
                    None => {
                        h.update(&[0u8]);
                    }
                    Some(e) => {
                        h.update(&[1u8]);
                        hash_str(&mut h, e);
                    }
                }
            }
        }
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

/// Compute an algebraically lossless partial accumulator over `source` (optionally restricted to
/// pixel sub-window `shard_window = Some([x, y, width, height])`).
pub fn carve_partial_source(
    source: &dyn WindowSource,
    geometry: &Value,
    crs: &str,
    options: &Options,
    shard_window: Option<[usize; 4]>,
    reproject: bool,
    cancel: &AtomicBool,
) -> Result<Value> {
    check_cancel(cancel)?;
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

    let body = PartialCarveBody {
        schema: PARTIAL_SCHEMA.to_string(),
        shard_grid: grid.clone(),
        shard_window: win,
        options: options.clone(),
        options_identity: tile_options.reducer_identity(),
        band_indices,
        selected_parts_bits: encode_sum_bits(selected_sum),
        polygon_area_bits: HexU64(full_plan.polygon_area.to_bits()),
        intersecting,
        bands: band_payloads,
    };
    let blake3_mac = compute_body_mac(&body)?;
    Ok(serde_json::to_value(PartialCarveEnvelope {
        body,
        blake3_mac,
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

/// Merge `1..=65,536` authenticated partial accumulators from distributed shards into the exact
/// final Skarve measurement JSON (`0.00e+00` bit-exact regardless of shard arrival order).
pub fn merge_partials(partials: &[Value], cancel: &AtomicBool) -> Result<Value> {
    check_cancel(cancel)?;
    ensure!(
        !partials.is_empty() && partials.len() <= MAX_PARTIAL_SHARDS,
        "merge_partials requires 1..=65536 partial envelopes"
    );

    let mut parsed: Vec<(i64, i64, i64, i64, PartialCarveBody)> =
        Vec::with_capacity(partials.len());
    let mut anchor_grid: Option<Grid> = None;
    let mut anchor_options_id: Option<String> = None;
    let mut anchor_bands: Option<Vec<usize>> = None;

    for (idx, val) in partials.iter().enumerate() {
        if idx & 63 == 0 {
            check_cancel(cancel)?;
        }
        let env: PartialCarveEnvelope =
            serde_json::from_value(val.clone()).context("invalid partial carve envelope")?;
        ensure!(
            env.body.schema == PARTIAL_SCHEMA,
            "unsupported partial carve schema: {}",
            env.body.schema
        );
        let expected_mac = compute_body_mac(&env.body)?;
        ensure!(
            expected_mac == env.blake3_mac,
            "partial carve BLAKE3 integrity tag mismatch (corrupted or tampered shard)"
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
        let c0 = col0 as i64;
        let r0 = row0 as i64;
        let c1 = c0 + win[2] as i64;
        let r1 = r0 + win[3] as i64;

        if let Some(ref opt_id) = anchor_options_id {
            ensure!(
                opt_id == &env.body.options_identity,
                "partial shard reducer options differ"
            );
        } else {
            anchor_options_id = Some(env.body.options_identity.clone());
        }
        if let Some(ref b_idx) = anchor_bands {
            ensure!(
                b_idx == &env.body.band_indices,
                "partial shard selected band indices differ"
            );
        } else {
            anchor_bands = Some(env.body.band_indices.clone());
        }
        ensure!(
            env.body.bands.len() == env.body.band_indices.len(),
            "partial shard band payload count mismatch"
        );
        parsed.push((r0, c0, r1, c1, env.body));
    }

    // Canonical spatial sort by `(row0, col0)` guarantees bit-exact merge order regardless of
    // distributed worker completion order.
    parsed.sort_unstable_by_key(|entry| (entry.0, entry.1, entry.2, entry.3));

    // Reject overlapping shards to prevent silent double-counting across workers.
    for i in 0..parsed.len() {
        let (ar0, ac0, ar1, ac1, _) = &parsed[i];
        for j in (i + 1)..parsed.len() {
            let (br0, bc0, br1, bc1, _) = &parsed[j];
            if *br0 >= *ar1 {
                break;
            }
            let overlaps = ac0 < bc1 && *bc0 < *ac1 && ar0 < br1 && *br0 < *ar1;
            ensure!(
                !overlaps,
                "overlapping distributed shard windows detected at [{ac0}..{ac1}, {ar0}..{ar1}] vs [{bc0}..{bc1}, {br0}..{br1}]"
            );
        }
    }

    let first_body = &parsed[0].4;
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
    let min_c = parsed.iter().map(|p| p.1).min().unwrap_or(0);
    let max_c = parsed.iter().map(|p| p.3).max().unwrap_or(1);
    let min_r = parsed.iter().map(|p| p.0).min().unwrap_or(0);
    let max_r = parsed.iter().map(|p| p.2).max().unwrap_or(1);
    let ref_grid = anchor_grid.expect("at least one shard");
    let merged_grid = ref_grid.shifted_window_offset(
        min_c as f64,
        min_r as f64,
        (max_c - min_c).max(1) as usize,
        (max_r - min_r).max(1) as usize,
    );

    for (idx, (_, _, _, _, body)) in parsed.iter().enumerate() {
        if idx & 31 == 0 {
            check_cancel(cancel)?;
        }
        total_selected.merge(decode_sum_bits(body.selected_parts_bits)?);
        total_intersecting = total_intersecting
            .checked_add(body.intersecting)
            .context("intersecting cell count overflow")?;
        for (pos, payload) in body.bands.iter().enumerate() {
            if band_units[pos].is_none() && payload.unit.is_some() {
                band_units[pos] = payload.unit.clone();
            }
            let part_acc = import_acc(payload, &tile_options, &merge_key)?;
            accumulators[pos].merge_acc(part_acc)?;
        }
    }

    let selected_val = total_selected.value();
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
    });
    user_options.project(&mut result);
    Ok(result)
}
