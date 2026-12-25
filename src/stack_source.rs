//! Virtual aligned multi-source band stack (`StackSource`).
//!
//! Combines up to 4,096 rasters that share the exact same pixel grid (dimensions,
//! affine transform, and CRS) into a single multi-band [`WindowSource`] without
//! resampling or reprojection, so polygon coverage is computed once across all
//! stacked files.
use crate::{
    downloads::at_once,
    model::{Band, Grid, Raster, check_cancel},
    parallel::Permits,
    projection::Projection,
    source::{
        Ahead, BandMetadata, Chunks, Held, MAX_BANDS, RasterMetadata, RawBandMetadata,
        RawBandWindow, RawRasterMetadata, RawWindow, ReadMetrics, SharedSource, Wanted,
        WindowSource, source_window_overhead,
    },
    together::Together,
    typed_reduce::TypedBandView,
};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::{Arc, atomic::AtomicBool};

/// Maximum number of aligned sources admitted in one [`StackSource`].
pub const MAX_STACK_SOURCES: usize = 4096;

const PIXEL_VECTOR_REL_TOL: f64 = 1e-12;
const PHASE_ALIGNMENT_TOL_PIXELS: f64 = 1e-7;

/// Verify that `other` shares the same CRS and affine pixel basis as `base`,
/// and return the integer pixel offset `[ox, oy]` such that pixel `(col, row)`
/// of `base` aligns with pixel `(col + ox, row + oy)` of `other`.
pub(crate) fn aligned_pixel_offset(base: &Grid, other: &Grid, label: &str) -> Result<[i64; 2]> {
    base.validate_planar()?;
    other.validate_planar()?;
    let same_crs = base.crs == other.crs || Projection::new(&base.crs, &other.crs)?.is_none();
    ensure!(
        same_crs,
        "{label} CRS {:?} does not match raster CRS {:?}; reprojection is not implicit",
        other.crs,
        base.crs
    );
    let t0 = base.transform;
    let t1 = other.transform;
    let scale_x = t0[1].hypot(t0[4]).max(1e-300);
    let scale_y = t0[2].hypot(t0[5]).max(1e-300);
    ensure!(
        (t1[1] - t0[1]).abs() <= PIXEL_VECTOR_REL_TOL * scale_x
            && (t1[4] - t0[4]).abs() <= PIXEL_VECTOR_REL_TOL * scale_x
            && (t1[2] - t0[2]).abs() <= PIXEL_VECTOR_REL_TOL * scale_y
            && (t1[5] - t0[5]).abs() <= PIXEL_VECTOR_REL_TOL * scale_y,
        "{label} pixel resolution or orientation does not match raster grid; resampling is not implicit"
    );
    let (fx, fy) = other.world_to_pixel(t0[0], t0[3]);
    if !fx.is_finite() || !fy.is_finite() {
        bail!("{label} is not phase-aligned to the raster pixel grid; resampling is not implicit");
    }
    let rx = fx.round();
    let ry = fy.round();
    if (fx - rx).abs() > PHASE_ALIGNMENT_TOL_PIXELS
        || (fy - ry).abs() > PHASE_ALIGNMENT_TOL_PIXELS
        || rx.abs() > i64::MAX as f64 / 2.0
        || ry.abs() > i64::MAX as f64 / 2.0
    {
        bail!("{label} is not phase-aligned to the raster pixel grid; resampling is not implicit");
    }
    Ok([rx as i64, ry as i64])
}

/// Aligned multi-source band stack implementing [`WindowSource`].
pub struct StackSource {
    metadata: RasterMetadata,
    raw_metadata: Option<RawRasterMetadata>,
    members: Vec<Arc<SharedSource>>,
    /// Global band index -> `(member_index, local_band_index)`.
    band_map: Vec<(usize, usize)>,
    scan_grid: Option<(usize, usize)>,
    scan_chunks: Chunks,
    max_read_band_cap: usize,
    max_raw_read_band_cap: usize,
    retained_bytes: usize,
    requests: usize,
    waiting: Permits,
}

