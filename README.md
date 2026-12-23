<p align="left"><img src="assets/brand/SKARVE%20primary%20logo.svg" alt="Skarve" width="370"></p>

**Fast, exact, cross-platform raster zonal statistics — direct GeoTIFF/COG or optional lossless SKV snapshots.**

Skarve is a standalone, embeddable raster query engine written in Rust with native bindings for **Python**, **Node.js / TypeScript**, **Rust**, **CLI**, and a **C ABI**. It runs on **Linux, macOS, and Windows** — either in **100% pure-Rust zero-C-dependency mode** (`--no-default-features` / prebuilt wheels) or with optional GDAL 3.8+ fallback — across GeoTIFF/BigTIFF/COG (including opt-in rotated/south-up affine grids), **Zarr v2 & v3**, **in-memory NumPy/xarray/TypedArray buffers**, **multi-file virtual mosaics**, supported CF NetCDF grids, or self-contained **SKV** snapshots.

- **Pure-Rust SIMD GeoTIFF/COG & Zarr v2/v3 engine + exact fractional coverage** — reads local and remote GeoTIFF/BigTIFF/COGs and Zarr v2/v3 arrays directly in pure Rust with AVX2/SSE2 vectorized reductions, SIMD TIFF Predictor 2/3 & Blosc v1, opt-in exact $2\times 2$ analytical pullback for rotated/sheared/south-up rasters (`allow_rotated=True`), exact integer/Knuth-TwoSum binary64 accumulation, bounded rational central moments, and unbounded-pixel IEEE-754 interval-certified exact quantiles/medians (`<= 16 MiB` RAM). Never silently approximates with pixel-center rasterization.
- **Deterministic multi-core (`SKARVE_THREADS`) & distributed Map-Reduce (`carve_partial` / `merge_partials`)** — scales across local CPU cores and distributed workers/shards (plus seamless virtual mosaics `format="mosaic"`) with BLAKE3-authenticated partial accumulators and `0.00e+00` arrival-order invariance across all 21 statistics.
- **Zero preprocessing required — fast everywhere, including zero-copy in-memory arrays** — query local files, remote HTTP/HTTPS COGs & Zarrs (S3, Cloudflare R2, GCS) with `fused_open`, bounded concurrent multi-wave prefetch, 8 MiB range coalescing + opt-in `coalesce_gap_bytes`, or zero-copy NumPy/xarray (`infuse_array` / `infuse_xarray`) and Node `TypedArray` (`infuseBuffer`) buffers.
- **Optional lossless SKV snapshots (`compile`) with order-statistic pruning** — multi-core SIMD compilation into a self-contained file with hierarchical tile summaries (`sum`, `support`, `mean`, `min`, `max`, `count`). Interior tiles are skipped in $O(1)$ — including spatial-interval order-statistic pruning on unweighted `median` & `quantiles`.
- **1,000,000-zone shared-scan batching (`cleave`) & zero-copy Apache Arrow ABI** — aggregate up to 1M polygons across multi-band or multi-date stacks in physical-tile-grouped passes and export directly to PyArrow / Polars / Pandas (`cleave_arrow`, `cleave_dataframe`, `cleave_columns`) or Arrow C Data Interface structs (`re_cleave_arrow`).
- **Ergonomic geometries & explicit CRS safety** — accepts GeoJSON, Shapely/GeoPandas, GeoArrow WKB, or direct zero-DOM 2D WKB (`hex`, `base64`, or raw bytes); fails closed on CRS mismatch by default and supports explicit opt-in polygon reprojection (`reproject=True`, powered by GDAL/PROJ or pure-Rust Krüger 6th-order WGS84 ↔ UTM / WebMercator in zero-GDAL builds).

---

## Install (`v0.5.0`)

