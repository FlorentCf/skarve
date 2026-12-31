# Source-built registry packages

Skarve **0.5.0** publishes three source-only registry packages:
- **Rust crate**: `skarve` on crates.io (library name `raster_engine`, CLI binary `raster-engine`)
- **Python sdist**: `skarve-engine` on PyPI (module `skarve`, CLI binary `skarve`)
- **Node.js tarball**: `@skarve/engine` on npm (ESM + TypeScript declarations)

The archives contain **no prebuilt native binaries**. Installing the Python or npm package compiles the included locked Rust crate on your machine using `cargo build --locked --release`.

## Supported platforms & prerequisites

Source builds are tested in CI on **Linux (`x86_64`)**, **macOS (`arm64`)**, and **Windows (`x64`)**.

Prerequisites on the installing machine:
- **Rust** (toolchain declared in `rust-toolchain.toml`, installed via `rustup`)
- **GDAL 3.8+ development headers** and C linker:
  - **Ubuntu / Debian**: `sudo apt-get install --no-install-recommends build-essential pkg-config libgdal-dev gdal-data libdeflate-dev python3-venv python3-dev` (`libdeflate-dev` is optional; falls back to pure-Rust SIMD `zlib-rs`)
  - **macOS**: `brew install gdal pkg-config` (Homebrew GDAL 3.13+ is handled automatically by `setup.py` and `install.mjs`)
  - **Windows**: `conda-forge` `libgdal>=3.8,<3.13` with `GDAL_HOME`, `GDAL_INCLUDE_DIR`, `GDAL_LIB_DIR`, `GDAL_DATA`, `GDAL_DRIVER_PATH`, `PROJ_DATA` set and `%GDAL_HOME%\bin` on `PATH` (see [INSTALL.md](INSTALL.md))
- **Python 3.10+** (for `skarve-engine`) and/or **Node.js 20+** (for `@skarve/engine`)

## Installing published packages

```sh
# Python + `skarve` CLI (prefix SKARVE_GEOPARQUET=1 to enable GeoParquet 2.0/1.x;
# prefix SKARVE_PURE_RUST=1 to build without GDAL/PROJ)
python3 -m venv skarve-env
skarve-env/bin/python -m pip install skarve-engine==0.5.0
skarve-env/bin/skarve --version

# Node.js / TypeScript (do NOT pass --ignore-scripts; install.mjs compiles the native core;
# set SKARVE_GEOPARQUET=1 to include GeoParquet 2.0/1.x support)
npm install @skarve/engine@0.5.0

# Rust CLI (add --features geoparquet for GeoParquet 2.0/1.x; add --no-default-features for zero-GDAL)
cargo install skarve --version 0.5.0 --locked --features geoparquet
raster-engine --version
```

Rust library consumers add `skarve = "0.5.0"` (or `skarve = { version = "0.5.0", features = ["geoparquet"] }`) to `Cargo.toml`. Prebuilt zero-GDAL wheels and standalone CLI archives produced by `scripts/package_wheel.py` (`.github/workflows/build-wheels.yml`) enable `--features geoparquet` by default with 100% permissive licenses and zero GDAL/PROJ/GEOS/GPL/LGPL linkage (pass `--no-geoparquet` for minimal core-only wheels).

## Testing local candidate archives

Build all three source-only archives from a clean Git checkout:
```sh
python3 scripts/package_registry_source.py --output-dir dist/registry-source
```

Verify checksums and install locally into fresh environments:
```sh
(cd dist/registry-source && sha256sum -c SHA256SUMS)
skarve-env/bin/python -m pip install ./dist/registry-source/skarve_engine-0.5.0.tar.gz
npm install ./dist/registry-source/skarve-engine-0.5.0.tgz
```

For Cargo, extract `skarve-0.5.0.crate` and run `cargo install --path ./skarve-0.5.0 --locked`. Both Python and npm installers limit Cargo to `CARGO_BUILD_JOBS=2` by default (override via `CARGO_BUILD_JOBS`) and check for `cargo` and GDAL headers before compiling.

## Publishing workflow (maintainers)

1. Tag a verified clean commit on `main` matching `Cargo.toml` (for example `v0.5.0`).
2. Validate the tag on Linux, macOS, and Windows via GitHub Actions workflow `.github/workflows/release.yml` (`workflow_dispatch`, `tag: v0.5.0`).
3. **PyPI (`skarve-engine`)**: Dispatch `.github/workflows/publish-pypi-source.yml` with `tag: v0.5.0`. It rebuilds and verifies the sdist in an unprivileged build job, then publishes via PyPI Trusted Publishing in the `pypi` environment.
4. **crates.io (`skarve`)**: From the clean tagged checkout, run `cargo publish --locked`.
5. **npm (`@skarve/engine`)**: Build the verified candidate tarball with `python3 scripts/package_registry_source.py --output-dir dist/registry-source` and publish with `npm publish dist/registry-source/skarve-engine-0.5.0.tgz --access public`.

Historical release receipts remain immutable under [`release/`](../release/).
