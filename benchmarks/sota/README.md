# Skarve State-of-the-Art (SOTA) Zonal Statistics Benchmark Suite

A reproducible, scientifically neutral benchmark comparing **Skarve** (direct GeoTIFF/COG and optional self-contained SKV snapshots) against modern raster zonal statistics engines on real, publicly available geospatial datasets.

All primary results are produced automatically on **free, standard public-repository GitHub Actions runners** (`ubuntu-24.04`) using within-runner paired, randomized repetitions so anyone can fork the repository, trigger the workflow, or run the exact same scripts locally to verify every number.

## Quick Start

### On GitHub Actions (free standard runner)

Trigger `.github/workflows/benchmark-sota.yml` via `workflow_dispatch` with:

- `intensity`: `quick` (~8–10 min, 3 repetitions) or `standard` (~20–30 min, 5–7 repetitions)
- `datasets`: `all` (default) or a comma-separated subset (`worldcover_10m_cog,copernicus_dem_30m_utm,worldpop_bel_100m,worldpop_bel_20band`)

Every run uploads compact machine-readable artifacts (`host_info.json`, `dataset_manifest.json`, `skv_preparation.json`, `correctness.json`, `raw_results.jsonl`, `summary.json`, `summary.csv`, `REPORT.md`, `dashboard.html`).

### Locally

Prerequisites:
- Skarve built in release mode (`cargo build --locked --release`) against system GDAL 3.8+ (and optional `libdeflate`).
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
