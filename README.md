<p align="left"><img src="assets/brand/SKARVE%20primary%20logo.svg" alt="Skarve" width="370"></p>

**Fast, exact, cross-platform raster zonal statistics — direct GeoTIFF/COG or optional lossless SKV snapshots.**

Skarve is a standalone, embeddable raster query engine written in Rust with native bindings for **Python**, **Node.js / TypeScript**, **Rust**, **CLI**, and a **C ABI**. It runs on **Linux, macOS, and Windows** with GDAL 3.8+ on any north-up GeoTIFF, Cloud Optimized GeoTIFF (COG), supported CF NetCDF grid, or self-contained **SKV** snapshot.

- **Exact fractional pixel coverage** by default — never silently approximates with pixel-center rasterization; uses compensated `f64` summation, bounded rational central moments, and IEEE-754 interval-certified exact quantiles/medians.
- **Zero preprocessing required** — query local GeoTIFFs or remote HTTP/HTTPS COGs (S3, Cloudflare R2, GCS, any range server) directly with bounded concurrency, metadata prefetch, and conditional `ETag`/`If-Match` verification.
- **Optional lossless SKV snapshots (`compile`)** — for repeated queries against the same raster, compile once into a self-contained file with hierarchical tile summaries (`sum`, `support`, `mean`, `min`, `max`, `count`). Interior tiles are skipped in $O(1)$, turning large-area queries from $O(\text{area})$ into $O(\text{perimeter})$.
- **Shared-scan batch execution (`cleave`)** — aggregate hundreds or thousands of polygons across multi-band or multi-date stacks in bounded memory pages (~50–70 MiB RSS).
- **Ergonomic geometries & explicit CRS safety** — accepts GeoJSON, Shapely/GeoPandas objects (Python), or 2D WKB; fails closed on CRS mismatch by default and supports explicit opt-in polygon reprojection (`reproject=True`).

---

## Install (`v0.2.0`)

