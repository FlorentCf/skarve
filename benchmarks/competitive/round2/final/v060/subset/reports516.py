"""Human-readable views over the complete release data. Do not rank times across machines."""
from collections import Counter
import csv

from candidate516 import OLD, SHA, BASE, RUNS, HANDOFF
from select516 import key, entry, STORES

PROJECT = "https://github.com/FlorentCf/skarve/"
BANDS = {"last":"20","first":"1, 2, 3, 4","spread":"20, 1, 14, 7","all":"1–20"}
OUTCOMES = ("win","equivalent","inconclusive","loss")


def run(number):
    return f"[{number}]({PROJECT}actions/runs/{number})"


def table(header,values,labels=1):
    def row(values):
        return "| "+" | ".join(map(str,values))+" |"
    header = header.split("|")
    line = ["---"]*labels + ["---:"]*(len(header)-labels)
    result = [row(header),row(line)]
    for values_row in values:
        if len(values_row)!=len(header):
            raise ValueError("Unexpected columns "+str(values_row))
        result.append(row(values_row))
    if len(result)==2:
        return "No rows met this condition."
    return "\n".join(result)


def ledger(state,jobs):
    ci = state["release"]
    d = ci["distribution"]
    overview = f"""# Public jobs for 516d5cc

[Decision](README.md) · [Plan](PLAN.md) · [Fresh launches](FOLLOWUP.md) · [Manifest](runs.json) · [Replay](METHODS.md)

[Handoff]({PROJECT}pull/20#issuecomment-{HANDOFF}) · [Candidate]({PROJECT}commit/{SHA}) · [Baseline]({PROJECT}commit/{BASE}) · [Changes]({PROJECT}compare/{BASE}...{SHA})

The required jobs passed on the candidate. CI ran {ci['passed'][0]} jobs in {run(RUNS[0])}. Wheels, CLI and Node ran {ci['passed'][1]} in {run(RUNS[1])}. The first build attempt lost an unassigned macOS arm64 npm job before it ran any steps. Its retry passed. The optional dependency review was skipped. [Attempt history](ci-attempts.json) · [Build steps](build-steps.json) · [Artifact metadata](artifacts.json)

The distribution review checked job outcomes and the names, sizes, digests and target SHA of {d['records']} artifact records across {d['checked_platforms']} platforms. It did not download distribution archives or publish packages. Independent public studies rebuilt the candidate and checked its runtime identities. The [handoff record](handoff.json) ties the source and build locks to the same Git object.

## Independent runs

Each of the {len(jobs)} measurements used a standard public Ubuntu 24.04 runner on `codex/competitive-evaluation` with a separate read-only review of the Actions artifact. The measurement column opens the source run. The review column opens the matching download and digest check. The study name opens the archived records. The [machine ledger](runs.json) includes full revisions, artifact digests, receipt hashes, UTC times and native library digests. All workers loaded the same candidate library digest `{state['library']}`.

"""
    def rev(obj):
        return f"[`{obj[:7]}`]({PROJECT}commit/{obj})"
    rows = [(f"[{r['study']}]({r['folder']})",run(r["source"]),run(r["review"]),
             rev(r["driver"]),rev(r["reader"]),r["cpu"]) for r in jobs]
    return overview+table("Study|Measurement|Review|Driver|Reviewer|CPU",rows,6)+f"""

## Annotation recovery

The [first review](attempts/52737225032-review.json) of {run(52734624175)} finished successfully, but GitHub returned a shortened page 113 in {run(52737225032)}. Recovery rejected it. The [transport change]({PROJECT}commit/e8521b0261d829811e9a08a5a656de1985b99391) recompressed the same verified data. The accepted readback {run(52737653846)} used the original artifact, with identical measurement receipt and uncompressed record digest in both headers. The original timing job ran once.

The last two rows repeat the frozen `fresh-unseen` schedule. [Registration](replication/registration.json) predates both supplemental runs. Their results are descriptive. See [the complete worker comparison](PORTABILITY.md).
"""


def bounds(r):
    return f"{r['lower']:.5f}–{r['upper']:.5f}"


