# Registry packages

Skarve **0.5.0** has a package for each of three registries:

- **PyPI**: `skarve-engine` (module `skarve`, command `skarve`), as source and as wheels
- **npm**: `@skarve/engine` (ESM and TypeScript declarations), as source
- **crates.io**: `skarve` (library `raster_engine`, command `raster-engine`), as source

The source packages contain **no native binaries**. Installing one compiles the included Rust crate
with its locked dependencies on your machine. See [Install Skarve](INSTALL.md) for what this needs.

## Wheels

The [workflow for wheels](../.github/workflows/build-wheels.yml) builds a wheel for each of

- Linux with glibc 2.17 or later, on x86-64 and ARM;
- Alpine Linux and others with musl 1.2, on x86-64 and ARM;
- macOS on Apple silicon and Intel;
- Windows on x86-64.

It installs each wheel on such a system and runs the Python tests of [this list](../tests/portable.txt)
with it. It also tries the ones for Linux on CentOS 7 and Alpine, with the oldest and the newest
Python they support.

A wheel works without GDAL. It contains the notices of everything that is compiled in, and nothing
under the GPL or LGPL. [`package_wheel.py`](../scripts/package_wheel.py) refuses binaries that need
a library which is not on every system of this kind, and names the wheel after the oldest system
that its binaries run on. For the machine it runs on:

```sh
python3 -m pip install -r scripts/packaging-requirements.txt
python3 scripts/package_wheel.py --output-dir dist/wheel --skip-node
```

On Linux, that wheel needs the glibc of your machine or a later one. For older systems:

```sh
python3 -m pip install -r scripts/wheel-requirements.txt
python3 scripts/package_wheel.py --output-dir dist/wheel --skip-node --target x86_64-unknown-linux-gnu.2.17
```

Without `--skip-node`, it also makes an npm package with the library inside. Either way, it makes an
archive with the command line tool.

## Testing local candidate archives

Build all three source packages from a clean Git checkout:

```sh
python3 scripts/package_registry_source.py --output-dir dist/registry-source
```

Verify checksums and install them into fresh environments:

```sh
(cd dist/registry-source && sha256sum -c SHA256SUMS)
python3 -m venv skarve-env
skarve-env/bin/python -m pip install ./dist/registry-source/skarve_engine-0.5.0.tar.gz
npm install ./dist/registry-source/skarve-engine-0.5.0.tgz
```

Don't pass `--ignore-scripts` to npm, because the script `install.mjs` compiles the library. For
Cargo, extract `skarve-0.5.0.crate` and run `cargo install --path ./skarve-0.5.0 --locked`.

## Publishing workflow (maintainers)

1. Tag a verified clean commit on `main` matching `Cargo.toml` (for example `v0.5.0`).
2. Validate the tag on Linux, macOS, and Windows via GitHub Actions workflow `.github/workflows/release.yml` (`workflow_dispatch`, `tag: v0.5.0`).
3. **PyPI (`skarve-engine`)**: Dispatch `.github/workflows/publish-pypi-source.yml` with `tag: v0.5.0`. It builds and tests the source package and all wheels in unprivileged jobs, then publishes them together via PyPI Trusted Publishing in the `pypi` environment.
4. **crates.io (`skarve`)**: From the clean tagged checkout, run `cargo publish --locked`.
5. **npm (`@skarve/engine`)**: Build the verified candidate tarball with `python3 scripts/package_registry_source.py --output-dir dist/registry-source` and publish with `npm publish dist/registry-source/skarve-engine-0.5.0.tgz --access public`.

Historical release receipts remain immutable under [`release/`](../release/).
