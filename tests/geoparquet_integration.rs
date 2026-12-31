#![cfg(feature = "geoparquet")]
//! Pure-Rust (GDAL-free) integration tests for Skarve's GeoParquet 2.0 reader,
//! writer, row-group spatial pruning, and execution strategies.

use arrow_array::{Array, ArrayRef, BinaryArray, RecordBatch, StringArray};
use arrow_schema::{DataType, Field, Schema};
use parquet::{arrow::ArrowWriter, basic::Compression, file::properties::WriterProperties};
use raster_engine::{
    Skarve,
    geoparquet::{ExecutionStrategy, GeoParquetJob, inspect_geoparquet},
};
use std::{collections::HashMap, fs::File, sync::Arc};

fn rect_wkb(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<u8> {
    let mut wkb = Vec::with_capacity(1 + 4 + 4 + 4 + 5 * 16);
    wkb.push(1u8); // NDR little-endian
    wkb.extend_from_slice(&3u32.to_le_bytes()); // Polygon
    wkb.extend_from_slice(&1u32.to_le_bytes()); // 1 ring
    wkb.extend_from_slice(&5u32.to_le_bytes()); // 5 points
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)] {
        wkb.extend_from_slice(&x.to_le_bytes());
        wkb.extend_from_slice(&y.to_le_bytes());
    }
    wkb
}

fn write_native_geoparquet_20(
    path: &std::path::Path,
    rows: &[(&str, Option<Vec<u8>>)],
    crs: &str,
    row_group_size: usize,
) {
    let mut md = HashMap::new();
    md.insert("ARROW:extension:name".to_owned(), "geoarrow.wkb".to_owned());
    md.insert(
        "ARROW:extension:metadata".to_owned(),
        serde_json::json!({"crs": crs}).to_string(),
    );
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("geometry", DataType::Binary, true).with_metadata(md),
    ]));
    let props = WriterProperties::builder()
        .set_compression(Compression::SNAPPY)
        .set_max_row_group_row_count(Some(row_group_size))
        .build();
    let file = File::create(path).unwrap();
    let mut writer = ArrowWriter::try_new(file, Arc::clone(&schema), Some(props)).unwrap();
    for chunk in rows.chunks(row_group_size) {
        let ids: ArrayRef = Arc::new(StringArray::from(
            chunk.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        ));
        let geoms: ArrayRef = Arc::new(BinaryArray::from_opt_vec(
            chunk.iter().map(|(_, w)| w.as_deref()).collect::<Vec<_>>(),
        ));
        let batch = RecordBatch::try_new(Arc::clone(&schema), vec![ids, geoms]).unwrap();
        writer.write(&batch).unwrap();
        writer.flush().unwrap();
    }
    writer.close().unwrap();
}

