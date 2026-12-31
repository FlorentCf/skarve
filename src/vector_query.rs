//! Minimal standalone GeoParquet 2.0 / 1.x spatial vector extraction engine.
//!
//! Operates independently of raster inputs by reusing [`crate::geoparquet_io`]'s
//! metadata discovery, CRS/edge-semantics validation, row-group & page-level
//! spatial pruning, coalesced HTTP range prefetching, zero-allocation 2D WKB
//! bounding-box filtering, and GeoParquet 2.0 writing.
//!
//! Supports Points, MultiPoints, LineStrings, MultiLineStrings, Polygons,
//! MultiPolygons, and GeometryCollections with planar 2D semantics. Rejects
//! `GEOGRAPHY` / non-planar edges and implicit CRS reprojection.

use crate::{
    geoparquet_io::{
        Bbox2D, DEFAULT_COALESCE_GAP_BYTES, DEFAULT_MAX_COALESCED_BYTES, GeoParquet2Writer,
        RemoteIoTelemetry, collect_projected_ranges, current_peak_rss_bytes, extract_wkb_slice,
        leaf_indices_for_roots, load_page_indexes_for_active, make_geoarrow_wkb_field,
        normalize_crs_code, normalize_wkb_array_to_binary, open_geoparquet_dataset,
        parse_filter_polygon, prune_pages_for_row_group, prune_row_groups_by_bbox,
        row_ranges_to_selection, select_geometry_column, transform_bbox_conservatively,
        validate_planar_wkb_column, wkb_fast_inspect_2d, wkb_to_geo_geometry,
    },
    model::check_cancel,
    session::Session,
};
use anyhow::{Context, Result, ensure};
use arrow_array::{ArrayRef, BooleanArray, RecordBatch};
use arrow_schema::{Field, Schema, SchemaRef};
use geo::Intersects;
use parquet::arrow::{ProjectionMask, arrow_reader::ParquetRecordBatchReaderBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, atomic::AtomicBool},
    time::Instant,
};

/// Configuration for a standalone GeoParquet spatial extraction query.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct VectorQuerySpec {
    /// Local file path or HTTP(S) URL of a GeoParquet 2.0 or 1.x dataset.
    pub source: String,
    /// Explicit geometry column name; auto-discovered when `None`.
    pub geometry_column: Option<String>,
    /// Optional list of attribute column names to read. When `None`, all
    /// non-geometry columns are included.
    pub columns: Option<Vec<String>>,
    /// Include the geometry column in output Arrow/Parquet (default `true`).
    pub include_geometry: bool,
    /// Optional 2D bounding box filter `[xmin, ymin, xmax, ymax]`.
    pub bbox: Option<[f64; 4]>,
    /// Optional exact polygon filter (GeoJSON Polygon/MultiPolygon/Feature or
    /// Skarve `{"type":"WKB",...}` envelope).
    pub polygon: Option<Value>,
    /// Optional CRS override when dataset CRS is unknown (`srid:0` or `crs: null`).
    pub crs: Option<String>,
    /// Optional CRS of `bbox`/`polygon`. Defaults to dataset CRS when `None`.
    pub filter_crs: Option<String>,
    /// Explicitly opt into reprojecting `bbox`/`polygon` from `filter_crs` into
    /// the dataset CRS. Defaults to `false` (no silent reprojection).
    pub reproject_filter: bool,
    /// Optional output `.parquet` path. Writes GeoParquet 2.0 when
    /// `include_geometry=true`, or plain Parquet when `false`.
    pub output: Option<String>,
    /// Arrow record batch size while streaming (default `16_384`).
    pub batch_size: usize,
    /// Optional maximum number of matching features to return.
    pub limit: Option<usize>,
    /// Enable conservative row-group spatial pruning (default `true`).
    pub prune_row_groups: bool,
    /// Enable conservative page-level bbox pruning via Parquet Page Index
    /// when `covering.bbox` is present (default `true`).
    pub prune_pages: bool,
    /// Gap threshold in bytes for adaptive HTTP range coalescing (default 64 KiB).
    pub coalesce_gap_bytes: u64,
    /// ZSTD compression level for output Parquet files (default `3`).
    pub zstd_level: i32,
    /// Output Parquet max row group row count (default `65_536`).
    pub output_row_group_size: usize,
}

