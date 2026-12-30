#!/usr/bin/env bash
# Manual public runner. Reuse the exact registered drivers at their own revisions.
set -euo pipefail
root="$PWD/benchmarks/competitive"
work="${RUNNER_TEMP:?}/zonal"
py="$work/py/bin/python"
export PYTHON=python3.12 JOBS=3 RUSTUP_TOOLCHAIN=1.98.1 CANDIDATE="${ENGINE_SHA:?}"
export PROJ_NETWORK=OFF OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 NUMEXPR_NUM_THREADS=1 OMP_NUM_THREADS=1
export PATH="$work/bin:$PATH" MAMBA_ROOT_PREFIX="$work/mamba"
phase=setup
trap 'echo "::error title=Locked study::Failure during $phase at public_study.sh line $LINENO"' ERR
[[ $CANDIDATE =~ ^[0-9a-f]{40}$ ]]
test "$(git rev-parse --verify "$CANDIDATE^{commit}")" = "$CANDIDATE"
release_sha=6f9049602db87bdf02b486204a801ac706319d21
final_sha=c49fa75d281e2b8d934fb5c1d5bd436eee02842f
subset_sha=516d5cc6d4847370806bf7aececb871689ce5e3e
subset="$root/round2/final/v060/subset"
retest_sha=8a91b079d5c5652b2430c2292e8ede65ce8dfb0c
retest="$subset/retest"
if [[ $CANDIDATE == 755a6a7d59b70385e6618553d69f1fdd4265665d ]]; then
    retest_sha=$CANDIDATE
    retest="$retest/cursor"