impl StackSource {
    /// Construct a validated [`StackSource`] from `1..=4096` owned aligned sources.
    pub fn new(members: Vec<Box<SharedSource>>) -> Result<Self> {
        Self::new_cancellable(members, &AtomicBool::new(false))
    }

    /// Cancellable constructor taking ownership of `1..=4096` aligned sources and sharing
    /// HTTP concurrency permits across them.
    pub fn new_cancellable(
        mut members: Vec<Box<SharedSource>>,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        ensure!(
            (1..=MAX_STACK_SOURCES).contains(&members.len()),
            "stack requires 1..={MAX_STACK_SOURCES} sources"
        );
        let requests = members.iter().map(|member| member.requests_at_once());
        let together = Together::new(members.len(), requests.max().unwrap_or(0));
        for member in &mut members {
            member.join(&together);
        }
        let shared: Vec<Arc<SharedSource>> = members.into_iter().map(Arc::from).collect();
        Self::from_shared_cancellable(shared, true, cancel)
    }

    /// Cancellable constructor over shared (`Arc`) aligned sources.
    ///
    /// Pass `owns_members = true` when the stack is the sole owner for session memory
    /// accounting (e.g. `format: "stack"` or consumed session sources), or `false` when
    /// member readers remain independently registered in the session.
    pub fn from_shared_cancellable(
        members: Vec<Arc<SharedSource>>,
        owns_members: bool,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        ensure!(
            (1..=MAX_STACK_SOURCES).contains(&members.len()),
            "stack requires 1..={MAX_STACK_SOURCES} sources"
        );
        let ref_meta = members[0].metadata().clone();
        ref_meta.grid.validate_planar()?;
        let requests = members
            .iter()
            .map(|member| member.requests_at_once())
            .max()
            .unwrap_or(0);

        let all_have_raw = members.iter().all(|m| m.raw_metadata().is_some());
        let ref_pixel_convention = members[0]
            .raw_metadata()
            .map(|r| r.pixel_convention.clone());

        let mut bands: Vec<BandMetadata> = Vec::new();
        let mut band_map: Vec<(usize, usize)> = Vec::new();
        let mut raw_bands: Vec<RawBandMetadata> = Vec::new();
        let mut max_read_band_cap = 64usize;
        let mut max_raw_read_band_cap = 64usize;
        let mut retained_bytes = 65_536usize.saturating_add(members.len().saturating_mul(128));

        let first_scan = members[0].scan_tile_grid().filter(|&(w, h)| w > 0 && h > 0);
        let mut shared_scan = first_scan;
        let mut max_chunk_bytes = 0usize;

        for (i, member) in members.iter().enumerate() {
            check_cancel(cancel)?;
            let meta = member.metadata();
            if i > 0 {
                let offset =
                    aligned_pixel_offset(&ref_meta.grid, &meta.grid, &format!("stack source {i}"))?;
                ensure!(
                    offset == [0, 0]
                        && meta.grid.width == ref_meta.grid.width
                        && meta.grid.height == ref_meta.grid.height,
                    "stack source {i} extent ({}x{}, offset {:?}) does not match source 0 ({}x{}); all stacked sources must share the same grid",
                    meta.grid.width,
                    meta.grid.height,
                    offset,
                    ref_meta.grid.width,
                    ref_meta.grid.height,
                );
            }
            ensure!(!meta.bands.is_empty(), "stack source {i} has zero bands");
            ensure!(
                bands.len().saturating_add(meta.bands.len()) <= MAX_BANDS,
                "stack exceeds maximum band count ({MAX_BANDS})"
            );
            for (local_band, band_meta) in meta.bands.iter().enumerate() {
                bands.push(band_meta.clone());
                band_map.push((i, local_band));
            }
            if all_have_raw {
                let raw = member.raw_metadata().expect("checked all_have_raw");
                ensure!(
                    raw.bands.len() == meta.bands.len(),
                    "stack source {i} raw metadata band count mismatch"
                );
                ensure!(
                    Some(&raw.pixel_convention) == ref_pixel_convention.as_ref(),
                    "stack source {i} pixel_convention {:?} differs from source 0",
                    raw.pixel_convention
                );
                for rb in &raw.bands {
                    let mut cloned = rb.clone();
                    cloned.original_band_index = raw_bands.len();
                    raw_bands.push(cloned);
                }
            }
            let member_read_cap = if meta.bands.len() <= member.max_read_bands() {
                64
            } else {
                member.max_read_bands()
            };
            let member_raw_cap = if meta.bands.len() <= member.max_raw_read_bands() {
                64
            } else {
                member.max_raw_read_bands()
            };
            max_read_band_cap = max_read_band_cap.min(member_read_cap);
            max_raw_read_band_cap = max_raw_read_band_cap.min(member_raw_cap);

            if shared_scan != member.scan_tile_grid().filter(|&(w, h)| w > 0 && h > 0) {
                shared_scan = None;
            }
            max_chunk_bytes = max_chunk_bytes.max(member.scan_chunks().bytes);
            if owns_members {
                retained_bytes = retained_bytes.saturating_add(member.retained_memory_bound());
            }
        }
        retained_bytes = retained_bytes.saturating_add(band_map.len().saturating_mul(16));
        max_read_band_cap = max_read_band_cap.clamp(20, 64);
        max_raw_read_band_cap = max_raw_read_band_cap.clamp(20, 64);

        let mut id_hasher = blake3::Hasher::new();
        id_hasher.update(b"skarve-stack-source-v1\0");
        id_hasher.update(&serde_json::to_vec(&ref_meta.grid)?);
        id_hasher.update(&serde_json::to_vec(&bands)?);
        for member in &members {
            id_hasher.update(member.metadata().source_id.as_bytes());
            id_hasher.update(&[0u8]);
        }
        let source_id = format!("stack-blake3:{}", id_hasher.finalize().to_hex());

        let raw_metadata = if all_have_raw {
            Some(RawRasterMetadata {
                source_band_count: bands.len(),
                bands: raw_bands,
                pixel_convention: ref_pixel_convention.unwrap_or_else(|| "Area".into()),
                source_overview: None,
            })
        } else {
            None
        };

        let scan_chunks = if shared_scan.is_some() {
            Chunks {
                bands: if members.len() == 1 {
                    members[0].scan_chunks().bands
                } else {
                    1
                },
                bytes: max_chunk_bytes,
            }
        } else {
            Chunks { bands: 1, bytes: 0 }
        };

        Ok(Self {
            metadata: RasterMetadata {
                grid: ref_meta.grid,
                bands,
                source_id,
            },
            raw_metadata,
            members,
            band_map,
            scan_grid: shared_scan,
            scan_chunks,
            max_read_band_cap,
            max_raw_read_band_cap,
            retained_bytes,
            requests,
            waiting: Permits::new(requests.max(1)),
        })
    }

