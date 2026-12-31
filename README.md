<p align="left"><img src="assets/brand/SKARVE%20primary%20logo.svg" alt="Skarve" width="370"></p>

**What the pixels of a raster are like in each of your polygons: exact at the edges, for any number of zones, and fast.**

```python
from skarve import zonal_stats

table = zonal_stats("counties.gpkg", "elevation.tif", ["mean", "max", "p90"], include="name")
```

```text
      name        mean    max    p90
0  Ardenne  412.306817  694.0  563.0
1  Condroz  248.119402  352.0  301.0
```

The default result is a pandas DataFrame. For a list of dictionaries with just Skarve installed, add `output="records"`. You can [try a two-pixel example](docs/getting-started.md#try-it-without-data-files) before opening your own files.

Skarve is an engine for zonal statistics, written in Rust, for Linux, macOS and Windows. The same call exists in [Python](docs/zonal-stats.md), in [Node.js](docs/node.md#statistics-of-many-zones) (`zonalStats`), in [Rust](docs/rust.md#statistics-of-many-zones) (`ZonalStats`) and on the [command line](docs/cli.md#statistics-of-zones):

```sh
skarve zonal-stats counties.gpkg elevation.tif --stats mean,max,p90 --include name --output result.csv
```

- **Exact.** A pixel that lies partly in a zone counts with exactly the part that does. Neither the number of threads nor the other zones change a digit of a result. See [Numerical contracts](docs/NUMERICS.md).
- **Fast.** 10,000 zones on a raster of 100 million pixels take 0.3 seconds on 4 cores, and a million zones 2.3 seconds. See [How fast](#how-fast).
- **Any size.** Skarve reads one group of blocks after the other, so a raster can be much larger than the memory, and a zone can cover all of it.
- **Takes what you have.** [Zones](docs/zonal-stats.md#zones) from GeoPackage, Shapefile, FlatGeobuf, GeoParquet and GeoJSON files, GeoPandas, Shapely, WKB, Arrow or Polars. [Rasters](docs/zonal-stats.md#rasters) from GeoTIFF, COG and Zarr files, NumPy, xarray, dask, rasterio or typed arrays, also thousands of files as one (`"tiles/*.tif"`). Tables come as pandas, GeoPandas, Polars, Arrow or files.
- **From any server or bucket.** Rasters and zones can stay on a web server, or in a public or private bucket of Amazon S3, Google Cloud Storage, Azure or Cloudflare R2 (`"s3://bucket/dem.tif"`). Skarve finds the keys that other programs use, and only downloads the parts of a raster that it needs, many at the same time. See [Files in buckets](docs/sources-and-caching.md#files-in-buckets) and [Rasters on a server](docs/sources-and-caching.md#rasters-on-a-server).
- **More than means.** [Medians and other percentiles](docs/zonal-stats.md#statistics), the most common class, the share or area of each class, [areas on the ground](docs/zonal-stats.md#areas-on-the-ground) in m², and [weights](docs/zonal-stats.md#weights) from another raster, such as numbers of people.
- **Careful.** Zones and rasters in different coordinate systems are an error unless you allow to move the zones, and so are zones whose area isn't clear. Moved zones keep their course, also around a pole or [across the edge of a map](docs/polygons.md#zones-in-another-crs).
- **Knows where things are.** [More than 11,500 coordinate systems](docs/coordinate-systems.md) of EPSG and Esri, any definition as WKT, PROJJSON or PROJ string, and the grids of weather models and satellites, without GDAL or PROJ.

For repeated queries you can keep a raster open, process many slices in one job (`cleave`), combine results from several computers, or use tile summaries (SKV) to skip reads. See [For servers and large systems](#for-servers-and-large-systems).

## Install

To try this checkout before the 0.6.0 packages are available, follow [From a checkout](docs/INSTALL.md#from-a-checkout). For a published release, use the command for your language.

```sh
# Python 3.10+ with the DataFrame output shown above
python -m pip install skarve-engine==0.6.0 pandas

# Node.js 20+ / TypeScript, also with the command `skarve`
npm install @skarve/engine@0.6.0

# Only the command `skarve`
uv tool install skarve-engine==0.6.0
```

The [prebuilt packages](docs/INSTALL.md#finished-packages) run without GDAL or a compiler. In Python you can omit `pandas` for records, CSV or JSON. Try `python -m skarve smoke` to check the installation. The result includes `"ok":true` and a fractional sum of 2.

Rust programs add `skarve = "0.6.0"` to `Cargo.toml` and import `raster_engine::{ZonalStats, Skarve, ...}`. See the [Rust guide](docs/rust.md) and [what GDAL adds](docs/INSTALL.md#what-gdal-adds).

## How fast

Seconds for the mean, the smallest and the largest pixel of every zone, on a raster of 100 million pixels and 4 cores. These are the fastest of four runs, except for exactextract and GDAL on a million zones, which ran once.

| | 10,000 small zones | 10,000 medium | 500 large | 1,000,000 small |
|---|---:|---:|---:|---:|
| **Skarve** in Python | **0.25** | **0.31** | **0.30** | **2.3** |
| Skarve in Python, 1 thread | 0.83 | 1.05 | 0.88 | 5.7 |
| exactextract 0.3.0 in Python | 2.83 | 4.47 | 4.14 | 108 |
| **`skarve zonal-stats`** | **0.25** | **0.30** | **0.29** | **2.2** |
| `gdal raster zonal-stats` 3.12 | 0.74 | 2.12 | 2.59 | 15.8 |

All of them count the covered part of each pixel, and agree to 9 digits. The medians of the 500 large zones take 0.42 s, and 25 s with exactextract. [How fast Skarve is](docs/performance.md) says how this was measured, how to repeat it, and what makes a query fast.

The [benchmark suite](#reproducible-sota-benchmark-results-v050) below compares more programs on public rasters, with one zone or one batch at a time.

## For servers and large systems

- **One raster, many questions.** A `Source` stays open between queries, keeps decoded tiles, and answers a single zone with all details (`carve`).
- **Many zones and many slices in one job** (`cleave`), such as all months of 20 years, with [results in pages](docs/batch.md) as JSON or Arrow without copies (`cleave_arrow`, `cleave_dataframe`, `re_cleave_arrow` in C).
- **Several computers.** `carve_partial` measures a part of a raster, and `merge_partials` adds up [checksummed partial results](docs/batch.md#one-zone-several-workers) in any order.
- **SKV snapshots.** [`compile`](docs/skv.md) writes a raster into one lossless file with summaries of its tiles. For a mean, `carve` can use summaries for the entire interior of a zone. For a median, it also reads interior tiles whose values could change the answer.
- **Bounded and careful.** Requests, downloads and memory have limits, queries can be cancelled, and a file that changes during a query is an error. See [Sources and caching](docs/sources-and-caching.md) and [Limitations](docs/limitations.md).

## One zone, with all details

### Python

```python
from skarve import Skarve

zone = {
    "type": "Polygon",
    "coordinates": [[[4.30, 50.80], [4.45, 50.80], [4.45, 50.90], [4.30, 50.90], [4.30, 50.80]]],
}

with Skarve() as engine:
    # A file, an address on a server, or an SKV snapshot
    with engine.infuse("elevation_cog.tif") as source:
        result = source.carve(
            zone=zone,           # GeoJSON dict, Shapely geometry, or raw WKB bytes
            crs="EPSG:4326",
            reproject=True,      # Move the zone to the CRS of the raster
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

### Command line

```sh
# Any raster, as it is
skarve carve elevation_cog.tif polygon.geojson --crs EPSG:4326 --reproject \
  --bands 0 --metrics sum,support,mean,min,max

# For many queries on one raster: compile it once into an SKV snapshot, which is lossless
skarve compile elevation_cog.tif --output elevation.skv \
  --chunk-edge 64 --band-group 4 --codec deflate --predictor byte_delta_v1
skarve carve elevation.skv polygon.geojson --crs EPSG:4326 --reproject \
  --bands 0 --metrics sum,support,mean,min,max
```

Without a raster at hand, make a small one:

```sh
python examples/generate_fixtures.py example-data
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max
```

---

## Reproducible SOTA Benchmark Results (`v0.5.0`)

Skarve includes an independent, scientifically neutral benchmark suite under [`benchmarks/sota/`](benchmarks/sota/README.md) executed on **free standard GitHub Actions runners (`ubuntu-24.04`)** across 4 real public datasets (ESA WorldCover 10 m 1.296B px, Copernicus DEM 30 m, WorldPop 100 m 1-band & 20-band), 40 workloads (34 single-core + 6 multi-core Category I), and 19 engine configurations (`exactextract 0.3.0`, `GDAL 3.13.3 + GEOS 3.14.1 --pixels fractional`, `R terra 1.9.50`, plus Class 2 discrete-center baselines kept strictly separate).

Verified run: [GitHub Actions Run #51380520138](https://github.com/FlorentCf/skarve/actions/runs/51380520138) (`AMD EPYC 9V74`, 4 vCPU, 15.6 GiB RAM, **0 Skarve errors**, **0 median Class 1 losses across all 40 workloads**, **`0.00e+00` error** vs independent Shapely float64 oracle and **`0.00e+00`** 1-core vs 4-core multi-thread parity). Speedups below compare Skarve against the **fastest eligible non-Skarve Class 1 (exact fractional) competitor** per workload (`competitor_ms / skarve_ms`).

The tables below reflect archived run `#51380520138` (`055da9b`). Post-fix re-verification on `0d5a4f5` ([GitHub Actions Run #51982597873](https://github.com/FlorentCf/skarve/actions/runs/51982597873)) confirmed **0 Skarve errors**, **0 median Class 1 losses**, **72/72 exact inverted-CDF quantile oracle matches (`0` mismatches)**, and **4.86×** native / **7.12×** SKV geometric mean speedups across the corrected adversarial suite.

### Single-Core Apples-to-Apples (`SKARVE_THREADS=1`, 0 losses across both Native COGs & SKV)

| Workload Family (Class 1 Exact Fractional, 1 Core) | Workloads | Skarve Native (Unprepared COG) | Skarve SKV (With Summaries) | Key Finding |
|---|---:|---|---|---|
| **10 m WorldCover Area Scaling** (`1–48 km`, up to 135M px) | 5 | **16.90×** geo mean (**5W/0L**) | **25.57×** geo mean (**5W/0L**) | **43.24×** on plain COG (`84.0 ms` vs `3.63 s` GDAL / `4.99 s` exactextract); **93.78×** on SKV (`38.5 ms`, $\alpha = 0.372$) |
| **Single-Band Interactive** (DEM, WorldCover, WorldPop) | 6 | **6.42×** geo mean (**6W/0L**) | **10.95×** geo mean (**6W/0L**) | **17.74×** on complex WorldCover (`19.3 ms` vs `344 ms`); **18.62×** SKV on 35 km DEM (`15.8 ms` vs `294 ms`) |
| **Repeated Interactive Queries** (25 polygons / open source) | 3 | **5.77×** geo mean (**3W/0L**) | **6.47×** geo mean (**3W/0L**) | **35.29×** native / **24.62×** SKV on 10 m WorldCover (`128 ms` / `182 ms` vs `4.48 s`); **5.25×** SKV on DEM |
| **Adversarial Suite** (subpixel, median/quantiles, high-vertex) | 5 | **5.31×** geo mean (**5W/0L**) | **7.06×** geo mean (**5W/0L**) | **4.68×** native / **5.58×** SKV on exact median+quantiles; **17.77×** native / **12.88×** SKV on 6,000-vertex WorldCover |
| **Shared-Scan Batch (`cleave`)** (581 municipalities & 1,000 H3 hexes) | 4 | **4.29×** geo mean (**4W/0L**) | **3.68×** geo mean (**4W/0L**) | **8.47×** on 1k WorldCover hexes (`482 ms` vs `4.08 s`); **3.39×** SKV / **3.34×** native on 20-band admin (`919 ms` vs `3.11 s`) |
| **Sum-Only vs R `terra` & GDAL/exactextract** | 3 | **3.81×** geo mean (**3W/0L**) | **4.50×** geo mean (**3W/0L**) | **4.58×** native / **9.21×** SKV single DEM; `terra-exact` timed out (>90 s) on 581-zone batches |
| **Remote WAN HTTP (`35 ms` RTT, metered)** | 3 | **2.40×** geo mean (**3W/0L**) | **1.98×** geo mean (**3W/0L**) | **3.96×** native (`250 ms`) & **1.28×** SKV (`772 ms`, 9.3× less data) on DEM; **3.43×** SKV `row_group_v1` on 20-band (`262 ms`, 7 reqs) |
| **20-Band Demographics** (WorldPop Belgium, single query) | 3 | **1.87×** geo mean (**3W/0L**) | **4.71×** geo mean (**3W/0L**) | **7.40×** SKV on small 20-band (`13.9 ms` vs `103 ms`), **4.69×** on large (`88.8 ms` vs `415 ms`); native beats GDAL on all 3 |
| **Live AWS S3 HTTPS COGs** (WorldCover & DEM) | 2 | **1.07×** geo mean (**1W/0L/1I**) | — | **1.09×** win on live S3 WorldCover (`1.74 s` vs `1.92 s`); `1.04×` faster median on live S3 DEM (`1.68 s` vs `1.74 s`) |

### Multi-Core Scaling (Category I, `SKARVE_THREADS=auto` on 4 vCPU, 6/6 wins)

| Multi-Core Workload (4 vCPU) | Skarve Native (4T) | Skarve SKV (4T) | GDAL 3.13 MT (4T) | `exactextract` (1T) | Speedup vs GDAL-MT / `exactextract` |
|---|---:|---:|---:|---:|---|
| **WorldCover 10 m 48 km** (135M px) | **38.4 ms** | **23.2 ms** | 3,509.4 ms | 4,963.0 ms | **91.3×** / **129.2×** (SKV **151.4×** / **214.1×**) |
| **WorldCover 1,000 H3 Hex Batch** | **244.9 ms** | 372.2 ms | 4,269.6 ms | 6,130.8 ms | **17.4×** / **25.0×** |
| **Copernicus DEM 30 m 35 km** | **23.4 ms** | **9.1 ms** | 213.0 ms | 300.8 ms | **9.1×** / **12.9×** (SKV **23.5×** / **33.2×**) |
| **Copernicus DEM 581 Admin Batch** | **208.3 ms** | 276.7 ms | 1,484.6 ms | 2,744.4 ms | **7.1×** / **13.2×** |
| **WorldPop 20-Band 45 km** | **63.7 ms** | **28.2 ms** | 229.0 ms | 528.8 ms | **3.6×** / **8.3×** (SKV **8.1×** / **18.7×**) |
| **WorldPop 20-Band 581 Admin Batch** | **397.2 ms** | 408.0 ms | 6,143.5 ms | 3,104.6 ms | **15.5×** / **7.8×** |

Skarve also uses the **lowest peak RSS** of all Class 1 engines: **52.5 MiB** median (`skarve-skv`, **102.6 MiB** on 4 threads) and **67.8 MiB** median (`skarve-native`, **114.0 MiB** on 4 threads) vs `171.2 MiB` (`gdal-zonal-frac`), `192.7–351.9 MiB` (`exactextract`, up to `855 MiB` on 20-band admin), and `360.6 MiB` (`terra-exact`, up to `1.59 GiB`).

**Honest scope & remaining trade-offs:**
- **One-shot queries (`N = 1`)**: Multi-core SIMD SKV compilation in `v0.5.0` cut 1.30B-pixel WorldCover 10 m compilation from `26.15 s` down to **`12.77 s`** (`N*` break-even vs GDAL/exactextract dropped to **75 queries** on WorldCover, **164** on DEM, and **343** on 20-band WorldPop); use direct `skarve-native` (faster than all competitors across all native workloads with zero preprocessing) for one-off rasters, and optional SKV for repeated serving and `9.3×` lower object-storage egress.
- **Live AWS S3 DEM (`catG2_live_s3_dem`)**: `skarve-native-http-tuned` achieves a faster median (`1.68 s` vs `1.74 s` `exactextract`/`gdal` = `1.04×`) using only 2 GETs + 1 final `HEAD`, which remains statistically tied (`ns`) within live internet RTT variance.
- **Order-statistic pruning & row-group trade-offs**: Exact unweighted `median`/`quantiles` prune non-straddling interior SKV tiles via `measure_order_stats` and take any pixel count when `quantile_max_samples` is omitted ([limits](docs/NUMERICS.md#quantiles)), while explicit `quantile_max_samples` caps continue to fail closed; single-band queries against a 20-band `row_group_v1` SKV decode all 20 bands per touched boundary tile (use `payload_layout=band` when single-band queries dominate).

Full scientific report, historical archives (`baseline_b4cc97f` → `v0.2.0` → `v0.3.0` → `v0.4.0` → `v0.5.0`), raw CSV/JSON, and standalone interactive HTML dashboard:
- [**Full SOTA Report (`REPORT.md`)**](benchmarks/sota/results/REPORT.md) · [**Interactive Dashboard (`dashboard.html`)**](benchmarks/sota/results/dashboard.html) · [**Protocol & Reproduction**](benchmarks/sota/README.md) · [**Earlier Native-SKV Archive**](benchmarks/native-skv/REPORT.md)

---

## Documentation Map (Humans & AI Agents)

| Audience / Topic | Start Here |
|---|---|
| **AI Coding Agents & Contributors** | [**`AGENTS.md`**](AGENTS.md) — module map, non-negotiable invariants, exact build/test/audit commands, release checklist |
| **Getting Started & Installation** | [Getting Started](docs/getting-started.md) · [Installation Guide (Linux/macOS/Windows)](docs/INSTALL.md) · [Registry Packages](docs/REGISTRY_PACKAGES.md) |
| **Language Guides** | [Python](docs/python.md) · [Node.js / TypeScript](docs/node.md) · [Rust](docs/rust.md) · [CLI](docs/cli.md) · [C ABI (`skarve_v05.h`)](include/skarve_v05.h) |
| **Core Features** | [Statistics of Many Zones](docs/zonal-stats.md) · [How Fast Skarve Is](docs/performance.md) · [API Overview](docs/api.md) · [Shared Batch (`cleave`)](docs/batch.md) · [SKV Snapshots](docs/skv.md) · [SKV v0 Format Spec](docs/skv-format-v0.md) · [Source Windows & HTTP Limits](docs/source-windows.md) |
| **Contracts & Policies** | [Numerical Contracts](docs/NUMERICS.md) · [Backends & Optional `exactextract`](docs/backends.md) · [Coordinate Systems](docs/coordinate-systems.md) · [Limitations & Scope](docs/limitations.md) · [Ordered Source Selections](docs/ordered-source.md) |
| **GeoParquet 2.0** | [Audit](docs/geoparquet-audit.md) · [Architecture](docs/geoparquet-architecture.md) · [Benchmarks](docs/geoparquet-benchmarks.md) · [Examples](docs/geoparquet-examples.md) |
| **Runnable Examples** | [`examples/geoparquet_workflow.py`](examples/geoparquet_workflow.py) · [`examples/rust_skv.rs`](examples/rust_skv.rs) · [`examples/rust-consumer/`](examples/rust-consumer) · [`examples/python_skv.py`](examples/python_skv.py) · [`examples/node_skv.mjs`](examples/node_skv.mjs) |

---

## Authorship & License

Created by **Florent Chif**. Skarve combines independently authored systems engineering with attributed upstream libraries and established geospatial algorithms.

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Citation](CITATION.cff) · [Apache-2.0 License](LICENSE) · [Third-Party Notices](THIRD_PARTY.md) · [Distribution Policy](release/DISTRIBUTION.md).
