#!/usr/bin/env bash
# Manual Linux x86-64 replication. Run in the driver checkout next to engine/.
# DRIVER (this tree) and ENGINE_SHA are intentionally independent.
set -euo pipefail

driver="$PWD/benchmarks/competitive"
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
  *) echo "Unexpected replication set"; exit 2 ;;
esac

case "$1" in
  install)
    python -c 'import os; assert len(os.sched_getaffinity(0)) >= 4'
    (cd "$engine" && cargo build --locked --release --no-default-features --features fast-codecs --lib -j 3)
    test -s "$SKARVE_LIBRARY"
    python -m pip install --only-binary=:all: --no-cache-dir -r "$driver/requirements.lock"
    curl -fsSL --retry 3 'https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.10.0-1.tar.bz2' -o "$base/mamba.tar.bz2"
    echo "ac4e93e4e20c41525042e7c789efc6a3a615a954dfed52afebe83ddafe4199ad  $base/mamba.tar.bz2" | sha256sum --check
    tar -xjf "$base/mamba.tar.bz2" -C "$base" bin/micromamba
    "$base/bin/micromamba" create -y -p "$base/gdal" --file "$driver/env/gdal-linux-64.lock"
    "$base/gdal/bin/python" -m pip install --only-binary=:all: --no-deps exactextract==0.3.0
    "$base/gdal/bin/python" -c 'from osgeo import gdal; import exactextract; print(gdal.__version__,exactextract.__version__)'
    git -C "$engine" diff --exit-code
    git -C "$engine" rev-parse HEAD > "$report/engine.txt"
    git rev-parse HEAD > "$report/driver.txt"
    (cd "$engine" && rustc -Vv) > "$report/compiler.txt"
    python -m pip freeze --all > "$report/requirements.txt"
    "$base/bin/micromamba" list --explicit -p "$base/gdal" > "$report/gdal.txt"
    sha256sum "$SKARVE_LIBRARY" > "$report/library.sha256"
    ;;
  input)
    python -m unittest discover -s "$driver"
    if ! python "$driver/prepare.py" --work "$base/frozen"; then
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
    python "$driver/oracle.py" --work "$base/frozen" --output "$base/ref" --cases "${cases[@]}"
    python "$driver/build_index.py" --work "$base/frozen" --skv "$base/skv" --report "$report/indexes" \
      --sha "$ENGINE_SHA" --cpus 1 4 --rasters "${rasters[@]}"
    ;;
  measure)
    python "$driver/run.py" --work "$base/frozen" --reference "$base/ref" --skv "$base/skv" \
      --library "$SKARVE_LIBRARY" --bindings "$PYTHONPATH" --sha "$ENGINE_SHA" --bench "$base/gdal" \
      --r "$base/unused" --output "$report/paired" --logs "$base/logs" --stage secondary --cpus 4 1 \
      --cases "${cases[@]}" \
      --engines skarve skarve-skv exact-feature exact-raster gdal-feature gdal-raster terrio
    python "$driver/runner_review.py" "$report"
    ;;
  *) exit 2 ;;
esac