fn write_tiny_uncompressed_geotiff(path: &std::path::Path, width: u32, height: u32) {
    // Minimal 1-band Float32 GeoTIFF with ModelPixelScale=[1,1,0], ModelTiepoint=[0,0,0, 0,height,0]
    // and EPSG:3857 GeoKeyDirectoryTag so Skarve's pure-Rust geotiff_native reads it without GDAL!
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    for r in 0..height {
        for c in 0..width {
            let val = ((r * width + c) % 100 + 1) as f32;
            pixels.extend_from_slice(&val.to_le_bytes());
        }
    }
    // Build classic little-endian TIFF with 12 IFD entries
    let mut buf = Vec::new();
    buf.extend_from_slice(b"II");
    buf.extend_from_slice(&42u16.to_le_bytes());
    buf.extend_from_slice(&8u32.to_le_bytes()); // IFD at offset 8

    let num_entries: u16 = 12;
    let ifd_size = 2 + (num_entries as usize) * 12 + 4;
    let data_start = 8 + ifd_size;

    let scale_off = data_start as u32;
    let tie_off = scale_off + 24;
    let geokeys_off = tie_off + 48;
    let strip_off = geokeys_off + 32;

    buf.extend_from_slice(&num_entries.to_le_bytes());
    let mut entry = |tag: u16, typ: u16, count: u32, val: u32| {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&typ.to_le_bytes());
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(&val.to_le_bytes());
    };
    entry(256, 4, 1, width); // ImageWidth
    entry(257, 4, 1, height); // ImageLength
    entry(258, 3, 1, 32); // BitsPerSample
    entry(259, 3, 1, 1); // Compression = None
    entry(262, 3, 1, 1); // PhotometricInterpretation = MinIsBlack
    entry(273, 4, 1, strip_off); // StripOffsets
    entry(277, 3, 1, 1); // SamplesPerPixel
    entry(278, 4, 1, height); // RowsPerStrip
    entry(279, 4, 1, pixels.len() as u32); // StripByteCounts
    entry(339, 3, 1, 3); // SampleFormat = IEEEFP
    entry(33550, 12, 3, scale_off); // ModelPixelScaleTag
    entry(33922, 12, 6, tie_off); // ModelTiepointTag
    // Wait: we need GeoKeyDirectoryTag (34735) too -> 13 entries!
    // Patch num_entries and offsets cleanly:
    buf.clear();
    buf.extend_from_slice(b"II");
    buf.extend_from_slice(&42u16.to_le_bytes());
    buf.extend_from_slice(&8u32.to_le_bytes());
    let num_entries: u16 = 13;
    let ifd_size = 2 + (num_entries as usize) * 12 + 4;
    let scale_off = (8 + ifd_size) as u32;
    let tie_off = scale_off + 24;
    let geokeys_off = tie_off + 48;
    let strip_off = geokeys_off + 32;
    buf.extend_from_slice(&num_entries.to_le_bytes());
    let mut entry = |tag: u16, typ: u16, count: u32, val: u32| {
        buf.extend_from_slice(&tag.to_le_bytes());
        buf.extend_from_slice(&typ.to_le_bytes());
        buf.extend_from_slice(&count.to_le_bytes());
        buf.extend_from_slice(&val.to_le_bytes());
    };
    entry(256, 4, 1, width);
    entry(257, 4, 1, height);
    entry(258, 3, 1, 32);
    entry(259, 3, 1, 1);
    entry(262, 3, 1, 1);
    entry(273, 4, 1, strip_off);
    entry(277, 3, 1, 1);
    entry(278, 4, 1, height);
    entry(279, 4, 1, pixels.len() as u32);
    entry(339, 3, 1, 3);
    entry(33550, 12, 3, scale_off);
    entry(33922, 12, 6, tie_off);
    entry(34735, 3, 16, geokeys_off);
    buf.extend_from_slice(&0u32.to_le_bytes()); // next IFD = 0

    // ModelPixelScale: [1.0, 1.0, 0.0]
    for v in [1.0f64, 1.0, 0.0] {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    // ModelTiepoint: [0, 0, 0, 0, height, 0]
    for v in [0.0f64, 0.0, 0.0, 0.0, height as f64, 0.0] {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    // GeoKeyDirectoryTag: version=1, rev=1.0, num_keys=3
    // GTModelTypeGeoKey(1024)=1 (Projected), GTRasterTypeGeoKey(1025)=1 (Area), ProjectedCSTypeGeoKey(3072)=3857
    let geokeys: [u16; 16] = [1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 3857];
    for k in geokeys {
        buf.extend_from_slice(&k.to_le_bytes());
    }
    buf.extend_from_slice(&pixels);
    std::fs::write(path, &buf).unwrap();
}

#[test]
fn pure_rust_geoparquet_20_roundtrip_pruning_and_strategies() {
    let dir = tempfile::tempdir().unwrap();
    let tif = dir.path().join("r.tif");
    write_tiny_uncompressed_geotiff(&tif, 64, 64);

    let gp_in = dir.path().join("zones.parquet");
    // 3 row groups: RG 0 inside, RG 1 outside (pruned!), RG 2 inside + null geom
    let rows = vec![
        ("a0", Some(rect_wkb(2.0, 2.0, 10.0, 10.0))),
        ("a1", Some(rect_wkb(12.0, 12.0, 20.0, 20.0))),
        ("out0", Some(rect_wkb(500.0, 500.0, 520.0, 520.0))),
        ("out1", Some(rect_wkb(600.0, 600.0, 620.0, 620.0))),
        ("b0", Some(rect_wkb(30.0, 30.0, 40.0, 40.0))),
        ("b_null", None),
    ];
    write_native_geoparquet_20(&gp_in, &rows, "EPSG:3857", 2);

    let info = inspect_geoparquet(gp_in.to_str().unwrap()).unwrap();
    assert_eq!(info.num_rows, 6);
    assert_eq!(info.num_row_groups, 3);
    assert_eq!(info.primary_column, "geometry");
    assert!(info.has_native_geospatial_stats);

    let mut sk = Skarve::new();
    let out_file = dir.path().join("enriched.parquet");
    let job = GeoParquetJob {
        raster: tif.to_str().unwrap().to_owned(),
        zones: gp_in.to_str().unwrap().to_owned(),
        id_column: Some("id".to_owned()),
        passthrough_columns: vec!["id".to_owned()],
        include_geometry: true,
        output: Some(out_file.to_str().unwrap().to_owned()),
        strategy: ExecutionStrategy::Auto,
        prune_row_groups: true,
        ..Default::default()
    };
    let res = sk.cleave_geoparquet(&job).unwrap();
    assert_eq!(res.metrics.row_groups_total, 3);
    assert_eq!(res.metrics.row_groups_pruned, 1);
    assert_eq!(res.metrics.zones_pruned, 2);
    assert_eq!(res.metrics.zones_null_or_empty, 1);
    assert_eq!(res.metrics.output_rows, 6);

    // Output file itself must be a valid GeoParquet 2.0 with native GEOMETRY + GeoStatistics!
    let out_info = inspect_geoparquet(out_file.to_str().unwrap()).unwrap();
    assert_eq!(out_info.num_rows, 6);
    assert!(out_info.has_native_geospatial_stats);

    // Verify Streaming and HybridSpatial produce identical results to SharedScan!
    let mut baseline_sums = None;
    for strat in [
        ExecutionStrategy::SharedScan,
        ExecutionStrategy::Streaming,
        ExecutionStrategy::HybridSpatial,
    ] {
        let j = GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp_in.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            strategy: strat,
            batch_size: 2,
            prune_row_groups: true,
            ..Default::default()
        };
        let r = sk.cleave_geoparquet(&j).unwrap();
        let mut sums = Vec::new();
        for rb in &r.batches {
            let col = rb
                .column_by_name("fractional_sum")
                .unwrap()
                .as_any()
                .downcast_ref::<arrow_array::Float64Array>()
                .unwrap();
            for i in 0..col.len() {
                sums.push(col.value(i));
            }
        }
        assert_eq!(sums.len(), 6);
        assert_eq!(sums[2], 0.0);
        assert_eq!(sums[3], 0.0);
        assert_eq!(sums[5], 0.0);
        if let Some(ref exp) = baseline_sums {
            assert_eq!(&sums, exp, "strategy {strat:?} diverged from SharedScan");
        } else {
            baseline_sums = Some(sums);
        }
        assert_eq!(
            r.metrics.experimental_strategy,
            strat == ExecutionStrategy::HybridSpatial
        );
    }
}

