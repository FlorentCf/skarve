#!/usr/bin/env bash
# Manual Linux x86-64 replication. Run in the driver checkout next to engine/.
# DRIVER (this tree) and ENGINE_SHA are intentionally independent.
set -euo pipefail

driver="$PWD/benchmarks/competitive"
frozen=""
engine="$PWD/engine"
base="${RUNNER_TEMP:?}/holdout"
report="$PWD/scratch/replication"
mkdir -p "$base" "$report"
test "$(git -C "$engine" rev-parse HEAD)" = "$ENGINE_SHA"
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 NUMEXPR_NUM_THREADS=1 OMP_NUM_THREADS=1
export PROJ_NETWORK=OFF MAMBA_ROOT_PREFIX="$base/mamba" NUMBA_CACHE_DIR="$base/numba"
export SKARVE_LIBRARY="$engine/target/release/libraster_engine.so"
export PYTHONPATH="$engine/bindings/python"

case "${REPLICATION_SET:-}" in
  "") cases=(three thirty drive retail admin)
      rasters=(pop.tif rwanda_pop.tif) ;;
  remaining) cases=(hex boxes coast landsat)
             rasters=(pop.tif night.tif dem.tif landsat.tif) ;;
  terrain) cases=(cover_03 cover_10 cover_48 cover_h3 dem_02 dem_12 dem_35 dem_tiny)
           rasters=(worldcover_10m_cog.tif copernicus_dem_30m_utm.tif) ;;
  transfer|transfer-lock|strips)
           cases=(cri_three cri_thirty cri_stores lka_three lka_thirty lka_stores mwi_three mwi_thirty mwi_stores)
           rasters=(cri_ppp_2020_UNadj.tif lka_ppp_2020_UNadj.tif mwi_ppp_2020_UNadj.tif) ;;
  full) cases=(three thirty drive admin coast boxes retail hex landsat)
        rasters=(pop.tif rwanda_pop.tif dem.tif night.tif landsat.tif)
        frozen="$PWD/original-driver/benchmarks/competitive"
        test "$(git -C "$frozen" rev-parse HEAD)" = 08608369ad04b1e4c4cd68514303367d83e7591e ;;
  recipes) cases=(three thirty drive retail admin hex boxes)
           rasters=(pop.tif rwanda_pop.tif night.tif) ;;
  fixed) cases=(admin drive retail hex three thirty boxes)
         rasters=(pop.tif rwanda_pop.tif night.tif) ;;
  rust) cases=(three thirty retail hex drive boxes admin)
        rasters=(pop.tif rwanda_pop.tif night.tif) ;;
  live) cases=(live_cover live_dem) ;;
  tiles) cases=(three thirty drive retail hex admin boxes)
         rasters=(pop.tif rwanda_pop.tif night.tif)
         frozen="$PWD/original-driver/benchmarks/competitive"
         test "$(git -C "$frozen" rev-parse HEAD)" = 63fdf0adbb2d4a24bdf60de32f6a5835ae97e8cc ;;
  native|features) cases=(three thirty retail hex drive admin boxes)
          rasters=(pop.tif rwanda_pop.tif night.tif) ;;
  scale) cases=(small million)
         frozen="$PWD/original-driver/benchmarks/competitive"
         test "$(git -C "$frozen" rev-parse HEAD)" = 5da6b3d6ad9a382a404aec3bc5e400eb79d6d6e3 ;;
  population|layouts) cases=(brussels_1_three brussels_20_three brussels_1_thirty
                     brussels_20_thirty brussels_1_stores brussels_20_stores)
              rasters=(worldpop_bel_100m.tif worldpop_bel_20band.tif) ;;
  *) echo "Unexpected replication set"; exit 2 ;;
esac

if [[ "${REPLICATION_SET:-}" == fixed || "${REPLICATION_SET:-}" == recipes ]]; then
  frozen="$PWD/original-driver/benchmarks/competitive"
  test "$(git -C "$frozen" rev-parse HEAD)" = be94c7a74ae13d087f8307ecc245fa0193dba116
fi

