# Install Skarve

Skarve **0.5.0** builds and runs on **Linux, macOS, and Windows** either in **100% pure-Rust zero-C-dependency mode** (`--no-default-features` / `SKARVE_PURE_RUST=1` / prebuilt wheels via `scripts/package_wheel.py`) or with **GDAL 3.8+** development headers and a pinned Rust toolchain ([`rust-toolchain.toml`](../rust-toolchain.toml)).

- **Python (`skarve-engine`)**: Python 3.10+ (`import skarve`, plus installs the `skarve` CLI)
- **Node.js / TypeScript (`@skarve/engine`)**: Node 20+ (default export and named `Skarve`/`RasterEngine` exports, bundled `.d.ts` types)
- **Rust (`skarve` crate / `raster_engine` library + `raster-engine` CLI)**: Rust edition 2024
- **C ABI**: [`include/skarve_v05.h`](../include/skarve_v05.h), [`include/skarve_bulk.h`](../include/skarve_bulk.h), [`include/skarve_source_buffer.h`](../include/skarve_source_buffer.h)

> **Source-built & prebuilt options**: Published registry source packages on PyPI, npm, and crates.io compile the locked Rust core locally (`SKARVE_PURE_RUST=1` compiles without GDAL/PROJ; default mode links system GDAL 3.8+). Zero-C-dependency prebuilt wheels, Node prebuilts, and standalone CLI archives can also be built directly via `python3 scripts/package_wheel.py --output-dir dist/prebuilt` (or `.github/workflows/build-wheels.yml`). See [registry package details](REGISTRY_PACKAGES.md) and [external runtime licenses](RUNTIME_LICENSES.md).

## 1. Install system prerequisites