fn point_wkb(x: f64, y: f64) -> Vec<u8> {
    let mut wkb = Vec::with_capacity(21);
    wkb.push(1u8);
    wkb.extend_from_slice(&1u32.to_le_bytes());
    wkb.extend_from_slice(&x.to_le_bytes());
    wkb.extend_from_slice(&y.to_le_bytes());
    wkb
}

fn linestring_wkb(pts: &[(f64, f64)]) -> Vec<u8> {
    let mut wkb = Vec::with_capacity(9 + pts.len() * 16);
    wkb.push(1u8);
    wkb.extend_from_slice(&2u32.to_le_bytes());
    wkb.extend_from_slice(&(pts.len() as u32).to_le_bytes());
    for &(x, y) in pts {
        wkb.extend_from_slice(&x.to_le_bytes());
        wkb.extend_from_slice(&y.to_le_bytes());
    }
    wkb
}

fn complex_circle_polygon_wkb(cx: f64, cy: f64, radius: f64, n_verts: usize) -> Vec<u8> {
    let mut wkb = Vec::with_capacity(13 + (n_verts + 1) * 16);
    wkb.push(1u8);
    wkb.extend_from_slice(&3u32.to_le_bytes());
    wkb.extend_from_slice(&1u32.to_le_bytes());
    wkb.extend_from_slice(&((n_verts + 1) as u32).to_le_bytes());
    for i in 0..=n_verts {
        let angle = 2.0 * std::f64::consts::PI * ((i % n_verts) as f64) / (n_verts as f64);
        let x = cx + radius * angle.cos();
        let y = cy + radius * angle.sin();
        wkb.extend_from_slice(&x.to_le_bytes());
        wkb.extend_from_slice(&y.to_le_bytes());
    }
    wkb
}

