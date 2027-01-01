//! Standalone GeoParquet 2.0 / 1.x spatial vector inspection and query functions
//! (`skarve_geoparquet_info` and `skarve_query_geoparquet`).

use crate::{
    geom_util::parse_polygon_filter_str,
    raster_ops::{parse_bbox_csv, split_csv},
    table_data::SkdTable,
};
use anyhow::{Result, ensure};
use arrow_array::{
    Array, BinaryArray, BinaryViewArray, BooleanArray, Date32Array, Float32Array, Float64Array,
    Int8Array, Int16Array, Int32Array, Int64Array, LargeBinaryArray, LargeStringArray, StringArray,
    StringViewArray, TimestampMicrosecondArray, TimestampMillisecondArray,
    TimestampNanosecondArray, TimestampSecondArray, UInt8Array, UInt16Array, UInt32Array,
    UInt64Array,
};
use arrow_schema::DataType;
use raster_engine::{
    Skarve,
    vector_query::{VectorQueryResult, VectorQuerySpec},
};
use serde_json::{Value, json};

/* ============================================================================
 * 1. skarve_geoparquet_info(source VARCHAR)
 * ============================================================================ */

pub fn build_geoparquet_info(source: &str) -> Result<SkdTable> {
    let engine = Skarve::new();
    let info = engine.inspect_geoparquet(source)?;
    let n = info.geometry_columns.len().max(1);

    let mut col_loc = Vec::with_capacity(n);
    let mut col_ver = Vec::with_capacity(n);
    let mut col_primary = Vec::with_capacity(n);
    let mut col_gcol = Vec::with_capacity(n);
    let mut col_native = Vec::with_capacity(n);
    let mut col_edges = Vec::with_capacity(n);
    let mut col_crs = Vec::with_capacity(n);
    let mut col_crs84 = Vec::with_capacity(n);
    let mut col_enc = Vec::with_capacity(n);
    let mut col_rg_bbox = Vec::with_capacity(n);
    let mut col_has_cov = Vec::with_capacity(n);
    let mut col_has_pi = Vec::with_capacity(n);
    let mut col_rgs = Vec::with_capacity(n);
    let mut col_rows = Vec::with_capacity(n);
    let mut col_cols = Vec::with_capacity(n);
    let cols_json = serde_json::to_string(&info.columns)?;

    if info.geometry_columns.is_empty() {
        col_loc.push(Some(source.to_owned()));
        col_ver.push(info.geoparquet_version.clone());
        col_primary.push(Some(info.primary_column.clone()));
        col_gcol.push(None);
        col_native.push(Some(false));
        col_edges.push(None);
        col_crs.push(None);
        col_crs84.push(Some(false));
        col_enc.push(None);
        col_rg_bbox.push(Some(0));
        col_has_cov.push(Some(info.has_bbox_covering));
        col_has_pi.push(Some(info.has_page_index));
        col_rgs.push(Some(info.num_row_groups as i64));
        col_rows.push(Some(info.num_rows));
        col_cols.push(Some(cols_json));
    } else {
        for gc in &info.geometry_columns {
            col_loc.push(Some(source.to_owned()));
            col_ver.push(info.geoparquet_version.clone());
            col_primary.push(Some(info.primary_column.clone()));
            col_gcol.push(Some(gc.name.clone()));
            col_native.push(Some(gc.native_logical_type.is_some()));
            col_edges.push(Some(gc.edges.clone()));
            col_crs.push(gc.crs.clone());
            col_crs84.push(Some(gc.is_crs84));
            col_enc.push(Some(gc.encoding.clone()));
            col_rg_bbox.push(Some(gc.row_groups_with_bbox as i64));
            col_has_cov.push(Some(info.has_bbox_covering));
            col_has_pi.push(Some(info.has_page_index));
            col_rgs.push(Some(info.num_row_groups as i64));
            col_rows.push(Some(info.num_rows));
            col_cols.push(Some(cols_json.clone()));
        }
    }

    let mut tbl = SkdTable::new(n);
    tbl.push_str("location", col_loc)?;
    tbl.push_str("geoparquet_version", col_ver)?;
    tbl.push_str("primary_column", col_primary)?;
    tbl.push_str("geometry_column", col_gcol)?;
    tbl.push_bool("native_geometry", col_native)?;
    tbl.push_str("edges", col_edges)?;
    tbl.push_str("crs", col_crs)?;
    tbl.push_bool("is_crs84", col_crs84)?;
    tbl.push_str("encoding", col_enc)?;
    tbl.push_i64("row_groups_with_bbox", col_rg_bbox)?;
    tbl.push_bool("has_bbox_covering", col_has_cov)?;
    tbl.push_bool("has_page_index", col_has_pi)?;
    tbl.push_i64("row_groups", col_rgs)?;
    tbl.push_i64("total_rows", col_rows)?;
    tbl.push_str("columns_json", col_cols)?;
    Ok(tbl)
}

