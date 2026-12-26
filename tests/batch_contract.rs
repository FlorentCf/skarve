//! Independent geometry/reducer oracle and cancellation probes for native jobs.
use anyhow::{Result, ensure};
use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};
use raster_engine::{
    batch::{BorrowedSource, Job, JobSpec},
    model::{Band, Grid, Raster},
    source::{BandMetadata, RasterMetadata, ReadMetrics, WindowSource},
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Source<'a> {
    meta: RasterMetadata,
    values: Vec<Vec<f64>>,
    masks: Vec<Vec<bool>>,
    cancel_after_read: Option<&'a AtomicBool>,
    reads: AtomicUsize,
}
impl<'a> Source<'a> {
    fn new(version: usize, cancel: Option<&'a AtomicBool>) -> Self {
        let width = 64;
        let height = 2;
        let values = (0..3)
            .map(|b| {
                (0..width * height)
                    .map(|i| match b {
                        0 => (i % 3) as f64,
                        1 => 1e16 + (i % 7) as f64 * 2.,
                        _ => {
                            if i % 11 == 0 {
                                -1.
                            } else {
                                (i % 5) as f64
                            }
                        }
                    })
                    .collect()
            })
            .collect();
        let masks = (0..3)
            .map(|b| {
                (0..width * height)
                    .map(|i| (i + version * 3 + b) % 13 != 0)
                    .collect()
            })
            .collect();
        Self {
            meta: RasterMetadata {
                grid: Grid {
                    width,
                    height,
                    transform: [0., 1., 0., 2., 0., -1.],
                    crs: "LOCAL".into(),
                },
                source_id: format!("independent-batch-source-{version}"),
                bands: (0..3)
                    .map(|_| BandMetadata {
                        data_type: "Float64".into(),
                        nodata: None,
                        scale: 1.,
                        offset: 0.,
                        unit: None,
                        block_size: (32, 2),
                    })
                    .collect(),
            },
            values,
            masks,
            cancel_after_read: cancel,
            reads: AtomicUsize::new(0),
        }
    }
}
impl WindowSource for Source<'_> {
    fn metadata(&self) -> &RasterMetadata {
        &self.meta
    }
    fn verify_immutable(&self) -> Result<()> {
        Ok(())
    }
    fn read_selected_window_cancellable(
        &self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        indices: &[usize],
        max: usize,
        _: &AtomicBool,
    ) -> Result<(Raster, ReadMetrics)> {
        ensure!(
            self.read_buffer_bound(w, h, indices)? <= max,
            "fixture read budget"
        );
        let mut grid = self.meta.grid.clone();
        grid.width = w;
        grid.height = h;
        grid.transform[0] += x as f64;
        grid.transform[3] -= y as f64;
        let bands = indices
            .iter()
            .map(|&b| {
                let mut values = vec![];
                let mut valid = vec![];
                for row in y..y + h {
                    for col in x..x + w {
                        let i = row * self.meta.grid.width + col;
                        values.push(self.values[b][i]);
                        valid.push(self.masks[b][i]);
                    }
                }
                Band {
                    values,
                    valid,
                    unit: None,
                }
            })
            .collect();
        self.reads.fetch_add(1, Ordering::SeqCst);
        if let Some(cancel) = self.cancel_after_read {
            cancel.store(true, Ordering::SeqCst);
        }
        Ok((
            Raster {
                grid,
                bands,
                source_id: self.meta.source_id.clone(),
            },
            ReadMetrics::default(),
        ))
    }
}
fn rectangle(bounds: [f64; 4]) -> Vec<[f64; 2]> {
    let [x0, y0, x1, y1] = bounds;
    vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]
}
fn spec(schedule: &str, layout: &str, options: Value) -> JobSpec {
    serde_json::from_value(json!({"zones":[
        {"id":"outer","version":"v1","geometry":{"type":"Polygon","coordinates":[rectangle([0.25,0.25,63.75,1.75])]}},
        {"id":"hole","version":"v1","geometry":{"type":"Polygon","coordinates":[rectangle([0.25,0.25,63.75,1.75]),rectangle([20.25,0.5,40.75,1.5])]}},
        {"id":"overlap","version":"v1","geometry":{"type":"Polygon","coordinates":[rectangle([7.25,0.,30.5,2.])]}},
    ],"slices":[{"id":"a","source":"a"},{"id":"b","source":"b"}],"crs":"LOCAL","schedule":schedule,"geometry_layout":layout,"tile_edge":32,"options":options})).unwrap()
}
fn coverage(zone: &str, row: usize, col: usize) -> f64 {
    let cell = [
        col as f64,
        1. - row as f64,
        col as f64 + 1.,
        2. - row as f64,
    ];
    let overlap = |r: [f64; 4]| {
        (cell[2].min(r[2]) - cell[0].max(r[0])).max(0.)
            * (cell[3].min(r[3]) - cell[1].max(r[1])).max(0.)
    };
    match zone {
        "outer" => overlap([0.25, 0.25, 63.75, 1.75]),
        "hole" => overlap([0.25, 0.25, 63.75, 1.75]) - overlap([20.25, 0.5, 40.75, 1.5]),
        _ => overlap([7.25, 0., 30.5, 2.]),
    }
}
fn reference(
    source: &Source,
    zone: &str,
    band: usize,
    weighted: bool,
) -> (Option<f64>, [BigRational; 3], Option<f64>, usize) {
    let mut pairs = vec![];
    let mut categories: [BigRational; 3] = std::array::from_fn(|_| BigRational::zero());
    let mut count = 0;
    for i in 0..128 {
        let f = coverage(zone, i / 64, i % 64);
        if f <= 0. || !source.masks[band][i] {
            continue;
        }
        let v = source.values[band][i];
        let mut mass = BigRational::from_float(f).unwrap();
        if weighted {
            if !source.masks[2][i] || source.values[2][i] < 0. {
                continue;
            };
            mass *= BigRational::from_float(source.values[2][i]).unwrap();
        }
        if !mass.is_zero() {
            count += 1;
        }
        if band == 0 {
            categories[v as usize] += &mass;
        }
        pairs.push((v, BigRational::from_float(v).unwrap(), mass));
    }
    let total: BigRational = pairs.iter().map(|(_, _, w)| w).sum();
    if total.is_zero() {
        return (None, categories, None, count);
    }
    let mean = pairs.iter().map(|(_, x, w)| x * w).sum::<BigRational>() / &total;
    let variance = (pairs
        .iter()
        .map(|(_, x, w)| {
            let d = x - &mean;
            &d * &d * w
        })
        .sum::<BigRational>()
        / &total)
        .to_f64();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cumulative = BigRational::zero();
    let mut median = None;
    for (value, _, mass) in pairs {
        if mass.is_zero() {
            continue;
        }
        cumulative += mass;
        if &cumulative * BigRational::from_integer(2.into()) >= total {
            median = Some(value);
            break;
        }
    }
    (variance, categories, median, count)
}
fn close(actual: &Value, expected: Option<f64>) {
    match expected {
        None => assert!(actual.is_null()),
        Some(expected) => {
            let actual = actual.as_f64().unwrap();
            let ulp = expected - expected.next_down();
            assert!(
                (actual - expected).abs() <= expected.abs() * 1e-10 + 8. * ulp,
                "{actual} != {expected}"
            );
        }
    }
}

