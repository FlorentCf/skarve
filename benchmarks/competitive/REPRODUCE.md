# Reproduce the comparison

Two distinct tasks are possible. **Auditing the committed measurements** takes seconds, works offline and needs no geospatial packages. **Remeasuring** starts with a new scratch directory, builds selected engines and fetches the permitted inputs. A repeat is a new experiment with its own timings, uncertainty and failures.

The evaluation object is [`63efb72361b9f4abd6b102a4292ac45da09c148b`](https://github.com/FlorentCf/skarve/commit/63efb72361b9f4abd6b102a4292ac45da09c148b). The benchmark branch contains the drivers. See [the registration](BENCHMARK_METHODOLOGY.md), [deviations and extensions](DECISIONS.md) and [independent audit](AUDIT.md).

For a quick correctness check with only a Skarve executable and Python, run [the two tiny CLI examples](CANDIDATE.md#check-both-numerical-failures-in-one-command). This is separate from verifying the archived results.

## 1. Audit without running the engines

Use a full clone of `codex/competitive-evaluation` with LF line endings. The pinned benchmark commits and the release object must be in the local object database. Check with `git cat-file -t 63efb72361b9f4abd6b102a4292ac45da09c148b`. If missing, fetch `git fetch origin refs/heads/rc/v0.5.0` and check for the precise object again. [Candidate verification](CANDIDATE.md) uses both source trees. From the repository root with CPython 3.12, run `python -BS benchmarks/competitive/verify_study.py` for a read-only audit. It checks all tracked files in the study directory against [the inventory](data/manifest.json), which excludes itself. It also verifies the archived drivers, regenerates derived data in memory or a temporary directory, compares the results including the dashboard, checks local Markdown paths and recalculates registered decisions. The inventory covers compressed bytes as stored. The regeneration test compares decompressed content to allow for differences between zlib implementations. This detects drift in the package. Authenticate the Git revision separately.

For individual checks and in-place regeneration use the commands below.

```bash
cd benchmarks/competitive
python -S candidate.py
python -S study.py --check-git
python -S export_study.py
python -S audit_decisions.py
python -S reporting.py
git diff --exit-code -- data/export dashboard.html tables LOSSES.md METHODS.md
```

`study.py` validates the expected series and candidate, recorded code and reference digests, measured rounds, deterministic ordering, exclusions, compilation receipts and compatible pairs. It resolves the registered comparisons in two stages. The `--check-git` option compares the recorded local scripts to their original Git objects. The checked-in files are the evidence. A valid checksum establishes file identity. It cannot certify an independent rerun of an engine. Do not copy new measurements into the historical directories.

For a separate check, [audit_decisions.py](audit_decisions.py) needs only the Python standard library, the registration, the two local trial folders and [decisions.csv](data/export/decisions.csv). It imports no benchmark code. It reads all scheduled rows including warm-ups in order, applies the documented definition and capability exclusions, and recomputes the trigger list, paired ratios, both intervals and verdicts using rational arithmetic on the recorded decimal times. It accepts a relative rounding tolerance of 1e-14 for comparisons with floating-point output. This checks analysis and export. Rebuilding the oracle and rerunning engines are separate steps.

* [Release calls](data/rc/measured) include a host receipt and lossless compressed JSON lines. Round 0 is warm-up. [Release preprocessing](data/rc/build) contains the separate build records. The large batch has its own compile receipts in its host file.
* The [first local study](data/measured) and [its builds](data/build) retain the earlier Skarve object alongside the Skarve-free discrete comparisons. Reconstruct the former with `python -S study.py --preliminary`. [The preliminary decision family](data/export/preliminary.csv) and [each slot on both revisions](data/export/revisions.csv) keep separate intervals. The release dashboard contains no earlier Skarve clocks.
* [Signals from Actions](data/actions) include workflow, revision, job identifiers, artifact names, sizes, digests, expiration dates and the reported per-round clocks where available. See the retention limits below.
* [Reference receipts](data/definitions) contain hashes and rule probes. The separate [scale receipts](data/scale) include decoded identities and GEOS cross-checks. The [pilot](data/pilot) and [adapter checks](data/diagnostic) never enter a ranking. A diagnostic runs only a warm-up. Some precede a correction to an adapter or a change to the requested calculation.
* [The export](data/export) includes `cells.csv` for configurations, `pairs.csv` for both stages and secondary contrasts, `decisions.csv` for the 306 registered slots, `costs.csv` for direct crossovers, `all_in.csv` for competition against all priced alternatives, and `study.json.gz` for the nested, typed records. Null means missing or inapplicable. For example, a failed operation has no usable latency. CSV list fields are JSON. Leading formula characters in strings are quoted for spreadsheet safety.
* Download [dashboard.html](dashboard.html) as a file and open it locally with JavaScript enabled. Its observations and code are embedded. The source links are optional. A group uses one machine, input, operation, timing boundary and CPU budget. Ratios divide second time by first time within a paired round. The paired CSV includes consistency checks as well as registered tests. For confirmatory statements use `decisions.csv`, which resolves the stages.
* [Strongest external settings](data/export/strongest.csv) gives 36 summaries of those decisions. To check one row, filter by workload, budget and target, remove the internal direct rival and excluded settings, then take three separate minima over the ratios and the two simultaneous endpoints. A possible minimizer has a lower endpoint at most equal to the smallest upper endpoint.
* [Payback sensitivity](data/export/payback.csv) contains 54 [scenarios](payback.py) based only on the 21-round stage. In each row `against` selects direct Skarve, external readers or both. `first` prices the observed medians. A blank `latest` with `crossing=uncertain` includes the possibility of never paying back. A blank `earliest` with `crossing=none` rules out a finite crossing throughout the sensitivity range. The two columns ending in `_with_builds` additionally vary the build over its observed prices. See [the calculation](tables/PRIMARY.md#how-uncertain-is-payback).

[tradeoffs.csv](data/export/tradeoffs.csv) contains **every** planned external pair including those without a usable clock. Filter `supported_loss` for the registered losses. `speed_signal` also includes a lower marginal or paired median, even if inconclusive. `any_signal` includes those comparisons, lower observed resource counters, windows of lower modeled total cost and an eligible rival where Skarve could not return a comparable answer. Inspect `role`, `decision`, `priced`, the preparation scope and the individual counters before interpreting any direction. [The loss report](LOSSES.md) gives the definitions and groups the time observations by series. No aggregate rank is computed.

[status.csv](data/export/status.csv) maps configuration IDs to projects and recipes, with the actual inclusion rule, planned and completed slots, reason and source per setting. It counts the two clocks of the established suite once. [METHODS.md](METHODS.md) summarizes the denominators and explains why missing slots do not count as separate crashes.

In [all_in.csv](data/export/all_in.csv), `first` and `last` give the interval where a prepared setting costs strictly less than every priced non-Skarve alternative to that setting. The `first_all` and `last_all` fields additionally include all priced Skarve options, such as competing index layouts. A missing first count means no such interval. A missing last count with a valid first means it continues indefinitely under the model. The `unpriced_all` field identifies any omitted method without a matching build bill. A calendar refresh or a batch size change can invalidate these estimates.

In the dashboard open **Build costs**, expand a setting and change **Queries per build**. Bars show the build time divided by the query count plus the per-query time. They include the selected comparison and the lowest-cost settings, with each build charged once. Filters change which rows you inspect. They do not narrow the eligible alternatives in a price comparison. The filtered CSV includes your chosen count, both totals, the saving, the number of priced settings, the cheapest setting overall and the cheapest non-Skarve alternative excluding the selected index. These are modeled costs within the displayed experiment. Use [the session study](tables/SESSIONS.md) to check startup, repeated visits and changes in the first sustained crossing.

Use **Workload mix** for several request types on one population file between updates. Enter whole calls, from zero to one million for each request type. Every candidate must handle the complete selected set with the same reader and at most one shared build. The model omits switching between readers and reuse of geometry-specific plans. It never combines different hosts, studies or CPU budgets. Each input median is rounded to the nearest nanosecond before integer arithmetic. This unit facilitates comparison at strict boundaries and implies no additional precision in the measurements. The table gives the interval of whole repetitions of the selected mix where each reader is strictly cheapest, with ties left unassigned.

[One of each](data/export/mixes.csv) supplies an example for every eligible experiment and roster, including exclusions. Check it with [the independent Python implementation](workload_mix.py). The offline browser test matches the downloaded CSV, prices and integer crossings to Python, including zeros and very large request counts. The measured Sessions view uses separate clocks and observations. A model total is neither a measured end-to-end session nor a statistically supported win.

[mix_bounds.csv](data/export/mix_bounds.csv) checks the three-country conversion study [for arbitrary request counts](mix_bounds.py). The four prices in each vector are the build and the three single-call medians in the order of `cases`. Multiply reader A by `a_weight` and reader B by its complement. Each of the four component prices of that blend is at most `ceiling` times the corresponding target price. The cheaper single reader always costs at most the blend. The exact fractions are supplied for checking the inequalities. The `sensitivity_ceiling` keeps those weights and includes both favorable build extremes for SKV and omission of any one paired round per request type. The single-request sensitivity column gives only nonempty SKV windows against the complete roster. Omission 0 means the original 13 rounds. The samples behind the build medians appear in `build_samples_ms` in [costs.csv](data/export/costs.csv). These are deterministic checks of a cost model. They cannot establish a statistical verdict.

[formats.csv](data/export/formats.csv) prices the original file, losslessly converted COG and SKV options, including the case where a COG is already available. See [the format comparison](tables/FORMATS.md) for the corresponding cost windows. In [costs.csv](data/export/costs.csv), `first` is the registered estimate from marginal medians. A separate sensitivity analysis computes `paired_first` from the median per-round saving and maps both ends of a pointwise 95% sign interval for that saving to `paired_range`. A null endpoint means no finite crossing at that saving. These scenarios hold build prices fixed and describe different estimates of query cost.

[sensitivity.csv](data/export/sensitivity.csv) preserves early, late and relative-order subsets of the selected complete pairs. [answers.csv](data/export/answers.csv) checks consistency of serialized results across selected Skarve paths and budgets. [replications.csv](data/export/replications.csv) retains each matching comparison, including the absence of a particular configuration from a rerun. These are exploratory checks for reversals. None feeds back into the registered decisions.

Open **Sessions** to compare actual cumulative costs for different starting files and workloads. Switch between elapsed time and the paired ratio. Click the chart or move the slider with the arrow keys to inspect a call count. The expandable table and curve CSV include all measured call counts for the selected pair. No curve extends beyond the observations. The [original](data/rc/measured/sessions), [paid conversion](data/rc/public/formats/measured/repeat-tiles) and [existing COG](data/rc/public/formats/measured/repeat-owned) clocks include each preparation, every call and the separate verification.

[sessions.csv](data/export/sessions.csv) includes the observed cost through each query in each scenario with a new build. Columns `first` and `sustained` use the median paired ratio and strict savings. The latter requires savings through the last tested call. `best_direct` names the competing direct engine with the smallest median total at the endpoint. The `best-per-round` comparator allows retrospective choice of one competing direct engine for an entire prefix in each block. This is a conservative cost control, unavailable as an a priori deployment choice.

A minimal example reads one configuration and its paired decision without any software beyond Python.

```bash
python -S - <<'PY'
import gzip, json
from pathlib import Path
data = json.loads(gzip.decompress(Path("data/export/study.json.gz").read_bytes()))
row, = (r for r in data["decisions"] if r["case"] == "three" and
        r["target"] == "skarve" and r["rival"] == "terrio" and r["cpus"] == 1)
print(row)
series, = (s for s in data["series"] if s["name"] == row["series"])
print([(c["engine"], c["ms"]) for c in series["cells"] if c["case"] == row["case"]
       and c["cpus"] == row["cpus"] and c["engine"] in (row["target"], row["rival"])])
PY
```

## 2. Build the registered comparison

Use an unprivileged x86-64 Linux account. The measured system was Debian 13. See [environment details](ENVIRONMENT.md) for precise versions, build flags, dependencies, storage and differences between hosts. Review the licenses in the [inventory](COMPETITIVE_LANDSCAPE.md) and [input manifest](sources.json) before fetching. None of the following dispatches cloud jobs or publishes data.

Start in `benchmarks/competitive`. Choose a short, private scratch path outside the repository. Avoid spaces in the prefix for the R and JVM build tools. Keep this shell for the later commands.

```bash
work=$(mktemp -d)
export PYTHON=python3.12 RUSTUP_TOOLCHAIN=1.98.1 JOBS=2
export PROJ_NETWORK=OFF OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 NUMEXPR_NUM_THREADS=1 OMP_NUM_THREADS=1
unset PYTHONPATH GDAL_DATA GDAL_DRIVER_PATH PROJ_DATA PROJ_LIB LD_LIBRARY_PATH
bash env/install.sh "$work" py engine gdal r cogzilla
py="$work/py/bin/python"
"$py" prepare.py --work "$work/frozen"
"$py" oracle.py --work "$work/frozen" --output "$work/ref"
"$py" verify_inputs.py --work "$work"
```

The [input builder](prepare.py) verifies downloads and checks the regenerated holdout manifest. [Verification](verify_inputs.py) checks every TIFF, GeoJSON, ordered zone ID, coordinate, CRS and reference digest. A different GeoPackage creation timestamp is harmless. Investigate any other mismatch before benchmarking. No calls to the candidate are needed to create the planar answer keys.

### Run paired trials

```bash
"$py" reproduce.py primary --work "$work" --show
"$py" reproduce.py compile --work "$work"
"$py" reproduce.py primary --work "$work"
"$py" reproduce.py confirm --work "$work"
"$py" evidence.py "$work/raw/closed-63efb72" --build "$work/raw/build-63efb72" --out "$work/primary.json"
```

[series.json](series.json) lists the arguments and full driver commit for each original local series. [supplements.json](supplements.json) records the additions after the release freeze. [reproduce.py](reproduce.py) extracts the selected driver under `$work/tmp` and launches the original scripts. `--show` prints the recipe before any automatic restriction to confirmation cases. The confirmation command recomputes the trigger from *your* first stage. It skips untriggered workloads and exits successfully if none qualify. The two samples never pool. To reconstruct the decisions from your own run, use the same resolver.

```bash
"$py" - "$work" <<'PY'
from pathlib import Path
import sys
from collections import Counter
from evidence import analyze
from study import resolve, claims
raw = Path(sys.argv[1])/"raw"
first = analyze(raw/"closed-63efb72")
repeat = analyze(raw/"confirm-63efb72") if first["confirmation"] else None
decisions = resolve(first,repeat)
for target in ("skarve", "skarve-skv"):
    print(target,Counter(r["verdict"] for r in decisions if r["target"]==target))
    print("Ahead of all eligible external settings",
          sum(r["all_eligible"] for r in claims(decisions) if r["target"]==target))
PY
```

Do not start concurrent timing jobs on the same host. Use at least four available logical CPUs. Preserve stderr under `$work/errors`, host receipts, build records and warm-ups. A trial failure remains visible. A driver or machine failure calls for a new independent series and a recorded deviation. A different hash, implementation or host can change which settings win.

## 3. Replay an extension

The table gives additional components beyond the registered install. Install each component once with `bash env/install.sh "$work" COMPONENT ...`. Reuse the verified `compile` output. Each command below runs one whole study, including any associated non-SKV build step. Do not select only the fastest query plan.

| Series argument to `reproduce.py` | Extra installation or dependency |
|---|---|
| `defaults`, `default-geo`, `default-satellite`, `prepared`, `cold`, `scale-cpu`, `more-r`, `more-r-five` | `cli r-current` |
| `satellite` | Base install and `compile`. This [supplement](satellite.py) keeps the one-request failures and measures a [native split](cogzilla_blocks.py) separately. |
| `batch-readers` | Base install and `compile`. [Worker pool](pool_reader.py) measurement uses Linux CPU clocks and per-process I/O counters. The frozen GeoPackages have one-based contiguous integer FIDs. |
| `pip-readers` | `fiona` adds a separate import directory. Keep both Fiona and the osgeo bindings out of the default Python environment. The [adapter](pip_readers.py) enables each reader only in its own worker. |
| `imports-warm`, `imports-cold` | No extra component for warm. Add `cli r-current` for cold |
| `zarr-v2`, `zarr-v3`, `zarr-shard`, `zarr-http-v2`, `zarr-http-v3`, `zarr-http-shard`, `zarr-default-shard` | `zarr-http`. Run `zarr-v2` first to build all three stores |
| `resident`, `interactive`, `service` | `cli r-current sabre` |
| `http-0`, `http-tuned-0`, `http-20`, `http-tuned-20` | `cli r-current` and local loopback |
| `environment`, `stress`, `rss`, `rectangles` | `cli r-current` |
| `higher` | Extra metric answer keys and shared building weight file below |
| `percentiles` | Use `planar` and the current terra installation. Generate the rank reference below. |
| `bundle`, `arrivals` | `operators`, four building layers and answer keys below. Every call starts without a coverage plan. [Observed file-by-file costs](data/export/arrivals.csv) include operator creation. |
| `zonal-bundle`, `zonal-arrivals` | Same inputs, plus the optional R zonal setup below. A separate set of four readers. |
| `native-cli`, `million` | `cli`. See the extra inputs for `million` below |
| `features-cli` | `cli terrio-cli` for native commands retaining geometry. The standalone Terrio executable is pinned separately from the Python wheel. |
| `page-cache` | Same as `features-cli`, on Linux with `mincore`, `posix_fadvise` and about 80 MiB of disposable local storage. Both temperature ledgers are generated in one run. |
| `saga-radius`, `saga-batches` | `saga` and the Debian runtime libraries. Build the [external command meter](cli_meter.c) as `cc -O2 -Wall -Wextra -Werror cli_meter.c -o "$work/meter"`. This roster uses no R reader. |
| `sql` | `postgis`. Run as a non-root account |
| `sparse` | `cli r-current coverage` |
| `decoded`, `decoded-five`, `decoded-r` | `cli r-current coverage arrays`. The R lock includes raster and stars. The additional Python wheels live under `$work/arrays/libs`. |
| `operators` | `coverage operators` |
| `planar` | `coverage planar` |
| `response` | Run `planar` and `compile` first and retain their row prefixes and SKV. Install `cli cogzilla` and the base readers. [Responses](data/export/responses.csv) include opening at every horizon. Disk build costs remain separate. |
| `sessions` | `coverage planar cogzilla` for complete application sessions including construction |
| `repeat-tiles`, `repeat-owned` | `planar cogzilla` and the exact conversion input described under [COG sessions](#cog-sessions). |
| `temporal` | Original primary configuration with 13 rounds. The release repeat uses a fresh public VM. [Replication checks](data/export/replications.csv) list all matched, excluded and absent settings. |
| `carve`, `carve-interactive` | Run `carve` before `carve-interactive` for the separate RSI |
| `sampling` | `cli r-current sampling` |
| `dev` | `dev` |
| `cog` | `eider` |
| `tiles` then `owned` | Base install including Cogzilla. Keep the three COGs per CPU budget from `tiles` available when running `owned`. The latter builds separate SKVs from those exact files. |
| `nested` | Run `tiles` after the primary setup. Keep the verified four-CPU COG and SKV. This experiment uses 45 persistent workers with one active call at a time. |
| `geotrellis` | `geo-jvm` |
| `spark-center`, `spark-touch` | `spark`, GeoArrow and discrete answer keys. The first includes the lossless TIFF conversion |
| `labels` | Discrete answer keys below |
| `center` | `cli geo-jvm discrete whitebox` and `labels` |
| `touch` | `geo-jvm discrete` and discrete answer keys |
| `hybrid` | `discrete`, system QGIS and discrete answer keys |

For example, to check the native executables and the specialized row-prefix alternative in a fresh registered installation, run the following.

```bash
bash env/install.sh "$work" cli coverage planar
"$py" reproduce.py native-cli --work "$work"
"$py" reproduce.py planar --work "$work"
"$py" evidence.py "$work/raw/planar" --build "$work/raw/build-63efb72" \
    --integral-build "$work/raw/build-prefix" --out "$work/planar.json"
```

The input generators below never time a candidate. The scale command will create a 100-million-pixel TIFF and two GeoPackages if absent. For this comparison allow space for the transient million-row CSV files and several GiB of RAM. GeoArrow comes with the `discrete` component. To install it separately, use `"$py" -m pip install --no-deps --only-binary=:all: --require-hashes --target "$work/geoarrow" -r env/wheels/geoarrow.lock`.

```bash
"$py" discrete_reference.py --work "$work/frozen" --out "$work/discrete" --fractional "$work/ref"
"$py" -S membership.py --work "$work" --check
"$py" higher_oracle.py --work "$work/frozen" --out "$work/higher" --receipt "$work/higher/receipt.json"
cmp data/definitions/higher.json "$work/higher/receipt.json"
"$py" verify_inputs.py --work "$work" --higher
"$py" reproduce.py higher --work "$work"
"$py" rank_oracle.py --work "$work/frozen" --output "$work/ranks/ref" --manifest "$work/ranks/receipt.json"
cmp data/definitions/percentiles.json "$work/ranks/receipt.json"
"$py" verify_inputs.py --work "$work" --percentiles
"$py" rank_probe.py --bench "$work/gdal" --r "$work/r" --r-extra "$work/r-current" --tbb "$work/cpp/tbb" \
    --geos-grid "$work/geos_percentiles.so" --library "$work/engine/target/release/libraster_engine.so" \
    --bindings "$work/engine/bindings/python" --output "$work/ranks/probe.json"
"$py" rank_symmetry.py --bench "$work/gdal" --r "$work/r" --r-extra "$work/r-current" --tbb "$work/cpp/tbb" \
    --geos-grid "$work/geos_percentiles.so" --library "$work/engine/target/release/libraster_engine.so" \
    --bindings "$work/engine/bindings/python" --output "$work/ranks/symmetry.json"
PYTHONPATH="$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
    "$py" rank_classes.py --output "$work/ranks/classes.json"
PYTHONPATH="$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
    "$py" rank_table.py --output "$work/ranks/table.json"
"$py" reproduce.py percentiles --work "$work"
"$py" edge_probe.py --bench "$work/gdal" --r "$work/r" --r-extra "$work/r-current" --tbb "$work/cpp/tbb" \
    --library "$work/engine/target/release/libraster_engine.so" --bindings "$work/engine/bindings/python" \
    --output "$work/edges.json"
"$py" orientation_probe.py --bench "$work/gdal" --r "$work/r" --r-extra "$work/r-current" --tbb "$work/cpp/tbb" \
    --library "$work/engine/target/release/libraster_engine.so" --bindings "$work/engine/bindings/python" \
    --output "$work/orientations.json"
"$py" orientation_cli.py --bench "$work/gdal" --output "$work/orientation_cli.json"
# After installing the operators component, check geographic coverage models.
"$py" area_rules.py --work "$work/frozen" --operators "$work/weights/libs" \
    --library "$work/engine/target/release/libraster_engine.so" --bindings "$work/engine/bindings/python" \
    --output "$work/area_rules.json"
# Optional, separate physical-area and climate stack. Keep the primary Python
# environment for the outer script. Only the climate subprocess uses ESMF.
micromamba create -y -p "$work/weather" --file env/weather-linux-64.lock
"$py" weather_probe.py --climate-env "$work/weather" --work "$work/frozen" \
    --operators "$work/weights/libs" --library "$work/engine/target/release/libraster_engine.so" \
    --bindings "$work/engine/bindings/python" --output "$work/weather.json"
"$py" edge_values.py --bench "$work/gdal" --r "$work/r" \
    --library "$work/engine/target/release/libraster_engine.so" --bindings "$work/engine/bindings/python" \
    --output "$work/edge_values.json"
"$py" edge_sweep.py --library "$work/engine/target/release/libraster_engine.so" \
    --bindings "$work/engine/bindings/python" --output "$work/edge_sweep.json"
"$py" contact_probe.py --library "$work/engine/target/release/libraster_engine.so" \
    --bindings "$work/engine/bindings/python" --output "$work/contact.json"
LD_LIBRARY_PATH="$work/gdal/lib" PROJ_DATA="$work/gdal/share/proj" GDAL_DATA="$work/gdal/share/gdal" \
    "$work/gdal/bin/python" envelope_probe.py --output "$work/envelope.json"
"$py" slivers.py --work "$work/frozen" --reference "$work/ref" --output "$work/slivers.json"
cmp data/definitions/slivers.json "$work/slivers.json"
"$py" extrema_probe.py --work "$work/frozen" --reference "$work/ref" --skv "$work/skv-63efb72" \
    --bench "$work/gdal" --r "$work/r" --r-extra "$work/r-current" --tbb "$work/cpp/tbb" \
    --library "$work/engine/target/release/libraster_engine.so" --bindings "$work/engine/bindings/python" \
    --output "$work/extrema.json"
"$py" grid_reference.py --work "$work/frozen" --grid "$work/changing" --receipt "$work/changing/grid.json"
cmp data/definitions/grid.json "$work/changing/grid.json"
"$py" verify_inputs.py --work "$work" --grid
"$py" reproduce.py bundle --work "$work"
"$py" reproduce.py arrivals --work "$work"
micromamba create -y -p "$work/zonal-env" --file env/zonal-linux-64.lock
bash env/zonal.sh "$work"
"$py" reproduce.py zonal-bundle --work "$work"
"$py" reproduce.py zonal-arrivals --work "$work"
"$py" reproduce.py labels --work "$work"
for name in small million; do
  "$py" million_oracle.py --work "$work/many" --name "$name" --out "$work/scale-ref"
done
"$py" verify_inputs.py --work "$work" --discrete --scale --higher --percentiles --grid
"$py" reproduce.py million --work "$work"
"$py" scale_contacts.py --work "$work/many" --reference "$work/scale-ref" \
  --out "$work/scale_contacts.json"
cmp "$work/scale_contacts.json" data/definitions/scale_contacts.json
"$py" scale_replay.py --base "$work" --series "$work/raw/million-63efb72" \
  --bench "$work/gdal" --out "$work/scale_replay.json"
```

### COG sessions

Use a fresh scratch directory with the registered inputs, oracles and installed readers for this pair of studies. The measured sessions used the original statistics metadata. Adding it to a scratch directory used by other comparisons can change the bytes of their inputs. For `tiles`, `owned`, `nested` and the HTTP studies keep the clean input. [The metadata decision](DECISIONS.md) and [the verification code](session_inputs.py) explain the two COG hashes.

```bash
"$py" session_inputs.py "$work/frozen"
"$py" retile.py --work "$work/frozen" --cog "$work/tiles" --cpus 4 \
    --rasters pop.tif --output "$work/input-tiles"
"$py" session_inputs.py "$work/frozen" --verify "$work/tiles/4/pop.tif"
"$py" reproduce.py repeat-tiles --work "$work"
"$py" reproduce.py repeat-owned --work "$work"
```

Only `repeat-owned` receives the prepared COG. `repeat-tiles` reads the original and pays for conversion in each applicable session. The untimed check before these runs compares the compressed payload, grid, values, masks, statistics and both file identities.

### Check command I/O separately

Once `million`, `native-cli` and `features-cli` have finished, keep their raw directories, inputs, binaries and indexes. This [independent replay](cli_io.py) reruns each command twice in the order of rounds one and two, using the same CPU sets. It checks the complete output again. It publishes only I/O counts and accuracy information. Linux must account for reaped children in the parent's counters. The [meter](cli_io.c) calibration requires exactly 5,100 logical bytes read and 1,771 written, in two reads and one write.

```bash
cc -std=c11 -O2 -Wall -Wextra -Werror cli_io.c -o "$work/cli_io"
"$work/cli_io" --control
for study in million native-cli features-cli; do
  "$py" cli_io.py "$study" --base "$work" --bench "$work/gdal" \
    --binary "$work/engine/target/release/skarve" --meter "$work/cli_io" \
    --out "$work/io_${study}.json"
done
```

[cli_io.csv](data/export/cli_io.csv) keeps these observations separate from the timed trials. `matches` counts the matching answer checks, including the ordered numerical digest, **and** file sizes among the 14 original calls (including warm-up). A matching size does not establish a byte-identical file. Check `valid` separately. A failed gate can reproduce too.

### Vary CPU budget and batch size together

`"$py" reproduce.py nested --work "$work"` runs the [scaling experiment](nested.py) on the first 1 through 256 stores in powers of two. It checks every geometry, a [frozen digest per batch](data/definitions/nested.json) and each answer against the corresponding row of the complete reference. All readers open the same GeoPackage for a given size. Identical raster bytes are used at each CPU setting. Both converted files were prepared with four CPUs. Only the four-CPU rows include their build costs.

[scaling.csv](data/export/scaling.csv) gives every reader's change in throughput across budget pairs and across neighboring batch sizes. The ratio is (zones after / seconds after) divided by (zones before / seconds before) in each of 13 rounds. The central value and pointwise interval refer to those paired ratios. The separate zones per second columns use individual time medians. A ratio above one means higher throughput. A larger batch can still take more time. Worker RSS records the process high-water mark including earlier sizes, so it cannot establish the incremental memory cost of an extra store.

### Separate parallel reads from growth in the raster footprint

`python -BS batch_review.py --raster "$work/inputs/pop.tif"` verifies the original file hash and decodes BigTIFF tags 273 and 279 directly. It then validates the [fixed-footprint trials](data/rc/public/footprint) against the frozen assignment and all 14 rounds. Omit `--raster` for the offline audit without the source image. For each four versus one CPU pair the [contrast table](data/export/footprint_pairs.csv) records the signed within-round change in logical read bytes, including its minimum and maximum. Only the repeated single-circle case on the original file has a single encoded strip as a yardstick. These counts include process overhead and can differ from physical I/O. Use the `footprint` public study to repeat the measurement.

### Check the effect of file residency

`"$py" reproduce.py page-cache --work "$work"` uses the [same native geometry commands](native_commands.py) with the [input page experiment](page_cache.py). The `cli` installation builds two versions of the [wait-based meter](cli_io.c). The version here adds a clock, stopped before reading any counters. Its calibration is recorded in both host files. The temporary directory must support synchronization, per-file eviction and residency checks on private copies. If any file cannot reach the chosen state the experiment stops. There is no global cache flush.

Each record's `before` and `after` arrays give resident pages of the vector and raster in that order. Multiply by `page_bytes` for page capacity. Bytes in the final page may be unused. `within_pair` is 0 for the first temperature and 1 for the second. Use [input_cache.csv](data/export/input_cache.csv) to compare a reader against itself across the two states. Ratios divide cold by warm wall time within rounds, excluding warm-up. `identical` counts identical ordered numerical answers. This experiment measures the state of input file pages in the guest OS. Storage devices, filesystem metadata and library pages may remain warm.

### Cost accounting

Use `evidence.py --help` for separate inputs to the cost model. A measured CPU budget without a matching build gets no same-budget crossover. The two-CPU series reuses a four-CPU index. [study.py](study.py) also joins verified rasterized labels to the center-only comparison and computes total-cost windows from [costs.py](costs.py). Calculations use medians and a strict inequality. Where applicable the export gives both the individual builds and the first actual cumulative crossing in measured round order. Rebuilding the input resets reuse.

For repeated calls see [the first and sustained crossings](tables/SESSIONS.md). [sessions.csv](data/export/sessions.csv) gives every prefix under each fixed setting and two retrospective rival controls. The `best-per-round` column value means the fastest cumulative total from a single external direct setting at that prefix within that round. `best-paid-per-round` also permits external alternatives with their observed preparation charge, excluding the target. No rival can switch readers within the prefix. All the intermediate answers must pass. Failed sessions appear in the configuration and status files and have no eligible curve. Whole-session medians include construction once. Multiplying such a time by another call count would double charge the build.

## 4. Check the public replications

### Read or repeat a full study on a fresh public runner

The [worker index](tables/WORKERS.md) maps each filter to its measurement, review, host and archived files. The [JSON version](data/export/public_workers.json) also lists the run times, binary digests, compiler, kernel, CPU IDs, workflow revisions and artifact checksum. One job can contain multiple series. The [attempt log](DECISIONS.md#infrastructure-failures-and-recovery) includes the jobs that did not supply usable observations. Keep those separate from failed reader settings inside successful jobs.

For [these studies](data/rc/public), open the study directory and read `source.json`, `review.json` and `receipt.json` together. The original measurements live under `measured/` and `build/`. Diagnostic jobs instead contain `probes.json`. [The verifier](public_ledger.py) reads the files without network access. The first public rebuild [repeated the eight diagnostics twice](data/rc/public/probes) including every recorded HTTP range. Only the executable hashes differed from the earlier observations.

```bash
python -BS -c 'from public_ledger import baseline; print(sorted(baseline()))'
python -BS probe_review.py --out "$work/probe-review.json"
python -BS challenge_review.py --out "$work/challenge-review.json"
python -BS affine_review.py --out "$work/affine-review.json"
python -BS band_review.py --out "$work/band-review.json"
python -BS partition_review.py --out "$work/partitions.json"
python -BS strip_review.py --out "$work/prefixes.json"
# Rebuild the rational masses and independently compare all clipped cells with GEOS.
"$py" -B affine_oracle.py --geos
# To also rebuild every codec answer from the seeded arrays, use the NumPy environment.
"$py" -B challenge_review.py --arrays
```

The [validation tables](tables/VALIDATION.md) come from [both scored passes](data/export/verification.json). The [replay](verification.py) reads the numerical and transfer ledgers separately from the benchmark clocks. [Band selection builds](data/export/band_builds.csv), [query settings](data/export/band_cells.csv) and [paired estimates](data/export/band_pairs.csv) come from the separate `bands` public study. The reader recomputes each projected answer key from the archived all-band reference and verifies its digest before comparing the selected statistics.

To remeasure, run the manual workflow on a public branch containing the [driver](public_study.sh) and the desired engine commit. Use a standard free `ubuntu-24.04` runner. The program accepts a study name and a full engine SHA. This example uses the diagnostic study and keeps new files outside the permanent record.

```bash
sha=63efb72361b9f4abd6b102a4292ac45da09c148b
gh workflow run benchmark-sota.yml --ref codex/competitive-evaluation \
  -f intensity=study -f filter=probes -f engine_sha="$sha"
# After successful completion, put the run number in source_id.
gh workflow run benchmark-sota.yml --ref codex/competitive-evaluation \
  -f intensity=review-study -f filter=1 -f source_run="$source_id" -f engine_sha="$sha"
# After review, put the second run number in review_id.
python -BS public_ledger.py "$source_id" "$review_id" "$sha" "$work/review"
```

The source job creates the artifact. The read-only review verifies the digest, decompresses only the allowlisted JSON ledgers and validates them against the receipt. It exports the same records in numbered XZ and URL-safe base64 pages for clients that can read public job annotations but cannot download expiring storage links. Choose 1 through 6, 8 or 12 parts in the review filter. Recent source runs give a **Review parts** notice for the 48-page limit per job. If the pages do not fit, repeat only the review with more parts. [Recovery](public_review.py) checks page numbering, identifiers and hashes before restoring the original UTF-8 bytes. The local archive retains the verified tables and review headers without a second copy of the encoded transport.

### Preserve a replacement candidate separately

The [handoff](freeze.py) requires a full immutable commit in a comment on PR #20, the same object on the release branch when captured, and the matching completed CI and wheel workflows. Capture it only once. The engine is selected independently of the workflow ref. Use the IDs for those exact jobs. An intermediate branch tip alone is insufficient.

```bash
git fetch origin refs/heads/rc/v0.5.0:refs/remotes/origin/rc/v0.5.0
python -BS freeze.py "$sha" "$comment_id" "$ci_run" "$wheel_run" --out data/recheck/freeze.json
python -BS recheck.py --partial --check-git
```

Commit that handoff record to the benchmark branch before starting the new public runs. The [offline verifier](verify_study.py) recognizes a standalone handoff. Once a result is included, it requires the complete second report. Work in progress can be audited with the partial check above. The original measurements, exports, decisions and [dashboard](dashboard.html) stay under the original paths.

Use the frozen SHA with the same manual workflow commands as above. The complete [plan](recheck.py) consists of the following filters. Each study has its own measurement and review. For a replication filter, wait for the previous replication to complete before dispatching the next one. Use the same rule for its paired review. The workflow cancels overlapping runs in those groups.

| Workflow mode | Filters | Evidence |
|---|---|---|
| `study` | `family temporal http zarr tiles commands sessions formats metrics geometry defaults methods` | Measured series, including construction on that VM where required |
| `study` | `probes challenge effects versions reopens footprint imports affine bands partitions prefixes` | Separate checks and controls, including old and new binaries on the same VM for `versions` |
| `replicate` | `layouts full population native transfer strips` | Both hosts plus `review-pairs` with `filter=rounds` for the same source run |
| `replicate` | `live scale` | Original records for both hosts, no paired review |
| `study` | `changing coverage decoded operators` | Additional specialist comparisons for the sprint, each with a separate review |
| `replicate` | `fixed rust` | Additional specialist replicas on both hosts, each with a paired review using `rounds` |

For `study`, use the number printed under **Review parts** as the `review-study` filter. Check the original artifact, SHA and review together. Preserve unsuccessful runs separately. For the country tests retain the [existing input lock](data/definitions/transfer_inputs.json). Keep the 256-pixel compile in the primary program even if a package default changes. The separate `bands` program measures compilation without options.

```bash
# Once per study, including each diagnostic
python -BS public_ledger.py "$source_id" "$review_id" "$sha" data/recheck/public
# For each replicate filter, record its source and any paired review
python -BS action_data.py --notes --out data/actions "$source_id"
# For layouts, full, population, native, transfer, strips, fixed and rust
python -BS action_data.py --notes --out data/actions "$review_id"
python -BS recheck.py --panel "$filter" --source "$source_id" --review "$review_id"
# For live and scale only
python -BS recheck.py --panel "$filter" --source "$source_id"
# Once all inputs have been checked
python -BS recheck.py --write
python -BS audit_decisions.py --replacement
```

The writer reconstructs the separate replacement CSVs, HTML, tables, changes relative to the original decision slots and loss ledger. It also regenerates [the sprint list](SPRINT.md), [main pairs](sprint_targets.csv) and [other clocks](sprint_clocks.csv) using [the paired median filter](sprint_targets.py). The new methods inventory shows which series ran on each revision, including older observations that were never repeated. The narrative and the new interval citations require independent review before sealing. Use `verify_study.py` in a clean clone of the finished publication to rebuild the computed outputs and verify every printed interval. A checkout of the original report by itself needs no new jobs.

The [revision comparison](version_report.py) has two different sources. Use `revisions.csv` for changes in the registered competitive decisions. Only `versions.csv` measures the two Skarve builds in pairs on one machine. Its twelve rows, the direct-reader chart and `tables/RECHECK_VERSIONS.md` all come from [one diagnostic](version_pairs.py) with six workloads and two CPU budgets. Each summary retains both commits, the public run number and the status counts for both processes, including warm-ups. A change in the competitive decision alone cannot measure an engine speedup.

### Paired runs and special workloads

The [Belgian direct comparisons](data/export/belgium.csv) pair each workload, CPU budget and clock with two selection policies. The baseline uses the standard HTTP settings. The second picks the lowest observed eligible direct Skarve time, including tuning. A row without an eligible external rival has empty comparisons. For a strict reading check the lowest individual pointwise lower endpoint across eligible rivals, bearing in mind that these intervals are descriptive. All 50 workload and CPU combinations appear under both policies and clocks.

The existing [manual workflow](../../.github/workflows/benchmark-sota.yml) takes a benchmark ref and a separate `engine_sha`. The historical workflow does not support all these modes. Use the driver revisions in the linked receipts to inspect exactly what ran. Running this workflow on another account or repository can incur charges. It is not required for offline review.

The [release run ledger](data/rc/runs.json) identifies the original jobs for `63efb72`. The table gives the filter for `intensity=replicate` except for the first row. The `head_sha` in a run receipt is the workflow revision. The benchmark separately records the engine revision and any pinned earlier driver. The input lock runs no engine. Readback jobs check the original artifacts without timing the algorithms again.

| Study | Workflow input | Source run and saved receipt | Independent readback |
|---|---|---|---|
| Established Belgian suite | `rigorous`, empty filter | [52048207364](https://github.com/FlorentCf/skarve/actions/runs/52048207364) · [JSON](data/actions/52048207364.json) | [52056694846](https://github.com/FlorentCf/skarve/actions/runs/52056694846) · [JSON](data/actions/52056694846.json) |
| Complete primary roster | `full` | [52049175449](https://github.com/FlorentCf/skarve/actions/runs/52049175449) · [JSON](data/actions/52049175449.json) | [52061395704](https://github.com/FlorentCf/skarve/actions/runs/52061395704) · [JSON](data/actions/52061395704.json) |
| Tiled GeoTIFF alternative | `tiles` | [52079575036](https://github.com/FlorentCf/skarve/actions/runs/52079575036) · [JSON](data/actions/52079575036.json) | [52081776290](https://github.com/FlorentCf/skarve/actions/runs/52081776290) · [JSON](data/actions/52081776290.json) |
| Sum algorithms | `recipes` | [52071282322](https://github.com/FlorentCf/skarve/actions/runs/52071282322) · [JSON](data/actions/52071282322.json) | [52073649289](https://github.com/FlorentCf/skarve/actions/runs/52073649289) · [JSON](data/actions/52073649289.json) |
| Native CSV | `native` | [52083187143](https://github.com/FlorentCf/skarve/actions/runs/52083187143) · [JSON](data/actions/52083187143.json) | [52084464003](https://github.com/FlorentCf/skarve/actions/runs/52084464003) · [JSON](data/actions/52084464003.json) |
| Native GeoJSON | `features` | [52081747833](https://github.com/FlorentCf/skarve/actions/runs/52081747833) · [JSON](data/actions/52081747833.json) | [52083210973](https://github.com/FlorentCf/skarve/actions/runs/52083210973) · [JSON](data/actions/52083210973.json) |
| 10,000 and one million zones | `scale` | [52084436103](https://github.com/FlorentCf/skarve/actions/runs/52084436103) · [JSON](data/actions/52084436103.json) | Calls in source job |
| Brussels, one and 20 bands | `population` | [52065660922](https://github.com/FlorentCf/skarve/actions/runs/52065660922) · [JSON](data/actions/52065660922.json) | [52066925539](https://github.com/FlorentCf/skarve/actions/runs/52066925539) · [JSON](data/actions/52066925539.json) |
| 20-band SKV settings | `layouts` | [52069524111](https://github.com/FlorentCf/skarve/actions/runs/52069524111) · [JSON](data/actions/52069524111.json) | [52071313497](https://github.com/FlorentCf/skarve/actions/runs/52071313497) · [JSON](data/actions/52071313497.json) |
| WorldCover and elevation | `terrain` | [52059733106](https://github.com/FlorentCf/skarve/actions/runs/52059733106) · [JSON](data/actions/52059733106.json) | [52063423417](https://github.com/FlorentCf/skarve/actions/runs/52063423417) · [JSON](data/actions/52063423417.json) |
| Live S3 | `live` | [52063399169](https://github.com/FlorentCf/skarve/actions/runs/52063399169) · [JSON](data/actions/52063399169.json) | Calls in source job |
| Lock three national population grids | `transfer-lock` | [52057686946](https://github.com/FlorentCf/skarve/actions/runs/52057686946) · [JSON](data/actions/52057686946.json) | Two matching input sets |
| Unmodified national population grids | `transfer` | [52066906803](https://github.com/FlorentCf/skarve/actions/runs/52066906803) · [JSON](data/actions/52066906803.json) | [52069543175](https://github.com/FlorentCf/skarve/actions/runs/52069543175) · [JSON](data/actions/52069543175.json) |
| Paid transformations of national grids | `strips` | [52077568265](https://github.com/FlorentCf/skarve/actions/runs/52077568265) · [JSON](data/actions/52077568265.json) | [52079607680](https://github.com/FlorentCf/skarve/actions/runs/52079607680) · [JSON](data/actions/52079607680.json) |
| Stored coverage | `fixed` | [52058633079](https://github.com/FlorentCf/skarve/actions/runs/52058633079) · [JSON](data/actions/52058633079.json) | [52061436515](https://github.com/FlorentCf/skarve/actions/runs/52061436515) · [JSON](data/actions/52061436515.json) |
| Rust libraries and R binding | `rust` | [52073626015](https://github.com/FlorentCf/skarve/actions/runs/52073626015) · [JSON](data/actions/52073626015.json) | [52075303794](https://github.com/FlorentCf/skarve/actions/runs/52075303794) · [JSON](data/actions/52075303794.json) |

### Reading individual rounds

The [live S3 receipt](data/actions/52063399169.json) stores a lookup table of the actual answers. [live_calls.csv.gz](data/export/live_calls.csv.gz) expands it into 448 rows, including 32 warm-ups. Each row gives the output IDs and the five columns in sum, count, mean, minimum and maximum order, the query and process clocks and the query CPU and I/O counters. These read counters do not measure network traffic. The position in the randomized order is zero-based. The first repetition, number zero, is warm-up.

[clocks.csv](data/export/clocks.csv) and [the side-by-side tables](tables/CLOCKS.md) retain both clocks on the same calls for the local fresh-process Python and R experiment and the live and loopback experiments. The [reader](paired_clocks.py) checks that the original clock reproduces the reported medians, ratios and intervals. It then pairs the alternate clock on exactly those rounds. Time outside the query includes setup, transport to the parent and shutdown. It is the median of within-call differences, not a pure import timer. The second clock is exploratory. Excluded configurations stay excluded.

The two large native experiments use `replicate` with the `scale` filter. Each public runner regenerates and checks the same 100-million-pixel grid, 10,000 and one million zones, answer keys and metadata, then runs the pinned [large-batch driver](series.json) and publishes four sets of eight [readable tables](public_scale.py). These include the input and toolchain identities, builds, warm-ups and 13 complete randomized rounds. A checksum covers the entire recovered ledger. This format needs no second run to retrieve the trial counters.

[scale_calls.csv.gz](data/export/scale_calls.csv.gz) combines all **separately labeled** large native calls. Blank run and job IDs mark the local series. The [untimed replay](scale_replay.py) repeats the two million-zone GDAL commands and checks every output against the original calls. `matches_replayed_table` compares the ordered binary64 answer digest to this replay, only for the corresponding million-zone traversal. The [independent envelope analysis](scale_contacts.py) needs the retained GeoPackages, raster and reference arrays. A compressed file's container bytes may vary with creation time. The verifier checks the decoded coordinates and grid independently.

The [four established workload shards](data/actions/52048207364.json) have a [separate four-job review](data/actions/52056694846.json) using `review-pairs` with an empty filter. It checks every scheduled call and produces [one row per physical attempt](data/export/belgian_calls.csv.gz) for both clocks together. The original round numbers run from 0 to 12 with −1 for a warm-up when present. In this table, `checked` means the per-call gate passed. That gate checks only the output structure for other inclusion rules. Overall eligibility still requires the separate synthetic and real controls and the requested definition. [The reader](belgian_calls.py) matches 4,123 calls to the original randomized order and the two-clock review tables, including the 262 warm-ups. It checks the number of distinct answer digests, measured CPU medians, peak RSS, request and byte medians and maximum absolute deviations. Each shard's review identifies the SHA-256 of the scheduled calls, warm-ups, plan, gate and build records.

The [round reviews](data/rc/counters.json) correspond by study name to the release ledger. For each of these jobs the `review-pairs` intensity, `rounds` filter, original `source_run` and immutable engine SHA request two read-only replays. The reviewer checks the downloaded artifact digest before reading any data. [public_calls.py](public_calls.py) then checks the engine and schedule and prints the case and engine identifiers, status codes, digest of the original trial file and numerical counters. Consecutive columns give the actual randomized order, status, elapsed and CPU nanoseconds, peak RSS in KiB, logical and storage read bytes and maximum scaled error. The first entry is warm-up. A single value repeats for all 14 slots. A dash means unobserved, distinct from a measured zero. Nanoseconds and KiB are rounded to the nearest integer. This conversion does not increase the precision of a clock or a meter.

A separate page set binds the [environment records](ENVIRONMENT.md#public-workers) and each successful output digest to the same trial file. The [first full](data/actions/52057707913.json) and [first fixed-zone](data/actions/52059755494.json) counter reviews preceded these pages. [A regression test](test_public_integrity.py) compares them with the [second full](data/actions/52061395704.json) and [second fixed-zone](data/actions/52061436515.json) reviews of the same artifacts, matching all 9,744 numerical and status records. Each original call counts once. [host_answers.csv](data/export/host_answers.csv) compares 90 case and configuration combinations across the four complete samples. It preserves failures and exclusions, counts successful timed outputs per digest and withholds an identity verdict unless all budget and sample combinations are eligible. See [the implementation](stability.py) and [the output checks](tables/PRIMARY.md).

The offline reader matches the replicas by their raw trial digests, regenerates the randomized order and checks every displayed per-round time and aggregate counter, allowing for rounding. Read the resulting [trial CSV](data/export/public_calls.csv.gz) alongside the original tables, which remain the source of the eight-significant-figure timing comparisons. It includes attempts excluded for using another area convention and slots that never executed because their warm-up failed. An `ok` status denotes an individual successful call. Consult the corresponding setting in [cells.csv](data/export/cells.csv) before pairing anything. The live S3 and established Belgian studies have their own per-round tables and clocks in [the Actions receipts](data/actions).

For the three-country population check, first run `replicate` with filter `transfer-lock`. This mode installs the data dependencies, fetches the three specified unwarped TIFFs, rebuilds [the nine zone files](transfer.json) and computes reference outputs. It runs no engine or index build. Capture that run with `action_data.py --notes`. In a clean authoring tree without an input receipt, `transfer.py freeze path/to/run.json` requires both runners to agree before writing a new lock. For verification, call `transfer.freeze(path)` and compare the encoded result to the committed file. Commit the lock before running `replicate` with `transfer`. Any change in grid, file hash, zone or answer prevents measurement. The timing job keeps only the last verified index of each kind per CPU budget, retaining all three cost and verification records.

The follow-up uses `replicate` with filter `strips` and the same three-country lock. Each job rebuilds all three alternatives from each original file on four CPUs. [The driver](strip_trials.py) tests the original strip reader, a verified tiled input for each direct method, SKV and the mapped row prefix in one 18-configuration block. Every conversion in [formats.csv](data/export/formats.csv) starts from the original distributed TIFF. Look up all priced choices, including the sum-only method, in [all_in.csv](data/export/all_in.csv).

### Preliminary and standalone evidence

The runs below concern earlier engines or standalone tools. They are kept for auditing and do not supply timing claims about the release.

The [read-only counter rehearsal](data/actions/52052565279.json) verifies 5,040 planned attempts in the two [preliminary full-roster replicas](data/actions/52031812548.json), including 360 warm-ups. It also supplies a regression check for the release reader.

| Intensity | Filter or input | Retained evidence |
|---|---|---|
| `review` | Historical combined benchmark | [Read-only historical review](data/actions/51993114785.json) |
| `rigorous` | Empty | [Four Belgian shards](data/actions/51988753607.json) |
| `review-pairs` | `source_run=51988753607` | [Final two-page review](data/actions/51997843431.json) and [earlier reading](data/actions/51996728786.json) |
| `replicate` | Empty, then `remaining` | [Population](data/actions/51993118822.json) and [other four workloads](data/actions/52008148022.json), two additional machines each |
| `replicate` | `full` | [All ten settings and both budgets on two more hosts](data/actions/52031812548.json), including R and Cogzilla |
| `replicate` | `tiles` | [The same original TIFF, retiled COG and SKV options](data/actions/52043839884.json) with three local builds per raster, representation and budget on each of two new hosts |
| `replicate` | `recipes` | [Sum operators](data/actions/52012449064.json) plus [two-page artifact replay](data/actions/52014716099.json) |
| `replicate` | `features` | [GeoJSON command output](data/actions/52029033465.json), checked for geometry, IDs and values |
| `replicate` | `native` | [Native commands](data/actions/52014720814.json) |
| `replicate` | `population` | [Brussels one- and twenty-band sums](data/actions/52024124830.json) |
| `replicate` | `layouts` | [Fixed-file SKV settings](data/actions/52026462211.json) on the twenty-band Brussels inputs |
| `discrete-sql` | Empty | [First attempt](data/actions/51999710132.json) and [signed installation](data/actions/52001941664.json) |
| `discrete-julia` | Empty | [Julia and controls](data/actions/52003425224.json) |

The GitHub runner could read the archived ZIPs. The research workstation could read GitHub job annotations but its requests to the artifact storage host were denied. Reanalysis therefore uses the preserved numeric clocks and gate records, including digest-checked re-reads on GitHub where required. It does **not** rely on a workstation copy of every ZIP. Reported numeric strings have finite display precision. Do not expect bitwise identity with arbitrary-precision timings. Runner archives also contain additional environment, diagnostic and per-attempt detail. Download them while available using their recorded IDs and validate the SHA-256 of each ZIP before unpacking.

```bash
run=52048207364
artifact=$("$py" -c 'import json,sys; print(json.load(open(sys.argv[1]))["artifacts"][0]["id"])' "data/actions/$run.json")
gh api "repos/FlorentCf/skarve/actions/artifacts/$artifact/zip" > "$work/$artifact.zip"
"$py" - "data/actions/$run.json" "$work/$artifact.zip" <<'PY'
import hashlib, json, sys
from pathlib import Path
f = Path(sys.argv[2])
entry, = (a for a in json.load(open(sys.argv[1]))["artifacts"] if a["id"] == int(f.stem))
with f.open("rb") as stream:
    if entry["digest"] != "sha256:"+hashlib.file_digest(stream, "sha256").hexdigest():
        raise ValueError("Artifact SHA-256 differs")
print(entry["name"],entry["digest"])
PY
```

The [reader](action_data.py) uses the GitHub API. For example, `"$py" action_data.py --notes --out "$work/actions" 52014720814` captures a run without changing this evidence. A review workflow does not execute programs from the source archives. [The Belgian driver notes](../sota/RUNNER_CHANGES.md) describe the two clocks and relevant historical limits.

## 5. Regression checks

The [citation index](data/intervals.csv) binds each bracketed numerical interval in the narrative reports and proposed copy to a particular exported CSV, one-based **data record** (header excluded), comparison and field. `python -BS verify_quotes.py` checks the document, line, printed values, comparison identity, endpoint order and rounding. It never searches for a substitute record. `verify_study.py` also regenerates those CSVs from the checked ledgers. Repeated numbers can refer to distinct comparisons. The index covers interval transcriptions, leaving interpretation and unbracketed quantities for separate review.

The sharded request probe uses the pinned Python source, shared library and the extra HTTP client. It separates opening from the first and second full-extent sums. Run it on a single logical CPU with a fresh process. The comparison below assumes that CPU 0 is available.

```bash
PYTHONPATH="$work/engine/bindings/python:$work/za/libs" \
SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
  taskset -c 0 "$py" shard_access.py --out "$work/shard_access.json"
diff -u data/definitions/shard_access_release.json "$work/shard_access.json"
PYTHONPATH="$work/engine/bindings/python" SKARVE_LIBRARY="$work/engine/target/release/libraster_engine.so" \
  taskset -c 0 "$py" shard_operations.py --out "$work/shard_operations.json"
SKARVE_THREADS=1 RAYON_NUM_THREADS=1 taskset -c 0 "$py" open_policy.py \
  --work "$work/frozen" --reference "$work/ref" --library "$work/engine/target/release/libraster_engine.so" \
  --bindings "$work/engine/bindings/python" --output "$work/open_policy.json" \
  --ranges "$work/open_ranges.json.gz"
diff <(gzip -dc data/definitions/open_ranges.json.gz) <(gzip -dc "$work/open_ranges.json.gz")
```

For the [multi-operation diagnostic](data/definitions/shard_operations_release.json), compare the exact window hashes, weighted answers and network counters. A new compilation may change the library hash. The seeded fixture has partial edge shards and separate value and weight bands. The complete and edge-only selections each open a fresh source, with one repeat on that handle. The recorded CPU numbers were 0 for the request cap and 4 for the multi-operation checks. A different available CPU is sufficient for these untimed checks.

The optional coverage, GIS and browser packages are separate. Report skips explicitly.

```bash
GRID_SO="$work/geos_grid.so" GDAL_PREFIX="$work/gdal" DUCK_LIBS="$work/dds/libs" \
  "$py" -m unittest discover -s .
"$work/bpython/bin/python" -m unittest discover -s . -p test_sampling.py
(cd ../.. && "$py" -m pytest -q tests/test_sota.py tests/test_sota_runner.py tests/test_many_zones.py)
npm install --prefix "$work/browser" --ignore-scripts --no-audit --no-fund playwright@1.62.1 axe-core@4.14.1
NODE_PATH="$work/browser/node_modules" CHROMIUM=/usr/bin/chromium node dashboard/test.cjs
```

The browser test runs offline, checks all matrix decisions, visits every detail, tests the filters, download contents, reuse calculator, accessibility and six viewport widths. Its CSV reader uses `python` from PATH. The displayed outcome categories keep unsupported methods and other definitions visible.