#[test]
fn pure_rust_standalone_vector_query_points_lines_polygons_and_exact_filter() {
    use raster_engine::vector_query::VectorQuerySpec;

    let dir = tempfile::tempdir().unwrap();
    let gp = dir.path().join("mixed_features.parquet");

    // Mix of Points, LineStrings, and Polygons across 2 row groups in EPSG:3857.
    let rows = vec![
        // Inside lower-left arm of L-shape [0..10, 0..10]
        ("p_in", Some(point_wkb(2.0, 2.0))),
        // Inside concave notch of L-shape [5..10, 5..10] -> bbox hits, exact polygon misses!
        ("p_notch", Some(point_wkb(7.5, 7.5))),
        // Diagonal line whose bbox [0..10, 0..10] overlaps [0..4, 6..10] box,
        // wait: line (0,0)->(10,10) passes through (2,2) and misses box [0..2, 6..8]!
        (
            "line_diag",
            Some(linestring_wkb(&[(0.0, 0.0), (10.0, 10.0)])),
        ),
        // Polygon in RG 0 intersecting L-shape
        ("poly_in", Some(rect_wkb(1.0, 7.0, 4.0, 9.0))),
        // RG 1: completely far outside (row-group pruned!)
        ("far_pt", Some(point_wkb(1000.0, 1000.0))),
        ("far_poly", Some(rect_wkb(1100.0, 1100.0, 1120.0, 1120.0))),
    ];
    write_native_geoparquet_20(&gp, &rows, "EPSG:3857", 4);

    let mut sk = Skarve::new();

    // 1. Exact bbox test on [0, 6, 2, 8]:
    // - p_in (2,2): bbox miss
    // - p_notch (7.5, 7.5): bbox miss
    // - line_diag (0,0)->(10,10): bbox [0..10,0..10] hits [0,6,2,8], exact line misses!
    // - poly_in [1..4, 7..9]: hits [0,6,2,8]!
    let q_bbox = VectorQuerySpec {
        source: gp.to_str().unwrap().to_owned(),
        bbox: Some([0.0, 6.0, 2.0, 8.0]),
        ..Default::default()
    };
    let r_bbox = sk.query_geoparquet(&q_bbox).unwrap();
    assert_eq!(r_bbox.metrics.row_groups_pruned, 1);
    assert_eq!(r_bbox.metrics.features_matched, 1);
    assert!(r_bbox.metrics.features_exact_rejected >= 1);
    let ids: Vec<String> = r_bbox
        .batches
        .iter()
        .flat_map(|rb| {
            let a = rb
                .column_by_name("id")
                .unwrap()
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap();
            (0..a.len())
                .map(|i| a.value(i).to_owned())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(ids, vec!["poly_in"]);

    // 2. Concave L-shaped polygon filter: [(0,0),(10,0),(10,4),(4,4),(4,10),(0,10),(0,0)]
    // Matches p_in (2,2), line_diag (0,0)->(10,10) (passes through (0,0)-(4,4)), poly_in ([1..4,7..9])
    // Rejects p_notch (7.5,7.5) via exact topological check!
    let l_shape = serde_json::json!({
        "type": "Polygon",
        "coordinates": [[
            [0.0, 0.0], [10.0, 0.0], [10.0, 4.0],
            [4.0, 4.0], [4.0, 10.0], [0.0, 10.0], [0.0, 0.0]
        ]]
    });
    let out_gp = dir.path().join("selected.parquet");
    let q_poly = VectorQuerySpec {
        source: gp.to_str().unwrap().to_owned(),
        polygon: Some(l_shape),
        columns: Some(vec!["id".to_owned()]),
        include_geometry: true,
        output: Some(out_gp.to_str().unwrap().to_owned()),
        ..Default::default()
    };
    let r_poly = sk.query_geoparquet(&q_poly).unwrap();
    assert_eq!(r_poly.metrics.row_groups_pruned, 1);
    assert_eq!(r_poly.metrics.features_matched, 3);
    assert_eq!(r_poly.metrics.features_exact_rejected, 1);
    let out_info = inspect_geoparquet(out_gp.to_str().unwrap()).unwrap();
    assert_eq!(out_info.num_rows, 3);
    assert!(out_info.has_native_geospatial_stats);

    // 3. Explicit CRS contract: mismatched filter_crs must fail closed without reproject_filter.
    let q_mismatch = VectorQuerySpec {
        source: gp.to_str().unwrap().to_owned(),
        bbox: Some([0.0, 0.0, 0.001, 0.001]),
        filter_crs: Some("EPSG:4326".to_owned()),
        reproject_filter: false,
        ..Default::default()
    };
    assert!(sk.query_geoparquet(&q_mismatch).is_err());

    // With explicit reproject_filter=true (uses pure-Rust proj_native EPSG:4326 -> EPSG:3857!):
    let q_reproj = VectorQuerySpec {
        source: gp.to_str().unwrap().to_owned(),
        bbox: Some([0.0, 0.0, 0.001, 0.001]),
        filter_crs: Some("EPSG:4326".to_owned()),
        reproject_filter: true,
        include_geometry: false,
        columns: Some(vec!["id".to_owned()]),
        ..Default::default()
    };
    let r_reproj = sk.query_geoparquet(&q_reproj).unwrap();
    assert!(r_reproj.metrics.filter_reprojected);
    assert_eq!(r_reproj.metrics.features_matched, 4);
}

#[test]
fn pure_rust_budget_aware_auto_and_adaptive_fallback_stress() {
    let dir = tempfile::tempdir().unwrap();
    let tif = dir.path().join("stress.tif");
    write_tiny_uncompressed_geotiff(&tif, 64, 64);

    // Build 120 overlapping high-vertex polygons (600 vertices each ~= 9.6 KiB WKB)
    // + a large 8 KiB attribute payload column to stress memory budgeting.
    let gp = dir.path().join("stress_zones.parquet");
    let mut md = HashMap::new();
    md.insert("ARROW:extension:name".to_owned(), "geoarrow.wkb".to_owned());
    md.insert(
        "ARROW:extension:metadata".to_owned(),
        serde_json::json!({"crs": "EPSG:3857"}).to_string(),
    );
    let schema = Arc::new(Schema::new(vec![
        Field::new("id", DataType::Utf8, false),
        Field::new("payload", DataType::Utf8, false),
        Field::new("geometry", DataType::Binary, true).with_metadata(md),
    ]));
    let file = File::create(&gp).unwrap();
    let mut writer = ArrowWriter::try_new(file, Arc::clone(&schema), None).unwrap();
    let payload_str = "x".repeat(8192);
    let mut ids = Vec::new();
    let mut payloads = Vec::new();
    let mut geoms = Vec::new();
    for i in 0..120usize {
        let cx = 20.0 + ((i % 10) as f64) * 2.5;
        let cy = 20.0 + ((i / 10) as f64) * 2.0;
        ids.push(format!("poly_{i}"));
        payloads.push(payload_str.clone());
        geoms.push(complex_circle_polygon_wkb(cx, cy, 18.0, 600));
    }
    let rb = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            Arc::new(StringArray::from(ids)) as ArrayRef,
            Arc::new(StringArray::from(payloads)) as ArrayRef,
            Arc::new(BinaryArray::from_iter_values(
                geoms.iter().map(Vec::as_slice),
            )) as ArrayRef,
        ],
    )
    .unwrap();
    writer.write(&rb).unwrap();
    writer.close().unwrap();

    let mut sk = Skarve::new();
    // Baseline generous SharedScan
    let baseline = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            passthrough_columns: vec!["payload".to_owned()],
            strategy: ExecutionStrategy::SharedScan,
            ..Default::default()
        })
        .unwrap();

    // Impossible budget (working_bytes < 16 MiB raster source retained memory) must fail closed clearly.
    let mut impossible_budget = raster_engine::batch::Budget::default();
    impossible_budget.working_bytes = 6 << 20;
    assert!(
        sk.cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            strategy: ExecutionStrategy::Auto,
            budget: impossible_budget,
            ..Default::default()
        })
        .is_err()
    );

    // Tight constrained working budget (22 MiB working = ~4 MiB above 16 MiB raster source reserve,
    // 1 MiB geometry): Auto planner MUST select Streaming (not SharedScan), stay strictly bounded,
    // and match baseline sums bit-for-bit!
    let mut tight_budget = raster_engine::batch::Budget::default();
    tight_budget.working_bytes = 22 << 20;
    tight_budget.geometry_bytes = 1 << 20;
    tight_budget.tile_bytes = 2 << 20;
    tight_budget.output_bytes = 512 * 1024;

    let bounded = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            passthrough_columns: vec!["payload".to_owned()],
            strategy: ExecutionStrategy::Auto,
            batch_size: 16_384, // intentionally oversized — planner must clamp!
            budget: tight_budget.clone(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(bounded.metrics.strategy_used, ExecutionStrategy::Streaming);
    assert!(bounded.metrics.effective_batch_size < 120);
    assert!(bounded.metrics.peak_tracked_bytes <= tight_budget.working_bytes);
    assert!(!bounded.metrics.experimental_strategy);

    // Forced SharedScan under tiny geometry budget (256 KiB) must trigger
    // safe recursive adaptive fallback and still match bit-for-bit!
    let mut tiny_geom_budget = tight_budget;
    tiny_geom_budget.geometry_bytes = 256 * 1024;
    let fallback_res = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            strategy: ExecutionStrategy::SharedScan,
            budget: tiny_geom_budget,
            ..Default::default()
        })
        .unwrap();
    assert!(
        fallback_res.metrics.adaptive_fallbacks > 0,
        "expected recursive adaptive fallback on tiny geometry budget"
    );

    let extract_sums = |batches: &[RecordBatch]| -> Vec<f64> {
        batches
            .iter()
            .flat_map(|rb| {
                let c = rb
                    .column_by_name("fractional_sum")
                    .unwrap()
                    .as_any()
                    .downcast_ref::<arrow_array::Float64Array>()
                    .unwrap();
                (0..c.len()).map(|i| c.value(i)).collect::<Vec<_>>()
            })
            .collect()
    };
    let s_base = extract_sums(&baseline.batches);
    let s_bounded = extract_sums(&bounded.batches);
    let s_fallback = extract_sums(&fallback_res.batches);
    assert_eq!(s_base.len(), 120);
    assert_eq!(
        s_base, s_bounded,
        "budget-aware Streaming diverged from SharedScan"
    );
    assert_eq!(
        s_base, s_fallback,
        "adaptive fallback diverged from SharedScan"
    );
}