def change(value):
    return f"{value:+.2f}%" if abs(value)>=0.005 else "0.00%"


def time_limits(r):
    return f"{change((1/r['upper']-1)*100)} to {change((1/r['lower']-1)*100)}"


def split(label,rows):
    counts = Counter(r["result"] for r in rows)
    return (label,len(rows),*(counts[k] for k in OUTCOMES),
            sum(r["slower_5"] for r in rows),sum(r["lower"]>20/21 for r in rows))


def describe(row):
    return (row["case"],row["shape"],row["cpus"])


def primary_table(state):
    with (OLD/"signals.csv").open(newline="") as src:
        before = {(r["shape"],int(r["cpus"])):float(r["change_pct"]) for r in csv.DictReader(src)
                  if r["case"]==STORES and r["reference"]=="rc-skv"}
    group = state["primary"]["rows"]
    rows = []
    for r in group:
        old = before.get((r["shape"],r["cpus"]))
        rows.append((BANDS[r["shape"]],r["cpus"],change(old) if old is not None else "—",
                     change(r["change_pct"]),time_limits(r),f'{r["over"]}/63',
                     "Pass" if r["cleared"] else "Open"))
    return table("Bands|CPUs|6f90496 repeat|516d5cc repeat|516d5cc limits|>5% slower|5% margin",rows)


