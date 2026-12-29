# Independent replay and definitions

[Schedule fixed before timing](PLAN.md) · [handoff](handoff.json) ·
[original registration](../registration.json) · [prior decisions](../DECISIONS.md) ·
[reader configurations](ROSTER.md) · [comparison code](ledger.py) · [independent recount](recount.py)

## Verify from the checked-in evidence

Use an unmodified full Git checkout with the evaluation history and the two
engine commits available. Git is used to check the engine trees, the CI
handoff, the version of each driver on the runner and the historical data.
From `benchmarks/competitive` with CPython 3.11 or later run the following.

```bash
git cat-file -e '3071aa403975049a5a64cbc714c989d969875615^{commit}'
git cat-file -e 'd4207abdd091f4b67aad7f8b9edd692af6289c0a^{commit}'
python -BS v06/test_evaluation.py
python -BS v06/verify.py
python -BS verify_study.py
```

These checks use the standard library and local Git objects. The experimental
verifier checks the public readbacks, reconstructs the trial schedules,
regenerates the reports in a temporary directory, compares them with the stored
versions and separately recalculates the intervals. The top-level verifier
also rebuilds the two older studies, checks report links and checks the full
file inventory. To rerun independent array and transfer-grid reconstruction
with NumPy available, use the commands below.

```bash
python -B v06/legacy_checks.py --arrays
python -B v06/transfer.py
```

A reproduced failure is a successful verification of the **record**. The
release decision depends on the actual failures. The old gates, extra controls
and each round are preserved under [public](public). Look up the dispatch,
readback, driver and processor in [runs.csv](export/runs.csv). Each directory
has a source and review identity, an artifact digest and a measurement receipt.
The readback runner checked the original GitHub archive. This analysis recovered
the lossless record through job annotations and verified its hashes. It does
not depend on direct workstation access to expiring artifact URLs. The 30-day
GitHub archives are additional copies. [Early attempts](attempts/README.md)
record the incomplete memory inspection, input download failure and damaged
readback pages. The accepted long reuse copy has the same uncompressed digest
and receipt as both incomplete copies of that one measurement.

The [offline viewer](explore.html) embeds all supplemental and registered
comparisons, the 1,024-request curves and the SKV payback model. Save the
file and open it locally in a modern browser. Selecting a ratio displays
the sample size, applicable interval, any conversion fees and the exact
source run. The CSV button downloads the current filtered rows. The
optional local integration test uses Node.js, Playwright and Chromium.

```bash
node v06/viewer/test.cjs
```

## Collect another sample

The public [workflow](../../../.github/workflows/benchmark-sota.yml) checks the
repository visibility and uses ordinary Ubuntu 24.04 hosted VMs. The study
entry point is [public_study.sh](../public_study.sh). The evaluation branch
provides the harness and the explicit SHA selects the engine. A fresh dispatch
will have a different run ID and may have a different processor. Keep new runs
in an empty directory outside this evidence. Do not mix hosts or pool a later
sample into these comparisons.

```bash
repo=FlorentCf/skarve
branch=codex/competitive-evaluation
object=d4207abdd091f4b67aad7f8b9edd692af6289c0a
test "$(gh api "repos/$repo" --jq .visibility)" = public
panel=next-gate
gh workflow run benchmark-sota.yml --repo "$repo" --ref "$branch" \
    -f intensity=study -f filter="$panel" -f engine_sha="$object"
```

For each successful study, take the number of parts from its **Review parts**
notice. Use the source and review run IDs from GitHub. The last command imports
the authenticated JSON records under the requested destination.

```bash
out=$(mktemp -d)
gh workflow run benchmark-sota.yml --repo "$repo" --ref "$branch" \
    -f intensity=review-study -f filter="$parts" \
    -f source_run="$source" -f engine_sha="$object"
python -BS public_ledger.py "$source" "$review" "$object" "$out"
```

The filter names and order matter. The original probes plus the new contract
test were read back before timing. A failed gate blocks sign-off. Performance
observations for independently validated answers can still guide fixes.

