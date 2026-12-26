# Skarve State-of-the-Art (SOTA) Zonal Statistics Benchmark Suite

A reproducible, scientifically neutral benchmark comparing **Skarve** (direct GeoTIFF/COG and optional self-contained SKV snapshots) against modern raster zonal statistics engines on real, publicly available geospatial datasets.

Read [the runner revisions](RUNNER_CHANGES.md) with the historical v1 protocol. Historical arguments for excluding other languages and storage models do not establish a performance ordering. The [independent study](../competitive/BENCHMARK_METHODOLOGY.md) includes additional competitors, a locked data split and a separate statistical decision rule.

All primary results are produced automatically on **free, standard public-repository GitHub Actions runners** (`ubuntu-24.04`) using within-runner paired, randomized repetitions so anyone can fork the repository, trigger the workflow, or run the exact same scripts locally to verify every number.

## Quick Start

### On GitHub Actions (free standard runner)

Trigger `.github/workflows/benchmark-sota.yml` via `workflow_dispatch` with:

- `intensity` selects `quick` (2 repetitions), `standard` (3, 5 or 7 depending on the workload) or `rigorous` (13 on each workload, including four extra population requests).
- `engine_sha` selects an optional full 40-character commit in this repository. The scripts come from the dispatch revision. A modified benchmark directory is expected in that case. The workflow verifies the engine tree and records both revisions and the script digests.
- `filter` selects workload IDs containing the given text, such as `catH_adv_median_quantile`. Leave it blank for the whole suite. It only filters the timing runs.

The correctness checks run first. They compare every zone, band and statistic, including Skarve's quartiles against a sorted reference with exact sums of the coverage fractions. Any Skarve failure stops the run before timing. Each Class 1 engine needs a recorded pass on the applicable real checks. HTTP configurations use their local reader's results. Multi-core configurations have their own real checks. Discrete engines can differ numerically, but malformed rows and nonfinite values fail the check.

The median and quartile workload also requires a match with the inverted-CDF reference. For example, exactextract interpolates between values. If its quartiles differ, the report keeps its measured times and omits the pair from that ranking. Its results for sums, counts, means and extrema are assessed separately.

The report keeps raw timings and errors for incomplete runs. Comparisons require every scheduled repetition to finish successfully and at least two matching pairs. Two to five pairs give a descriptive median and an inconclusive verdict. Even the full range of five independent observations covers the population median of a continuous distribution only 93.75% of the time. The report therefore reserves 95% bootstrap intervals and win or loss verdicts for six or more pairs. A quick run checks the pipeline. Only the seven-repetition workloads of a standard run can produce a verdict.

Unfiltered rigorous runs split whole workloads among four standard Linux runners. Compare engines only within one workload and host. Each runner has its own report. The job notices show conservative pointwise sign intervals alongside the existing report's bootstrap analysis. Treat the Belgian results as descriptive in the [independent competitive study](../competitive/BENCHMARK_METHODOLOGY.md).

Completed runs upload `host_info.json`, `dataset_manifest.json`, `skv_preparation.json`, `correctness.json`, `plan.json`, `warmups.jsonl`, `raw_results.jsonl`, `summary.json`, `summary.csv`, `REPORT.md` and `dashboard.html`. Each timed call now returns the actual answer for a cross-check on that input. Failed calls, disagreements and exclusions remain visible. Archived results retain their original timing boundaries.

### Locally

The default never evicts OS caches. Use `--allow-drop-caches` only on a disposable dedicated Linux runner. This requests system-wide cache eviction before every cold call. Unverified attempts produce failed records. To distribute work, specify both `--shard-count N` and a zero-based `--shard-index I`.

Prerequisites:
- Skarve built in release mode (`cargo build --locked --release`) against system GDAL 3.8+.
- Isolated competitor environment (e.g. `micromamba` / `conda-forge`) providing:
  - `gdal>=3.12`, `libgdal`, `geos>=3.14` (for `gdal raster zonal-stats --pixels fractional`)
  - Python 3.12: `exactextract`, `rasterio`, `rasterstats`, `shapely`, `pyproj`, `numpy`
  - R (`r-base`, `r-terra`, `r-sf`, `r-jsonlite`)

Run the full pipeline:

```bash
WORK=/tmp/skarve-sota-work
OUT=/tmp/skarve-sota-out

# 1. Download real public datasets & build deterministic workload polygons
$COMPETITOR_PYTHON benchmarks/sota/acquire_data.py --work "$WORK" --out "$OUT"

# 2. Compile optional SKV snapshots and record exact compile cost & storage
PYTHONPATH=bindings/python python3 benchmarks/sota/prepare_skv.py --work "$WORK" --out "$OUT"

# 3. Mandatory numerical correctness verification (oracle + real cross-engine checks)
python3 benchmarks/sota/correctness.py \
  --work "$WORK" --out "$OUT" \
  --skarve-python python3 \
  --competitor-python "$COMPETITOR_PYTHON" \
  --competitor-gdal "$COMPETITOR_GDAL" \
  --competitor-rscript "$COMPETITOR_RSCRIPT"

# 4. Run randomized paired benchmarks
python3 benchmarks/sota/run_sota.py \
  --work "$WORK" --out "$OUT" \
  --intensity standard \
  --skarve-python python3 \
  --competitor-python "$COMPETITOR_PYTHON" \
  --competitor-gdal "$COMPETITOR_GDAL" \
  --competitor-rscript "$COMPETITOR_RSCRIPT"

# 5. Compute bootstrap statistics, scientific report, and interactive HTML dashboard
python3 benchmarks/sota/analyze_and_report.py --out "$OUT"
```

To include a previous run in the report, add `--baseline-summary path/to/summary.json` to
the last command. The reader validates the summary before writing new output. It rechecks
both readers against the saved accuracy results and uses only the paired ratios from that
run. The table names each competitor, flags differences in software versions and workload
settings, and distinguishes other measured configurations from failures. Use a fresh
output directory for each run to preserve the evidence.

## Layout

| File | Role |
|---|---|
| [`PROTOCOL.md`](PROTOCOL.md) | Frozen benchmark protocol, accuracy classes, competitor inclusion/exclusion matrix, correctness thresholds, and statistical methods |
| [`acquire_data.py`](acquire_data.py) | Automated download, SHA-256 verification, and preparation of real public rasters and administrative/catchment/hex workloads |
| [`prepare_skv.py`](prepare_skv.py) | Compiles and verifies SKV v0 snapshots while recording compile time, peak RSS, and storage amplification |
| [`range_proxy.py`](range_proxy.py) | Metered HTTP/1.1 range server (supports 0 ms loopback and 35 ms WAN-emulated RTT) counting exact HEAD/GET requests and body bytes |
| [`correctness.py`](correctness.py) | Independent Shapely float64 oracle on pathological synthetic geometries + real-world cross-engine verification |
| [`run_sota.py`](run_sota.py) | Sequential within-runner randomized paired benchmark runner across Categories A–H |
| [`analyze_and_report.py`](analyze_and_report.py) | Paired bootstrap 95% CIs, scaling regressions, break-even analysis, `REPORT.md`, and standalone `dashboard.html` |
| [`workers/`](workers/) | Process-isolated engine adapters (`skarve_worker.py`, `exactextract_worker.py`, `gdal_zonal_worker.py`, `rasterstats_worker.py`, `terra_worker.R`) |
| `results/` | Committed machine-readable results, `REPORT.md`, and `dashboard.html` from the latest verified GitHub Actions run |