    /// Partition requested global `indices` by member, preserving exact output positions.
    /// Returns `(member_index, local_bands, output_positions)` per touched member.
    fn group_bands(&self, indices: &[usize]) -> Result<Vec<(usize, Vec<usize>, Vec<usize>)>> {
        let mut groups: Vec<(usize, Vec<usize>, Vec<usize>)> = Vec::new();
        for (out_pos, &global_band) in indices.iter().enumerate() {
            let &(member_idx, local_band) = self
                .band_map
                .get(global_band)
                .ok_or_else(|| anyhow::anyhow!("stack band index {global_band} out of range"))?;
            if let Some(group) = groups.iter_mut().find(|g| g.0 == member_idx) {
                group.1.push(local_band);
                group.2.push(out_pos);
            } else {
                groups.push((member_idx, vec![local_band], vec![out_pos]));
            }
        }
        Ok(groups)
    }

    fn verify_all(&self, check: impl Fn(&SharedSource) -> Result<()> + Sync) -> Result<()> {
        if self.requests > 0 && self.members.len() > 1 {
            let cancel = AtomicBool::new(false);
            at_once(&self.waiting, self.members.len(), &cancel, |i, _| {
                check(self.members[i].as_ref())
            })?;
            Ok(())
        } else {
            for member in &self.members {
                check(member.as_ref())?;
            }
            Ok(())
        }
    }
}

/// Zero-allocation stack-linked list collecting borrowed typed views across stacked members.
enum ViewFrame<'a> {
    Empty,
    Node {
        parent: &'a ViewFrame<'a>,
        out_positions: &'a [usize],
        views: &'a [TypedBandView<'a>],
    },
}