fi
reference=()
components=(py engine gdal)
case "${STUDY:?}" in
    fresh-grid-a|fresh-grid-b)
        [[ $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        series=()
        ;;
    spans-check|remote-128)
        [[ $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        series=()
        ;;
    local516|query516)
        [[ $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        series=()
        ;;
    surface060|remote060|remote-repeat)
        [[ $STUDY != remote060 || $CANDIDATE == "$release_sha" ]]
        [[ $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        series=()
        ;;
    layout-known|layout-belgium|layout-unseen|fresh-known|fresh-belgium|fresh-unseen|fresh-stores-a|fresh-stores-b|fresh-direct-a|fresh-direct-b)
        [[ ( $STUDY != fresh-stores-* && $STUDY != fresh-direct-* ) || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        [[ $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        if [[ $STUDY == layout-belgium || $STUDY == fresh-belgium || $STUDY == fresh-stores-* ]]; then components+=(gdal); fi
        if [[ $STUDY != layout-unseen && $STUDY != fresh-unseen && $STUDY != fresh-direct-* ]]; then reference=(landsat weather stack); fi
        series=()
        ;;
    final-admin)
        [[ $CANDIDATE == "$final_sha" || $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        reference=(admin)
        series=()
        ;;
    final-transfer)
        [[ $CANDIDATE == "$final_sha" || $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]
        components=(py engine)
        series=()
        ;;
    round-admin)
        test "$CANDIDATE" = 23155a0104652c80d4603c5bdca6d126e077a106
        components+=(coverage)
        reference=(admin)
        series=()
        ;;
    round-identity|round-step|round-orthogonal)
        [[ $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" || $CANDIDATE == "$release_sha" || $CANDIDATE == "$final_sha" || $CANDIDATE == 23155a0104652c80d4603c5bdca6d126e077a106 ]]
        components=(py engine)
        series=()
        ;;
    next-gate|next-depth|next-extent|next-metadata|next-smoke)
        components=(py engine)
        series=()
        ;;
    next-indexes)
        components+=(r cogzilla fiona)
        series=()
        reference=(three thirty drive admin coast boxes retail hex landsat)
        ;;
    next-positions|next-blocks)
        components+=(cogzilla)
        series=()
        reference=(landsat weather stack)
        ;;
    next-factors)
        components=(py engine)
        series=()
        reference=(admin boxes)
        ;;
    next-primary|next-startup|next-belgium|next-known|next-unseen)
        components+=(r cogzilla)
        series=()
        case "$STUDY" in
            next-primary) reference=(three thirty drive admin coast boxes retail hex landsat) ;;
            next-startup) reference=(three thirty retail) ;;
            next-belgium|next-known) reference=(landsat weather stack) ;;
        esac
        ;;
    next-coverage|next-sparse|next-fixed)
        series=()
        reference=(three thirty drive retail admin hex boxes)
        case "$STUDY" in
            next-coverage) components+=(r cli r-current coverage) ;;
            next-sparse) components+=(operators planar) ;;
            next-fixed) components=(py engine) ;;
        esac
        ;;
    next-retention|next-horizon)
        if [[ $STUDY == next-horizon ]]; then reference=(admin); fi
        components=(py engine)
        series=()
        ;;
    next-arrivals)
        series=()
        components+=(r)
        # verify_inputs checks every frozen reference as well as the four new layers.
        ;;
    commands)
        components+=(cli terrio-cli)
        reference=(three thirty retail hex drive admin boxes)
        series=(compile native-cli features-cli page-cache)
        ;;
    defaults)
        components+=(r cogzilla cli r-current fiona)
        series=(compile defaults default-geo default-satellite prepared cold scale-cpu imports-warm imports-cold pip-readers more-r more-r-five)
        ;;
    methods)
        components+=(r cogzilla cli r-current sabre sampling)
        series=(compile resident interactive service environment stress rss sampling rectangles)
        ;;
    metrics)
        components+=(r cogzilla cli r-current planar)
        series=(compile higher percentiles)
        ;;
    decoded)
        components+=(r cli r-current coverage arrays)
        series=(compile decoded decoded-five decoded-r)
        ;;
    changing)
        components+=(r)
        series=(compile bundle arrivals zonal-bundle zonal-arrivals)
        ;;
    geometry)
        components+=(r cogzilla coverage planar)
        series=(compile planar response carve carve-interactive)
        ;;
    coverage)
        components+=(r cli r-current coverage)
        series=(compile sparse)
        ;;
    operators)
        components+=(coverage operators)
        series=(compile operators)
        ;;
    dev)
        components+=(r dev)
        series=(compile dev)
        ;;
    sql)
        components+=(postgis)
        series=(compile sql)
        ;;
    saga)
        components+=(saga)
        reference=(three thirty admin drive retail hex boxes)
        series=(compile saga-radius saga-batches)
        ;;
    geotrellis)
        components+=(geo-jvm)
        series=(compile geotrellis)
        ;;
    cog)
        components+=(eider)
        series=(compile cog)
        ;;
    temporal)
        components+=(r cogzilla)
        series=(compile temporal)
        ;;
    tiles)
        components+=(cogzilla)
        series=(compile tiles owned nested)
        ;;
    probes)
        components=(py engine zarr-http)
        reference=(three thirty landsat fragments stack)
        series=()
        ;;
    challenge)
        components=(py engine)
        series=()
        ;;
    partitions)
        components=(py engine)
        series=()
        ;;
    prefixes)
        components=(py engine)
        series=()
        ;;
    effects)
        components+=(r cogzilla)
        reference=(three thirty retail hex drive http)
        series=()
        ;;
    versions)
        components=(py engine)
        reference=(three thirty drive hex admin retail)
        series=()
        ;;
    footprint)
        components=(py engine)
        reference=(retail)
        series=()
        ;;
    imports)
        components=(py engine)
        reference=(http three admin)
        series=()
        ;;
    affine)
        components=(py engine)
        reference=(three)
        series=()
        ;;
    bands)
        reference=(landsat weather stack)
        series=()
        ;;
    family)
        components+=(r cogzilla)
        reference=(three thirty drive admin coast boxes retail hex landsat)
        series=(compile primary confirm)
        ;;
    zarr)
        components+=(zarr-http)
        reference=(three thirty drive retail)
        series=(zarr-v2 zarr-v3 zarr-shard zarr-http-v2 zarr-http-v3 zarr-http-shard zarr-default-shard)
        ;;
    http)
        components+=(r cogzilla cli r-current)
        reference=(http)
        series=(compile http-0 http-tuned-0 http-20 http-tuned-20)
        ;;
    reopens)
        components+=(r cogzilla cli r-current)
        reference=(http)
        series=(compile)
        ;;
    sessions)
        components+=(cogzilla planar)
        reference=(three thirty drive retail visit)
        series=(sessions)
        ;;
    formats)
        components+=(cogzilla planar)
        reference=(three thirty drive retail visit)
        series=(repeat-tiles repeat-owned)
        ;;
    *) echo "Unexpected study" >&2; exit 2 ;;