| Filters | What they cover |
|---|---|
| `probes`, `challenge`, `affine`, `partitions`, `prefixes`, `next-gate` | Locked numerical, codec and HTTP checks, then RAM, disk and SKV controls |
| `family` | Original registered family and any required confirmation |
| `next-primary`, `next-coverage`, `next-sparse`, `next-startup` | Both engines on one host per panel, the file readers, specialist sums and cold Python |
| `next-fixed`, `next-arrivals` | Fixed sums across seven geometries, sequential and bundled four-layer work |
| `next-belgium`, `next-known`, `next-unseen` | Three sets of stack cases with four selections and all layout controls |
| `next-depth`, `next-metadata`, `next-extent`, `next-retention` | Supplemental adversarial and accounting checks |
| `next-horizon` | Exploratory [long reuse](HORIZON.md) after the four-application results |
| `next-factors` | [Cost controls](FACTORS.md) chosen after the long run, including a deliberately empty case |
| `next-positions` | [Cogzilla band names](POSITIONS.md) after the unseen readback, retaining all original failures |
| `next-indexes` | [Reader and storage alternatives](INDEXES.md) after the primary readback |
| `next-smoke` | [Standalone release repro](check_release.py) on a fresh process with site packages disabled |
| `next-blocks` | [Native Cogzilla partitions](BLOCKS.md) on Landsat and the 20-band stress raster after the primary readback |

See [the original protocol](../REPRODUCE.md) for the frozen inputs, compilers,
reader locks, data acquisition and the historical drivers. No package or
running service must be published to reproduce the measurements.

## What counts as an answer

Use an ordered, complete table of actual feature IDs. Match each feature to the
independent reference by its unique ID. The [agreement check](../agreement.py)
requires the same bands and statistics and rejects wrong nulls, invalid counts,
nonfinite values, missing features and wrong exact extrema, ranks or classes.
For inexact fields the maximum allowed absolute error divided by the greater
of one and the magnitude of the reference is 10⁻⁵. A zero-support sum may be
empty or zero. Supplementary correctness probes use stricter per-metric checks,
including exact nonzero support at the critical ULPs. Mask and sample hashes
are independent of the reductions. A disk-only positional comparison can
detect changed values but cannot certify IDs.

Exclude an unusable configuration even if only one timed answer or the
warm-up failed. Keep its failure and each unmeasured slot. Exclude a different
definition even when numerical values happen to agree. In particular, terra
with the supplied geographic CRS weights cells by ellipsoidal area. The
separate `terra-grid` adapter uses grid coordinates after checking the common
CRS. The new synthetic answers are generated by per-cell GEOS intersections
and independently rebuilt from scalar rectangle overlaps. Input hashes,
projected band order and feature counts are checked by [audit.py](audit.py).

The original secondary panels contain 39,120 slots including warm-ups.
The column recheck adds 2,016 slots for the spread selections only. Both
Skarve objects and both plan paths are remeasured on its own host.
The follow-up repeats each request with a single multi-band call and with
one call per band. It cannot change the denominator or replace any answer
in the original study. A second follow-up adds 6,720 slots for Rasterio,
one- and two-dimensional integral tables and tiled GeoTIFFs. The conditional
COG clocks use the same verified file. The paid clocks bill one conversion
to every consumer, including both sides of a COG pair. A third follow-up
adds 1,568 slots for the native Cogzilla partition control and repeats both
versions and both plans on its worker. All follow-up contrasts are pointwise.

## Interpret the clocks

Each worker is restricted to either one or four available CPUs. A budget
does not guarantee parallelism. Warm trials reuse the process, open the inputs
on each request and check for retained file descriptors. File data can remain
in the OS cache. The cold clock spans process launch through exit, including
imports and result transfer. It is a fresh Python or R process on a warmed
machine. The separate preload controls incur the imported dependencies. No
paired ratio here divides measurements from different hosts or CPU budgets.

| Path | Charge |
|---|---|
| `direct` and registered `skarve` | Open original raster, read features and return results |
| `auto` and registered `skarve-skv` | Query an existing automatic SKV. The conversion is priced separately |
| `rc-direct`, `rc-skv` | Same-host controls on 3071aa4 with its own defaults |
| `plan`, `plan-skv` | Build a new plan inside each timed sequence, then apply to TIFF or automatic SKV |
| `plan-disk` | Also save, close, bind feature IDs, verify and reload before applying |
| `terrio-reducer`, `geohalo-ram`, `extractrs-ram` | Reuse the public reducer, planar sparse stencil or coverage cache within a sequence |
| `geohalo-npz` | Serialize the stencil and grid descriptor, reload and validate before first use |
| `burn-parquet-index` | Prebuilt BURN weights. Add its measured construction for an all-in comparison |

