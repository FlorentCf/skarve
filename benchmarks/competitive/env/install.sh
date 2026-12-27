#!/usr/bin/env bash
# Build selected study components in a new scratch directory on x86-64 Linux.
# See ../REPRODUCE.md for the component order, prerequisites and disk usage.
set -euo pipefail

if (( $# < 2 )); then
    echo "Usage: bash env/install.sh WORK COMPONENT [COMPONENT ...]" >&2
    exit 2
fi
root=$(cd "$(dirname "$0")" && pwd)
bench=$(dirname "$root")
repo=$(git -C "$bench" rev-parse --show-toplevel)
work=$(realpath -m "$1")
shift
if [[ $work == / || $work == "$repo" || $work == "$repo/"* ]]; then
    echo "Choose a separate scratch directory" >&2
    exit 2
fi
if [[ $(uname -sm) != "Linux x86_64" ]]; then
    echo "These binary locks require Linux x86_64" >&2
    exit 2
fi
mkdir -p "$work" "$work/tmp"
cd "$work"
unset LD_LIBRARY_PATH GDAL_DATA GDAL_DRIVER_PATH PROJ_DATA PROJ_LIB R_LIBS R_LIBS_USER
unset PYTHONPATH PYTHONHOME CARGO_TARGET_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
export TMPDIR="$work/tmp" PROJ_NETWORK=OFF MAMBA_ROOT_PREFIX="$work/mamba"
export RUSTUP_TOOLCHAIN=${RUSTUP_TOOLCHAIN:-1.98.1}
jobs=${JOBS:-2}
candidate=${CANDIDATE:-63efb72361b9f4abd6b102a4292ac45da09c148b}
py="$work/py/bin/python"
gdal="$work/gdal"
r="$work/r"
src="$work/source"
export PATH="$work/py/bin:$PATH"

function install_wheels() {
    local group=$1
    shift
    "$py" -m pip install --only-binary=:all: --require-hashes --no-deps -r "$root/wheels/$group.lock" "$@"
}
function build_prefix() {
    local lock=$1 name=$2
    if [[ -e "$work/$name" ]]; then echo "Prefix exists: $name" >&2; exit 1; fi
    micromamba create -y -p "$work/$name" --file "$root/$lock-linux-64.lock"
}
function unpack() {
    "$py" "$root/vendor.py" "$work" "$@"
}
function install_r() (
    local name=$1 dest=$2
    shift 2
    mkdir -p "$work/$dest"
    export CONDA_PREFIX="$r" MAKEFLAGS="-j$jobs" R_LIBS_USER="$work/$dest"
    export PATH="$r/bin:$PATH" LD_LIBRARY_PATH="$r/lib" PKG_CONFIG_PATH="$r/lib/pkgconfig"
    export GDAL_DATA="$r/share/gdal" PROJ_DATA="$r/share/proj"
    export LIBRARY_PATH="$r/lib" CPATH="$r/include"
    if [[ $name == terra ]]; then
        local tbb="$work/cpp/tbb/lib"
        test -d "$tbb"
        export LD_LIBRARY_PATH="$r/lib:$tbb" LIBRARY_PATH="$r/lib:$tbb"
        export PKG_CONFIG_PATH="$r/lib/pkgconfig:$tbb/pkgconfig"
    fi
    cd "$src/$name"
    R CMD INSTALL --library="$R_LIBS_USER" "$@" .
)
function build_exact_module() (
    local source="$src/$1" prefix="$work/$2"
    install_wheels build --target "$prefix/builddeps"
    cmake -S "$source" -B "$prefix/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_TEST=OFF \
      -DBUILD_PYTHON=ON -DBUILD_DOC=OFF -DBUILD_CLI=OFF -DPython_EXECUTABLE="$gdal/bin/python" \
      -DCMAKE_PREFIX_PATH="$gdal;$prefix/builddeps/pybind11" -DCMAKE_BUILD_RPATH="$gdal/lib"
    cmake --build "$prefix/build" --parallel "$jobs"
    mkdir -p "$prefix/python/exactextract"
    cp "$source"/python/src/exactextract/*.py "$prefix"/build/python/exactextract/*.so "$prefix/python/exactextract/"
)
function component() (
    echo "Building $1 in $work"
    case $1 in
      py)
        test ! -e "$work/py"
        "${PYTHON:-python3.12}" -m venv "$work/py"
        install_wheels py
        "$py" -m pip check
        ;;
      engine)
        [[ $candidate =~ ^[0-9a-f]{40}$ ]]
        mkdir "$work/engine"
        git -C "$repo" archive "$candidate" | tar -xf - -C "$work/engine"
        cd "$work/engine"
        cargo build --locked --release --no-default-features --features fast-codecs --lib --bin skarve -j "$jobs"
        printf '%s\n' "$candidate" > "$work/engine.sha"
        sha256sum target/release/libraster_engine.so target/release/skarve
        ;;
      gdal)
        build_prefix gdal gdal
        "$gdal/bin/python" -m pip install --only-binary=:all: --require-hashes --no-deps -r "$root/wheels/gdal.lock"
        "$gdal/bin/python" -c 'from osgeo import gdal; import exactextract; print(gdal.__version__,exactextract.__version__)'
        ;;
      r)
        build_prefix r r
        LD_LIBRARY_PATH="$r/lib" "$r/bin/Rscript" --vanilla -e 'print(packageVersion("terra")); print(packageVersion("exactextractr"))'
        ;;
      cogzilla)
        unpack cogzilla
        cd "$src/cogzilla/crates/cogzilla-py"
        CARGO_TARGET_DIR="$work/cog-target" maturin build --locked --release --jobs "$jobs" -i "$py" --out "$work/cog-dist"
        "$py" -m pip install --no-deps "$work/cog-dist"/cogzilla-*.whl
        ;;
      terrio-cli)
        bash "$root/terrio.sh" "$work/terrio-release"
        ;;
      cli)
        cc -O2 -Wall -Wextra -Werror "$bench/cli_meter.c" -o "$work/meter"
        cc -O2 -Wall -Wextra -Werror -DCOMMAND_TIMEOUT_SECONDS=600 "$bench/cli_meter.c" -o "$work/meter600"
        cc -std=c11 -O2 -Wall -Wextra -Werror -DCLI_CLOCK "$bench/cli_io.c" -o "$work/page-meter"
        cc -std=c11 -O2 -Wall -Wextra -Werror "$bench/cli_io.c" -o "$work/cli_io"
        bash "$bench/install_cli.sh" "$gdal" "$work/cpp" "$jobs"
        ;;
      r-current)
        unpack terra vaster ximage controlledburn libgeos gridburn
        install_r terra r-current "--configure-args=--with-gdal-config=$r/bin/gdal-config --with-geos-config=$r/bin/geos-config --with-proj-include=$r/include --with-proj-lib=$r/lib"
        for name in vaster ximage controlledburn; do install_r "$name" r-extra; done
        for name in libgeos gridburn; do install_r "$name" r-grid; done
        ;;
      sabre)
        unpack sabre
        cd "$src/sabre"
        CARGO_TARGET_DIR="$work/sabre-target" cargo build --locked --release -j "$jobs" -p sabre-server
        ;;
      dev)
        unpack exactextract exactextract-dev exactextractr-dev
        build_exact_module exactextract cpp-local
        build_exact_module exactextract-dev cpp-dev
        install_r exactextractr-dev r-exact-dev "--configure-args=--with-geos-config=$r/bin/geos-config"
        ;;
      zarr-http)
        install_wheels zarr-http --target "$work/za/libs"
        ;;
      arrays)
        install_wheels arrays --target "$work/arrays/libs"
        ;;
      fiona)
        install_wheels fiona --target "$work/pip-rasterio"
        ;;
      sampling)
        "$py" -m venv "$work/bpython"
        "$work/bpython/bin/python" -m pip install --only-binary=:all: --require-hashes --no-deps -r "$root/wheels/sampling.lock"
        "$work/bpython/bin/python" -m pip check
        ;;
      postgis)
        build_prefix postgis postgis
        install_wheels postgres --target "$work/pg-client"
        ;;
      saga)
        unpack saga
        ;;
      coverage)
        export PYO3_PYTHON="$py" CARGO_TARGET_DIR="$work/rival-target"
        export LIBRARY_PATH="$("$py" -c 'import sys; print(sys.base_prefix)')/lib"
        export LD_LIBRARY_PATH="$LIBRARY_PATH"
        cd "$bench/coverage_trials"
        cargo test --locked --release -j "$jobs"
        PYO3_BUILD_EXTENSION_MODULE=1 cargo build --release --locked -j "$jobs"
        mkdir -p "$work/rust-extensions"
        cp "$CARGO_TARGET_DIR/release/libcoverage_trials.so" "$work/rust-extensions/coverage_trials.so"
        ;;
      planar)
        g++ -std=c++17 -O3 -fopenmp -fPIC -shared -Wall -Wextra -Werror -I"$gdal/include" \
          -L"$gdal/lib" -Wl,-rpath,"$gdal/lib" -Wl,-z,defs "$bench/geos_grid.cpp" -lgdal -lgeos_c -o "$work/geos_grid.so"
        g++ -std=c++17 -O3 -fopenmp -fPIC -shared -Wall -Wextra -Werror -I"$gdal/include" \
          -L"$gdal/lib" -Wl,-rpath,"$gdal/lib" -Wl,-z,defs "$bench/geos_percentiles.cpp" -lgdal -lgeos_c -o "$work/geos_percentiles.so"
        "$py" -m pip install --only-binary=:all: --no-deps --require-hashes --target="$work/dds/libs" -r "$root/duck-spatial.lock"
        ;;
      operators)
        unpack controlledburn-cpp gdal-burn pixtract
        build_prefix burn burn-env
        install_wheels operators --target "$work/weights/libs"
        (cd "$src/controlledburn-cpp/python" &&
          CARGO_TARGET_DIR="$work/rival-target" maturin build --locked --release --jobs "$jobs" -i "$py" --out "$work/weights/dist")
        "$py" -m pip install --no-deps --no-index --target "$work/weights/libs" "$work/weights/dist"/controlledburn*.whl
        cp -R "$src/pixtract/python/pixtract" "$work/weights/libs/"
        export GDAL_HOME="$gdal" GDAL_DATA="$gdal/share/gdal" PROJ_DATA="$gdal/share/proj"
        export PATH="$gdal/bin:$PATH" LD_LIBRARY_PATH="$gdal/lib"
        cmake -S "$src/gdal-burn" -B "$work/gdal-burn" -DCMAKE_BUILD_TYPE=Release \
          -DCMAKE_PREFIX_PATH="$gdal" -DCMAKE_BUILD_RPATH="$gdal/lib" -DCONTROLLEDBURN_SOURCE_DIR="$src/controlledburn-cpp"
        cmake --build "$work/gdal-burn" --parallel "$jobs"
        ctest --test-dir "$work/gdal-burn" --output-on-failure
        ;;
      eider)
        install_wheels eider --target "$work/eider/libs"
        cd "$work/eider"
        # Public GitHub asset 449429383, reachable on hosted runners without a repository token.
        curl --fail --location --silent --show-error --retry 3 \
            https://github.com/dnf0/eider/releases/download/v0.34.0/eider-linux-amd64.duckdb_extension \
            --output eider.duckdb_extension
        echo '4db965b0fef6c4e192ceec346c613b04caabe7b467d849908e3da14038f2e330  eider.duckdb_extension' | sha256sum --check
        ;;
      geo-jvm)
        gt="$work/geo-jvm"
        mkdir -p "$gt/classes"
        mvn -B -f "$root/geo-jvm/pom.xml" -Dmaven.repo.local="$gt/repository" \
            org.apache.maven.plugins:maven-dependency-plugin:3.9.0:build-classpath -Dmdep.outputFile="$gt/classpath"
        unpack jars
        java -cp "$(cat "$gt/classpath")" scala.tools.nsc.Main -deprecation \
             -classpath "$(cat "$gt/classpath")" -d "$gt/classes" "$bench/GeoTile.scala"
        ;;
      spark)
        for item in sedona raptor; do
            project="$work/spark/$item"
            mkdir -p "$project/classes"
            mvn -B -f "$root/$item/pom.xml" -Dmaven.repo.local="$work/geo-jvm/repository" \
                org.apache.maven.plugins:maven-dependency-plugin:3.9.0:build-classpath -Dmdep.outputFile="$project/classpath"
            java -XX:ActiveProcessorCount=1 -m jdk.compiler/com.sun.tools.javac.Main -proc:none \
                -cp "$(cat "$project/classpath")" -d "$project/classes" "$root/Batch.java" "$root/$item/"*Batch.java
        done
        ;;
      discrete)
        install_wheels geoarrow --target "$work/geoarrow"
        build_prefix grass86 grass86
        build_prefix qgis4 qgis4
        ;;
      whitebox)
        unpack whitebox
        mkdir "$work/wb-core"
        cd "$work/wb-core"
        for member in whitebox-common whitebox-lidar whitebox-raster whitebox-tools-app whitebox-vector; do
            ln -s "$src/whitebox/$member" "$member"
        done
        sed 's/"whitebox-plugins", //; s/"whitebox-runner", //' "$src/whitebox/Cargo.toml" > Cargo.toml
        cp "$root/whitebox-core.lock" Cargo.lock
        if grep -q 'tsp-rs' Cargo.lock; then exit 2; fi
        CARGO_TARGET_DIR="$work/whitebox-target" cargo build --locked --release -j "$jobs" -p whitebox_tools
        ;;
      *) echo "Unknown component $1" >&2; exit 2 ;;
    esac
)
for tool in "$@"; do component "$tool"; done