#[test]
fn batch_layouts_and_schedules_match_independent_masked_distribution_oracle() {
    let a = Source::new(0, None);
    let b = Source::new(1, None);
    let cancel = AtomicBool::new(false);
    for schedule in ["feature", "tile", "mixed"] {
        for layout in ["csr", "compact", "compact_shared"] {
            let s = spec(
                schedule,
                layout,
                json!({"bands":[0],"weight_band":2,"statistics":["variance","weighted_variance","categories","majority","variety","median","weighted_median","quantiles"],"category_values":[0.,1.,2.],"quantiles":[0.,0.5,1.]}),
            );
            let mut job = Job::new(s, None, 32_768, 1024 << 20).unwrap();
            let mut rows = vec![];
            loop {
                let page = job
                    .next(
                        2,
                        |slice| {
                            Ok(Box::new(BorrowedSource(if slice.id == "a" {
                                &a
                            } else {
                                &b
                            })))
                        },
                        &cancel,
                    )
                    .unwrap();
                rows.extend(page["rows"].as_array().unwrap().clone());
                if page["complete"] == true {
                    break;
                }
            }
            assert_eq!(rows.len(), 6);
            assert_eq!(job.metrics.geometry_compilations, 3);
            assert_eq!(job.metrics.geometry_cache_hits, 3);
            for row in rows {
                let source = if row["slice_id"] == "a" { &a } else { &b };
                let zone = row["zone_id"].as_str().unwrap();
                let r = &row["bands"][0];
                let (variance, masses, median, count) = reference(source, zone, 0, false);
                let (weighted, _, weighted_median, _) = reference(source, zone, 0, true);
                close(&r["variance"], variance);
                close(&r["weighted_variance"], weighted);
                assert_eq!(r["valid_cell_count"], count);
                assert_eq!(r["median"], json!(median));
                assert_eq!(r["weighted_median"], json!(weighted_median));
                assert_eq!(
                    r["categories"]["covered_cell_equivalents"],
                    json!(
                        masses
                            .iter()
                            .map(|v| v.to_f64().unwrap())
                            .collect::<Vec<_>>()
                    )
                );
                let mut winner = 0;
                for i in 1..3 {
                    if masses[i] > masses[winner] {
                        winner = i
                    }
                }
                assert_eq!(r["majority"].as_f64(), Some(winner as f64));
                assert_eq!(r["variety"], 3);
            }
        }
    }
}