case "$1" in
  install)
    python -c 'import os; assert len(os.sched_getaffinity(0)) >= 4'
    products=(--lib)
    if [[ "${REPLICATION_SET:-}" =~ ^(native|features|scale)$ ]]; then
      products+=(--bin skarve)
    fi
    (cd "$engine" && cargo build --locked --release --no-default-features --features fast-codecs "${products[@]}" -j 3)
    test -s "$SKARVE_LIBRARY"
    python -m pip install --only-binary=:all: --no-cache-dir -r "$driver/requirements.lock"
    if [[ "${REPLICATION_SET:-}" == fixed ]]; then
      python -m pip install --only-binary=:all: --no-deps --require-hashes --target "$base/weights" \
        -r "$driver/env/wheels/operators.lock"
      PYTHONPATH="$base/weights" python -c 'import geohalo, extractrs'
    fi
    curl -fsSL --retry 3 'https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.10.0-1.tar.bz2' -o "$base/mamba.tar.bz2"
    echo "ac4e93e4e20c41525042e7c789efc6a3a615a954dfed52afebe83ddafe4199ad  $base/mamba.tar.bz2" | sha256sum --check
    tar -xjf "$base/mamba.tar.bz2" -C "$base" bin/micromamba
    "$base/bin/micromamba" create -y -p "$base/gdal" --file "$driver/env/gdal-linux-64.lock"
    "$base/gdal/bin/python" -m pip install --only-binary=:all: --no-deps exactextract==0.3.0
    "$base/gdal/bin/python" -c 'from osgeo import gdal; import exactextract; print(gdal.__version__,exactextract.__version__)'
    if [[ "${REPLICATION_SET:-}" == full || "${REPLICATION_SET:-}" == rust ]]; then
      "$base/bin/micromamba" create -y -p "$base/r" --file "$driver/env/r-linux-64.lock"
      "$base/bin/micromamba" list --explicit -p "$base/r" > "$report/r.txt"
      LD_LIBRARY_PATH="$base/r/lib" "$base/r/bin/Rscript" --vanilla -e \
        'stopifnot(as.character(packageVersion("terra"))=="1.9.50", as.character(packageVersion("exactextractr"))=="0.10.1")'
    fi
    if [[ "${REPLICATION_SET:-}" == full || "${REPLICATION_SET:-}" == tiles || "${REPLICATION_SET:-}" == terrain || "${REPLICATION_SET:-}" == transfer || "${REPLICATION_SET:-}" == strips || "${REPLICATION_SET:-}" == live ]]; then
      python "$driver/env/vendor.py" "$base" cogzilla
      py="$(command -v python)"
      (cd "$base/source/cogzilla/crates/cogzilla-py" && RUSTUP_TOOLCHAIN=1.98.1 \
        CARGO_TARGET_DIR="$base/cog-target" maturin build --locked --release --jobs 3 -i "$py" --out "$base/cog-dist")
      python -m pip install --no-deps "$base/cog-dist"/cogzilla-*.whl
      python -c 'import cogzilla, importlib.metadata as m; assert m.version("cogzilla")=="0.18.0"'
    fi
    if [[ "${REPLICATION_SET:-}" == features ]]; then
      bash "$driver/env/terrio.sh" "$base/terrio-release"
    fi
    if [[ "${REPLICATION_SET:-}" =~ ^(native|features|scale)$ ]]; then
      bash "$driver/install_cli.sh" "$base/gdal" "$base/cpp" 3
      if [[ "$REPLICATION_SET" == scale ]]; then
        cc -O2 -Wall -Wextra -Werror -DCOMMAND_TIMEOUT_SECONDS=600 -o "$base/meter600" "$frozen/cli_meter.c"
      else
        cc -O2 -Wall -Wextra -Werror -o "$base/meter" "$driver/cli_meter.c"
      fi
      test -x "$engine/target/release/skarve"
    fi
    if [[ "${REPLICATION_SET:-}" == rust ]]; then
      bash "$driver/env/cbr.sh" "$base"
      mkdir "$base/new-burn"
      for crate in coverage_trials coverage_current; do
        PYO3_PYTHON="$(command -v python)" PYO3_BUILD_EXTENSION_MODULE=1 CARGO_TARGET_DIR="$base/rust-target" \
          cargo build --manifest-path "$driver/$crate/Cargo.toml" --locked --release -j 3
        target="$base"
        if [[ "$crate" == coverage_current ]]; then target="$base/new-burn"; fi
        cp "$base/rust-target/release/libcoverage_trials.so" "$target/coverage_trials.so"
      done
    fi
    if [[ "${REPLICATION_SET:-}" == recipes ]]; then
      g++ -std=c++17 -O3 -fopenmp -fPIC -shared -I"$base/gdal/include" -L"$base/gdal/lib" \
        -Wl,-rpath,"$base/gdal/lib" -Wl,-z,defs "$driver/geos_grid.cpp" -lgdal -lgeos_c -o "$base/geos_grid.so"
      PYO3_PYTHON="$(command -v python)" PYO3_BUILD_EXTENSION_MODULE=1 CARGO_TARGET_DIR="$base/rust-target" \
        cargo build --manifest-path "$driver/coverage_trials/Cargo.toml" --locked --release -j 3
      cp "$base/rust-target/release/libcoverage_trials.so" "$base/coverage_trials.so"
      python "$driver/runner_review.py" "$base" --install-spatial
      cp "$base/spatial.json" "$report"
    fi
    git -C "$engine" diff --exit-code
    git -C "$engine" rev-parse HEAD > "$report/engine.txt"
    git rev-parse HEAD > "$report/driver.txt"
    (cd "$engine" && rustc -Vv) > "$report/compiler.txt"
    python -m pip freeze --all > "$report/requirements.txt"
    "$base/bin/micromamba" list --explicit -p "$base/gdal" > "$report/gdal.txt"
    sha256sum "$SKARVE_LIBRARY" > "$report/library.sha256"
    ;;
  input)
    if [[ "${REPLICATION_SET:-}" == transfer-lock ]]; then
      # This job must not build indexes or run engines, even with cached products.
      python -m unittest discover -s "$driver" -p test_transfer.py
      python "$driver/transfer.py" prepare --base "$base" --report "$report" --input-only
      cp "$base/frozen/holdout.json" "$report"
      python "$base/driver/oracle.py" --work "$base/frozen" --output "$base/ref" --cases "${cases[@]}"
      python "$driver/transfer.py" emit --base "$base" --report "$report" --input-only
      git rev-parse HEAD > "$report/driver.txt"
      python -m pip freeze --all > "$report/requirements.txt"
      exit 0
    fi
    python -m unittest discover -s "$driver"
    if [[ "${REPLICATION_SET:-}" == scale ]]; then
      for name in "${cases[@]}"; do
        python "$frozen/million_oracle.py" --work "$base/many" --name "$name" --out "$base/scale-ref"
      done
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == live ]]; then
      python "$driver/live.py" prepare --work "$base" --report "$report"
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == transfer || "${REPLICATION_SET:-}" == strips ]]; then
      python "$driver/transfer.py" prepare --base "$base" --report "$report"
      driver="$base/driver"
    elif [[ "${REPLICATION_SET:-}" == terrain ]]; then
      host_python="$(command -v python)"
      PATH="$base/gdal/bin:$PATH" "$host_python" "$driver/terrain.py" prepare --base "$base" --report "$report"
      driver="$base/driver"
    elif [[ "${REPLICATION_SET:-}" == population || "${REPLICATION_SET:-}" == layouts ]]; then
      # Use the same CLI tools as the other readers for raster preprocessing.
      host_python="$(command -v python)"
      PATH="$base/gdal/bin:$PATH" "$host_python" "$driver/population.py" prepare --base "$base" --report "$report"
      driver="$base/driver"
    elif ! python "$driver/prepare.py" --work "$base/frozen"; then
      if test -s "$base/frozen/holdout.json"; then
        python - "$driver/holdout.json" "$base/frozen/holdout.json" <<'PY'