/* ============================================================================
 * 2. skarve_query_geoparquet(source, [bbox, polygon, columns, ...])
 * ============================================================================ */

pub struct QueryGeoParquetOpts {
    pub source: String,
    pub geometry_column: Option<String>,
    pub columns: Option<String>,
    pub include_geometry: Option<bool>,
    pub bbox_csv: Option<String>,
    pub polygon_raw: Option<String>,
    pub crs: Option<String>,
    pub filter_crs: Option<String>,
    pub reproject_filter: bool,
    pub output: Option<String>,
    pub limit: Option<usize>,
    pub prune_row_groups: Option<bool>,
    pub prune_pages: Option<bool>,
}

pub fn build_query_geoparquet(opts: &QueryGeoParquetOpts) -> Result<SkdTable> {
    let mut spec = VectorQuerySpec {
        source: opts.source.clone(),
        geometry_column: opts
            .geometry_column
            .clone()
            .filter(|s| !s.trim().is_empty()),
        include_geometry: opts.include_geometry.unwrap_or(true),
        crs: opts.crs.clone().filter(|s| !s.trim().is_empty()),
        filter_crs: opts.filter_crs.clone().filter(|s| !s.trim().is_empty()),
        reproject_filter: opts.reproject_filter,
        output: opts.output.clone().filter(|s| !s.trim().is_empty()),
        limit: opts.limit,
        prune_row_groups: opts.prune_row_groups.unwrap_or(true),
        prune_pages: opts.prune_pages.unwrap_or(true),
        ..Default::default()
    };

    if let Some(ref cols_csv) = opts.columns {
        let trimmed = cols_csv.trim();
        if trimmed != "*" && !trimmed.is_empty() {
            spec.columns = Some(split_csv(trimmed));
        }
    }
    if let Some(ref bbox_csv) = opts.bbox_csv {
        if !bbox_csv.trim().is_empty() {
            spec.bbox = Some(parse_bbox_csv(bbox_csv)?);
        }
    }
    if let Some(ref poly) = opts.polygon_raw {
        if !poly.trim().is_empty() {
            spec.polygon = Some(parse_polygon_filter_str(poly)?);
        }
    }

    let mut engine = Skarve::new();
    let res = engine.query_geoparquet(&spec)?;

    // When `output` is specified, return a clean 1-row write telemetry receipt.
    if let Some(out_path) = spec.output {
        let m = &res.metrics;
        let mut tbl = SkdTable::new(1);
        tbl.push_str("output", vec![Some(out_path)])?;
        tbl.push_str("geometry_column", vec![Some(m.geometry_column.clone())])?;
        tbl.push_str("dataset_crs", vec![Some(m.dataset_crs.clone())])?;
        tbl.push_i64("features_scanned", vec![Some(m.features_scanned as i64)])?;
        tbl.push_i64("features_matched", vec![Some(m.features_matched as i64)])?;
        tbl.push_i64("row_groups_total", vec![Some(m.row_groups_total as i64)])?;
        tbl.push_i64("row_groups_pruned", vec![Some(m.row_groups_pruned as i64)])?;
        tbl.push_i64("pages_pruned", vec![Some(m.pages_pruned as i64)])?;
        tbl.push_f64("total_ms", vec![Some(m.total_ms)])?;
        return Ok(tbl);
    }

    record_batches_to_skd_table(&res)
}

