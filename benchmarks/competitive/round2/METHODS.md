# Verify the second experimental candidate

[Verdict](README.md) · [Plan fixed before timing](PLAN.md) ·
[Admin supplement](ADMIN_PLAN.md) · [Public jobs](RUNS.md) ·
[Prior experiments](../v06/METHODS.md) · [Original protocol](../REPRODUCE.md)

## Offline replay

Use the evaluation checkout with full Git history, including the three
frozen objects and the original driver revisions. A single-branch or shallow
clone may omit engine objects. A normal full clone of the public repository
contains the required refs. From its root, with Python 3.12 and Git, run

```bash
git switch codex/competitive-evaluation
python -BS benchmarks/competitive/round2/handoff.py
python -BS benchmarks/competitive/round2/test_round2.py
python -BS benchmarks/competitive/round2/replay.py
```

[Replay](replay.py) needs no engine, network or third-party Python packages.
It checks both CI records, the PR handoff, the engine ancestry, frozen plans
and archived outputs. It verifies run identities, workflow file, source and
review headers, hashes of input records, randomized trial order, answers,
CPU budgets, confirmation selection, medians, sign intervals, exclusions and
loss flags. It rebuilds the exports, generated tables and interactive viewer
in a new temporary directory and compares them byte for byte. A successful
replay means the evidence reproduces the **HOLD** decision.

For another copy of the derived files use `replay.py --emit /tmp/new-name`
with a new destination outside the repository. The following optional
checks cover the original codec arrays, the earlier evaluation, the shared
inventory and the viewer. The array replay uses NumPy. The last command needs
Playwright and a headless Chromium binary, selected with `CHROMIUM` if needed.

```bash
python -B benchmarks/competitive/round2/gate_scores.py --legacy --arrays
python -BS benchmarks/competitive/v06/verify.py
python -BS benchmarks/competitive/verify_study.py
node benchmarks/competitive/round2/viewer/test.cjs
```

Open [explore.html](explore.html) locally to filter comparisons, see individual
costs, export a CSV or inspect the two failures. The file embeds all data
needed for display. Only explicit links to GitHub need a connection.

## Provenance

The [handoff](handoff.json) binds the source tree to
`23155a0104652c80d4603c5bdca6d126e077a106` and the public branch
`exp/v0.6-round2`. CI and distribution jobs belong to that same object.
The evaluation branch supplies measurement code. The scripts use the full
engine SHA for the source archive. No candidate branch supplies timing data.

Each study ran with four available CPU IDs on a standard public Ubuntu
24.04 host. Its independent review ran on public Ubuntu workers with read
permissions. The [workflow](../../../.github/workflows/benchmark-sota.yml)
checks public visibility for both jobs. The review requires a matching
GitHub artifact digest, checks the measurement receipt and exports the
public JSON. [Recovery](../public_ledger.py) checks for missing or duplicate
pages, inconsistent hashes and mismatched source runs before saving a
complete record. [Provenance](provenance2.py) also checks that the last
correctness readback ended before the first timing job started.