#[test]
fn pure_rust_non_utm_crs_reprojection_and_unpruned_validation() {
    let dir = tempfile::tempdir().unwrap();
    // Write a 32x32 GeoTIFF in EPSG:31370 (Belgian Lambert 72 — outside WGS84/WebMercator/UTM,
    // exercising v0.6.0's pure-Rust EPSG projection engine even without GDAL!).
    let tif = dir.path().join("belgium_31370.tif");
    let width = 32usize;
    let height = 32usize;
    let origin_x = 148_000.0f64;
    let origin_y = 172_000.0f64;
    let pixel = 100.0f64;
    let mut pixels = vec![0u8; width * height * 4];
    for r in 0..height {
        for c in 0..width {
            let v = ((r * width + c) % 40 + 1) as f32;
            pixels[(r * width + c) * 4..(r * width + c + 1) * 4].copy_from_slice(&v.to_le_bytes());
        }
    }
    let num_entries: u16 = 13;
    let ifd_size = 2 + (num_entries as usize) * 12 + 4;
    let scale_off = 8 + ifd_size;
    let tie_off = scale_off + 24;
    let geo_off = tie_off + 48;
    let strip_off = geo_off + 32;
    let mut buf = vec![0u8; strip_off + pixels.len()];
    buf[0..2].copy_from_slice(b"II");
    buf[2..4].copy_from_slice(&42u16.to_le_bytes());
    buf[4..8].copy_from_slice(&8u32.to_le_bytes());
    buf[8..10].copy_from_slice(&num_entries.to_le_bytes());
    let mut off = 10usize;
    let mut entry = |tag: u16, typ: u16, count: u32, val: u32| {
        buf[off..off + 2].copy_from_slice(&tag.to_le_bytes());
        buf[off + 2..off + 4].copy_from_slice(&typ.to_le_bytes());
        buf[off + 4..off + 8].copy_from_slice(&count.to_le_bytes());
        buf[off + 8..off + 12].copy_from_slice(&val.to_le_bytes());
        off += 12;
    };
    entry(256, 4, 1, width as u32);
    entry(257, 4, 1, height as u32);
    entry(258, 3, 1, 32);
    entry(259, 3, 1, 1);
    entry(262, 3, 1, 1);
    entry(273, 4, 1, strip_off as u32);
    entry(277, 3, 1, 1);
    entry(278, 4, 1, height as u32);
    entry(279, 4, 1, pixels.len() as u32);
    entry(339, 3, 1, 3);
    entry(33550, 12, 3, scale_off as u32);
    entry(33922, 12, 6, tie_off as u32);
    entry(34735, 3, 16, geo_off as u32);
    buf[off..off + 4].copy_from_slice(&0u32.to_le_bytes());
    for (i, v) in [pixel, pixel, 0.0].into_iter().enumerate() {
        buf[scale_off + i * 8..scale_off + (i + 1) * 8].copy_from_slice(&v.to_le_bytes());
    }
    for (i, v) in [0.0, 0.0, 0.0, origin_x, origin_y, 0.0]
        .into_iter()
        .enumerate()
    {
        buf[tie_off + i * 8..tie_off + (i + 1) * 8].copy_from_slice(&v.to_le_bytes());
    }
    let keys: [u16; 16] = [1, 1, 0, 3, 1024, 0, 1, 1, 1025, 0, 1, 1, 3072, 0, 1, 31370];
    for (i, k) in keys.into_iter().enumerate() {
        buf[geo_off + i * 2..geo_off + (i + 1) * 2].copy_from_slice(&k.to_le_bytes());
    }
    buf[strip_off..].copy_from_slice(&pixels);
    std::fs::write(&tif, &buf).unwrap();

    // Brussels polygon in WGS84 (EPSG:4326) covering center of the EPSG:31370 raster
    let gp = dir.path().join("brussels_4326.parquet");
    let brussels_wkb = rect_wkb(4.35, 50.84, 4.37, 50.855);
    let far_wkb = rect_wkb(10.0, 45.0, 10.1, 45.1);
    write_native_geoparquet_20(
        &gp,
        &[("bxl", Some(brussels_wkb)), ("far", Some(far_wkb))],
        "EPSG:4326",
        1,
    );

    let mut sk = Skarve::new();
    // Explicit CRS mismatch fails closed when reproject=false
    assert!(
        sk.cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            reproject: false,
            ..Default::default()
        })
        .is_err()
    );

    // Opt-in pure-Rust EPSG:4326 -> EPSG:31370 reprojection succeeds and matches pruned vs unpruned
    let pruned = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            reproject: true,
            prune_row_groups: true,
            ..Default::default()
        })
        .unwrap();
    let unpruned = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp.to_str().unwrap().to_owned(),
            id_column: Some("id".to_owned()),
            reproject: true,
            prune_row_groups: false,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(pruned.metrics.row_groups_pruned, 1);
    assert_eq!(unpruned.metrics.row_groups_pruned, 0);
    let sums = |batches: &[RecordBatch]| -> Vec<f64> {
        batches
            .iter()
            .flat_map(|rb| {
                let c = rb
                    .column_by_name("fractional_sum")
                    .unwrap()
                    .as_any()
                    .downcast_ref::<arrow_array::Float64Array>()
                    .unwrap();
                (0..c.len()).map(|i| c.value(i)).collect::<Vec<_>>()
            })
            .collect()
    };
    let s_p = sums(&pruned.batches);
    let s_u = sums(&unpruned.batches);
    assert_eq!(s_p.len(), 2);
    assert!(s_p[0] > 0.0, "expected positive sum in Brussels: {s_p:?}");
    assert_eq!(s_p[1], 0.0);
    assert_eq!(
        s_p, s_u,
        "pruned and unpruned EPSG:31370 reprojection sums must match"
    );

    // Unpruned mode must still reject 3D WKB consistently with pruned mode
    let mut wkb_3d = Vec::new();
    wkb_3d.push(1u8);
    wkb_3d.extend_from_slice(&1003u32.to_le_bytes()); // Polygon Z
    wkb_3d.extend_from_slice(&1u32.to_le_bytes());
    wkb_3d.extend_from_slice(&5u32.to_le_bytes());
    for (x, y) in [
        (4.35f64, 50.84f64),
        (4.37, 50.84),
        (4.37, 50.855),
        (4.35, 50.855),
        (4.35, 50.84),
    ] {
        wkb_3d.extend_from_slice(&x.to_le_bytes());
        wkb_3d.extend_from_slice(&y.to_le_bytes());
        wkb_3d.extend_from_slice(&10.0f64.to_le_bytes());
    }
    let gp_3d = dir.path().join("poly3d.parquet");
    write_native_geoparquet_20(&gp_3d, &[("z3d", Some(wkb_3d))], "EPSG:4326", 1);
    let err = sk
        .cleave_geoparquet(&GeoParquetJob {
            raster: tif.to_str().unwrap().to_owned(),
            zones: gp_3d.to_str().unwrap().to_owned(),
            reproject: true,
            prune_row_groups: false,
            ..Default::default()
        })
        .err()
        .expect("expected 3D WKB rejection when prune_row_groups=false");
    assert!(
        format!("{err:#}").contains("2D WKB"),
        "expected 2D WKB error when prune_row_groups=false, got: {err:#}"
    );
}