#[test]
fn batch_variance_with_large_offsets_matches_exact_centered_reference() {
    let a = Source::new(0, None);
    let b = Source::new(1, None);
    let cancel = AtomicBool::new(false);
    let mut job=Job::new(spec("tile","compact_shared",json!({"bands":[1],"weight_band":2,"statistics":["variance","stddev","weighted_variance"]})),None,32_768,1024<<20).unwrap();
    loop {
        let page = job
            .next(
                4,
                |slice| {
                    Ok(Box::new(BorrowedSource(if slice.id == "a" {
                        &a
                    } else {
                        &b
                    })))
                },
                &cancel,
            )
            .unwrap();
        for row in page["rows"].as_array().unwrap() {
            let source = if row["slice_id"] == "a" { &a } else { &b };
            let zone = row["zone_id"].as_str().unwrap();
            close(
                &row["bands"][0]["variance"],
                reference(source, zone, 1, false).0,
            );
            close(
                &row["bands"][0]["weighted_variance"],
                reference(source, zone, 1, true).0,
            );
        }
        if page["complete"] == true {
            break;
        }
    }
}

#[test]
fn cancellation_after_window_read_prevents_any_reduction_or_publication() {
    for stats in [json!(["sum"]), json!(["variance", "median"])] {
        let cancel = AtomicBool::new(false);
        let source = Source::new(0, Some(&cancel));
        let mut job = Job::new(
            spec(
                "tile",
                "compact_shared",
                json!({"bands":[0],"statistics":stats}),
            ),
            None,
            32_768,
            1024 << 20,
        )
        .unwrap();
        let error = job
            .next(2, |_| Ok(Box::new(BorrowedSource(&source))), &cancel)
            .unwrap_err();
        assert!(error.to_string().contains("cancel"));
        assert_eq!(source.reads.load(Ordering::SeqCst), 1);
        assert_eq!(
            job.metrics.raw_band_cell_visits, 0,
            "cancelled source must not be reduced"
        );
        assert_eq!(job.metrics.shared_range_reductions, 0);
        assert_eq!(job.metrics.output_rows, 0);
        assert_eq!(job.checkpoint().next_row, 0);
    }
}

