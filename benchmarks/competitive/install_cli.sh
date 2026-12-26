#!/usr/bin/env bash
# Build the published exactextract CLI with TBB against the pinned GDAL/GEOS stack.
# Usage: bash install_cli.sh GDAL_PREFIX EMPTY_BUILD_PREFIX [JOBS]
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
gdal=$(realpath "$1")
mkdir -p "$2"
root=$(realpath "$2")
cd "$root"
mkdir src build tbb build/CLI11
curl -fsSL --retry 3 'https://codeload.github.com/isciences/exactextract/tar.gz/94f5882ad6904d9d44d9199164d671fa48dc78eb' -o exactextract.tar.gz
echo 'd6b72056342bfa89839da2436575abaa1ad0cdd177e9901ec1abd5b74aee0c0e  exactextract.tar.gz' | sha256sum --check
tar -xzf exactextract.tar.gz --strip-components=1 -C src
curl -fsSL --retry 3 'https://github.com/CLIUtils/CLI11/releases/download/v2.3.2/CLI11.hpp' -o build/CLI11/CLI11.hpp
echo 'ba83806399a66634ca8f8d292df031e5ed651315ceb9a6a09ba56f88d75f1797  build/CLI11/CLI11.hpp' | sha256sum --check
python -m pip install --only-binary=:all: --ignore-installed --no-deps --require-hashes --prefix "$root/tbb" \
    -r "$here/env/wheels/tbb.lock"
cmake -S src -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_TEST=OFF -DBUILD_PYTHON=OFF \
    -DBUILD_DOC=OFF -DBUILD_PARALLEL_TBB=ON -DCMAKE_PREFIX_PATH="$gdal;$root/tbb" \
    -DCMAKE_BUILD_RPATH="$gdal/lib;$root/tbb/lib"
cmake --build build --parallel "${3:-2}"
test -x build/exactextract
ldd build/exactextract
LD_LIBRARY_PATH="$gdal/lib:$root/tbb/lib" build/exactextract --help