def performance(state,cells,direct,repeats,fixed,readers):
    summary = state["layouts"]
    fresh = state["fresh"]
    extra = fresh["supplemental"]
    gate = state["primary"]
    old = [r for r in cells if r["reference"]=="rc-skv"]
    new = [r for r in repeats if r["reference"]=="rc-skv"]
    first = {key(entry(row)):row for row in cells+direct}
    again = {key(r):r for r in repeats}
    singles = [r for r in new if r["panel"]=="belgium" and r["case"]!=STORES]
    rows = []
    for r in gate["rows"]:
        for w in r["workers"]:
            rows.append((r["shape"],r["cpus"],run(w["run"]),f"{w['current_ms']:.6f}",
                        f"{w['reference_ms']:.6f}",change(w["change_pct"]),bounds(w),f'{w["over"]}/21'))
    result = [f"""# SKV layout and Direct results for 516d5cc

[Decision](README.md) · [Primary design](FOLLOWUP.md) · [Worker ledger](RUNS.md) · [Additional Direct results](DIRECT_RESULTS.md) · [Previous review](../LAYOUTS.md)

## Did the four store regressions clear?

**{gate['cleared']} of 4 cleared the 5% margin.** The first four rows are the release checks. The final two use all bands as positive controls. Every change compares a candidate with `c49fa75` auto, within a worker. Negative means faster. The previous repeat used 21 launch pairs on one worker. This time each setting has 63 pairs on three workers. Compare their changes relative to the common baseline.

{primary_table(state)}

The interval is over the paired median, using ranks {gate['rank']} and {64-gate['rank']} of the 63 ordered launch ratios. Its endpoints are inverted to express elapsed time. The margin requires both the simultaneous upper time limit and every worker’s median increase to be below 5%. An interval wholly above 1.05× in **speed** supports a win. Clearing the margin alone does not require a speedup.

### Separate worker medians

Each launch has one excluded warm-up and nine timed pairs. Each time shown is a median of 21 per-launch time medians in ms. Ratios use the paired observations, so dividing these time columns can give a different value. Bounds here account for the four primary comparisons on each worker. The wider repeat table below uses its own family.

{table("Bands|CPUs|Worker|516d5cc ms|c49fa75 ms|Change|Ratio bounds|>5% slower",rows,3)}

[Store gate](stores.csv) · [Main launches](launches.csv) · [Two supplemental workers](supplemental.csv) · [Their launches](extra-launches.csv)

## Full screen

The initial panels have 72 settings, eight readers, {summary['queries']:,} queries including warm-ups and {summary['fields']:,} output values checked against the registered answers. {summary['conversions']} conversions were timed separately. Each default used the expected recipe and matched its explicit counterpart in logical digest and byte size. The prior default at 256 is also compared with the current binary at 256 under the same first-pass schedule.

The main repeat covers {fresh['signals']} contrasts including all 72 defaults against the approved version, all 25 earlier signals and every new initial median over 5% slower. These overlap. The main repeat contributes {fresh['launches']:,} launch medians and {fresh['pairs']:,} timed pairs. The two supplemental store workers contribute another {extra['launches']} launch medians and {extra['pairs']:,} pairs. [Exact selection](select516.py) · [All repeats](signals.csv)

The columns on the right count point estimates above the slowdown threshold and intervals that exclude such slowdowns. Only the four outcome columns divide each row into disjoint counts. Rows describe overlapping slices. None contributes to the archived 302 external matchups."""]
    groups = [
        split("Initial SKV vs c49fa75",old),
        split("Fresh SKV vs c49fa75",new),
        split("Initial Direct vs c49fa75",direct),
        split("Fresh Direct vs c49fa75",[r for r in repeats if r["reference"]=="rc-direct"]),
        split("Initial default vs explicit auto",[r for r in cells if r["reference"]=="auto"]),
        split("Initial default vs resolved recipe",[r for r in cells if r["reference"]==r["target"]]),
        split("Initial edge 256 on both builds",fixed),
        split("Fresh vs same recipe or explicit auto",[r for r in repeats if r["same_layout"]]),
        split("Fresh vs alternative recipes",[r for r in repeats if not r["same_layout"] and not r["previous"]]),
        split("Fresh Brussels single polygons",singles),
    ]
    result.append(table("Scope|N|Win|Equivalent|Uncertain|Loss|Median >5% slower|Excludes >5%",groups))
    result.append("""## All 72 default queries against c49fa75

Each initial setting has 61 paired rounds. Each fresh setting has 21 launch pairs on another worker. Bounds on this table use simultaneous coverage over the main repeat family. Last means the final band, first selects leading bands and spread uses separated band positions. See [layouts.csv](layouts.csv) for the exact one-based band order on each raster.""")
    values = []
    for r in sorted(old,key=describe):
        t = again[key(entry(r))]
        values.append((*describe(r),r["target"],change(r["change_pct"]),f"{t['current_ms']:.6f}",
                       f"{t['reference_ms']:.6f}",change(t["change_pct"]),bounds(t),t["result"]))
    result.append(table("Workload|Bands|CPUs|Default|Initial|516d5cc ms|c49fa75 ms|Repeat|Ratio limits|Result",values,2))
    result.append("""## Every slowdown above 5% in either pass

Includes provisional signals and confirmed losses. `rc-skv` and `rc-direct` are the previous binary. `auto` and the matching fixed layout hold the physical recipe constant. The remaining explicit recipes change the storage choice on the new binary. A change to faster performance on repeat stays in this table if the first estimate crossed the threshold. [Two further workers](DIRECT_RESULTS.md) cover every held-out Direct setting separately.""")
    values = []
    for t in sorted(repeats,key=lambda r:-max(r["change_pct"],r["initial_change"])):
        if not (t["slower_5"] or first[key(t)]["slower_5"]):
            continue
        category = "previous" if t["previous"] else "same" if t["same_layout"] else "alternative"
        values.append((*describe(t),t["reference"],category,change(t["initial_change"]),t["initial_result"],
                       f"{t['current_ms']:.6f}",f"{t['reference_ms']:.6f}",change(t["change_pct"]),
                       bounds(t),t["result"]))
    result.append(table("Workload|Bands|CPUs|Reference|Type|Initial|Initial result|Current ms|Reference ms|Repeat|Ratio limits|Result",values,2))
    result.append("""## Launch order

These rows are the main repeats where the two launch orders fell on opposite sides of the 5% time margin. The groups of ten and eleven are descriptive. All 21 launches remain in the interval.""")
    values = [(*describe(t),t["reference"],change(t["current_first_pct"]),change(t["reference_first_pct"]),
               change(t["change_pct"]),t["result"]) for t in repeats
              if (t["current_first_pct"]>5)!=(t["reference_first_pct"]>5)]
    result.append(table("Workload|Bands|CPUs|Reference|Current launched first|Reference launched first|Overall|Result",values,2))
    result.append("""## Store work on the original worker

The same-worker comparisons below keep either the file recipe or the library fixed. They help separate scheduling from storage. They cannot isolate the time spent in a particular Rust function. Process CPU time is summed across threads. Logical bytes count reads reported by the process. They can come from the operating system cache.""")
    values = []
    for r in readers:
        if r["case"]==STORES and r["method"] in ("default","delta256","rc-skv"):
            values.append((r["shape"],r["cpus"],r["method"],r["recipe"],f"{r['ms']:.6f}",f"{r['cpu_ms']:.3f}",
                           f"{r['logical_read']/1048576:.3f}",r["physical_reads"]))
    result.append(table("Bands|CPUs|Reader|Layout|Wall ms|CPU ms|Logical MiB|Rounds with disk reads",values))
    result.append("""## Data files

- [360 default comparisons](layouts.csv) and [72 Direct comparisons](direct.csv) retain all initial medians, pointwise and simultaneous limits.
- [Reader costs](readers.csv) include every reader. [Identical edge](edge256.csv) pairs the old default and the matching current 256 recipe. [Builds](builds.csv) includes all three conversion samples, resolved layout and byte counts.
- [Main repeats](signals.csv) and [supplemental worker estimates](supplemental.csv) include the point estimates split by launch order. Complete raw timing records, exact builds and checks are under [public](public).""")
    return "\n\n".join(result)+"\n"


