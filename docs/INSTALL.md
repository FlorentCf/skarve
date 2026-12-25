# Install Skarve

| For | Install | You get |
|---|---|---|
| Python 3.10 or later | `pip install skarve-engine==0.5.0` | `import skarve` and the command `skarve` |
| Node.js 20 or later | `npm install @skarve/engine@0.5.0` | `import { Skarve } from '@skarve/engine'`, with types |
| Rust | `cargo add skarve@0.5.0` | the library `raster_engine`, see the [Rust guide](rust.md) |
| Command line only | `cargo install skarve --version 0.5.0 --locked` | the command `raster-engine` |
| C | a build of the library, see [below](#build-and-test-from-source) | [`skarve_v05.h`](../include/skarve_v05.h), [`skarve_bulk.h`](../include/skarve_bulk.h), [`skarve_source_buffer.h`](../include/skarve_source_buffer.h) |

If a registry doesn't offer this version yet, [install it from a checkout](#from-a-checkout).

## Python

`pip` finds a finished package, a wheel, for these systems. It needs no compiler, no GDAL and no
other package:

| System | Processor | Oldest version |
|---|---|---|
| Linux | x86-64, ARM | glibc 2.17, such as CentOS 7, Debian 8 or Ubuntu 14.04 |
| Alpine Linux | x86-64, ARM | musl 1.2, such as Alpine 3.13 |
| macOS | Apple silicon | macOS 11 |
| macOS | Intel | macOS 10.12 |
| Windows | x86-64 | Windows 10 |

On other systems, `pip` builds Skarve [from source](#builds-from-source).

Statistics come as whatever table your program already uses: pandas, GeoPandas, Polars, PyArrow,
NumPy or a list. Zones can be GeoPackage, Shapefile, FlatGeobuf and GeoJSON files, and be moved
between WGS 84, its UTM zones and Web Mercator. For everything else that GDAL knows, there is

```sh
pip install "skarve-engine[geo]==0.5.0"
```

which also installs [GeoPandas](https://geopandas.org/), PyArrow and
[rasterio](https://rasterio.readthedocs.io/). With them, Skarve reads all vector files and all
rasters, and moves zones between any coordinate systems.

## What GDAL adds

Skarve reads GeoTIFF, COG, Zarr, SKV and arrays without GDAL. A build with GDAL 3.8 or later also
reads

- NetCDF files;
- [some TIFF files](sources-and-caching.md#tiff-files), such as those with JPEG or LERC compression.
  Without GDAL, `zonal_stats` in Python reads them through `rasterio` if that is installed;
- zones in all vector formats of GDAL. Without it, Node, Rust and the command line read GeoPackage,
  Shapefile, FlatGeobuf, GeoJSON and WKB files;
- the EPSG dataset, so that Node, Rust and the command line can also move zones between any
  coordinate systems.

The wheels are built without GDAL. To build one with GDAL, install
[GDAL and Rust](#builds-from-source) first:

```sh
SKARVE_GDAL=1 pip install --no-binary skarve-engine skarve-engine==0.5.0
```

`sk.call({"op": "backends"})["gdal"]` tells whether a build has GDAL.

## Builds from source

The npm package, `cargo install` and `pip` on a system without a wheel compile Skarve on your
machine. This takes a few minutes and needs

- [Rust](https://rustup.rs/), in the version that [`rust-toolchain.toml`](../rust-toolchain.toml)
  names or a later one;
- a C compiler: `build-essential` on Debian and Ubuntu, `xcode-select --install` on macOS, or the
  Build Tools for Visual Studio on Windows;
- GDAL 3.8 or later with its headers, if you want what [it adds](#what-gdal-adds).

`pip` and `npm` use GDAL if they find it, and otherwise build without it. These variables decide
instead:

| Variable | Effect |
|---|---|
| `SKARVE_GDAL=1` | Stop with an error if there is no GDAL |
| `SKARVE_GDAL=0` | Build without GDAL, even if there is one |
| `SKARVE_PURE_RUST=1` | Also build without the C libraries for DEFLATE and ZSTD. Their Rust counterparts are 2 to 5 times as slow |
| `CARGO_BUILD_JOBS=8` | Compile up to 8 files at once, instead of 2 |

`cargo` doesn't look for GDAL but expects it. Tell it to build without, or without both:

```sh
cargo install skarve --version 0.5.0 --locked --no-default-features --features fast-codecs
cargo install skarve --version 0.5.0 --locked --no-default-features
```

### GDAL on Linux

```sh
sudo apt-get update
sudo apt-get install -y --no-install-recommends build-essential pkg-config libgdal-dev gdal-data
```

### GDAL on macOS

```sh
brew install gdal pkg-config
```

The Rust bindings know GDAL up to version 3.12 and also work with later ones, if told that it is
3.12. `pip` and `npm` do that. For `cargo`, set `GDAL_VERSION=3.12.0` yourself.

GDAL from Homebrew has its own copy of Apache Arrow. After Skarve has loaded it, `pyarrow` in the
same process may refuse to open files by name
(`Attempted to register factory for scheme 'file'`). Give it an open file, as in
`pyarrow.parquet.read_table(open(path, "rb"))`. Builds of Skarve without GDAL don't have this
problem.

### Windows (x64)

Install GDAL 3.8–3.12, for example from conda-forge:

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

### From a checkout

This builds the packages for the registries, in a clean Git checkout:

```sh
python3 -m venv .venv
.venv/bin/python -m pip install -r scripts/packaging-requirements.txt
.venv/bin/python scripts/package_registry_source.py --output-dir dist/registry-source
```

Then install the one you need:

```sh
python3 -m pip install dist/registry-source/skarve_engine-0.5.0.tar.gz
npm install /path/to/skarve/dist/registry-source/skarve-engine-0.5.0.tgz
cargo install --path . --locked
```

The [workflow for wheels](../.github/workflows/build-wheels.yml) also keeps its wheels for 14 days,
as files of each run on GitHub. [This](REGISTRY_PACKAGES.md#wheels) is how to build one yourself.

## Try generated data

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

Skarve itself needs neither NumPy nor rasterio. Python bulk typed-buffer operations additionally require NumPy; original source-window reads return Python `memoryview` objects without NumPy.

Leave `SKARVE_LIBRARY`, `RASTER_ENGINE_LIB`, `RASTER_ENGINE_LIBRARY`, and custom native-library overrides unset for ordinary installed use. A missing GDAL runtime raises an explicit loader error.

## Build and test from source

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

## Build the optional `exactextract` C++ backend

The default native build requires no C++ or GEOS headers. To additionally enable the pinned upstream `exactextract` 0.3.0 C++ backend, install `cmake`, a C++17 compiler (`g++`), and `libgeos-dev` matching your GDAL/GEOS runtime, then run:

```sh
python3 native/exactextract/fetch.py
python3 scripts/build.py --exactextract --target target/exactextract --test
```

`skarve backends` reports which backends are compiled into the active binary. See [`native/exactextract/README.md`](../native/exactextract/README.md) for offline and custom-header builds.

## Build source-only registry archives & audit

From a clean Git checkout:
```sh
python3 scripts/package_registry_source.py --output-dir dist/registry-source
python3 scripts/audit_publication.py --output dist/audit.json
```

See [registry package installation and publishing](REGISTRY_PACKAGES.md) and [distribution policy](../release/DISTRIBUTION.md).