impl Default for VectorQuerySpec {
    fn default() -> Self {
        Self {
            source: String::new(),
            geometry_column: None,
            columns: None,
            include_geometry: true,
            bbox: None,
            polygon: None,
            crs: None,
            filter_crs: None,
            reproject_filter: false,
            output: None,
            batch_size: 16_384,
            limit: None,
            prune_row_groups: true,
            prune_pages: true,
            coalesce_gap_bytes: DEFAULT_COALESCE_GAP_BYTES,
            zstd_level: 3,
            output_row_group_size: 65_536,
        }
    }
}

/// Detailed telemetry for a standalone [`query_geoparquet`] execution.
#[derive(Clone, Debug, Default, Serialize)]
pub struct VectorQueryMetrics {
    pub geoparquet_version: Option<String>,
    pub native_geometry_type: bool,
    pub geometry_column: String,
    pub dataset_crs: String,
    pub filter_crs: Option<String>,
    pub filter_reprojected: bool,
    pub row_groups_total: usize,
    pub row_groups_read: usize,
    pub row_groups_pruned: usize,
    pub pages_total: usize,
    pub pages_pruned: usize,
    pub features_scanned: usize,
    pub features_matched: usize,
    pub features_bbox_rejected: usize,
    pub features_exact_rejected: usize,
    pub features_null_or_empty: usize,
    pub metadata_ms: f64,
    pub planning_ms: f64,
    pub vector_read_ms: f64,
    pub filter_ms: f64,
    pub write_ms: f64,
    pub total_ms: f64,
    pub remote_io: RemoteIoTelemetry,
    pub process_peak_rss_bytes: Option<u64>,
}

/// Output of [`query_geoparquet`].
pub struct VectorQueryResult {
    pub schema: SchemaRef,
    /// Output Arrow `RecordBatch`es (populated when `spec.output` is `None`).
    pub batches: Vec<RecordBatch>,
    pub metrics: VectorQueryMetrics,
}

fn bbox_contained_in(inner: &Bbox2D, outer: &Bbox2D) -> bool {
    inner.xmin >= outer.xmin
        && inner.xmax <= outer.xmax
        && inner.ymin >= outer.ymin
        && inner.ymax <= outer.ymax
}

fn intersect_bboxes(a: Bbox2D, b: Bbox2D) -> Option<Bbox2D> {
    let xmin = a.xmin.max(b.xmin);
    let ymin = a.ymin.max(b.ymin);
    let xmax = a.xmax.min(b.xmax);
    let ymax = a.ymax.min(b.ymax);
    if xmin <= xmax && ymin <= ymax {
        Some(Bbox2D {
            xmin,
            ymin,
            xmax,
            ymax,
        })
    } else {
        None
    }
}