#[test]
fn sample_budget_failure_publishes_no_partial_slice() {
    let source = Source::new(0, None);
    let cancel = AtomicBool::new(false);
    let mut job = Job::new(
        spec(
            "tile",
            "compact",
            json!({"bands":[0],"statistics":["median"],"quantile_max_samples":10}),
        ),
        None,
        32_768,
        1024 << 20,
    )
    .unwrap();
    assert!(
        job.next(2, |_| Ok(Box::new(BorrowedSource(&source))), &cancel)
            .unwrap_err()
            .to_string()
            .contains("sample budget")
    );
    assert_eq!(
        source.reads.load(Ordering::SeqCst),
        1,
        "first-tile reducer failure must prevent later source reads"
    );
    assert_eq!(job.metrics.output_rows, 0);
    assert_eq!(job.checkpoint().next_row, 0);
}

#[test]
fn large_zone_cleave_unweighted_quantiles_match_zonal_stats_exact() {
    use raster_engine::{
        memory_source::{MemoryBandInput, MemoryRasterSource, MemoryStorage},
        model::Grid,
        session::Session,
        source::RawScalarType,
    };

    // 600 x 600 = 360,000 pixels (> 262,144 threshold -> activates quantile_select Pass 2!).
    let (w, h) = (600usize, 600usize);
    let mut b0 = Vec::with_capacity(w * h * 4);
    let mut b1 = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let idx = (y * w + x) as u64;
            let v0 = if idx % 17 == 0 {
                -9999.0f32
            } else {
                (((idx.wrapping_mul(6364136223846793005).wrapping_add(1)) >> 33) % 10_000) as f32
                    * 0.1
            };
            let v1 = ((x as f32) * 0.5 - (y as f32) * 0.25).round();
            b0.extend_from_slice(&v0.to_le_bytes());
            b1.extend_from_slice(&v1.to_le_bytes());
        }
    }

    // Large zone (~340k cells, fractional edges!) + small zone (25 cells) in the SAME batch slice.
    let large_zone = json!({
        "type": "Polygon",
        "coordinates": [[[10.25, 10.25], [595.75, 10.25], [595.75, 595.75], [10.25, 595.75], [10.25, 10.25]]]
    });
    let small_zone = json!({
        "type": "Polygon",
        "coordinates": [[[5.5, 5.5], [10.5, 5.5], [10.5, 10.5], [5.5, 10.5], [5.5, 5.5]]]
    });
    let empty_zone = json!({
        "type": "Polygon",
        "coordinates": [[[700.0, 700.0], [710.0, 700.0], [710.0, 710.0], [700.0, 710.0], [700.0, 700.0]]]
    });

    let mut session = Session::default();
    let cancel = AtomicBool::new(false);
    let mem_src = MemoryRasterSource::new_cancellable(
        Grid {
            width: w,
            height: h,
            transform: [0.0, 1.0, 0.0, h as f64, 0.0, -1.0],
            crs: "EPSG:32631".into(),
        },
        vec![
            MemoryBandInput::new(
                RawScalarType::Float32,
                MemoryStorage::copy_from_slice(&b0).unwrap(),
            )
            .with_nodata(-9999.0),
            MemoryBandInput::new(
                RawScalarType::Float32,
                MemoryStorage::copy_from_slice(&b1).unwrap(),
            ),
        ],
        false,
        &cancel,
    )
    .unwrap();
    session.register_memory_source("r".into(), mem_src).unwrap();

    // Reference from zonal::run (exact quantile_select + exact fractional coverage)
    let ref_tbl = session
        .zonal_stats(
            json!({
                "rasters": [{"source": "r"}],
                "crs": "EPSG:32631",
                "statistics": ["sum", "mean", "median", "p10", "p25", "p75", "p90"],
                "zones": [large_zone, small_zone, empty_zone],
            }),
            None,
            &cancel,
        )
        .unwrap();
    let ref_col = |name: &str, row: usize| -> f64 {
        ref_tbl.columns.iter().find(|(n, _)| n == name).unwrap().1[row]
    };

    // Execute via Session::call start_job / next_job (runs batch::Job with quantile_select Pass 2)
    let cleave_job = json!({
        "crs": "EPSG:32631",
        "zones": [
            {"id": "large", "version": "v1", "geometry": large_zone},
            {"id": "small", "version": "v1", "geometry": small_zone},
            {"id": "empty", "version": "v1", "geometry": empty_zone}
        ],
        "slices": [{"id": "s0", "source": "r"}],
        "options": {
            "bands": [0, 1],
            "statistics": ["sum", "mean", "median", "quantiles"],
            "quantiles": [0.1, 0.25, 0.5, 0.75, 0.9]
        }
    });
    session
        .call(
            json!({"op": "start_job", "id": "j", "job": cleave_job}),
            &cancel,
        )
        .unwrap();
    let page = session
        .call(
            json!({"op": "next_job", "id": "j", "max_rows": 16}),
            &cancel,
        )
        .unwrap();
    assert_eq!(page["complete"], true);
    let rows = page["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);

    for (row_idx, z_row) in rows.iter().enumerate() {
        let bands_out = z_row["bands"].as_array().unwrap();
        assert_eq!(bands_out.len(), 2);
        for b in 0..2 {
            let prefix = format!("band_{}", b + 1);
            if row_idx == 2 {
                assert!(bands_out[b]["median"].is_null());
                let qv = bands_out[b]["quantiles"]["values"].as_array().unwrap();
                assert_eq!(qv.len(), 5);
                assert!(qv.iter().all(Value::is_null));
                continue;
            }
            let got_med = bands_out[b]["median"].as_f64().unwrap();
            let exp_med = ref_col(&format!("{prefix}_median"), row_idx);
            assert_eq!(
                got_med.to_bits(),
                exp_med.to_bits(),
                "row {row_idx} band {b} median mismatch: {got_med} vs {exp_med}"
            );
            let got_qs = bands_out[b]["quantiles"]["values"].as_array().unwrap();
            let exp_qs = [
                ref_col(&format!("{prefix}_p10"), row_idx),
                ref_col(&format!("{prefix}_p25"), row_idx),
                exp_med,
                ref_col(&format!("{prefix}_p75"), row_idx),
                ref_col(&format!("{prefix}_p90"), row_idx),
            ];
            for (qi, (&exp_q, got_q_val)) in exp_qs.iter().zip(got_qs.iter()).enumerate() {
                let got_q = got_q_val.as_f64().unwrap();
                assert_eq!(
                    got_q.to_bits(),
                    exp_q.to_bits(),
                    "row {row_idx} band {b} q[{qi}] mismatch: {got_q} vs {exp_q}"
                );
            }
            let got_sum = bands_out[b]["fractional_sum"].as_f64().unwrap();
            let exp_sum = ref_col(&format!("{prefix}_sum"), row_idx);
            assert!(
                (got_sum - exp_sum).abs() <= exp_sum.abs() * 1e-12 + 1e-9,
                "row {row_idx} band {b} sum mismatch: {got_sum} vs {exp_sum}"
            );
        }
    }
    session
        .call(json!({"op": "close_job", "id": "j"}), &cancel)
        .unwrap();
}