def http(state,costs):
    remote = state["remote"]
    times = remote["cold"]
    x = remote["formats"]
    values = []
    for row in times:
        values.append(("SKV" if row["kind"]=="skv" else "COG","signed" if row["signed"] else "plain",
                       row["mode"],row["open_requests"],row["payload_gets"],row["verification"],
                       row["repeat_requests"],f'{row["open_ms"]:.3f}',f'{row["total_ms"]:.3f}'))
    overlap = [(r["case"],r["api"],r["policy"],r["gets"],r["body_bytes"],r["duplicated"])
               for r in costs if r["duplicated"]]
    return f"""# HTTP and header cache on 516d5cc

[Decision](README.md) · [Raw records](public/remote-repeat) · [Cold opens](cold.csv) · [All original policies](http.csv) · [Protocol correction](../RECHECK.md)

Run {run(remote['source'])} kept the corrected wire comparison, a worker-local range service and a generated 20-band image. Each response had {remote['latency_ms']} ms of simulated latency. Times in ms are medians across five fresh opens. Totals use paired open and first query measurements. Caching a header saves the discovery requests. A read of uncached data still needs the file.

{table("Format|Address|Mode|Open requests|Data GETs|End probe|Repeat requests|Open ms|Open + query ms",values,3)}

## Identity and reuse

`plain` uses no header cache. `cache` uses the saved SKHD header and verifies the object on the first query. `immutable` uses the explicit `http.assume_immutable` option. Only use this option with genuinely immutable objects. A warm, fully cached answer can otherwise be stale. Conditional payload reads and explicit transaction boundaries still check the object. A local range server cannot measure actual cloud latency.

{table("Format|Invalid cases|Changes|HTTP 412|Explicit queries|Header bytes|Node",[(k,v['rejected_cases'],v['mutation_cases'],v['mutation_412'],v['explicit'],v['header_bytes'],v['node']) for k,v in x.items()])}

The verifier checks request methods, ranges, validators, answers, quarantine, malformed or oversized inputs and synthetic query-string markers in snapshots. See [the complete checks](../remote_review.py) and [fixture](../remote060.py). Separate local reader results and the low-level callback difference are in [QUERY.md](QUERY.md).

## Unchanged overlap

All {len(costs)} original open-policy profiles matched `c49fa75` including the answer, range digest, request counts and body sizes. The {len(overlap)} profiles below still fetch some bytes twice. Duplicate bytes are the body total less the union of intervals. These are existing costs.

{table("Workload|API|Policy|GETs|Total bytes|Duplicate bytes",overlap,3)}
"""