#[allow(clippy::too_many_arguments)]
fn visit_stacked_tile(
    members: &[Arc<SharedSource>],
    groups: &[(usize, Vec<usize>, Vec<usize>)],
    total_bands: usize,
    ty: usize,
    tx: usize,
    max_bytes: usize,
    cancel: &AtomicBool,
    // The window that has to be right and values that mark missing pixels, for a scan.
    scan: Option<([usize; 4], &[f64])>,
    frame: &ViewFrame<'_>,
    metrics: &mut ReadMetrics,
    visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
) -> Result<bool> {
    if groups.is_empty() {
        let mut assembled: Vec<Option<TypedBandView<'_>>> = vec![None; total_bands];
        let mut cursor = frame;
        while let ViewFrame::Node {
            parent,
            out_positions,
            views,
        } = cursor
        {
            ensure!(
                views.len() == out_positions.len(),
                "stack member returned unexpected band count"
            );
            for (&out_pos, &view) in out_positions.iter().zip(views.iter()) {
                assembled[out_pos] = Some(view);
            }
            cursor = parent;
        }
        let views: Vec<TypedBandView<'_>> = assembled
            .into_iter()
            .map(|v| v.context("missing stacked band view"))
            .collect::<Result<_>>()?;
        visitor(&views)?;
        return Ok(true);
    }

    let (member_idx, local_bands, out_positions) = &groups[0];
    let rest = &groups[1..];
    let member = members[*member_idx].as_ref();
    let mut inner_ok = false;
    let mut inner_visitor = |views: &[TypedBandView<'_>]| {
        let node = ViewFrame::Node {
            parent: frame,
            out_positions,
            views,
        };
        inner_ok = visit_stacked_tile(
            members,
            rest,
            total_bands,
            ty,
            tx,
            max_bytes,
            cancel,
            scan,
            &node,
            metrics,
            visitor,
        )?;
        Ok(())
    };
    let member_metrics = if let Some((window, nodata)) = scan {
        let wanted = Wanted {
            window,
            bands: local_bands,
        };
        member.scan_native_tile(
            ty,
            tx,
            wanted,
            nodata,
            max_bytes,
            cancel,
            &mut inner_visitor,
        )?
    } else {
        member.visit_native_tile(ty, tx, local_bands, max_bytes, cancel, &mut inner_visitor)?
    };
    let Some(m) = member_metrics else {
        return Ok(false);
    };
    metrics.read_decode_ms += m.read_decode_ms;
    metrics.normalization_ms += m.normalization_ms;
    metrics.raster_io_calls += m.raster_io_calls;
    metrics.decoder_cache_flushes += m.decoder_cache_flushes;
    metrics.decoder_cache_reused_chunks += m.decoder_cache_reused_chunks;
    Ok(inner_ok)
}

impl WindowSource for StackSource {
    fn metadata(&self) -> &RasterMetadata {
        &self.metadata
    }

    fn verify_immutable(&self) -> Result<()> {
        self.verify_all(WindowSource::verify_immutable)
    }

    fn verify_before_query(&self) -> Result<()> {
        self.verify_all(WindowSource::verify_before_query)
    }

    fn begin_query_budget(&self) -> Result<()> {
        self.verify_all(WindowSource::begin_query_budget)
    }

    fn begin_verified_query(&self, renew: bool) -> Result<()> {
        self.verify_all(|m| m.begin_verified_query(renew))
    }

    fn end_verified_query(&self) -> Result<()> {
        self.verify_all(WindowSource::end_verified_query)
    }

    fn verify_window(
        &self,
        window: [usize; 4],
        bands: &[usize],
        cancel: &AtomicBool,
    ) -> Result<()> {
        let groups = self.group_bands(bands)?;
        for (member_idx, local_bands, _) in &groups {
            self.members[*member_idx].verify_window(window, local_bands, cancel)?;
        }
        Ok(())
    }

    fn max_read_bands(&self) -> usize {
        self.max_read_band_cap
    }