Install system prerequisites (**Rust** + **GDAL 3.8+ development headers**):
- **Ubuntu / Debian**: `sudo apt-get install -y build-essential pkg-config libgdal-dev gdal-data` *(optional `libdeflate-dev` accelerates SKV deflate; pure-Rust `miniz_oxide` is used automatically otherwise)*
- **macOS**: `brew install gdal pkg-config` *(Python & Node installers automatically handle Homebrew GDAL 3.13+)*
- **Windows**: `conda-forge` `libgdal>=3.8,<3.13` with GDAL env vars on `PATH` — see [Windows setup](docs/INSTALL.md#windows-x64)

Then install Skarve for your language (source-built packages — no prebuilt binaries yet):

```sh
# Python 3.10+ (installs `skarve` module + `skarve` CLI)
pip install skarve-engine==0.2.0

# Node.js 20+ / TypeScript
npm install @skarve/engine@0.2.0

# Rust CLI (`raster-engine`)
cargo install skarve --version 0.2.0 --locked
```

Rust library consumers add `skarve = "0.2.0"` to `Cargo.toml` and import `raster_engine::{Skarve, CarveOptions, ...}`. Full instructions: [docs/INSTALL.md](docs/INSTALL.md) · [docs/REGISTRY_PACKAGES.md](docs/REGISTRY_PACKAGES.md).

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

## Reproducible SOTA Benchmark Results (`v0.2.0`)

Skarve includes an independent, scientifically neutral benchmark suite under [`benchmarks/sota/`](benchmarks/sota/README.md) executed on **free standard GitHub Actions runners (`ubuntu-24.04`)** across 4 real public datasets (ESA WorldCover 10 m 1.296B px, Copernicus DEM 30 m, WorldPop 100 m 1-band & 20-band), 34 workloads, and 16 engine configurations (`exactextract 0.3.0`, `GDAL 3.13.3 + GEOS 3.14.1 --pixels fractional`, `R terra 1.9.50`, plus Class 2 discrete-center baselines kept strictly separate).

Verified run: [GitHub Actions Run #50930714621](https://github.com/FlorentCf/skarve/actions/runs/50930714621) (`AMD EPYC 9V74`, 4 vCPU, 15.6 GiB RAM, single-threaded compute, **0 Skarve errors**, `0.00e+00` error vs independent Shapely float64 oracle). Speedups compare Skarve against the **fastest eligible non-Skarve Class 1 (exact fractional) competitor** per workload (`competitor_ms / skarve_ms`):

| Workload Family (Class 1 Exact Fractional) | Workloads | Skarve Native (Unprepared COG) | Skarve SKV (With Summaries) | Key Finding |
|---|---:|---|---|---|
| **10 m WorldCover Area Scaling** (`1–48 km`, up to 100M+ px) | 5 | **1.42×** geo mean (`0.42–2.90×`) | **4.20×** geo mean (`0.64–26.39×`) | **26.25×** at 48 km (`112 ms` vs `2.95 s`); empirical $\alpha_{\text{skv}} = 0.21$ vs `0.69–0.71` |
| **Repeated Interactive Queries** (25 polygons / open source) | 3 | **0.97×** (`0.33–3.09×`) | **2.87×** (`1.20–7.72×`, **3/3 wins**) | Up to **7.71×** on 10 m WorldCover (`481 ms` vs `3.71 s`) |
| **20-Band Demographics** (WorldPop Belgium, single query) | 3 | **0.52×** (`0.48–0.56×`) | **1.82×** (`1.24–2.22×`, **3/3 wins**) | SKV `row_group_v1` is **0.91×** original COG size and **2.23×** faster |
| **Single-Band Interactive** (DEM, WorldCover, WorldPop) | 6 | **0.96×** (`0.52–2.88×`) | **1.88×** (`0.91–6.02×`, **4/6 wins**) | **6.04×** on 35 km DEM (`39.3 ms` vs `237 ms`) |
| **Shared-Scan Batch (`cleave`)** (581 municipalities & 1,000 H3 hexes) | 4 | **0.88×** (`0.70–1.08×`) | **1.30×** (`1.17–1.56×`, **4/4 wins**) | Lowest peak RSS across all Class 1 engines (**53.2 MiB** median) |
| **Exact Median & Quantiles** (349k DEM cells, adversarial) | 1 | **2.17×** (`75.0 ms` vs `162.5 ms`) | **2.81×** (`57.8 ms` vs `162.5 ms`) | IEEE-754 interval-certified exact rank with automatic `BigRational` fallback |
| **Remote WAN HTTP (`35 ms` RTT, metered)** | 3 | **1.75×** on DEM (`532 ms`, 19 reqs) | **2.05×** on 20-band (`428 ms`, **11 vs 42 reqs**) | `row_group_v1` cuts WAN latency 2.05× & requests 3.8×; 64px single-band DEM SKV sends 9.3× fewer bytes (`2.39 MiB` vs `22.2 MiB`) but takes `2.07 s` (89 reqs) |

**Honest scope & where Skarve is NOT fastest:**
- **One-shot queries (`N = 1`)**: Compiling SKV takes `0.8–44 s` up front (`N*` break-even is ~338–3,045 queries depending on dataset); use direct `skarve-native` for one-off rasters.
- **Tiny single-tile queries (<20 ms)** & **unprepared 20-band native GeoTIFFs**: Minimal GDAL/exactextract CLI calls beat Skarve's fixed open/validation overhead on 1-tile queries and decode 20-band unprepared GeoTIFFs without adaptive band splitting.
- **Live AWS S3 cold-start COGs**: Tuned `metadata_prefetch_bytes` + `max_concurrency=4` cut Skarve's live S3 latency by **2.91×** (`6.48 s → 2.23 s`), remaining ~1.3× behind GDAL `/vsicurl/` (`1.71 s`) due to explicit conditional `HEAD` identity probes.
- **Single-band reads from a 20-band `row_group_v1` SKV** must decode all 20 bands in touched boundary tiles (use `payload_layout="band"` when single-band queries dominate).

Full scientific report, before/after `b4cc97f → 0.2.0` verification, raw CSV/JSON, and standalone interactive HTML dashboard:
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