#[test]
fn every_quantile_pass_uses_the_same_slice_io_budget() {
    // All nine windows are the same size. A second pass is needed even though
    // this is a single band and every pixel has a value.
    let edge = 768;
    let mut source = Source::new(0, None);
    source.meta.grid.width = edge;
    source.meta.grid.height = edge;
    source.meta.grid.transform[3] = edge as f64;
    source.meta.bands.truncate(1);
    source.values = vec![(0..edge * edge).map(|i| i as f64).collect()];
    source.masks = vec![vec![true; edge * edge]];

    let bytes = 256 * 256 * 8;
    let cancel = AtomicBool::new(false);
    let measure = |windows, decoded| {
        let mut request = spec(
            "tile",
            "compact",
            json!({"bands":[0],"statistics":["median"]}),
        );
        request.slices.truncate(1);
        request.zones.truncate(1);
        request.zones[0].geometry = json!({"type": "Polygon", "coordinates": [
            rectangle([0., 0., edge as f64, edge as f64])
        ]});
        request.tile_edge = 256;
        request.budget.max_windows = windows;
        request.budget.decoded_bytes = decoded;
        let mut job = Job::new(request, None, 32_768, 1024 << 20).unwrap();
        source.reads.store(0, Ordering::SeqCst);
        let page = job.next(1, |_| Ok(Box::new(BorrowedSource(&source))), &cancel);
        (job, page, source.reads.load(Ordering::SeqCst))
    };

    let (job, page, reads) = measure(100, 100 * bytes);
    assert_eq!(
        page.unwrap()["rows"][0]["bands"][0]["median"],
        (edge * edge / 2 - 1) as f64
    );
    assert!(reads > 9);
    assert_eq!(job.metrics.windows_read, reads);
    assert_eq!(job.metrics.band_group_reads, reads);
    assert_eq!(job.metrics.decoded_value_bytes, reads as u64 * bytes);

    for (windows, decoded) in [(reads - 1, 100 * bytes), (100, reads as u64 * bytes - 1)] {
        let (job, page, served) = measure(windows, decoded);
        assert!(page.unwrap_err().to_string().contains("IO budget"));
        assert_eq!(
            served,
            reads - 1,
            "reject the read before the source sees it"
        );
        assert_eq!(job.metrics.output_rows, 0);
        assert_eq!(job.checkpoint().next_row, 0);
    }
}