esac

case "$1" in
    install)
        python -c 'import os; assert len(os.sched_getaffinity(0)) >= 4'
        mkdir -p "$work"
        rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal --no-self-update
        curl -fsSL --retry 3 'https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.10.0-1.tar.bz2' -o "$work/mamba.tar.bz2"
        echo "ac4e93e4e20c41525042e7c789efc6a3a615a954dfed52afebe83ddafe4199ad  $work/mamba.tar.bz2" | sha256sum --check
        tar -xjf "$work/mamba.tar.bz2" -C "$work" bin/micromamba
        for component in "${components[@]}"; do
            phase="install $component"
            echo "Installing $component"
            if [[ $component == dev ]]; then
                # Match the source-module toolchain on the original Debian VM.
                # Both exactextract revisions keep pybind11's release LTO.
                if ! command -v g++-14 >/dev/null || ! command -v ninja >/dev/null; then
                    sudo apt-get update
                    sudo apt-get install -y --no-install-recommends g++-14 ninja-build
                fi
                export CC=gcc-14 CXX=g++-14 CMAKE_GENERATOR=Ninja JOBS=2
                "$CXX" --version
            fi
            # Expose only short compiler diagnostics. The runner log itself can require a
            # signed download, whereas the GitHub checks API also works in a restricted VM.
            if ! bash "$root/env/install.sh" "$work" "$component" 2>&1 | tee "$work/compiler.log"; then
                grep -E ':[0-9]+:[0-9]+: (fatal )?error:|^CMake Error|cc1plus:|/ld:|^make|^ERROR: compilation failed|^lto|fatal error:|^collect2:|^g\+\+|^c\+\+|^ninja:|^FAILED:|[Aa]ssembler messages|: Error:|^/bin/sh:' \
                    "$work/compiler.log" | grep -vE '(https?://|@|[[:cntrl:]])' | tail -12 | \
                    cut -c1-240 | sed -e 's/%/%25/g' -e "s/^/::error title=Build $component::/" || true
                echo "::error title=Locked study::Failure during $phase"
                exit 1
            fi
        done
        if [[ $STUDY == layout-* || $STUDY == fresh-* || $STUDY == surface060 || $STUDY == local516 || $STUDY == query516 || $STUDY == spans-check ]]; then
            phase="build the approved layout control"
            CANDIDATE="$final_sha" bash "$root/env/install.sh" "$work/previous" engine
        elif [[ $STUDY == final-transfer || $STUDY == final-admin ]]; then
            phase="build the frozen same-worker control"
            control=23155a0104652c80d4603c5bdca6d126e077a106
            if [[ ( $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ) && $STUDY == final-admin ]]; then control="$final_sha"; fi
            CANDIDATE="$control" bash "$root/env/install.sh" "$work/previous" engine
            if [[ $STUDY == final-transfer ]]; then
                for src in "$work/engine" "$work/previous/engine"; do
                    npm ci --no-audit --no-fund --ignore-scripts --prefix "$src/bindings/node"
                done
            fi
        elif [[ $STUDY == round-admin ]]; then
            phase="build the previous experimental control"
            CANDIDATE=d4207abdd091f4b67aad7f8b9edd692af6289c0a bash "$root/env/install.sh" "$work/previous" engine
            "$py" -m pip install --only-binary=:all: --require-hashes --no-deps \
                --target "$work/weights/libs" -r "$root/env/wheels/operators.lock"
        elif [[ $STUDY == next-* ]]; then
            phase="build the frozen RC for paired control and backward reads"
            if [[ $CANDIDATE == "$final_sha" || $CANDIDATE == "$release_sha" || $CANDIDATE == "$subset_sha" || $CANDIDATE == "$retest_sha" ]]; then
                case "$STUDY" in
                    next-gate|next-smoke|next-depth|next-extent|next-metadata) ;;
                    *) exit 2 ;;
                esac
            elif [[ $CANDIDATE == 23155a0104652c80d4603c5bdca6d126e077a106 ]]; then
                case "$STUDY" in
                    next-gate|next-smoke|next-depth|next-extent|next-metadata|next-fixed|next-arrivals) ;;
                    *) exit 2 ;;
                esac
            else
                test "$CANDIDATE" = d4207abdd091f4b67aad7f8b9edd692af6289c0a
            fi
            CANDIDATE=3071aa403975049a5a64cbc714c989d969875615 bash "$root/env/install.sh" "$work/previous" engine
        elif [[ $STUDY == versions ]]; then
            phase="build the original release object for the paired control"
            CANDIDATE=63efb72361b9f4abd6b102a4292ac45da09c148b bash "$root/env/install.sh" "$work/previous" engine
        elif [[ $STUDY == saga ]]; then
            phase="verify SAGA runtime"
            lib="$work/debian/root/usr/lib/x86_64-linux-gnu"
            for f in "$work/debian/root/usr/bin/saga_cmd" "$lib/saga/"{libshapes_grid,libio_gdal}.so; do
                LD_LIBRARY_PATH="$lib" ldd "$f" > "$work/runtime"
                if grep 'not found' "$work/runtime"; then
                    echo "::error title=SAGA::Missing runtime dependency"
                    exit 1
                fi
            done
            cc -O2 -Wall -Wextra -Werror "$root/cli_meter.c" -o "$work/meter"
        fi
        if [[ $STUDY == query516 || $STUDY == round-identity || $STUDY == surface060 || $STUDY == remote060 || $STUDY == remote-repeat || $STUDY == remote-128 ]]; then
            phase="install the candidate's locked Node binding dependency"
            npm ci --no-audit --no-fund --ignore-scripts --prefix "$work/engine/bindings/node"
            if [[ $STUDY == query516 ]]; then
                npm ci --no-audit --no-fund --ignore-scripts --prefix "$work/previous/engine/bindings/node"
            fi
        elif [[ $STUDY == next-coverage || $STUDY == round-admin ]]; then
            phase="build the second Rust coverage revision"
            if [[ $STUDY == next-coverage ]]; then bash "$root/env/cbr.sh" "$work"; fi
            mkdir "$work/new-burn"
            PYO3_PYTHON="$py" PYO3_BUILD_EXTENSION_MODULE=1 CARGO_TARGET_DIR="$work/rival-target" \
                cargo build --manifest-path "$root/coverage_current/Cargo.toml" --locked --release -j 3
            cp "$work/rival-target/release/libcoverage_trials.so" "$work/new-burn/coverage_trials.so"
        elif [[ $STUDY == changing || $STUDY == next-arrivals || $STUDY == next-fixed || $STUDY == next-retention || $STUDY == next-horizon ]]; then
            phase="install geometry reuse readers"
            "$py" -m pip install --only-binary=:all: --require-hashes --no-deps \
                --target "$work/weights/libs" -r "$root/env/wheels/operators.lock"
            if [[ $STUDY != next-fixed && $STUDY != next-retention && $STUDY != next-horizon ]]; then
                micromamba create -y -p "$work/zonal-env" --file "$root/env/zonal-linux-64.lock"
                bash "$root/env/zonal.sh" "$work"
            fi
        fi
        df -h "$work"
        ;;
    inputs)
        if [[ $STUDY == spans-check || $STUDY == remote-128 || $STUDY == query516 || $STUDY == local516 || $STUDY == remote060 || $STUDY == remote-repeat || $STUDY == surface060 || $STUDY == final-transfer || $STUDY == round-identity || $STUDY == round-step || $STUDY == round-orthogonal || $STUDY == next-gate || $STUDY == next-smoke || $STUDY == next-depth || $STUDY == next-extent || $STUDY == next-metadata || $STUDY == challenge || $STUDY == partitions || $STUDY == prefixes ]]; then
            echo "All generated fixtures are checked inside the diagnostic."
            exit 0
        fi
        phase="acquire registered inputs"
        "$py" "$root/public_inputs.py" "$work/frozen/inputs"
        phase="holdout generation"
        "$py" "$root/prepare.py" --work "$work/frozen"
        cmp "$root/holdout.json" "$work/frozen/holdout.json"
        if [[ $STUDY == next-unseen || $STUDY == layout-unseen || $STUDY == fresh-unseen || $STUDY == fresh-direct-* || $STUDY == fresh-grid-* ]]; then
            echo "Transfer grids and answers generated together on this worker"
            exit 0
        fi
        phase="reference answers"
        "$py" "$root/oracle.py" --work "$work/frozen" --output "$work/ref" --cases "${reference[@]}"
        if [[ $STUDY == bands || $STUDY == layout-belgium || $STUDY == fresh-belgium || $STUDY == fresh-stores-* || $STUDY == next-belgium || $STUDY == next-positions ]]; then
            phase="reproduce Belgium's two original rasters and three all-band references"
            base="$work/brussels"
            mkdir -p "$base"
            PATH="$work/gdal/bin:$PATH" "$py" "$root/population.py" prepare --base "$base" --report "$base"
            "$py" -B "$base/driver/oracle.py" --work "$base/frozen" --output "$base/ref" \
                --cases brussels_20_three brussels_20_thirty brussels_20_stores
        elif [[ $STUDY == metrics ]]; then
            phase="higher moments and rank answer keys"
            "$py" "$root/higher_oracle.py" --work "$work/frozen" --out "$work/higher" --receipt "$work/higher/receipt.json"
            cmp "$root/data/definitions/higher.json" "$work/higher/receipt.json"
            "$py" "$root/rank_oracle.py" --work "$work/frozen" --output "$work/ranks/ref" --manifest "$work/ranks/receipt.json"
            cmp "$root/data/definitions/percentiles.json" "$work/ranks/receipt.json"
            "$py" "$root/verify_inputs.py" --work "$work" --higher --percentiles
        elif [[ $STUDY == changing || $STUDY == next-arrivals || $STUDY == next-retention ]]; then
            phase="four aligned grids and reference answers"
            "$py" "$root/grid_reference.py" --work "$work/frozen" --grid "$work/changing" --receipt "$work/changing/grid.json"
            cmp "$root/data/definitions/grid.json" "$work/changing/grid.json"
            "$py" "$root/verify_inputs.py" --work "$work" --grid
        elif [[ $STUDY == final-admin || $STUDY == round-admin || $STUDY == family || $STUDY == next-primary || $STUDY == next-indexes || $STUDY == sessions ]]; then
            phase="reproduce original RC input state"
            "$py" "$root/session_inputs.py" "$work/frozen"
        elif [[ $STUDY == formats ]]; then
            # This input is already owned in repeat-owned. repeat-tiles pays for its own conversion(s).
            phase="restore the statistics present during the original conversion"
            "$py" "$root/session_inputs.py" "$work/frozen"
            "$py" "$root/retile.py" --work "$work/frozen" --cog "$work/tiles" --output "$work/input-tiles" --cpus 4 --rasters pop.tif
            "$py" "$root/session_inputs.py" "$work/frozen" --verify "$work/tiles/4/pop.tif"
        fi
        ;;
    measure)
        if [[ $CANDIDATE == "$retest_sha" && $STUDY == fresh-grid-* ]]; then
            phase="repeat the registered automatic SKV grid"
            "$py" -B "$retest/grid.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$retest_sha" && ( $STUDY == local516 || $STUDY == query516 ||
                $STUDY == next-* || $STUDY == round-* || $STUDY == final-* || $STUDY == surface060 ||
                $STUDY == remote-repeat || $STUDY == remote-128 || $STUDY == spans-check ||
                $STUDY == layout-* || $STUDY == fresh-* ) ]]; then
            phase="verify the frozen candidate with the registered release drivers"
            if [[ $STUDY != final-admin && $STUDY != layout-* && $STUDY != fresh-* ]]; then
                export PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so"
            fi
            "$py" -B "$retest/driver.py" measure "$work" "$work/probes.json"
        elif [[ $STUDY == local516 || $STUDY == query516 ]]; then
            phase="check compact local zones, immutable SKV and concurrent reads"
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "$subset/$STUDY.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$subset_sha" && ( $STUDY == next-* || $STUDY == round-* || $STUDY == final-* || $STUDY == layout-* || $STUDY == surface060 || $STUDY == remote-repeat ) ]]; then
            phase="repeat the release panel on 516d5cc"
            if [[ $STUDY != final-admin && $STUDY != layout-* ]]; then
                export PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so"
            fi
            "$py" -B "$subset/run516.py" measure "$work" "$work/probes.json"
        elif [[ $STUDY == surface060 || $STUDY == remote060 || $STUDY == remote-repeat ]]; then
            phase="release API controls for $STUDY"
            probe="$STUDY"
            if [[ $STUDY == remote-repeat ]]; then probe=remote060; fi
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "$root/round2/final/v060/$probe.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$subset_sha" && $STUDY == fresh-direct-* ]]; then
            phase="repeat the complete Direct grid after the unseen signals"
            "$py" -B "$subset/direct516.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$subset_sha" && $STUDY == fresh-* ]]; then
            phase="repeat the registered 516d5cc process pairs"
            "$py" -B "$subset/fresh516.py" "$work" "$work/probes.json"
        elif [[ $STUDY == fresh-* ]]; then
            phase="repeat slower pairs on fresh processes"
            "$py" -B "$root/round2/final/v060/replicate060.py" "$work" "$work/probes.json"
        elif [[ $STUDY == layout-* ]]; then
            phase="paired automatic SKV selection"
            "$py" -B "$root/round2/final/v060/layout060.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$release_sha" && ( $STUDY == final-* || $STUDY == round-* || $STUDY == next-* ) ]]; then
            phase="repeat the locked panel on v0.6.0"
            if [[ $STUDY != final-admin ]]; then
                export PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so"
            fi
            "$py" -B "$root/round2/final/v060/repeat.py" "$STUDY" "$work" "$work/probes.json"
        elif [[ $STUDY == final-admin ]]; then
            phase="same-worker regression study on Rwanda admin"
            "$py" -B "$root/round2/final/speed.py" "$work" "$work/probes.json"
        elif [[ $STUDY == final-transfer ]]; then
            phase="independent integer and slanted-edge controls"
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "$root/round2/final/transfer.py" "$work" "$work/probes.json"
        elif [[ $CANDIDATE == "$final_sha" && ( $STUDY == round-* || $STUDY == next-* ) ]]; then
            phase="repeat the independent controls on $STUDY"
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "$root/round2/final/locked_final.py" "$STUDY" "$work" "$work/probes.json"
        elif [[ $STUDY == round-identity || $STUDY == round-step || $STUDY == round-orthogonal || $STUDY == round-admin ]]; then
            phase="round two $STUDY"
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "$root/round2/${STUDY#round-}.py" "$work" "$work/probes.json"
        elif [[ $STUDY == next-* ]]; then
            phase="independent experiment $STUDY"
            driver=pairs
            case "$STUDY" in
                next-gate|next-smoke|next-depth|next-extent|next-metadata|next-retention|next-horizon|next-factors|next-positions|next-indexes|next-blocks)
                    driver="${STUDY#next-}" ;;
            esac
            entry=("$root/v06/$driver.py")
            if [[ $CANDIDATE == 23155a0104652c80d4603c5bdca6d126e077a106 ]]; then
                entry=("$root/round2/locked.py" "$driver")
            fi
            PYTHONPATH="$root:$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
                "$py" -B "${entry[@]}" "$work" "$work/probes.json"
        elif [[ $STUDY == probes ]]; then
            phase="independent diagnostic probes"
            "$py" -B "$root/probe_suite.py" "$work" "$work/probes.json"
        elif [[ $STUDY == challenge ]]; then
            phase="codec and geometry controls"
            "$py" -B "$root/challenge.py" "$work" "$work/probes.json"
        elif [[ $STUDY == partitions ]]; then
            phase="single-file partitions and merge order"
            "$py" -B "$root/partition_probe.py" "$work" "$work/probes.json"
        elif [[ $STUDY == prefixes ]]; then
            phase="unaligned native prefixes and changing row depths"
            "$py" -B "$root/strip_windows.py" "$work" "$work/probes.json"
        elif [[ $STUDY == effects ]]; then
            phase="metadata and client lifecycle controls"
            "$py" -B "$root/effects.py" "$work" "$work/probes.json"
        elif [[ $STUDY == versions ]]; then
            phase="paired direct-reader control on one VM"
            "$py" -B "$root/version_pairs.py" "$work" "$work/probes.json"
        elif [[ $STUDY == imports ]]; then
            phase="first-query optional imports and minimal interpreter"
            "$py" -B "$root/import_probe.py" "$work" "$work/probes.json"
        elif [[ $STUDY == affine ]]; then
            phase="verify pixel mass and extrema across affine embeddings"
            "$py" -B "$root/affine_probe.py" "$work" "$work/probes.json"
        elif [[ $STUDY == bands ]]; then
            phase="paired file queries for disjoint and contiguous band selections"
            "$py" -B "$root/band_probe.py" "$work" "$work/probes.json"
        elif [[ $STUDY == footprint ]]; then
            phase="repeat a fixed footprint over increasing batch sizes"
            "$py" -B "$root/batch_probe.py" "$work" "$work/probes.json"
        fi
        for tag in "${series[@]}"; do
            phase="measure $tag"
            "$py" -B "$root/reproduce.py" "$tag" --work "$work" --sha "$CANDIDATE"
        done
        if [[ $STUDY == reopens ]]; then
            phase="first request and identical-URL sessions"
            "$py" -B "$root/reopens.py" "$work" "$work/probes.json"
        elif [[ $STUDY == commands ]]; then
            phase="verify command I/O"
            for tag in native-cli features-cli; do
                "$py" "$root/cli_io.py" "$tag" --sha "$CANDIDATE" --base "$work" --bench "$work/gdal" \
                    --binary "$work/engine/target/release/skarve" --meter "$work/cli_io" \
                    --out "$work/io_$tag.json"
            done
        fi
        phase="verify records"
        recorder="$root/public_record.py"
        if [[ $STUDY == remote060 || $STUDY == remote-repeat ]]; then
            recorder="$root/round2/final/v060/record060.py"
        fi
        if [[ $CANDIDATE == "$retest_sha" && $STUDY == remote-128 ]]; then
            "$py" -B "$subset/retest/record_fixed.py" "$retest" "$work" "$PWD/scratch/locked"
        elif [[ $CANDIDATE == "$retest_sha" && $STUDY == remote-repeat ]]; then
            "$py" -B "$retest/driver.py" record "$work" "$PWD/scratch/locked"
        elif [[ $CANDIDATE == "$subset_sha" && $STUDY == remote-repeat ]]; then
            "$py" -B "$subset/run516.py" record "$work" "$PWD/scratch/locked"
        else
            "$py" -B "$recorder" "$work" "$PWD/scratch/locked" "${series[@]}"
        fi
        ;;
    *) exit 2 ;;
esac
