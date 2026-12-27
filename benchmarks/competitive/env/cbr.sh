#!/usr/bin/env bash
# The R wrapper compiles its own pinned controlledburn 0.3.1 core.
set -euo pipefail

base="$(realpath "$1")"
r="$base/r"
src="$base/cbr-src"
mkdir "$src" "$base/cbr-R"
curl -fsSL --retry 3 'https://codeload.github.com/mdsumner/cbr/tar.gz/daacf121dfd84179838229b9bb172c76f14fc972' -o "$base/cbr.tar.gz"
echo "e4890bab54680989362091bd2a13f71605ded5e7675f2b1f862b6bc4ed8c4abf  $base/cbr.tar.gz" | sha256sum --check
tar -xzf "$base/cbr.tar.gz" -C "$src" --strip-components=1
cd "$src"
lock="bba0bf31b3f11abf05c2ff6a393b7674bd33b1b0058d3fae0700ab26c0c058c2  src/rust/Cargo.lock"
echo "$lock" | sha256sum --check
export CONDA_PREFIX="$r" MAKEFLAGS="-j1" CARGO_BUILD_JOBS=2 R_LIBS_USER="$base/cbr-R"
export RUSTUP_TOOLCHAIN=1.98.1 PATH="$r/bin:$PATH" LD_LIBRARY_PATH="$r/lib/R/lib:$r/lib"
export PKG_CONFIG_PATH="$r/lib/pkgconfig" LIBRARY_PATH="$r/lib" CPATH="$r/include"
R CMD INSTALL --library="$base/cbr-R" .
echo "$lock" | sha256sum --check
Rscript --vanilla -e 'stopifnot(as.character(packageVersion("cbr"))=="0.1.0", as.character(packageVersion("wk"))=="0.9.5")'
