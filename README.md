<p align="left"><img src="assets/brand/SKARVE%20primary%20logo.svg" alt="Skarve" width="370"></p>

**Fast, exact, cross-platform raster zonal statistics — direct GeoTIFF/COG or optional lossless SKV snapshots.**

Skarve is a standalone, embeddable raster query engine written in Rust with native bindings for **Python**, **Node.js / TypeScript**, **Rust**, **CLI**, and a **C ABI**. It runs on **Linux, macOS, and Windows** with GDAL 3.8+ on any north-up GeoTIFF, Cloud Optimized GeoTIFF (COG), supported CF NetCDF grid, or self-contained **SKV** snapshot.

- **Pure-Rust SIMD GeoTIFF/COG engine + exact fractional coverage** — reads local and remote GeoTIFF/BigTIFF/COGs directly in pure Rust with AVX2/SSE2 vectorized reductions, SIMD TIFF Predictor 2/3, exact integer/Knuth-TwoSum binary64 accumulation, bounded rational central moments, and IEEE-754 interval-certified exact quantiles/medians. Never silently approximates with pixel-center rasterization.
- **Deterministic multi-core scaling (`SKARVE_THREADS`)** — automatically utilizes available CPU cores with bounded per-worker scratch and canonical tile merge ordering, delivering bit-exact (`0.00e+00`) parity between single-core and multi-core runs.
- **Zero preprocessing required — fast everywhere** — query local GeoTIFFs or remote HTTP/HTTPS COGs (S3, Cloudflare R2, GCS, any range server) directly with opt-in single-request `fused_open`, bounded concurrent multi-wave prefetch, 8 MiB contiguous range coalescing, and conditional `ETag`/`If-Match` verification.
- **Optional lossless SKV snapshots (`compile`)** — for repeated queries against the same raster, compile once into a self-contained file with hierarchical tile summaries (`sum`, `support`, `mean`, `min`, `max`, `count`). Interior tiles are skipped in $O(1)$, turning large-area queries from $O(\text{area})$ into $O(\text{perimeter})$.
- **Shared-scan batch execution (`cleave`)** — aggregate hundreds or thousands of polygons across multi-band or multi-date stacks in physical-tile-grouped passes with compact numeric buffering (~52–68 MiB median RSS).
- **Ergonomic geometries & explicit CRS safety** — accepts GeoJSON, Shapely/GeoPandas objects (Python), or direct zero-DOM 2D WKB (`hex`, `base64`, or raw bytes); fails closed on CRS mismatch by default and supports explicit opt-in polygon reprojection (`reproject=True`).

---

## Install (`v0.3.0`)