def direct_results(state,tests,observations,historical):
    group = state["direct_screen"]
    ordered = ["layout-unseen","fresh-unseen","fresh-direct-a","fresh-direct-b"]
    costs = {(describe(r),r["worker"]):r for r in observations}
    workers = {r["worker"]:r["run"] for r in observations}
    settings = sorted(set(map(describe,observations)))
    summary = []
    for setting in settings:
        data = [costs.get((setting,k)) for k in ordered]
        def estimate(v):
            return "—" if v is None else change(v["change_pct"])+" "+v["result"]
        summary.append((*setting,*(estimate(row) for row in data)))
    prior = {describe(r):r for r in historical}
    history = []
    for setting in settings:
        before = prior[setting]
        records = [before]+[costs.get((setting,k)) for k in ordered]
        def volume(r):
            if r is None:
                return "—"
            return change(100*(r["current_logical_read"]/r["reference_logical_read"]-1))
        history.append((*setting,change(before["change_pct"]),*(volume(r) for r in records)))
    rows = []
    for r in tests:
        c = costs[describe(r),next(k for k in ordered if workers[k]==r["run"])]
        def detail(field,divisor):
            left,right = [c[k+"_"+field]/divisor for k in ("current","reference")]
            return f"{left:.3f} / {right:.3f}"
        rows.append((*describe(r),run(r["run"]),f'{r["current_ms"]:.6f}',f'{r["reference_ms"]:.6f}',
                     change(r["change_pct"]),bounds(r),detail("cpu_ms",1),detail("logical_read",1048576)))
    return f"""# Extra Direct checks on the held-out rasters

[Decision](README.md) · [Reason for the extra checks](DIRECT.md) · [All layout screens](LAYOUTS.md) · [Launches](direct-launches.csv) · [Medians](direct-repeats.csv) · [Process costs](direct-costs.csv)

The initial study showed six losses to `c49fa75` on Direct. We checked every Direct setting on two more workers, including the 18 others. This adds {group['launches']:,} fresh process pairs and {group['pairs']:,} measured query pairs. The two workers confirmed **{group['both']} losses in common**. Only one of the two supported a loss on each of {group['one']} other settings. Uncertainty on a different worker cannot erase a loss in the main repeat.

## Comparison by worker

Initial {run(workers[ordered[0]])} · Main repeat {run(workers[ordered[1]])} · A {run(workers[ordered[2]])} · B {run(workers[ordered[3]])}

Each entry is the change in paired elapsed time against the approved version. Positive means slower. Both extra workers use their own 24-comparison simultaneous intervals. The initial column uses 72 comparisons, the main repeat uses {state['fresh']['signals']}. A dash means the case was outside the main repeat. All measurements use 28 zones and 647 × 389 images. Byte has five bands, smooth has nine, and noise has seven.

{table("Raster|Bands|CPUs|Initial|Main repeat|A|B",summary,2)}

## Where did the amount of data read change?

The [earlier worker](../public/layout-unseen) ran `6f90496` against the same `c49fa75` library with the same raster, geometry and reference digests. Both studies kept the same reader order and timing rules. The first numeric column is the earlier paired time change. The remaining columns show changes in **logical bytes read**, each relative to its own `c49fa75` control. A positive read change means the process read more bytes. The measurements use the ratio of separate process medians and include reads served by the operating system cache. Neither absolute times across machines nor these counts determine the verdict.

{table("Raster|Bands|CPUs|6f90496 time|6f90496 bytes|516d5cc initial bytes|Main bytes|A bytes|B bytes",history,2)}

[Parent costs](parent-direct.csv) · [Earlier time intervals](../direct.csv) · [Earlier repeats](../signals.csv) · [Process counters](../../../../worker.py)

## Separate launch medians and process work

The paired comparisons use the [registered repeats](FOLLOWUP.md). The elapsed time columns use ms. Each CPU and byte cell lists `516d5cc` followed by `c49fa75`. CPU ms combine all threads. The read column is process-level logical volume in MiB, which can include data served by a cache. Changes in read volume make a testable lead for the scheduler. They do not prove which function dominated elapsed time.

{table("Raster|Bands|CPUs|Worker|516d5cc ms|c49fa75 ms|Change|Ratio bounds|CPU ms|Logical MiB",rows,2)}
"""


