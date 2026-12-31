# Registry packages

Skarve **0.6.0** has a package for each of three registries:

- **PyPI**: `skarve-engine` (module `skarve`, command `skarve`), as source and as wheels
- **npm**: `@skarve/engine` (ESM, TypeScript declarations and the command `skarve`), with the source, and
  packages such as `@skarve/engine-linux-x64` with a finished library, which it depends on
- **crates.io**: `skarve` (library `raster_engine`, command `skarve`), as source

The source packages contain **no native binaries**. If there is no finished package for a system,
installing one compiles the included Rust crate with its locked dependencies. See
[Install Skarve](INSTALL.md) for what this needs.

## Finished packages

The [workflow for wheels](../.github/workflows/build-wheels.yml) builds a wheel for Python and a package for
npm for each of

- Linux with glibc 2.17 or later, on x86-64 and ARM;
- Alpine Linux and others with musl 1.2, on x86-64 and ARM;
- macOS on Apple silicon and Intel;
- Windows on x86-64.

It installs each wheel on such a system and runs the Python tests of [this list](../tests/portable.txt)
with it. It also tries the ones for Linux on CentOS 7 and Alpine, with the oldest and the newest
Python they support. For npm, [`check_npm_packages.py`](../scripts/check_npm_packages.py) is the registry
for all packages of Skarve, lets npm install the main one, and checks the results of the library and
of the command.

They work without GDAL and include both `fast-codecs` (`libdeflate` + `zstd`) and the
`geoparquet` 2.0/1.x engine by default (`--no-geoparquet` omits GeoParquet). They contain the
notices of everything that is compiled in, and nothing under the GPL or LGPL.
[`package_wheel.py`](../scripts/package_wheel.py) refuses binaries that need a library which is not
on every system of this kind, and names the wheel after the oldest system that its library runs on.
For the machine it runs on:

```sh
python3 -m pip install -r scripts/packaging-requirements.txt
python3 scripts/package_wheel.py --output-dir dist/finished
```

On Linux, the result needs the glibc of your machine or a later one. For older systems:

```sh
python3 -m pip install -r scripts/wheel-requirements.txt
python3 scripts/package_wheel.py --output-dir dist/finished --target x86_64-unknown-linux-gnu.2.17
```

Besides the wheel and the npm package, it makes an archive with the program `skarve`, the library and
the headers for C. `--skip-node` leaves out the package for npm, which needs npm.

## Testing local candidate archives

Build all three source packages from a clean Git checkout:

```sh
python3 scripts/package_registry_source.py --output-dir dist/registry-source
```

Verify checksums and install them into fresh environments:

```sh
(cd dist/registry-source && sha256sum -c SHA256SUMS)
python3 -m venv skarve-env
skarve-env/bin/python -m pip install ./dist/registry-source/skarve_engine-0.6.0.tar.gz
npm install ./dist/registry-source/skarve-engine-0.6.0.tgz
```

As long as the finished packages of this version are not on npm, the script `install.mjs` compiles the
library, so don't pass `--ignore-scripts`. With finished packages in the same folder,

```sh
python3 scripts/check_npm_packages.py dist/npm
```

installs and checks them. For Cargo, extract `skarve-0.6.0.crate` and run
`cargo install --path ./skarve-0.6.0 --locked`.

## Publishing workflow (maintainers)

1. Tag a verified clean commit on `main` matching `Cargo.toml` (for example `v0.6.0`).
2. Validate the tag on Linux, macOS, and Windows via GitHub Actions workflow `.github/workflows/release.yml` (`workflow_dispatch`, `tag: v0.6.0`).
3. **PyPI (`skarve-engine`)**: Dispatch `.github/workflows/publish-pypi-source.yml` with `tag: v0.6.0`. It builds and tests the source package and all wheels in unprivileged jobs, then publishes them together via PyPI Trusted Publishing in the `pypi` environment.
4. **crates.io (`skarve`)**: From the clean tagged checkout, run `cargo publish --locked`.
5. **npm (`@skarve/engine`)**: Take the packages from the same run as the wheels, which has installed and checked them on all systems. The one that depends on the others comes last. If one of the others is missing, Yarn cannot install it:

   ```sh
   gh run download RUN_ID --pattern 'npm-*' --dir dist/npm
   ls dist/npm/*/*.tgz   # 8 files
   for package in dist/npm/npm-*-*/*.tgz dist/npm/npm-engine/*.tgz; do npm publish "$package" --access public; done
   ```

Historical release receipts remain immutable under [`release/`](../release/).