One [arrivals review](attempts/52507549438.json) hit the ten-minute checkout
limit on its second worker. [The retry](https://github.com/FlorentCf/skarve/actions/runs/52509291640)
read the same [original measurement](https://github.com/FlorentCf/skarve/actions/runs/52498969818).
The completed review headers agree, including the digest of the complete
record set. Only the successful readback supplies rows.

All measurements use the same SHA-256 for the candidate shared library.
CLI executable hashes are recorded separately and vary across builds.
The identity check for the paired Python engines uses their shared libraries.
The [archived drivers](locked.py) keep their original code, input contracts
and seed. Their control build is `3071aa4`. Its files also supply the older
SKV read tests. Only the [Rwanda diagnostic](admin.py) substitutes `d4207ab`
as the second binary to compare both experimental versions on one machine.
Its trial records include the live shared-library mappings for Skarve calls.
The raw `rc-*` labels on that one worker become `prior-*` in the exports.

Only tested answers qualify. The [table check](../agreement.py) requires a
unique ID for every expected feature, matched fields, bands and nulls, finite
numbers and the registered count support. Extrema, ranked and categorical
answers are exact. Continuous fields require absolute error divided by
`max(1, abs(reference))` of at most 10⁻⁵. A sum on empty support may be
empty or zero. The [gate checks](GATES.md) enforce the stricter numerical
boundary and identity requirements independently. One failed answer
including warm-up disqualifies that setting. A different area definition
also disqualifies it. All slots remain in the denominator.

## Comparison rules

* **Same round** — take the median of rival elapsed time divided by target
  elapsed time for every matched round on the same host, CPU budget, input,
  clock and horizon. Times shown separately are marginal medians. A ratio
  above one favors the target. An over-5% loss signal is strictly below
  20/21. A supported loss requires an upper simultaneous limit strictly
  below 20/21. A supported win requires a lower limit strictly above 1.05.
  An interval wholly inside the two margins gives equivalence. All other
  eligible comparisons are inconclusive.
* **Registered family** — the [registration](../registration.json) fixes
  nine cases, 1 and 4 CPUs, two targets and eight external settings. Add
  SKV against Direct in each case for 306 slots. Each stage has one warm-up.
  The first has 21 measured shuffled rounds. The conditional replication is
  a fresh 31-round block on all readers only for triggered four-CPU workloads
  among three, thirty and retail. An unresolved first-stage ratio in
  [0.8, 1.25] triggers it. Keep prior resolved decisions. Never pool stages.
  Exact equal-tail sign intervals spend 0.025/306 per stage per slot, giving
  endpoint ranks 2 and 20 of 21 or 5 and 27 of 31. See
  [selection](../study.py) and [independent rational replay](../audit_decisions.py).
* **Specialist family** — seven fixed-zone workloads and two sequential
  four-layer arrivals at both budgets, three RAM specialists and one
  TIFF plan. Include one warm-up and 21 measured shuffled rounds. Each
  trajectory starts from zones, constructs the operator, reads the sources
  and produces all four tables. The last time includes cleanup. Exact
  limits spend 0.05/54, taking ranks 3 and 19 of 21. The
  [second calculation](../v06/recount.py) reads decimals as fractions.
  These 54 decisions have their own family-wide error budget.
* **Descriptive observations** — earlier prefixes, later applications,
  conversions, simultaneous bundles, all other paths and the separate
  [admin version comparison](ADMIN.md) use pointwise 95% sign limits.
  Their directions cannot establish a formal win. The
  [admin recount](admin_recount.py) reconstructs all 1,108 prices from
  recorded decimals. Compare earlier studies by
  [decision changes](export/changes.csv) only. No timing ratio combines
  separate jobs.

## Which costs enter a clock?

Direct reopens the original TIFF. An SKV query uses the converted file.
Both clocks include the requested features and table assembly in a running
process. Caches are uncontrolled after warm-up. Existing-SKV comparisons
exclude conversion. The [registered conversion report](REGISTERED.md)
and [raw samples](export/registered-costs.csv) charge it separately. The
supplementary all-in price adds one median of three conversion trials to
each trajectory that needs a build. With both sides converted each pays
its own fee. The retained file is the third build.

The [additional first-use sensitivity](export/conversion.csv) prices one
median build on each of the 21 primary SKV queries against every reader.
It reuses the same round-level clocks and the first-stage price for that
CPU and raster. The pointwise limits condition on the median build.
Minimum and maximum build samples give two more sensitivity ratios. These
are separate from the registration and from the formal selected stage.
The [calculation](conversion.py) checks strict integer crossings with
rational costs and cumulative savings through the original 21 calls.

In the specialist panels, total measures from the start of the first call,
including construction. Query has the same scope on an existing SKV.
A prefix ends after its output has been collected. Reuse takes the median
of the last three increments within each trajectory, then compares those
medians in matched rounds. Increment measures a specific additional layer.
Bundle allows access to four source files from the start. Only its final
total is comparable. Model crossings use first-call and later medians under
constant marginal cost. Observed sustained crossings run through the
fourth application only. See [the full price definitions](../v06/ledger.py).

The frozen disk adapter still charges saving and validating an ID sidecar.
Its validation phase is reported separately. The supplemental
[native disk path](native.py) uses the v2 file directly, charging build,
save, close, load and four applications. File hashing for instrumentation
happens after the timed operation. This difference matters for deployment.

## Repeat on a new public worker

Follow the [public collection procedure](../v06/METHODS.md#collect-another-sample)
with the evaluation branch, this full object and the filters below. Use
`study` for the source and `review-study` for its readback with the number
of parts from the source notice. A new measurement has a separate run ID.
Keep it outside these frozen directories.

| Order | Filters |
|---|---|
| Original gates | `probes`, `challenge`, `affine`, `partitions`, `prefixes` |
| Earlier experimental controls | `next-gate`, `next-depth`, `next-extent`, `next-metadata`, `next-smoke` |
| New independent controls | `round-identity`, `round-step`, `round-orthogonal` |
| Paired studies after all thirteen readbacks | `family`, `next-fixed`, `next-arrivals`, `round-admin` |

This round targets the two requested performance families and Rwanda
diagnostic. The earlier startup, extended SKV stack timings and long reuse
studies remain specific to their [original object](../v06/README.md).
The SKV **correctness** matrix runs again here.