### Pure-Rust zero-C-dependency mode (no GDAL required)
If your workloads use GeoTIFF/BigTIFF/COG, Zarr v2/v3, SKV, virtual Mosaics, in-memory arrays, and WGS84 / WebMercator / UTM Zones 1–60 N/S reprojection, you only need [Rust (`rustup`)](https://rustup.rs/) — set `SKARVE_PURE_RUST=1` when installing Python/Node from source or pass `--no-default-features` to Cargo. In Python, zones in any other CRS can be moved if `pyproj` is installed, which comes with GeoPandas.

### Linux (Ubuntu / Debian, with optional GDAL 3.8+ fallback)
```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends \
  build-essential pkg-config libgdal-dev gdal-data libdeflate-dev
```
`libdeflate-dev` is optional and auto-detected on Linux to accelerate GeoTIFF and SKV deflate decoding; when absent, Skarve falls back cleanly to its built-in pure-Rust SIMD `zlib-rs` decoder.

### macOS (Apple Silicon or Intel)
```sh
brew install gdal pkg-config
```
The Python (`setup.py`) and Node (`install.mjs`) source installers automatically detect Homebrew GDAL 3.13+ and set `GDAL_VERSION=3.12.0` for `gdal-sys` ABI compatibility. If building directly with `cargo` against Homebrew GDAL 3.13+, export `GDAL_VERSION=3.12.0`.

GDAL from Homebrew has its own copy of Apache Arrow. After Skarve has loaded it, `pyarrow` in the same process may refuse to open files by name (`Attempted to register factory for scheme 'file'`). Give it an open file, as in `pyarrow.parquet.read_table(open(path, "rb"))`. Builds of Skarve without GDAL don't have this problem.

### Windows (x64)
Install GDAL 3.8–3.12 (for example via Conda/Micromamba `conda-forge`):
```powershell
conda create -y -p C:\skarve-gdal -c conda-forge "libgdal>=3.8,<3.13" "gdal>=3.8,<3.13"
$gdalHome = "C:\skarve-gdal\Library"
if (!(Test-Path "$gdalHome\lib\gdal_i.lib") -and (Test-Path "$gdalHome\lib\gdal.lib")) {
  Copy-Item "$gdalHome\lib\gdal.lib" "$gdalHome\lib\gdal_i.lib"
}
$env:GDAL_HOME = $gdalHome
$env:GDAL_INCLUDE_DIR = "$gdalHome\include"
$env:GDAL_LIB_DIR = "$gdalHome\lib"
$env:GDAL_DATA = "$gdalHome\share\gdal"
$env:GDAL_DRIVER_PATH = "$gdalHome\lib\gdalplugins"
$env:PROJ_DATA = "$gdalHome\share\proj"
$env:PATH = "$gdalHome\bin;$env:PATH"
```
Also install the Rust toolchain via [rustup](https://rustup.rs/) (MSVC toolchain on Windows).

## 2. Install Skarve

```sh
# Python + `skarve` CLI (use a fresh virtual environment; prefix SKARVE_PURE_RUST=1 for zero-GDAL build)
python3 -m venv .venv
.venv/bin/python -m pip install skarve-engine==0.5.0
.venv/bin/skarve --version

# Node.js / TypeScript
npm install @skarve/engine@0.5.0

# Rust CLI (append --no-default-features for zero-GDAL build)
cargo install skarve --version 0.5.0 --locked
```

### From a checkout

If a registry doesn't offer this version yet, build its packages from the source.
Run this in a clean Git checkout:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/packaging-requirements.txt
.venv/bin/python scripts/package_registry_source.py --output-dir dist/registry-source
```

Then install the one you need. As above, `SKARVE_PURE_RUST=1` builds it without GDAL:

```sh
python3 -m pip install dist/registry-source/skarve_engine-0.5.0.tar.gz
npm install /path/to/skarve/dist/registry-source/skarve-engine-0.5.0.tgz
cargo install --path . --locked
```

Rust library consumers add `skarve = "0.5.0"` to `Cargo.toml` and import `raster_engine::{Skarve, CarveOptions, ...}`. See [the Rust guide](rust.md).

Normal source operations require neither NumPy nor rasterio. Python bulk typed-buffer operations additionally require NumPy; original source-window reads return Python `memoryview` objects without NumPy.

Leave `SKARVE_LIBRARY`, `RASTER_ENGINE_LIB`, `RASTER_ENGINE_LIBRARY`, and custom native-library overrides unset for ordinary installed use. A missing GDAL runtime raises an explicit loader error.

## 3. Try generated data

From a source checkout with Skarve installed, generate a self-contained mathematical fixture (no external downloads or credentials required):

```sh
python -m pip install numpy rasterio
python examples/generate_fixtures.py example-data
skarve carve example-data/original.tif example-data/polygon.json \
  --crs EPSG:3857 --bands 0 --metrics sum,support,mean,min,max,count
python examples/python_source.py --fixture example-data/fixture.json --index python-index
node examples/node_source.mjs example-data/fixture.json node-index
python examples/python_bulk.py
node examples/node_bulk.mjs
```

See [Getting started](getting-started.md) and [WORKFLOWS.md](WORKFLOWS.md) for direct COG/GeoTIFF, remote HTTP/S3/R2, SKV snapshot, and batch `cleave` examples.

## 4. Build and test from source

```sh
git clone https://github.com/FlorentCf/skarve.git
cd skarve
cargo fmt --all --check
cargo test --locked
cargo build --locked --release
```

For full Python + Node development checks and packaging:
```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/packaging-requirements.txt -r scripts/test-requirements.txt
npm ci --ignore-scripts --prefix bindings/node
.venv/bin/python scripts/build.py --test
.venv/bin/python -m pytest -q tests
node --test bindings/node/*.test.mjs bindings/node/test.mjs
```

## 5. Build the optional `exactextract` C++ backend

The default native build requires no C++ or GEOS headers. To additionally enable the pinned upstream `exactextract` 0.3.0 C++ backend, install `cmake`, a C++17 compiler (`g++`), and `libgeos-dev` matching your GDAL/GEOS runtime, then run:

```sh
python3 native/exactextract/fetch.py
python3 scripts/build.py --exactextract --target target/exactextract --test
```

`skarve backends` reports which backends are compiled into the active binary. See [`native/exactextract/README.md`](../native/exactextract/README.md) for offline and custom-header builds.

## 6. Build source-only registry archives & audit

From a clean Git checkout:
```sh
python3 scripts/package_registry_source.py --output-dir dist/registry-source
python3 scripts/audit_publication.py --output dist/audit.json
```

See [registry package installation and publishing](REGISTRY_PACKAGES.md) and [distribution policy](../release/DISTRIBUTION.md).