def portability(state,observations):
    check = state["portability"]
    workers = {r["worker"]:r["run"] for r in observations}
    tags = list(workers)
    costs = {(key(r),r["worker"]):r for r in observations}
    rows,details = [],[]
    for k in sorted(set(key(r) for r in observations)):
        setting = [costs[k,t] for t in tags]
        rows.append((k[0],k[1],k[2],k[4],*(change(r["change_pct"])+" "+r["result"] for r in setting)))
        if all(r["result"]!="loss" for r in setting):
            continue
        def detail(field,divisor):
            left,right = [r[side+"_"+field]/divisor for side in ("current","reference")]
            return f"{left:.3f} / {right:.3f}"
        for r in setting:
            details.append((*describe(r),r["reference"],run(r["run"]),f'{r["current_ms"]:.6f}',
                            f'{r["reference_ms"]:.6f}',change(r["change_pct"]),detail("cpu_ms",1),
                            detail("logical_read",1048576)))
    return f"""# Do the held-out results repeat on other workers?

[Decision](README.md) · [First and main repeats](LAYOUTS.md) · [Two dedicated Direct screens](DIRECT_RESULTS.md) · [Registration]({PROJECT}pull/20#issuecomment-8218831332) · [Stored message](replication/registration.json)

The main repeat confirmed {check['main']} losses across the 36 held-out comparisons. Both additional workers reproduced **{check['repeated_on_both']}**, one worker reproduced **{check['repeated_on_one']}**, and neither reproduced **{check['only_main']}**. Both workers also reported {check['other_both']} losses outside the original set of confirmed losses. The new results describe how performance varies across workers. They do not change the registered verdict.

Main {run(workers[tags[0]])} · C {run(workers[tags[1]])} · D {run(workers[tags[2]])}

## All 36 comparisons

C and D repeated the entire [selection](signals-unseen.json) in the same order as the main study using the same public driver and candidate. They add {check['launches']:,} fresh process pairs and {check['pairs']:,} measured query pairs. Each column keeps the original simultaneous limits for 101 comparisons. The two dedicated workers A and B in [Direct results](DIRECT_RESULTS.md) have a different schedule and 24 comparisons each.

Positive values mean slower. `rc-direct` compares Direct reads and `rc-skv` compares the default SKV with earlier auto. Both controls use `c49fa75`. All other references are candidate layout choices. Each entry is one worker's change against its own reference. The process pairs share a worker for each setting. These estimates do not establish effects on every machine.

{table("Raster|Bands|CPUs|Reference|Main|C|D",rows,4)}

## Every loss on at least one of these three workers

The time columns show separate medians in ms. CPU and logical read columns list current followed by reference. CPU is summed across threads. Logical bytes include cache hits and other process reads. The full [costs](portability-costs.csv) include memory and physical read bytes. The paired ratios and intervals for C and D are in [worker estimates](portability.csv) with all [launches](portability-launches.csv). See [signals.csv](signals.csv) for the corresponding main estimates.

{table("Raster|Bands|CPUs|Reference|Worker|516d5cc ms|Reference ms|Change|CPU ms|Logical MiB",details,4)}
"""