For the disk plan the [adapter](lifecycle.py) charges reading the ordered
IDs, storing them next to the file, hashing the exact source GeoPackage and
plan, checking the sidecar against its independently retained digest,
rechecking both file identities and verifying row count. The adapter restores
ID order on each result and validates the final numeric table against the
oracle. This controls the benchmark join. Native persisted plans still lose
identity. GeoHalo stores its own keys and the adapter checks the grid and
key uniqueness. Where persistence is absent, leave its cost empty.
First-application components are estimated by subtracting the recorded setup
within each round. Component medians need not sum to the median total.
The setup clock for Terrio includes feature ingestion and reducer creation.
For GeoHalo and extractrs it includes reading polygons and computing the
operator. Raster opening remains in the first application for those paths.

* **total** covers all costs inside the sequence for a pair without a separate
  raster or index conversion. **query** uses any requisite prebuilt artifact.
  **all-in** adds the same-host median of three independent builds to each
  respective side. Conversions were run in shuffled order and verified. The
  third output is used, regardless of build speed. The compiler clock includes
  opening the source and compiling it. The separate SKV verification and
  header inspection run off the clock. The interval for a priced
  ratio is conditional on the measured median build fees.
* **fixed** reopens the same source four times. **arrivals** reads the four
  changing layers in order with no early access to later samples. Each
  horizon is cumulative. **bundle** exposes all four at once. **reuse**
  compares the within-sequence median of the last three increments. A separate
  **increment** compares the charge for each subsequent layer. The last
  increment includes teardown. These overlapping clocks describe the same
  data and their counts cannot be added as independent wins.
* The first observed crossing is the earliest prefix with a paired median
  favoring the target. A sustained crossing stays favorable to the last
  observed prefix. A fixed reuse model uses the median first total plus
  the median later cost for each additional call. It may predict a reversal
  beyond the observed sequence. No future arrival costs are extrapolated.
  For SKV the model is build cost plus query count times median query cost.
  A blank crossing for an eligible pair means no strict crossing on that
  definition. An excluded row cannot estimate payback.
* Report peak worker RSS in MiB and read counts in bytes. Logical reads can
  include cached and non-raster I/O. Physical reads can be zero. Process
  peaks, private pages, public object counters and sparse-array payload
  sizes measure different things. A process delta includes library and
  allocator state. Memory snapshots come from a separate fresh-process
  diagnostic with the same operator code.

## Interpret the ledger

For each matched round divide the rival time by the Skarve time, then take
the median. A ratio above one favors Skarve. The two displayed marginal
medians can give a different quotient. Flag every eligible paired median
below 20/21, including uncertain estimates. The separate 0.95 flag means
more than 5% less elapsed time. The profiling hints are hypotheses.
Aggregated clocks alone cannot identify a causal bottleneck.

The 306 registered slots include 18 SKV versus Direct controls. Use the
original 21-round stage and the locked 31-round confirmation rule. For
eligible 4-CPU three, thirty and retail comparisons, an inconclusive first
stage between 0.8 and 1.25 inclusive triggers confirmation of the case.
Only triggered contrasts can switch to a valid second-stage verdict. Each
stage has error budget 0.025 divided by 306. Keep conflicting replications
visible. A sweep requires supported wins over all eligible external settings
with no conflicts.

The 54 specialist slots concern the TIFF plan after four applications,
including setup, against three specific RAM operators. For 21 matched
observations the simultaneous sign limits are the third smallest and
third largest ratios at error probability 0.05/54. All other experimental
comparisons have descriptive pointwise 95% sign limits. There are 13
measured rounds per configuration except for four-call fixed and sequential
work, which use 21. There is one untimed warm-up in each block. Intervals
strictly above 1.05 are wins, those strictly below 20/21 are losses,
and those contained in the equivalence range are equivalent. All remaining
intervals are inconclusive. Keep descriptive comparisons separate from both
formal families. The [recount](recount.py) uses the decimal observations as
exact fractions and independently reconstructs all conditional and paid
ratios and sign limits.