    fn max_raw_read_bands(&self) -> usize {
        self.max_raw_read_band_cap
    }

    fn scan_chunks(&self) -> Chunks {
        self.scan_chunks
    }

    fn raw_metadata(&self) -> Option<&RawRasterMetadata> {
        self.raw_metadata.as_ref()
    }

    fn raw_read_buffer_bound(
        &self,
        width: usize,
        height: usize,
        indices: &[usize],
    ) -> Result<usize> {
        ensure!(
            self.raw_metadata.is_some(),
            "source does not support lossless typed reads"
        );
        let groups = self.group_bands(indices)?;
        let mut total = source_window_overhead(indices.len());
        for (member_idx, local_bands, _) in &groups {
            let b = self.members[*member_idx].raw_read_buffer_bound(width, height, local_bands)?;
            total = total
                .checked_add(b)
                .ok_or_else(|| anyhow::anyhow!("stack raw read buffer bound overflow"))?;
        }
        Ok(total)
    }

    fn raw_read_buffer_bound_at(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
    ) -> Result<usize> {
        ensure!(
            self.raw_metadata.is_some(),
            "source does not support lossless typed reads"
        );
        let groups = self.group_bands(indices)?;
        let mut total = source_window_overhead(indices.len());
        for (member_idx, local_bands, _) in &groups {
            let b = self.members[*member_idx].raw_read_buffer_bound_at(
                x,
                y,
                width,
                height,
                local_bands,
            )?;
            total = total
                .checked_add(b)
                .ok_or_else(|| anyhow::anyhow!("stack raw read buffer bound overflow"))?;
        }
        Ok(total)
    }

    fn read_raw_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(RawWindow, ReadMetrics)> {
        check_cancel(cancel)?;
        ensure!(
            self.raw_metadata.is_some(),
            "source does not support lossless typed reads"
        );
        ensure!(
            !indices.is_empty() && indices.len() <= self.max_raw_read_band_cap,
            "stack raw read requires 1..={} bands",
            self.max_raw_read_band_cap
        );
        let groups = self.group_bands(indices)?;
        if groups.len() == 1 {
            let (member_idx, local_bands, _) = &groups[0];
            return self.members[*member_idx].read_raw_selected_window_cancellable(
                x,
                y,
                width,
                height,
                local_bands,
                max_bytes,
                cancel,
            );
        }
        let mut out_bands: Vec<Option<RawBandWindow>> = (0..indices.len()).map(|_| None).collect();
        let mut metrics = ReadMetrics::default();
        let mut used = source_window_overhead(indices.len());
        ensure!(used <= max_bytes, "stack raw read exceeds memory budget");
        for (member_idx, local_bands, out_positions) in &groups {
            check_cancel(cancel)?;
            let remaining = max_bytes.saturating_sub(used);
            let (raw, m) = self.members[*member_idx].read_raw_selected_window_cancellable(
                x,
                y,
                width,
                height,
                local_bands,
                remaining,
                cancel,
            )?;
            metrics.read_decode_ms += m.read_decode_ms;
            metrics.normalization_ms += m.normalization_ms;
            metrics.raster_io_calls += m.raster_io_calls;
            metrics.decoder_cache_flushes += m.decoder_cache_flushes;
            metrics.decoder_cache_reused_chunks += m.decoder_cache_reused_chunks;
            for (&out_pos, band) in out_positions.iter().zip(raw.bands) {
                used = used
                    .saturating_add(band.samples_le.len())
                    .saturating_add(band.mask.len());
                ensure!(used <= max_bytes, "stack raw read exceeds memory budget");
                out_bands[out_pos] = Some(band);
            }
        }
        let bands = out_bands
            .into_iter()
            .map(|b| b.context("missing stacked raw band"))
            .collect::<Result<Vec<_>>>()?;
        Ok((
            RawWindow {
                width,
                height,
                bands,
            },
            metrics,
        ))
    }

    fn diagnostics(&self) -> Value {
        json!({
            "kind": "stack",
            "members": self.members.len(),
            "bands": self.band_map.len(),
        })
    }