Install system prerequisites (**Rust** + **GDAL 3.8+ development headers**):
- **Ubuntu / Debian**: `sudo apt-get install -y build-essential pkg-config libgdal-dev gdal-data` *(optional `libdeflate-dev` accelerates deflate on Linux; pure-Rust SIMD `zlib-rs` is used automatically everywhere else)*
- **macOS**: `brew install gdal pkg-config` *(Python & Node installers automatically handle Homebrew GDAL 3.13+)*
- **Windows**: `conda-forge` `libgdal>=3.8,<3.13` with GDAL env vars on `PATH` — see [Windows setup](docs/INSTALL.md#windows-x64)

Then install Skarve for your language (source-built packages — no prebuilt binaries yet):

```sh
# Python 3.10+ (installs `skarve` module + `skarve` CLI)
pip install skarve-engine==0.3.0

# Node.js 20+ / TypeScript
npm install @skarve/engine@0.3.0

# Rust CLI (`raster-engine`)
cargo install skarve --version 0.3.0 --locked
```

Rust library consumers add `skarve = "0.3.0"` to `Cargo.toml` and import `raster_engine::{Skarve, CarveOptions, ...}`. Full instructions: [docs/INSTALL.md](docs/INSTALL.md) · [docs/REGISTRY_PACKAGES.md](docs/REGISTRY_PACKAGES.md).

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

## Reproducible SOTA Benchmark Results (`v0.3.0`)

Skarve includes an independent, scientifically neutral benchmark suite under [`benchmarks/sota/`](benchmarks/sota/README.md) executed on **free standard GitHub Actions runners (`ubuntu-24.04`)** across 4 real public datasets (ESA WorldCover 10 m 1.296B px, Copernicus DEM 30 m, WorldPop 100 m 1-band & 20-band), 40 workloads (34 single-core + 6 multi-core Category I), and 19 engine configurations (`exactextract 0.3.0`, `GDAL 3.13.3 + GEOS 3.14.1 --pixels fractional`, `R terra 1.9.50`, plus Class 2 discrete-center baselines kept strictly separate).

Verified run: [GitHub Actions Run #51243002369](https://github.com/FlorentCf/skarve/actions/runs/51243002369) (`AMD EPYC 7763`, 4 vCPU, 15.6 GiB RAM, **0 Skarve errors**, **`0.00e+00` error** vs independent Shapely float64 oracle and **`0.00e+00`** 1-core vs 4-core multi-thread parity). Speedups below compare Skarve against the **fastest eligible non-Skarve Class 1 (exact fractional) competitor** per workload (`competitor_ms / skarve_ms`):

### Single-Core Apples-to-Apples (`SKARVE_THREADS=1`, 34/34 native wins/ties, 0 native losses)

| Workload Family (Class 1 Exact Fractional, 1 Core) | Workloads | Skarve Native (Unprepared COG) | Skarve SKV (With Summaries) | Key Finding |
|---|---:|---|---|---|
| **10 m WorldCover Area Scaling** (`1–48 km`, up to 135M px) | 5 | **16.39×** geo mean (**5W/0L**) | **20.02×** geo mean (**5W/0L**) | **43.00×** on plain COG (`79.6 ms` vs `3.42 s` GDAL / `4.86 s` exactextract); **67.36×** on SKV (`50.8 ms`) |
| **Single-Band Interactive** (DEM, WorldCover, WorldPop) | 6 | **6.05×** geo mean (**6W/0L**) | **8.37×** geo mean (**6W/0L**) | **14.95×** on complex WorldCover (`21.5 ms` vs `322 ms`); **13.89×** SKV on 35 km DEM (`19.7 ms` vs `274 ms`) |
| **Repeated Interactive Queries** (25 polygons / open source) | 3 | **5.46×** geo mean (**3W/0L**) | **4.16×** geo mean (**3W/0L**) | **33.07×** on 10 m WorldCover (`126.2 ms` vs `4.17 s` GDAL) |
| **Adversarial Suite** (subpixel, median/quantiles, high-vertex) | 5 | **4.95×** geo mean (**5W/0L**) | **5.12×** geo mean (**5W/0L**) | **4.49×** native / **4.85×** SKV on exact median+quantiles; **15.59×** on 1,000-vertex WorldCover |
| **Shared-Scan Batch (`cleave`)** (581 municipalities & 1,000 H3 hexes) | 4 | **3.53×** geo mean (**4W/0L**) | **2.28×** geo mean (**4W/0L**) | **6.08×** on 1k WorldCover hexes (`630 ms` vs `3.83 s`); **2.96×** on 20-band admin (`1.03 s` vs `3.05 s`) |
| **Sum-Only vs R `terra` & GDAL/exactextract** | 3 | **3.31×** geo mean (**3W/0L**) | **3.11×** geo mean (**3W/0L**) | **4.36×** native / **7.39×** SKV single DEM; `terra-exact` timed out (>90 s) on 581-zone batches |
| **Remote WAN HTTP (`35 ms` RTT, metered)** | 3 | **2.09×** geo mean (**3W/0L**) | **1.10×** geo mean (`2W/1L`) | **3.87×** native on DEM (`250 ms` vs `967 ms`); **2.18×** SKV `row_group_v1` on 20-band (`411 ms` vs `896 ms`) |
| **20-Band Demographics** (WorldPop Belgium, single query) | 3 | **1.78×** geo mean (**3W/0L**) | **3.23×** geo mean (**3W/0L**) | **5.51×** SKV on small 20-band (`18.4 ms` vs `101 ms`); native beats GDAL on all 3 sizes |
| **Live AWS S3 HTTPS COGs** (WorldCover & DEM) | 2 | **1.08×** geo mean (**1W/0L/1I**) | — | **1.12×** win on live S3 WorldCover (`1.86 s` vs `2.09 s`); `1.02×` faster median on live S3 DEM (`1.89 s` vs `1.92 s`) |

### Multi-Core Scaling (Category I, `SKARVE_THREADS=auto` on 4 vCPU, 6/6 wins)

| Multi-Core Workload (4 vCPU) | Skarve Native (4T) | Skarve SKV (4T) | GDAL 3.13 MT (4T) | `exactextract` (1T) | Speedup vs GDAL-MT / `exactextract` |
|---|---:|---:|---:|---:|---|
| **WorldCover 10 m 48 km** (135M px) | **37.8 ms** | **28.8 ms** | 3,269.6 ms | 4,834.6 ms | **86.4×** / **127.8×** (SKV **113.5×** / **168.1×**) |
| **WorldCover 1,000 H3 Hex Batch** | **447.3 ms** | 585.8 ms | 4,049.6 ms | 5,920.2 ms | **9.1×** / **13.2×** |
| **Copernicus DEM 30 m 35 km** | **23.2 ms** | **10.3 ms** | 197.0 ms | 287.1 ms | **8.5×** / **12.4×** (SKV **19.1×** / **27.9×**) |
| **Copernicus DEM 581 Admin Batch** | **277.7 ms** | 419.7 ms | 1,398.9 ms | 2,646.6 ms | **5.0×** / **9.5×** |
| **WorldPop 20-Band 45 km** | **63.2 ms** | **46.5 ms** | 215.3 ms | 509.5 ms | **3.4×** / **8.1×** (SKV **4.6×** / **10.9×**) |
| **WorldPop 20-Band 581 Admin Batch** | **432.2 ms** | 651.5 ms | 5,778.6 ms | 3,053.4 ms | **13.4×** / **7.1×** |

Skarve also uses the **lowest peak RSS** of all Class 1 engines: **52.0 MiB** median (`skarve-skv`) and **67.6 MiB** median (`skarve-native`, **114.1 MiB** on 4 threads) vs `171.0 MiB` (`gdal-zonal-frac`), `192.5–352.0 MiB` (`exactextract`), and `360.7 MiB` (`terra-exact`, up to 1.59 GiB).

**Honest scope & remaining trade-offs:**
- **One-shot queries (`N = 1`)**: Compiling SKV takes `4.8–31.6 s` up front (`N*` break-even vs GDAL/exactextract is ~204–608 queries); use direct `skarve-native` (now faster than all competitors on 34/34 native workloads with zero preprocessing!) for one-off rasters and batch jobs, and optional SKV for ultra-low-latency repeated large-area / multi-band serving.
- **64 px SKV over high-RTT WAN (`catG_http35ms_dem_large`)**: The single remaining recorded loss in the entire 40-workload suite is `skarve-skv-http` (`2.05 s`, `0.47×` vs GDAL `967 ms`) due to ~87 small 64 px boundary tile GETs; on that exact workload, direct `skarve-native-http-tuned` wins at **250 ms (`3.87×` faster than GDAL)**, while 20-band `row_group_v1` SKV wins WAN HTTP at **411 ms (`2.18×`)**.
- **Live AWS S3 DEM (`catG2_live_s3_dem`)**: `skarve-native-http-tuned` achieves a slightly faster median (`1,885.9 ms` vs `1,919.3 ms` GDAL = `1.02×`) using only 2 GETs + 1 final `HEAD`, which is statistically tied within internet RTT variance.

Full scientific report, historical archives (`baseline_b4cc97f` → `v0.2.0` → `v0.3.0`), raw CSV/JSON, and standalone interactive HTML dashboard:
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