fn record_batches_to_skd_table(res: &VectorQueryResult) -> Result<SkdTable> {
    let total_rows: usize = res.batches.iter().map(|b| b.num_rows()).sum();
    let geom_col = res.metrics.geometry_column.as_str();
    let mut tbl = SkdTable::new(total_rows);

    for (col_idx, field) in res.schema.fields().iter().enumerate() {
        let fname = field.name();
        let is_geom = fname == geom_col
            && matches!(
                field.data_type(),
                DataType::Binary | DataType::LargeBinary | DataType::BinaryView
            );

        if is_geom {
            let mut out = Vec::with_capacity(total_rows);
            for batch in &res.batches {
                collect_binary_column(batch.column(col_idx).as_ref(), &mut out)?;
            }
            tbl.push_geometry(fname, out)?;
            continue;
        }

        match field.data_type() {
            DataType::Boolean => {
                let mut out = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    let arr = batch
                        .column(col_idx)
                        .as_any()
                        .downcast_ref::<BooleanArray>()
                        .unwrap();
                    for r in 0..arr.len() {
                        out.push(if arr.is_null(r) {
                            None
                        } else {
                            Some(arr.value(r))
                        });
                    }
                }
                tbl.push_bool(fname, out)?;
            }
            DataType::Int8
            | DataType::Int16
            | DataType::Int32
            | DataType::Int64
            | DataType::UInt8
            | DataType::UInt16
            | DataType::UInt32
            | DataType::UInt64
            | DataType::Date32
            | DataType::Timestamp(_, _) => {
                let mut out = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_i64_column(batch.column(col_idx).as_ref(), &mut out)?;
                }
                tbl.push_i64(fname, out)?;
            }
            DataType::Float32 | DataType::Float64 => {
                let mut out = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_f64_column(batch.column(col_idx).as_ref(), &mut out)?;
                }
                tbl.push_f64(fname, out)?;
            }
            DataType::Binary | DataType::LargeBinary | DataType::BinaryView => {
                let mut out = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_binary_column(batch.column(col_idx).as_ref(), &mut out)?;
                }
                tbl.push_blob(fname, out)?;
            }
            _ => {
                let mut out = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_string_column(batch.column(col_idx).as_ref(), &mut out)?;
                }
                tbl.push_str(fname, out)?;
            }
        }
    }

    Ok(tbl)
}

fn collect_binary_column(arr: &dyn Array, out: &mut Vec<Option<Vec<u8>>>) -> Result<()> {
    if let Some(a) = arr.as_any().downcast_ref::<BinaryArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_vec())
            });
        }
    } else if let Some(a) = arr.as_any().downcast_ref::<LargeBinaryArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_vec())
            });
        }
    } else if let Some(a) = arr.as_any().downcast_ref::<BinaryViewArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_vec())
            });
        }
    } else {
        anyhow::bail!("unexpected binary Arrow type {:?}", arr.data_type());
    }
    Ok(())
}

fn collect_i64_column(arr: &dyn Array, out: &mut Vec<Option<i64>>) -> Result<()> {
    macro_rules! push_int {
        ($ty:ty) => {
            if let Some(a) = arr.as_any().downcast_ref::<$ty>() {
                for r in 0..a.len() {
                    out.push(if a.is_null(r) {
                        None
                    } else {
                        Some(a.value(r) as i64)
                    });
                }
                return Ok(());
            }
        };
    }
    push_int!(Int8Array);
    push_int!(Int16Array);
    push_int!(Int32Array);
    push_int!(Int64Array);
    push_int!(UInt8Array);
    push_int!(UInt16Array);
    push_int!(UInt32Array);
    push_int!(UInt64Array);
    push_int!(Date32Array);
    push_int!(TimestampSecondArray);
    push_int!(TimestampMillisecondArray);
    push_int!(TimestampMicrosecondArray);
    push_int!(TimestampNanosecondArray);
    anyhow::bail!("unexpected integer Arrow type {:?}", arr.data_type())
}

fn collect_f64_column(arr: &dyn Array, out: &mut Vec<Option<f64>>) -> Result<()> {
    if let Some(a) = arr.as_any().downcast_ref::<Float32Array>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(f64::from(a.value(r)))
            });
        }
    } else if let Some(a) = arr.as_any().downcast_ref::<Float64Array>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) { None } else { Some(a.value(r)) });
        }
    } else {
        anyhow::bail!("unexpected float Arrow type {:?}", arr.data_type());
    }
    Ok(())
}