    fn access_layout(&self) -> Value {
        let member_band_counts: Vec<usize> = self
            .members
            .iter()
            .map(|m| m.metadata().bands.len())
            .collect();
        json!({
            "kind": "stack",
            "members": self.members.len(),
            "member_band_counts": member_band_counts,
            "scan_tile_grid": self.scan_grid,
        })
    }

    fn retained_memory_bound(&self) -> usize {
        self.retained_bytes
    }

    fn read_buffer_bound(&self, width: usize, height: usize, indices: &[usize]) -> Result<usize> {
        let groups = self.group_bands(indices)?;
        let mut total = source_window_overhead(indices.len());
        for (member_idx, local_bands, _) in &groups {
            let b = self.members[*member_idx].read_buffer_bound(width, height, local_bands)?;
            total = total
                .checked_add(b)
                .ok_or_else(|| anyhow::anyhow!("stack read buffer bound overflow"))?;
        }
        Ok(total)
    }

    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        width: usize,
        height: usize,
        indices: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        check_cancel(cancel)?;
        ensure!(
            width > 0
                && height > 0
                && x.checked_add(width)
                    .is_some_and(|e| e <= self.metadata.grid.width)
                && y.checked_add(height)
                    .is_some_and(|e| e <= self.metadata.grid.height),
            "stack window lies outside raster"
        );
        ensure!(
            !indices.is_empty() && indices.len() <= self.max_read_band_cap,
            "stack read requires 1..={} bands",
            self.max_read_band_cap
        );
        let groups = self.group_bands(indices)?;
        let expected_grid = self.metadata.grid.shifted_window(x, y, width, height);
        if groups.len() == 1 {
            let (member_idx, local_bands, _) = &groups[0];
            let (mut raster, metrics) = self.members[*member_idx]
                .read_selected_window_cancellable(
                    x,
                    y,
                    width,
                    height,
                    local_bands,
                    max_bytes,
                    cancel,
                )?;
            raster.grid = expected_grid;
            raster.source_id = self.metadata.source_id.clone();
            return Ok((raster, metrics));
        }

        let cells = width
            .checked_mul(height)
            .ok_or_else(|| anyhow::anyhow!("stack window cell overflow"))?;
        let needed = cells
            .checked_mul(indices.len())
            .and_then(|n| n.checked_mul(9))
            .and_then(|n| n.checked_add(source_window_overhead(indices.len())))
            .ok_or_else(|| anyhow::anyhow!("stack window budget overflow"))?;
        ensure!(
            needed <= max_bytes,
            "stack read exceeds output memory budget"
        );