Skarve supports both **zero-C-dependency pure-Rust builds/wheels** (`SKARVE_PURE_RUST=1` / `scripts/package_wheel.py`, requiring zero GDAL/PROJ/C libraries) and **full GDAL 3.8+ source builds**:
- **Pure-Rust zero-GDAL mode** (GeoTIFF/BigTIFF/COG, Zarr v2/v3, SKV, Mosaic, Memory, WGS84/UTM/WebMercator): requires only Rust (`SKARVE_PURE_RUST=1 pip install ...` or prebuilt wheels from `.github/workflows/build-wheels.yml`).
- **Optional GDAL 3.8+ headers** (adds NetCDF fallback & full EPSG database reprojection):
  - **Ubuntu / Debian**: `sudo apt-get install -y build-essential pkg-config libgdal-dev gdal-data` *(optional `libdeflate-dev`)*
  - **macOS**: `brew install gdal pkg-config` *(Python & Node installers automatically handle Homebrew GDAL 3.13+)*
  - **Windows**: `conda-forge` `libgdal>=3.8,<3.13` with GDAL env vars on `PATH` — see [Windows setup](docs/INSTALL.md#windows-x64)

```sh
# Python 3.10+ (installs `skarve` module + `skarve` CLI)
pip install skarve-engine==0.5.0

# Node.js 20+ / TypeScript
npm install @skarve/engine@0.5.0

# Rust CLI (`raster-engine`) — add `--no-default-features` for zero-C-dependency pure-Rust build
cargo install skarve --version 0.5.0 --locked
```

Rust library consumers add `skarve = "0.5.0"` (or `skarve = { version = "0.5.0", default-features = false }` for pure-Rust) to `Cargo.toml` and import `raster_engine::{Skarve, CarveOptions, ...}`. Full instructions: [docs/INSTALL.md](docs/INSTALL.md) · [docs/REGISTRY_PACKAGES.md](docs/REGISTRY_PACKAGES.md).

---

## Quick Start

### Python (direct GeoTIFF/COG, Shapely/GeoJSON/WKB, optional `reproject=True`)

```python
from skarve import Skarve

zone = {
    "type": "Polygon",
    "coordinates": [[[4.30, 50.80], [4.45, 50.80], [4.45, 50.90], [4.30, 50.90], [4.30, 50.80]]],
}

with Skarve() as engine:
    # Works directly on any local GeoTIFF/COG, remote HTTPS COG URL, or .skv snapshot
    with engine.infuse("elevation_cog.tif") as source:
        result = source.carve(
            zone=zone,           # GeoJSON dict, Shapely geometry, or raw 2D WKB bytes
            crs="EPSG:4326",
            reproject=True,      # Opt-in polygon reprojection into the raster's native CRS
            bands=[0],
            metrics=["sum", "support", "mean", "min", "max", "median"],
        )
        print(result["bands"][0])
```

### Node.js / TypeScript

```js
import Skarve from '@skarve/engine';

const engine = new Skarve();
try {
  const source = await engine.infuse('elevation_cog.tif');
  try {
    const zone = {
      type: 'Polygon',
      coordinates: [[[4.30, 50.80], [4.45, 50.80], [4.45, 50.90], [4.30, 50.90], [4.30, 50.80]]],
    };
    const result = await source.carve({
      zone,
      crs: 'EPSG:4326',
      reproject: true,
      bands: [0],
      metrics: ['sum', 'support', 'mean', 'min', 'max'],
    });
    console.log(result.bands[0]);
  } finally {
    await source.close();
  }
} finally {
  await engine.close();
}
```

### CLI (direct COG or optional SKV snapshot)

```sh
# Direct query on any GeoTIFF/COG (no preprocessing required)
skarve carve elevation_cog.tif polygon.geojson --crs EPSG:4326 --reproject \
  --bands 0 --metrics sum,support,mean,min,max

# Optional: compile once into a self-contained lossless SKV snapshot for repeated queries
skarve compile elevation_cog.tif --output elevation.skv \
  --chunk-edge 64 --band-group 4 --codec deflate --predictor byte_delta_v1
skarve carve elevation.skv polygon.geojson --crs EPSG:4326 --reproject \
  --bands 0 --metrics sum,support,mean,min,max
```

Try the self-contained mathematical fixture without any external downloads:
```sh
python examples/generate_fixtures.py example-data
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max
```

---

## Reproducible SOTA Benchmark Results (`v0.4.0`)

Skarve includes an independent, scientifically neutral benchmark suite under [`benchmarks/sota/`](benchmarks/sota/README.md) executed on **free standard GitHub Actions runners (`ubuntu-24.04`)** across 4 real public datasets (ESA WorldCover 10 m 1.296B px, Copernicus DEM 30 m, WorldPop 100 m 1-band & 20-band), 40 workloads (34 single-core + 6 multi-core Category I), and 19 engine configurations (`exactextract 0.3.0`, `GDAL 3.13.3 + GEOS 3.14.1 --pixels fractional`, `R terra 1.9.50`, plus Class 2 discrete-center baselines kept strictly separate).

Verified run: [GitHub Actions Run #51301916462](https://github.com/FlorentCf/skarve/actions/runs/51301916462) (`AMD EPYC 9V74`, 4 vCPU, 15.6 GiB RAM, **0 Skarve errors**, **0 median Class 1 losses across all 40 workloads**, **`0.00e+00` error** vs independent Shapely float64 oracle and **`0.00e+00`** 1-core vs 4-core multi-thread parity). Speedups below compare Skarve against the **fastest eligible non-Skarve Class 1 (exact fractional) competitor** per workload (`competitor_ms / skarve_ms`):

### Single-Core Apples-to-Apples (`SKARVE_THREADS=1`, 0 losses across both Native COGs & SKV)

| Workload Family (Class 1 Exact Fractional, 1 Core) | Workloads | Skarve Native (Unprepared COG) | Skarve SKV (With Summaries) | Key Finding |
|---|---:|---|---|---|
| **10 m WorldCover Area Scaling** (`1–48 km`, up to 135M px) | 5 | **16.87×** geo mean (**5W/0L**) | **25.78×** geo mean (**5W/0L**) | **43.91×** on plain COG (`66.0 ms` vs `2.90 s` GDAL / `3.98 s` exactextract); **92.70×** on SKV (`31.4 ms`, $\alpha = 0.38$) |
| **Single-Band Interactive** (DEM, WorldCover, WorldPop) | 6 | **6.65×** geo mean (**6W/0L**) | **11.67×** geo mean (**6W/0L**) | **16.94×** on complex WorldCover (`16.4 ms` vs `280 ms`); **18.99×** SKV on 35 km DEM (`12.5 ms` vs `237 ms`) |
| **Repeated Interactive Queries** (25 polygons / open source) | 3 | **5.85×** geo mean (**3W/0L**) | **6.58×** geo mean (**3W/0L**) | **35.28×** native / **24.94×** SKV on 10 m WorldCover (`106 ms` / `150 ms` vs `3.78 s`); **5.42×** SKV on DEM |
| **Adversarial Suite** (subpixel, median/quantiles, high-vertex) | 5 | **5.32×** geo mean (**5W/0L**) | **7.05×** geo mean (**5W/0L**) | **4.80×** native / **5.72×** SKV on exact median+quantiles; **17.19×** native / **12.44×** SKV on 6,000-vertex WorldCover |
| **Shared-Scan Batch (`cleave`)** (581 municipalities & 1,000 H3 hexes) | 4 | **4.11×** geo mean (**4W/0L**) | **3.59×** geo mean (**4W/0L**) | **7.51×** on 1k WorldCover hexes (`427 ms` vs `3.22 s`); **3.40×** SKV / **3.33×** native on 20-band admin (`729 ms` vs `2.49 s`) |
| **Sum-Only vs R `terra` & GDAL/exactextract** | 3 | **3.77×** geo mean (**3W/0L**) | **4.47×** geo mean (**3W/0L**) | **4.70×** native / **9.41×** SKV single DEM; `terra-exact` timed out (>90 s) on 581-zone batches |
| **Remote WAN HTTP (`35 ms` RTT, metered)** | 3 | **2.39×** geo mean (**3W/0L**) | **1.98×** geo mean (**3W/0L**) | **3.96×** native (`235 ms`) & **1.21×** SKV (`767 ms`, 9.3× less data) on DEM; **3.58×** SKV `row_group_v1` on 20-band (`245 ms`, 7 reqs) |
| **20-Band Demographics** (WorldPop Belgium, single query) | 3 | **1.91×** geo mean (**3W/0L**) | **4.89×** geo mean (**3W/0L**) | **7.68×** SKV on small 20-band (`10.8 ms` vs `83.0 ms`), **4.97×** on large (`68.7 ms` vs `342 ms`); native beats GDAL on all 3 |
| **Live AWS S3 HTTPS COGs** (WorldCover & DEM) | 2 | **1.11×** geo mean (**1W/0L/1I**) | — | **1.16×** win on live S3 WorldCover (`1.49 s` vs `1.72 s`); `1.08×` faster median on live S3 DEM (`1.49 s` vs `1.55 s`) |

### Multi-Core Scaling (Category I, `SKARVE_THREADS=auto` on 4 vCPU, 6/6 wins)

| Multi-Core Workload (4 vCPU) | Skarve Native (4T) | Skarve SKV (4T) | GDAL 3.13 MT (4T) | `exactextract` (1T) | Speedup vs GDAL-MT / `exactextract` |
|---|---:|---:|---:|---:|---|
| **WorldCover 10 m 48 km** (135M px) | **30.5 ms** | **19.6 ms** | 2,787.7 ms | 3,951.8 ms | **91.5×** / **129.8×** (SKV **142.5×** / **202.0×**) |
| **WorldCover 1,000 H3 Hex Batch** | **215.6 ms** | 318.7 ms | 3,460.3 ms | 4,806.8 ms | **16.1×** / **22.3×** |
| **Copernicus DEM 30 m 35 km** | **19.2 ms** | **7.5 ms** | 172.6 ms | 244.7 ms | **9.0×** / **12.8×** (SKV **22.9×** / **32.5×**) |
| **Copernicus DEM 581 Admin Batch** | **178.4 ms** | 233.7 ms | 1,195.4 ms | 2,170.5 ms | **6.7×** / **12.2×** |
| **WorldPop 20-Band 45 km** | **50.5 ms** | **22.0 ms** | 190.5 ms | 429.2 ms | **3.8×** / **8.5×** (SKV **8.7×** / **19.5×**) |
| **WorldPop 20-Band 581 Admin Batch** | **326.4 ms** | 332.4 ms | 4,888.8 ms | 2,536.4 ms | **15.0×** / **7.8×** |

Skarve also uses the **lowest peak RSS** of all Class 1 engines: **52.0 MiB** median (`skarve-skv`, **101.8 MiB** on 4 threads) and **67.5 MiB** median (`skarve-native`, **112.2 MiB** on 4 threads) vs `171.2 MiB` (`gdal-zonal-frac`), `192.4–352.1 MiB` (`exactextract`), and `360.6 MiB` (`terra-exact`, up to 1.59 GiB).

**Honest scope & remaining trade-offs:**
- **One-shot queries (`N = 1`)**: Compiling SKV takes `4.2–26.2 s` up front (`N*` break-even vs GDAL/exactextract is ~181–426 queries); use direct `skarve-native` (faster than all competitors on 34/34 native workloads with zero preprocessing) for one-off rasters and batch jobs, and optional SKV for ultra-low-latency repeated large-area / multi-band serving and lower object-storage request cost.
- **Live AWS S3 DEM (`catG2_live_s3_dem`)**: `skarve-native-http-tuned` achieves a faster median (`1.49 s` vs `1.55 s` GDAL = `1.08×`) using only 2 GETs + 1 final `HEAD`, which remains statistically tied (`ns`) within live internet RTT variance.
- **Non-summarizable statistics & row-group trade-offs**: Exact median/quantiles cannot skip interior tiles using summaries and enforce Skarve's explicit `1,000,000`-sample memory cap; single-band queries against a 20-band `row_group_v1` SKV decode all 20 bands per touched boundary tile (use `payload_layout=band` when single-band queries dominate).

Full scientific report, historical archives (`baseline_b4cc97f` → `v0.2.0` → `v0.3.0` → `v0.4.0`), raw CSV/JSON, and standalone interactive HTML dashboard:
- [**Full SOTA Report (`REPORT.md`)**](benchmarks/sota/results/REPORT.md) · [**Interactive Dashboard (`dashboard.html`)**](benchmarks/sota/results/dashboard.html) · [**Protocol & Reproduction**](benchmarks/sota/README.md) · [**Earlier Native-SKV Archive**](benchmarks/native-skv/REPORT.md)

---

## Documentation Map (Humans & AI Agents)

| Audience / Topic | Start Here |
|---|---|
| **AI Coding Agents & Contributors** | [**`AGENTS.md`**](AGENTS.md) — module map, non-negotiable invariants, exact build/test/audit commands, release checklist |
| **Getting Started & Installation** | [Getting Started](docs/getting-started.md) · [Installation Guide (Linux/macOS/Windows)](docs/INSTALL.md) · [Registry Packages](docs/REGISTRY_PACKAGES.md) |
| **Language Guides** | [Python](docs/python.md) · [Node.js / TypeScript](docs/node.md) · [Rust](docs/rust.md) · [CLI](docs/cli.md) · [C ABI (`raster_engine.h`)](include/raster_engine.h) |
| **Core Features** | [API Overview](docs/api.md) · [Shared Batch (`cleave`)](docs/batch.md) · [SKV Snapshots](docs/skv.md) · [SKV v0 Format Spec](docs/skv-format-v0.md) · [Source Windows & HTTP Limits](docs/source-windows.md) |
| **Contracts & Policies** | [Numerical Contracts](docs/NUMERICS.md) · [Backends & Optional `exactextract`](docs/backends.md) · [Limitations & Scope](docs/limitations.md) · [Ordered Source Selections](docs/ordered-source.md) |
| **Runnable Examples** | [`examples/rust_skv.rs`](examples/rust_skv.rs) · [`examples/rust-consumer/`](examples/rust-consumer) · [`examples/python_skv.py`](examples/python_skv.py) · [`examples/node_skv.mjs`](examples/node_skv.mjs) |

---

## Authorship & License

Created by **Florent Chif**. Skarve combines independently authored systems engineering with attributed upstream libraries and established geospatial algorithms.

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Citation](CITATION.cff) · [Apache-2.0 License](LICENSE) · [Third-Party Notices](THIRD_PARTY.md) · [Distribution Policy](release/DISTRIBUTION.md).