import json, sys
expected, observed = (json.load(open(name)) for name in sys.argv[1:])
diff = [k for section in ("rasters","workloads") for k,v in expected[section].items()
        if v != observed[section].get(k)]
print("::error::Input reproduction failed for "+", ".join(diff))
PY
      fi
      exit 1
    fi
    cmp "$driver/holdout.json" "$base/frozen/holdout.json"
    cp "$base/frozen/holdout.json" "$report"
    if [[ -n "$frozen" ]]; then
      driver="$frozen"
    fi
    python "$driver/oracle.py" --work "$base/frozen" --output "$base/ref" --cases "${cases[@]}"
    if [[ "${REPLICATION_SET:-}" == terrain ]]; then
      python benchmarks/competitive/terrain.py emit --base "$base" --report "$report"
    fi
    if [[ "${REPLICATION_SET:-}" == transfer || "${REPLICATION_SET:-}" == strips ]]; then
      python benchmarks/competitive/transfer.py emit --base "$base" --report "$report"
      if [[ "$REPLICATION_SET" == strips ]]; then
        python "$driver/rectangles.py" --work "$base/frozen" --out "$report/rows" --index "$base/rows" \
          --row-prefix --cpus 4 --rasters "${rasters[@]}"
        python "$driver/build_index.py" --work "$base/frozen" --skv "$base/skv" --report "$report/indexes" \
          --sha "$ENGINE_SHA" --cpus 4 --rasters "${rasters[@]}"
        python "$driver/retile.py" --work "$base/frozen" --cog "$base/cog" --output "$report/tiles" \
          --cpus 4 --rasters "${rasters[@]}"
        exit 0
      fi
      python "$driver/rectangles.py" --work "$base/frozen" --out "$report/rows" --index "$base/rows" \
        --row-prefix --cpus 1 4 --rasters "${rasters[@]}"
    fi
    if [[ "${REPLICATION_SET:-}" == population || "${REPLICATION_SET:-}" == layouts ]]; then
      python benchmarks/competitive/population.py emit --base "$base" --report "$report"
      if [[ "${REPLICATION_SET:-}" == layouts ]]; then
        # This study randomizes the order of its own index builds.
        exit 0
      fi
    fi
    python "$driver/build_index.py" --work "$base/frozen" --skv "$base/skv" --report "$report/indexes" \
      --sha "$ENGINE_SHA" --cpus 1 4 --rasters "${rasters[@]}"
    if [[ "${REPLICATION_SET:-}" == tiles ]]; then
      python "$driver/retile.py" --work "$base/frozen" --cog "$base/cog" --output "$report/tiles" --cpus 1 4
    fi
    if [[ "${REPLICATION_SET:-}" == fixed ]]; then
      python "$driver/operator_builds.py" --work "$base/frozen" --reference "$base/ref" \
        --operators "$base/weights" --operator-data "$base/plans" --output "$report/operators" \
        --cases "${cases[@]}" --cpus 4 1
    fi
    if [[ "${REPLICATION_SET:-}" == recipes ]]; then
      python "$driver/rectangles.py" --work "$base/frozen" --out "$report/rows" --index "$base/rows" \
        --row-prefix --cpus 1 4
    fi
    ;;
  measure)
    if [[ "${REPLICATION_SET:-}" == scale ]]; then
      python -u "$frozen/million.py" --work "$base/many" --skv "$base/million.skv" \
        --reference "$base/scale-ref" --bindings "$PYTHONPATH" --output "$report/paired" \
        --logs "$base/logs" --meter "$base/meter600" --bench "$base/gdal" --tbb "$base/cpp/tbb" \
        --binary "$engine/target/release/skarve" --exact "$base/cpp/build/exactextract" \
        --library "$SKARVE_LIBRARY" --sha "$ENGINE_SHA"
      python "$driver/public_scale.py" "$report" --part 0
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == strips ]]; then
      python "$base/driver/strip_trials.py" measure --base "$base" --report "$report"
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == transfer-lock ]]; then
      echo "Input-only acquisition cannot time engines"; exit 2
    fi
    if [[ "${REPLICATION_SET:-}" == live ]]; then
      python "$driver/live.py" measure --work "$base" --report "$report"
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == full ]]; then
      python "$frozen/run.py" --work "$base/frozen" --reference "$base/ref" --skv "$base/skv" \
        --library "$SKARVE_LIBRARY" --bindings "$PYTHONPATH" --sha "$ENGINE_SHA" --bench "$base/gdal" \
        --r "$base/r" --output "$report/paired" --logs "$base/logs" --stage secondary --cpus 4 1 \
        --cases "${cases[@]}"
      python "$driver/runner_review.py" "$report" --budget 4
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == layouts ]]; then
      python "$base/driver/layouts.py" --work "$base/frozen" --reference "$base/ref" --skv "$base/skv" \
        --library "$SKARVE_LIBRARY" --bindings "$PYTHONPATH" --sha "$ENGINE_SHA" --bench "$base/gdal" \
        --logs "$base/logs" --output "$report/paired"
      exit 0
    fi
    if [[ "${REPLICATION_SET:-}" == population || "${REPLICATION_SET:-}" == terrain || "${REPLICATION_SET:-}" == transfer ]]; then
      driver="$base/driver"
    fi
    if [[ "${REPLICATION_SET:-}" == native || "${REPLICATION_SET:-}" == features ]]; then
      extra=()
      summary=()
      if [[ "${REPLICATION_SET:-}" == features ]]; then
        extra=(--terrio "$base/terrio-release/terrio")
        summary=(--budget 4)
      fi
      python "$driver/native_commands.py" --work "$base/frozen" --reference "$base/ref" --skv "$base/skv" \
        --library "$SKARVE_LIBRARY" --sha "$ENGINE_SHA" --bench "$base/gdal" --logs "$base/logs" \
        --output "$report/paired" --cpus 4 1 --cases "${cases[@]}" --meter "$base/meter" \
        --tbb "$base/cpp/tbb" --exact "$base/cpp/build/exactextract" --binary "$engine/target/release/skarve" "${extra[@]}"
      python "$driver/runner_review.py" "$report" "${summary[@]}"
      exit 0
    fi
    extra=()
    r="$base/unused"
    if [[ "${REPLICATION_SET:-}" == rust ]]; then
      r="$base/r"
      extra=(exactextractr controlledburn-rs controlledburn-033 burnscars exactcover cbr
             --coverage-trials "$base" --coverage-current "$base/new-burn" --cbr "$base/cbr-R")
    fi
    if [[ "${REPLICATION_SET:-}" == terrain ]]; then
      extra=(cogzilla cogzilla-parts)
    fi
    if [[ "${REPLICATION_SET:-}" == transfer ]]; then
      extra=(cogzilla prefix-direct prefix-map --row-prefix "$base/rows")
    fi
    if [[ "${REPLICATION_SET:-}" == fixed ]]; then
      extra=(geohalo extractrs geohalo-ram extractrs-ram geohalo-npz --operators "$base/weights" --operator-data "$base/plans")
    fi
    if [[ "${REPLICATION_SET:-}" == tiles ]]; then
      extra=(cogzilla skarve-cog exact-feature-cog exact-raster-cog gdal-feature-cog gdal-raster-cog terrio-cog
        cogzilla-cog --cog "$base/cog")
    fi
    if [[ "${REPLICATION_SET:-}" == recipes ]]; then
      extra=(controlledburn-rs burnscars exactcover geos-grid duck-spatial prefix-direct prefix-map
        --coverage-trials "$base" --geos-grid "$base/geos_grid.so" --duck-spatial "$base" --row-prefix "$base/rows")
    fi
    python "${frozen:-$driver}/run.py" --work "$base/frozen" --reference "$base/ref" --skv "$base/skv" \
      --library "$SKARVE_LIBRARY" --bindings "$PYTHONPATH" --sha "$ENGINE_SHA" --bench "$base/gdal" \
      --r "$r" --output "$report/paired" --logs "$base/logs" --stage secondary --cpus 4 1 \
      --cases "${cases[@]}" \
      --engines skarve skarve-skv exact-feature exact-raster gdal-feature gdal-raster terrio "${extra[@]}"
    if [[ "${REPLICATION_SET:-}" == recipes || "${REPLICATION_SET:-}" == tiles || "${REPLICATION_SET:-}" == terrain || "${REPLICATION_SET:-}" == fixed || "${REPLICATION_SET:-}" == transfer || "${REPLICATION_SET:-}" == rust ]]; then
      python "$driver/runner_review.py" "$report" --budget 4
    else
      python "$driver/runner_review.py" "$report"
    fi
    ;;
  *) exit 2 ;;
esac