/// Query features from a local or remote GeoParquet 2.0 / 1.x dataset using
/// optional bbox and exact polygon spatial filters, attribute projection,
/// row-group + page-level pruning, and coalesced HTTP range reads.
pub fn query_geoparquet(
    session: &mut Session,
    spec: &VectorQuerySpec,
    cancel: &AtomicBool,
) -> Result<VectorQueryResult> {
    let total_start = Instant::now();
    check_cancel(cancel)?;
    ensure!(
        !spec.source.trim().is_empty(),
        "GeoParquet source path/URL is required"
    );
    ensure!(spec.batch_size >= 1, "batch_size must be >= 1");

    // 1. Open dataset (with session footer cache reuse when validator matches).
    let meta_start = Instant::now();
    let (pq_source, cached_meta) =
        open_geoparquet_dataset(&spec.source, Some(session.geoparquet_metadata_cache_mut()))?;
    let mut arrow_meta = cached_meta.arrow_meta.clone();
    let input_schema = Arc::clone(arrow_meta.schema());
    let geom_col = select_geometry_column(
        &cached_meta.discovered,
        cached_meta.primary_from_meta.as_deref(),
        spec.geometry_column.as_deref(),
    )?
    .clone();
    let resolved_crs = validate_planar_wkb_column(&geom_col, spec.crs.as_deref())?;
    let metadata_ms = meta_start.elapsed().as_secs_f64() * 1000.0;

    // 2. Validate spatial filter CRS and construct exact filter geometries.
    let plan_start = Instant::now();
    let has_spatial_filter = spec.bbox.is_some() || spec.polygon.is_some();
    let mut filter_reprojected = false;
    let effective_filter_crs = if has_spatial_filter {
        if let Some(fcrs) = &spec.filter_crs {
            let (norm, _) = normalize_crs_code(fcrs);
            let same = crate::geometry::crs_equivalent(&norm, &resolved_crs.code) == Some(true);
            if !same {
                ensure!(
                    spec.reproject_filter,
                    "filter CRS '{}' does not match GeoParquet CRS '{}'; reprojection is not implicit (pass reproject_filter=true to explicitly reproject)",
                    norm,
                    resolved_crs.code
                );
                filter_reprojected = true;
            }
            Some(norm)
        } else {
            ensure!(
                !spec.reproject_filter,
                "reproject_filter=true requires an explicit filter_crs"
            );
            Some(resolved_crs.code.clone())
        }
    } else {
        None
    };

    let reproj_pair = if filter_reprojected {
        Some((
            effective_filter_crs.as_deref().unwrap(),
            resolved_crs.code.as_str(),
        ))
    } else {
        None
    };

    // Parse & optionally reproject bbox filter.
    // When reprojecting between CRSs, use the conservatively padded bbox for
    // row-group/page pruning, and a densified reprojected rectangle polygon for
    // exact topological intersection (zero padding false positives).
    let (exact_bbox_in_ds, exact_bbox_reproj_poly, prune_bbox_from_bbox): (
        Option<Bbox2D>,
        Option<geo::Geometry<f64>>,
        Option<Bbox2D>,
    ) = if let Some([xmin, ymin, xmax, ymax]) = spec.bbox {
        let raw_bb = Bbox2D {
            xmin,
            ymin,
            xmax,
            ymax,
        };
        ensure!(
            raw_bb.is_valid(),
            "invalid bbox filter [{xmin}, {ymin}, {xmax}, {ymax}]"
        );
        if let Some((src, dst)) = reproj_pair {
            let prune_bb = transform_bbox_conservatively(raw_bb, src, dst).ok_or_else(|| {
                anyhow::anyhow!("failed to conservatively reproject bbox from '{src}' to '{dst}'")
            })?;
            // Build exact densified rectangle ring (16 segments per edge) in filter CRS,
            // reproject vertices into dataset CRS for exact `geo::Intersects`.
            let segs = 16usize;
            let mut xs = Vec::with_capacity(segs * 4 + 1);
            let mut ys = Vec::with_capacity(segs * 4 + 1);
            let dx = raw_bb.xmax - raw_bb.xmin;
            let dy = raw_bb.ymax - raw_bb.ymin;
            for i in 0..segs {
                let t = (i as f64) / (segs as f64);
                xs.push(raw_bb.xmin + t * dx);
                ys.push(raw_bb.ymin);
            }
            for i in 0..segs {
                let t = (i as f64) / (segs as f64);
                xs.push(raw_bb.xmax);
                ys.push(raw_bb.ymin + t * dy);
            }
            for i in 0..segs {
                let t = (i as f64) / (segs as f64);
                xs.push(raw_bb.xmax - t * dx);
                ys.push(raw_bb.ymax);
            }
            for i in 0..segs {
                let t = (i as f64) / (segs as f64);
                xs.push(raw_bb.xmin);
                ys.push(raw_bb.ymax - t * dy);
            }
            crate::geometry::transform_points_in_place(src, dst, &mut xs, &mut ys)?;
            let mut coords: Vec<geo::Coord<f64>> = xs
                .into_iter()
                .zip(ys)
                .map(|(x, y)| geo::Coord { x, y })
                .collect();
            if let Some(&first) = coords.first() {
                coords.push(first);
            }
            let poly =
                geo::Geometry::Polygon(geo::Polygon::new(geo::LineString::new(coords), vec![]));
            (None, Some(poly), Some(prune_bb))
        } else {
            (Some(raw_bb), None, Some(raw_bb))
        }
    } else {
        (None, None, None)
    };

    let exact_bbox_rect: Option<geo::Rect<f64>> = exact_bbox_in_ds.map(Bbox2D::to_geo_rect);

    // Parse & optionally reproject polygon filter.
    let exact_polygon: Option<(geo::Geometry<f64>, Bbox2D)> = if let Some(poly_val) = &spec.polygon
    {
        Some(parse_filter_polygon(poly_val, reproj_pair, cancel)?)
    } else {
        None
    };

    // Combined conservative pruning bbox (intersection of bbox and polygon bbox if both set).
    let mut filter_disjoint_short_circuit = false;
    let prune_bbox: Option<Bbox2D> =
        match (prune_bbox_from_bbox, exact_polygon.as_ref().map(|p| p.1)) {
            (Some(a), Some(b)) => match intersect_bboxes(a, b) {
                Some(inter) => Some(inter),
                None => {
                    filter_disjoint_short_circuit = true;
                    None
                }
            },
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };

    // 3. Determine projected attribute columns & output schema.
    let selected_attr_names: Vec<String> = if let Some(cols) = &spec.columns {
        let mut seen = BTreeSet::new();
        let mut list = Vec::with_capacity(cols.len());
        for c in cols {
            if c == &geom_col.name {
                // Geometry column inclusion is governed by include_geometry; avoid duplicate.
                continue;
            }
            input_schema.index_of(c).with_context(|| {
                format!("requested column '{c}' not found in GeoParquet schema")
            })?;
            if seen.insert(c.clone()) {
                list.push(c.clone());
            }
        }
        list
    } else {
        input_schema
            .fields()
            .iter()
            .filter(|f| f.name() != &geom_col.name)
            .map(|f| f.name().clone())
            .collect()
    };

    let mut out_fields: Vec<Field> =
        Vec::with_capacity(selected_attr_names.len() + usize::from(spec.include_geometry));
    for col in &selected_attr_names {
        out_fields.push(input_schema.field_with_name(col)?.clone());
    }
    if spec.include_geometry {
        out_fields.push(make_geoarrow_wkb_field(&geom_col.name, &resolved_crs));
    }
    ensure!(
        !out_fields.is_empty(),
        "query must select at least one attribute column or include_geometry=true"
    );
    let out_schema: SchemaRef = Arc::new(Schema::new(out_fields));

    // Read projection: include geometry column whenever include_geometry=true OR spatial filtering is active.
    let need_geom_read = spec.include_geometry || has_spatial_filter;
    let mut read_roots: BTreeSet<usize> = BTreeSet::new();
    for col in &selected_attr_names {
        read_roots.insert(input_schema.index_of(col)?);
    }
    if need_geom_read {
        read_roots.insert(geom_col.root_index);
    }
    let read_leaves = leaf_indices_for_roots(arrow_meta.metadata(), &read_roots);
    let read_projection = ProjectionMask::roots(
        arrow_meta.metadata().file_metadata().schema_descr(),
        read_roots.iter().copied(),
    );

    // 4. Row-group pruning.
    let num_rgs = arrow_meta.metadata().num_row_groups();
    let active_rgs: Vec<usize> = if filter_disjoint_short_circuit || spec.limit == Some(0) {
        Vec::new()
    } else if spec.prune_row_groups && prune_bbox.is_some() {
        let (_pruned, active, _, _) =
            prune_row_groups_by_bbox(arrow_meta.metadata(), &geom_col, prune_bbox, false);
        active
    } else {
        (0..num_rgs).collect()
    };

    // 5. Optional Page-level bbox pruning via Parquet Page Index.
    let mut per_rg_surviving: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
    let mut pages_total = 0usize;
    let mut pages_pruned = 0usize;
    if spec.prune_pages
        && !active_rgs.is_empty()
        && let (Some(qbb), Some(bbox_leaves)) = (prune_bbox, geom_col.covering_bbox_leaves)
    {
        if let Some(updated_meta) = load_page_indexes_for_active(
            &pq_source,
            &arrow_meta,
            &active_rgs,
            bbox_leaves,
            &read_leaves,
            spec.coalesce_gap_bytes,
            cancel,
        )? {
            arrow_meta = updated_meta;
            for &rg_idx in &active_rgs {
                if let Some(plan) = prune_pages_for_row_group(
                    arrow_meta.metadata(),
                    rg_idx,
                    bbox_leaves,
                    qbb,
                    false,
                ) {
                    pages_total += plan.pages_total;
                    pages_pruned += plan.pages_pruned;
                    if plan.pages_pruned > 0 {
                        per_rg_surviving.insert(rg_idx, plan.surviving_ranges);
                    }
                }
            }
        }
    }
    let planning_ms = plan_start.elapsed().as_secs_f64() * 1000.0;

    let mut writer: Option<GeoParquet2Writer> = if let Some(out_path) = &spec.output {
        let geom_meta = if spec.include_geometry {
            Some((geom_col.name.clone(), resolved_crs.clone()))
        } else {
            None
        };
        Some(GeoParquet2Writer::try_new(
            out_path,
            Arc::clone(&out_schema),
            geom_meta,
            spec.zstd_level,
            spec.output_row_group_size,
        )?)
    } else {
        None
    };

    let mut metrics = VectorQueryMetrics {
        geoparquet_version: cached_meta.gp_version.clone(),
        native_geometry_type: geom_col.native_type.is_some(),
        geometry_column: geom_col.name.clone(),
        dataset_crs: resolved_crs.code.clone(),
        filter_crs: effective_filter_crs,
        filter_reprojected,
        row_groups_total: num_rgs,
        row_groups_read: 0,
        row_groups_pruned: num_rgs.saturating_sub(active_rgs.len()),
        pages_total,
        pages_pruned,
        metadata_ms,
        planning_ms,
        ..Default::default()
    };

    let mut out_batches: Vec<RecordBatch> = Vec::new();
    let mut remaining_limit = spec.limit;

    // 6. Stream active row groups with coalesced projected range prefetching.
    for &rg_idx in &active_rgs {
        check_cancel(cancel)?;
        if remaining_limit == Some(0) {
            break;
        }
        let rg_rows = arrow_meta.metadata().row_group(rg_idx).num_rows().max(0) as usize;
        if let Some(surviving) = per_rg_surviving.get(&rg_idx)
            && surviving.is_empty()
        {
            metrics.row_groups_pruned += 1;
            continue;
        }
        metrics.row_groups_read += 1;

        // Prefetch only projected chunks (or surviving pages) for this row group.
        pq_source.clear_prefetched();
        let ranges = collect_projected_ranges(
            arrow_meta.metadata(),
            &[rg_idx],
            &read_leaves,
            if per_rg_surviving.contains_key(&rg_idx) {
                Some(&per_rg_surviving)
            } else {
                None
            },
        );
        let r_start = Instant::now();
        pq_source.prefetch_ranges(
            &ranges,
            spec.coalesce_gap_bytes,
            DEFAULT_MAX_COALESCED_BYTES,
            false,
            cancel,
        )?;
        let mut builder = ParquetRecordBatchReaderBuilder::new_with_metadata(
            pq_source.clone(),
            arrow_meta.clone(),
        )
        .with_row_groups(vec![rg_idx])
        .with_projection(read_projection.clone())
        .with_batch_size(spec.batch_size);
        if let Some(surviving) = per_rg_surviving.get(&rg_idx) {
            builder = builder.with_row_selection(row_ranges_to_selection(rg_rows, surviving));
        }
        let reader = builder.build()?;
        metrics.vector_read_ms += r_start.elapsed().as_secs_f64() * 1000.0;

        for rb_res in reader {
            check_cancel(cancel)?;
            if remaining_limit == Some(0) {
                break;
            }
            let r_batch_start = Instant::now();
            let rb = rb_res?;
            metrics.vector_read_ms += r_batch_start.elapsed().as_secs_f64() * 1000.0;
            let n_rows = rb.num_rows();
            if n_rows == 0 {
                continue;
            }
            metrics.features_scanned += n_rows;

            let f_start = Instant::now();
            let filtered_rb = if has_spatial_filter {
                let g_idx = rb.schema().index_of(&geom_col.name)?;
                let g_arr = rb.column(g_idx);
                let mut mask = Vec::with_capacity(n_rows);
                let mut matched_in_batch = 0usize;
                for row in 0..n_rows {
                    if let Some(rem) = remaining_limit
                        && matched_in_batch >= rem
                    {
                        mask.push(false);
                        continue;
                    }
                    let Some(wkb) = extract_wkb_slice(g_arr, row)? else {
                        metrics.features_null_or_empty += 1;
                        mask.push(false);
                        continue;
                    };
                    if wkb.is_empty() {
                        metrics.features_null_or_empty += 1;
                        mask.push(false);
                        continue;
                    }
                    let meta = wkb_fast_inspect_2d(wkb)?;
                    let Some(feat_bb) = meta.bbox else {
                        metrics.features_null_or_empty += 1;
                        mask.push(false);
                        continue;
                    };
                    // Stage 1: Zero-allocation bounding-box rejection against combined bbox.
                    if let Some(qbb) = prune_bbox
                        && !feat_bb.intersects(&qbb)
                    {
                        metrics.features_bbox_rejected += 1;
                        mask.push(false);
                        continue;
                    }
                    // Stage 2: Exact bbox & polygon topological intersection check.
                    let mut keep = true;
                    let mut decoded_geom: Option<geo::Geometry<f64>> = None;

                    if let (Some(qbb), Some(qrect)) = (exact_bbox_in_ds, exact_bbox_rect) {
                        if !bbox_contained_in(&feat_bb, &qbb)
                            && meta.kind != crate::geoparquet_io::WkbGeomKind::Point
                        {
                            let g = wkb_to_geo_geometry(wkb, None)?;
                            if let Some(geom) = g {
                                if !geom.intersects(&qrect) {
                                    keep = false;
                                } else {
                                    decoded_geom = Some(geom);
                                }
                            } else {
                                keep = false;
                            }
                        }
                    } else if let Some(ref reproj_poly) = exact_bbox_reproj_poly {
                        let g = wkb_to_geo_geometry(wkb, None)?;
                        if let Some(geom) = g {
                            if !geom.intersects(reproj_poly) {
                                keep = false;
                            } else {
                                decoded_geom = Some(geom);
                            }
                        } else {
                            keep = false;
                        }
                    }

                    if keep && let Some((ref poly_geom, _)) = exact_polygon {
                        let g_opt = match decoded_geom {
                            Some(g) => Some(g),
                            None => wkb_to_geo_geometry(wkb, None)?,
                        };
                        match g_opt {
                            Some(geom) => {
                                if !geom.intersects(poly_geom) {
                                    keep = false;
                                }
                            }
                            None => keep = false,
                        }
                    }

                    if keep {
                        matched_in_batch += 1;
                        mask.push(true);
                    } else {
                        metrics.features_exact_rejected += 1;
                        mask.push(false);
                    }
                }
                if matched_in_batch == 0 {
                    metrics.filter_ms += f_start.elapsed().as_secs_f64() * 1000.0;
                    continue;
                }
                let bool_arr = BooleanArray::from(mask);
                arrow_select::filter::filter_record_batch(&rb, &bool_arr)
                    .context("failed to apply spatial filter mask to RecordBatch")?
            } else if let Some(rem) = remaining_limit {
                if n_rows > rem { rb.slice(0, rem) } else { rb }
            } else {
                rb
            };
            metrics.filter_ms += f_start.elapsed().as_secs_f64() * 1000.0;

            let kept = filtered_rb.num_rows();
            if kept == 0 {
                continue;
            }
            metrics.features_matched += kept;
            if let Some(rem) = &mut remaining_limit {
                *rem = rem.saturating_sub(kept);
            }

            // Assemble output batch matching `out_schema` (dropping geometry if !include_geometry
            // and normalizing geometry to Binary with GeoArrow metadata if include_geometry).
            let w_start = Instant::now();
            let mut cols: Vec<ArrayRef> = Vec::with_capacity(out_schema.fields().len());
            for col in &selected_attr_names {
                let idx = filtered_rb.schema().index_of(col)?;
                cols.push(Arc::clone(filtered_rb.column(idx)));
            }
            if spec.include_geometry {
                let idx = filtered_rb.schema().index_of(&geom_col.name)?;
                cols.push(normalize_wkb_array_to_binary(filtered_rb.column(idx))?);
            }
            let out_rb = RecordBatch::try_new(Arc::clone(&out_schema), cols)
                .context("failed to assemble output vector query RecordBatch")?;
            if let Some(w) = writer.as_mut() {
                w.write_batch(&out_rb)?;
            } else {
                out_batches.push(out_rb);
            }
            metrics.write_ms += w_start.elapsed().as_secs_f64() * 1000.0;
        }
    }

    if let Some(w) = writer {
        let w_start = Instant::now();
        w.close()?;
        metrics.write_ms += w_start.elapsed().as_secs_f64() * 1000.0;
    }

    metrics.remote_io = pq_source.telemetry();
    metrics.process_peak_rss_bytes = current_peak_rss_bytes();
    metrics.total_ms = total_start.elapsed().as_secs_f64() * 1000.0;

    Ok(VectorQueryResult {
        schema: out_schema,
        batches: out_batches,
        metrics,
    })
}