        let mut out_bands: Vec<Option<Band>> = (0..indices.len()).map(|_| None).collect();
        let mut metrics = ReadMetrics::default();
        let mut used = source_window_overhead(indices.len());
        for (member_idx, local_bands, out_positions) in &groups {
            check_cancel(cancel)?;
            let remaining = max_bytes.saturating_sub(used);
            let (raster, m) = self.members[*member_idx].read_selected_window_cancellable(
                x,
                y,
                width,
                height,
                local_bands,
                remaining,
                cancel,
            )?;
            metrics.read_decode_ms += m.read_decode_ms;
            metrics.normalization_ms += m.normalization_ms;
            metrics.raster_io_calls += m.raster_io_calls;
            metrics.decoder_cache_flushes += m.decoder_cache_flushes;
            metrics.decoder_cache_reused_chunks += m.decoder_cache_reused_chunks;
            for (&out_pos, band) in out_positions.iter().zip(raster.bands) {
                used = used.saturating_add(band.values.len().saturating_mul(9));
                out_bands[out_pos] = Some(band);
            }
        }
        let bands = out_bands
            .into_iter()
            .map(|b| b.context("missing stacked band"))
            .collect::<Result<Vec<_>>>()?;
        Ok((
            Raster {
                grid: expected_grid,
                bands,
                source_id: self.metadata.source_id.clone(),
            },
            metrics,
        ))
    }

    fn requests_at_once(&self) -> usize {
        self.requests
    }

    fn download(
        &self,
        wanted: &[Wanted<'_>],
        max_bytes: usize,
        cancel: &AtomicBool,
    ) -> Result<Ahead> {
        if wanted.is_empty() || self.requests == 0 {
            return Ok(Ahead::nothing_for(wanted.len()));
        }
        check_cancel(cancel)?;
        // Group wanted windows per touched member, preserving part indices.
        // Entry: (member_idx, Vec<(part_idx, window, local_bands)>)
        let mut per_member: Vec<(usize, Vec<(usize, [usize; 4], Vec<usize>)>)> = Vec::new();
        for (part_idx, part) in wanted.iter().enumerate() {
            let grouped = self.group_bands(part.bands)?;
            for (member_idx, local_bands, _) in grouped {
                if let Some(entry) = per_member.iter_mut().find(|e| e.0 == member_idx) {
                    entry.1.push((part_idx, part.window, local_bands));
                } else {
                    per_member.push((member_idx, vec![(part_idx, part.window, local_bands)]));
                }
            }
        }
        if per_member.is_empty() {
            return Ok(Ahead::nothing_for(wanted.len()));
        }
        let share = (max_bytes / per_member.len()).max(1);
        let run_one = |(member_idx, items): &(usize, Vec<(usize, [usize; 4], Vec<usize>)>),
                       stop: &AtomicBool|
         -> Result<(usize, usize, Held)> {
            let parts: Vec<Wanted<'_>> = items
                .iter()
                .map(|(_, window, bands)| Wanted {
                    window: *window,
                    bands,
                })
                .collect();
            let ahead = self.members[*member_idx].download(&parts, share, stop)?;
            let covered_global = if ahead.enough_for >= items.len() {
                wanted.len()
            } else {
                items[ahead.enough_for].0
            };
            Ok((covered_global, ahead.bytes, ahead.held))
        };
        let results = if per_member.len() == 1 {
            vec![run_one(&per_member[0], cancel)?]
        } else {
            at_once(&self.waiting, per_member.len(), cancel, |i, stop| {
                run_one(&per_member[i], stop)
            })?
        };
        let mut enough_for = wanted.len();
        let mut bytes = 0usize;
        let mut held = Held::new();
        for (covered, b, mut h) in results {
            enough_for = enough_for.min(covered);
            bytes = bytes.saturating_add(b);
            held.append(&mut h);
        }
        Ok(Ahead {
            enough_for: enough_for.max(1).min(wanted.len()),
            bytes,
            held,
        })
    }

    fn scan_tile_grid(&self) -> Option<(usize, usize)> {
        self.scan_grid
    }

    fn visit_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        bands: &[usize],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        if self.scan_grid.is_none() {
            return Ok(None);
        }
        let groups = self.group_bands(bands)?;
        if groups.len() == 1 {
            let (member_idx, local_bands, _) = &groups[0];
            return self.members[*member_idx].visit_native_tile(
                tile_y,
                tile_x,
                local_bands,
                max_bytes,
                cancel,
                visitor,
            );
        }
        let mut metrics = ReadMetrics::default();
        let ok = visit_stacked_tile(
            &self.members,
            &groups,
            bands.len(),
            tile_y,
            tile_x,
            max_bytes,
            cancel,
            None,
            &ViewFrame::Empty,
            &mut metrics,
            visitor,
        )?;
        Ok(ok.then_some(metrics))
    }

    fn scan_native_tile(
        &self,
        tile_y: usize,
        tile_x: usize,
        Wanted { window, bands }: Wanted<'_>,
        nodata: &[f64],
        max_bytes: usize,
        cancel: &AtomicBool,
        visitor: &mut dyn FnMut(&[TypedBandView<'_>]) -> Result<()>,
    ) -> Result<Option<ReadMetrics>> {
        if self.scan_grid.is_none() {
            return Ok(None);
        }
        let groups = self.group_bands(bands)?;
        if groups.len() == 1 {
            let (member_idx, local_bands, _) = &groups[0];
            let wanted = Wanted {
                window,
                bands: local_bands,
            };
            return self.members[*member_idx]
                .scan_native_tile(tile_y, tile_x, wanted, nodata, max_bytes, cancel, visitor);
        }
        let mut metrics = ReadMetrics::default();
        let ok = visit_stacked_tile(
            &self.members,
            &groups,
            bands.len(),
            tile_y,
            tile_x,
            max_bytes,
            cancel,
            Some((window, nodata)),
            &ViewFrame::Empty,
            &mut metrics,
            visitor,
        )?;
        Ok(ok.then_some(metrics))
    }

    fn begin_scan(&self) {
        for member in &self.members {
            member.begin_scan();
        }
    }

    fn end_scan(&self) {
        for member in &self.members {
            member.end_scan();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage};
    use crate::source::RawScalarType;

    fn mem_source(
        width: usize,
        height: usize,
        transform: [f64; 6],
        crs: &str,
        values: &[f32],
        allow_rotated: bool,
    ) -> Box<SharedSource> {
        let mut bytes = Vec::with_capacity(values.len() * 4);
        for &v in values {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        let grid = Grid {
            width,
            height,
            transform,
            crs: crs.into(),
        };
        let band = MemoryBandInput {
            scalar_type: RawScalarType::Float32,
            samples_le: MemoryStorage::owned(bytes),
            mask: None,
            nodata: None,
            scale: 1.0,
            offset: 0.0,
            unit: None,
            description: String::new(),
        };
        Box::new(MemoryRasterSource::new(grid, vec![band], allow_rotated).unwrap())
    }

    #[test]
    fn stacks_mixed_aligned_sources_and_preserves_band_order() {
        let g = [0.0, 1.0, 0.0, 4.0, 0.0, -1.0];
        let a = mem_source(4, 4, g, "EPSG:3857", &[1.0; 16], false);
        let b = mem_source(4, 4, g, "EPSG:3857", &[5.0; 16], false);
        let stack = StackSource::new(vec![a, b]).unwrap();
        assert_eq!(stack.metadata().bands.len(), 2);
        assert!(stack.scan_tile_grid().is_some());

        let cancel = AtomicBool::new(false);
        let (win, _) = stack
            .read_selected_window_cancellable(0, 0, 4, 4, &[1, 0], 1 << 20, &cancel)
            .unwrap();
        assert_eq!(win.bands.len(), 2);
        assert_eq!(win.bands[0].values[0], 5.0);
        assert_eq!(win.bands[1].values[0], 1.0);

        let mut seen = Vec::new();
        let wanted = Wanted {
            window: [0, 0, 4, 4],
            bands: &[1, 0],
        };
        stack
            .scan_native_tile(0, 0, wanted, &[], 1 << 20, &cancel, &mut |views| {
                assert_eq!(views.len(), 2);
                seen.push(views[0].sample_normalized(0, 0).0);
                seen.push(views[1].sample_normalized(0, 0).0);
                Ok(())
            })
            .unwrap()
            .expect("scan_native_tile supported");
        assert_eq!(seen, vec![5.0, 1.0]);
    }

    #[test]
    fn supports_rotated_aligned_stack_and_rejects_mismatched_grid() {
        let rotated = [10.0, 0.8, 0.6, 20.0, 0.6, -0.8];
        let a = mem_source(4, 4, rotated, "EPSG:3857", &[2.0; 16], true);
        let b = mem_source(4, 4, rotated, "EPSG:3857", &[3.0; 16], true);
        let stack = StackSource::new(vec![a, b]).unwrap();
        assert_eq!(stack.metadata().bands.len(), 2);

        let unaligned = [11.0, 0.8, 0.6, 20.0, 0.6, -0.8];
        let c = mem_source(4, 4, rotated, "EPSG:3857", &[2.0; 16], true);
        let d = mem_source(4, 4, unaligned, "EPSG:3857", &[3.0; 16], true);
        let err = StackSource::new(vec![c, d]).err().unwrap().to_string();
        assert!(err.contains("not phase-aligned"), "unexpected error: {err}");

        let shifted_one_pixel = [10.8, 0.8, 0.6, 20.6, 0.6, -0.8];
        let e = mem_source(4, 4, rotated, "EPSG:3857", &[2.0; 16], true);
        let f = mem_source(4, 4, shifted_one_pixel, "EPSG:3857", &[3.0; 16], true);
        let err = StackSource::new(vec![e, f]).err().unwrap().to_string();
        assert!(err.contains("same grid"), "unexpected error: {err}");
    }
}