#[test]
fn narrow_quantiles_trade_passes_for_memory_across_zones() {
    // Two outliers keep the first histogram wide. All other values fall in
    // one bucket. Keeping them would cost nearly 8 MiB per zone before scratch.
    let edge = 1024;
    let n = edge * edge;
    let mut source = Source::new(0, None);
    source.meta.grid.width = edge;
    source.meta.grid.height = edge;
    source.meta.grid.transform[3] = edge as f64;
    source.meta.bands.truncate(1);
    source.values = vec![(0..n).map(|i| 1024. + i as f64 / n as f64).collect()];
    source.values[0][0] = -1.0e100;
    source.values[0][n - 1] = 1.0e100;
    source.masks = vec![vec![true; n]];
    let cancel = AtomicBool::new(false);
    let measure = |working_bytes| {
        let mut request = spec(
            "tile",
            "compact",
            json!({"bands":[0],"statistics":["median"]}),
        );
        request.slices.truncate(1);
        request.zones.truncate(2);
        for zone in &mut request.zones {
            zone.geometry = json!({"type": "Polygon", "coordinates": [
                rectangle([0., 0., edge as f64, edge as f64])
            ]});
        }
        request.tile_edge = 256;
        request.budget.working_bytes = working_bytes;
        request.budget.geometry_bytes = 1 << 20;
        request.budget.tile_bytes = 1 << 20;
        request.budget.output_bytes = 1 << 18;
        let mut job = Job::new(request, None, 32_768, 1024 << 20).unwrap();
        source.reads.store(0, Ordering::SeqCst);
        let page = job.next(2, |_| Ok(Box::new(BorrowedSource(&source))), &cancel);
        (job, page, source.reads.load(Ordering::SeqCst))
    };
    let (roomy, page, reads) = measure(512 << 20);
    let (tight, smaller, more_reads) = measure(8 << 20);
    for result in [page.unwrap(), smaller.unwrap()] {
        let rows = result["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 2);
        for row in rows {
            assert_eq!(row["bands"][0]["median"], source.values[0][n / 2 - 1]);
        }
    }
    assert!(
        more_reads > reads,
        "narrow the bucket instead of storing it"
    );
    assert_eq!(more_reads, tight.metrics.windows_read);
    assert!(tight.metrics.peak_tracked_bytes <= 8 << 20);
    assert!(roomy.metrics.accumulator_reserved_bytes >= 2 * n * 8);
    assert!(roomy.metrics.accumulator_reserved_bytes > tight.metrics.accumulator_reserved_bytes);

    // Too little room even for the tile index and the smallest histograms.
    let (job, page, served) = measure(5 << 19);
    assert!(
        page.unwrap_err()
            .to_string()
            .contains("quantile working budget")
    );
    assert_eq!(served, 0);
    assert_eq!(job.checkpoint().next_row, 0);
}