fn collect_string_column(arr: &dyn Array, out: &mut Vec<Option<String>>) -> Result<()> {
    if let Some(a) = arr.as_any().downcast_ref::<StringArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_owned())
            });
        }
    } else if let Some(a) = arr.as_any().downcast_ref::<LargeStringArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_owned())
            });
        }
    } else if let Some(a) = arr.as_any().downcast_ref::<StringViewArray>() {
        for r in 0..a.len() {
            out.push(if a.is_null(r) {
                None
            } else {
                Some(a.value(r).to_owned())
            });
        }
    } else {
        // Fallback: preserve values losslessly as NULL/debug representation for nested types.
        for r in 0..arr.len() {
            out.push(if arr.is_null(r) {
                None
            } else {
                Some(format!("{:?}", arr.slice(r, 1)))
            });
        }
    }
    Ok(())
}

/// Helper used by `skarve_prepare_zones` to extract contiguous WKB + JSON attribute columns
/// directly from a `VectorQueryResult` without scanning the raster twice.
pub fn extract_wkb_and_json_columns(
    res: &VectorQueryResult,
    geom_col: &str,
) -> Result<(Vec<u8>, Vec<i64>, Vec<Value>)> {
    let total_rows: usize = res.batches.iter().map(|b| b.num_rows()).sum();
    let mut wkb_bytes = Vec::new();
    let mut wkb_offsets = Vec::with_capacity(total_rows + 1);
    wkb_offsets.push(0i64);

    let geom_idx = res
        .schema
        .index_of(geom_col)
        .map_err(|_| anyhow::anyhow!("geometry column '{geom_col}' not found"))?;

    for batch in &res.batches {
        let mut chunk_wkbs = Vec::with_capacity(batch.num_rows());
        collect_binary_column(batch.column(geom_idx).as_ref(), &mut chunk_wkbs)?;
        for item in chunk_wkbs {
            if let Some(b) = item {
                wkb_bytes.extend_from_slice(&b);
            }
            wkb_offsets.push(wkb_bytes.len() as i64);
        }
    }

    let mut attr_cols = Vec::new();
    for (col_idx, field) in res.schema.fields().iter().enumerate() {
        if col_idx == geom_idx {
            continue;
        }
        let mut vals = Vec::with_capacity(total_rows);
        match field.data_type() {
            DataType::Boolean => {
                for batch in &res.batches {
                    let a = batch
                        .column(col_idx)
                        .as_any()
                        .downcast_ref::<BooleanArray>()
                        .unwrap();
                    for r in 0..a.len() {
                        vals.push(if a.is_null(r) {
                            Value::Null
                        } else {
                            Value::Bool(a.value(r))
                        });
                    }
                }
            }
            DataType::Int8
            | DataType::Int16
            | DataType::Int32
            | DataType::Int64
            | DataType::UInt8
            | DataType::UInt16
            | DataType::UInt32
            | DataType::UInt64 => {
                let mut ints = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_i64_column(batch.column(col_idx).as_ref(), &mut ints)?;
                }
                for v in ints {
                    vals.push(v.map_or(Value::Null, |n| json!(n)));
                }
            }
            DataType::Float32 | DataType::Float64 => {
                let mut fs = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_f64_column(batch.column(col_idx).as_ref(), &mut fs)?;
                }
                for v in fs {
                    vals.push(
                        v.and_then(serde_json::Number::from_f64)
                            .map_or(Value::Null, Value::Number),
                    );
                }
            }
            _ => {
                let mut ss = Vec::with_capacity(total_rows);
                for batch in &res.batches {
                    collect_string_column(batch.column(col_idx).as_ref(), &mut ss)?;
                }
                for v in ss {
                    vals.push(v.map_or(Value::Null, Value::String));
                }
            }
        }
        ensure!(
            vals.len() == total_rows,
            "attribute column row count mismatch"
        );
        attr_cols.push(json!({
            "name": field.name(),
            "values": vals,
        }));
    }

    Ok((wkb_bytes, wkb_offsets, attr_cols))
}