def losses(state,ledger):
    totals = state["losses"]
    def name(r):
        return r["case"],r["shape"],r["cpus"],r["reference"]
    def estimates(r):
        def cell(stage):
            value = r[stage+"_change_pct"]
            return "—" if value is None else change(value)+" "+r[stage+"_result"]
        return (*name(r),*(cell(k) for k in ("main","a","b","c","d")))
    def reached(r):
        return r["initial_change"]>5 or any((r[f+"_change_pct"] or 0)>5 for f in ("main","a","b","c","d"))
    ordered = sorted(ledger,key=name)
    approved = [r for r in ordered if r["regression"]]
    pending = [r for r in ordered if not r["confirmed_by"] and reached(r)]
    alternates = [r for r in ordered if r["confirmed_by"] and not r["regression"]]
    rows = []
    for r in approved:
        for label in ("main","a","b"):
            if r[label+"_result"]!="loss":
                continue
            rows.append((*name(r),run(r[label+"_run"]),f'{r[label+"_current_ms"]:.6f}',
                         f'{r[label+"_reference_ms"]:.6f}',change(r[label+"_change_pct"]),
                         f'{r[label+"_lower"]:.6f}–{r[label+"_upper"]:.6f}'))
    return f"""# Which losses affect the release?

[Verdict](README.md) · [Full ledger](ledger.csv) · [Main estimates](signals.csv) · [Direct repeats](DIRECT_RESULTS.md) · [Later checks](PORTABILITY.md) · [Dashboard](../../unified/README.md)

**{totals['regressions']} distinct regressions against `c49fa75`.** {totals['direct']} were Direct and {totals['skv']} were default SKV. The main repeat found {totals['confirmed_main']} losses across all comparisons, including internal layout comparisons. Both dedicated Direct workers agreed on {state['direct_screen']['both']} losses. Of those, {totals['overlap']} already counted in the main repeat. That adds {totals['extra_only']} to the overall total. The {totals['confirmed']} confirmed losses break down as follows.

| Reference | Confirmed | Rule |
|---|---:|---|
| Previous build, same method | {totals['regressions']} | Blocks release |
| Explicit auto or matching recipe | {totals['matching']} | Blocks release |
| Different recipe on the new build | {totals['alternative']} | Report the trade-off |

This ledger compares Skarve versions and settings. The [302 external wins](../../../README.md) came from `23155a0` and refer to other tools under different clocks.

## Against the approved version

Each cell shows the paired change in elapsed time and its simultaneous decision. Positive means slower. `rc-direct` is `c49fa75` reading the original image. `rc-skv` is `c49fa75` using an existing auto SKV. A dash means that worker did not run that comparison.

{table("Raster|Bands|CPUs|Reference|Main|A|B|C|D",map(estimates,approved),4)}

The [main repeat](FOLLOWUP.md) covers 101 settings. Workers [A and B](DIRECT.md) independently checked all 24 Direct settings on the held-out images. A main loss or a loss on both A and B qualifies. The [later workers C and D](replication/registration.json) repeated the 36 held-out comparisons for context. They cannot change the gate. If the results disagree, retain that disagreement when assessing how widely a loss may apply.

### Timing pairs that triggered the rule

Times are separate medians in milliseconds. Use the paired ratios for the changes. A ratio interval entirely below 20/21 indicates more than 5% extra elapsed time. The table keeps each worker separate. Refer to [all worker estimates](ledger.csv) for the other measurements of the same settings, including their exact bands and limits.

{table("Raster|Bands|CPUs|Reference|Run|516d5cc ms|c49fa75 ms|Change|Ratio limits",rows,5)}

## Other confirmed losses

These compare two choices on `516d5cc`. See [layout measurements](LAYOUTS.md) for all selected settings including the initial timings, worker costs and conversions.

{table("Raster|Bands|CPUs|Reference|Category|Initial|Main repeat|Main interval",[
    (*name(r),r["category"],change(r["initial_change"]),change(r["main_change_pct"]),
     f'{r["main_lower"]:.6f}–{r["main_upper"]:.6f}') for r in alternates],5)}

## All other observations above 5%

At least one worker's median was more than 5% slower. No row below met the release rule for a confirmed loss. The interval may span the decision boundary or only one of the additional Direct workers may support a loss. A result marked uncertain can still be important to an application.

{table("Raster|Bands|CPUs|Reference|Initial|Main|A|B|C|D",[
    (*name(r),change(r["initial_change"])+" "+r["initial_result"],*estimates(r)[4:]) for r in pending],4)}

The [machine ledger](ledger.csv) contains all 432 first-pass comparisons. The separate [three-worker Brussels rule](LAYOUTS.md) also requires positive evidence that each of the four designated settings clears the 5% margin. The reports retain all timings regardless of the verdict.
"""
