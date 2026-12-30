"""Generate the run ledger and readable comparisons from the verified numeric rows."""
from collections import Counter
from statistics import median

GITHUB = "https://github.com/FlorentCf/skarve"
NAMES = {"brussels_20_stores":"Brussels stores", "brussels_20_thirty":"Brussels 30 km",
         "brussels_20_three":"Brussels 3 km", "stack":"20-band stack", "landsat":"Landsat",
         "weather":"Weather", "smooth":"Smooth", "byte":"Byte", "noise":"Noise"}
REFS = {"rc-skv":"Previous SKV", "rc-direct":"Previous Direct", "auto":"Explicit auto"}


def job(number):
    return f"[{number}]({GITHUB}/actions/runs/{number})"


def commit(sha):
    return f"[`{sha[:7]}`]({GITHUB}/commit/{sha})"


def row(*values):
    return "| "+" | ".join(map(str,values))+" |"


def counts(group):
    total = Counter(r["result"] for r in group)
    return " / ".join(str(total[name]) for name in ("win","equivalent","inconclusive","loss"))


def ledger(state,jobs):
    ci = state["release"]
    lines = [
        "# Public jobs for 6f90496", "",
        "[Verdict](README.md) · [Test plan](PLAN.md) · [Method](METHODS.md) · [Full run records](runs.json)", "",
        "## Candidate checks", "",
        f"Neon’s [handoff]({GITHUB}/pull/20#issuecomment-8204965361) identified {commit(state['candidate'])}. "
        f"The [captured handoff](handoff.json) includes the commit, the {ci['sources']}-file inventory and the "
        f"required platform jobs. [CI]({GITHUB}/actions/runs/52636341168) passed 4 of 4 on attempt 2. "
        f"[Distribution]({GITHUB}/actions/runs/52636344486) passed 13 of 13 on attempt 3. "
        "The optional dependency review was skipped.", "",
        "The earlier attempts each had one cancelled macOS job without an assigned runner or any executed step. "
        "The [attempt history](ci-attempts.json) retains those entries. "
        "[Build and install steps](build-steps.json) include wheel and npm installation checks. "
        "[Artifact metadata](artifacts.json) covers the 22 nonempty distribution records on this SHA with their "
        "GitHub-reported SHA-256 digests. GitHub denied direct download of the distribution ZIPs. "
        "We did not independently hash those archives or rebuild registry packages.", "",
        "## Independent evaluation", "",
        f"All {len(jobs)} measurements used manual dispatch on the public evaluation branch. "
        "Each had a separate artifact review on the same public workflow. Select a study for the retained "
        "measurements, a run number for the Actions job or a revision for the exact driver. "
        "The driver and reader revisions are evaluation code. Each measurement used the same candidate.", "",
        row("Study","Measurement","Review","Driver","Reader","Measurement CPU"),
        row("---","---:","---:","---","---","---")]
    for r in jobs:
        lines.append(row(f"[{r['study']}](public/{r['study']})",job(r["source"]),job(r["review"]),
                         commit(r["driver"]),commit(r["reader"]), r["cpu"]))
    lines.extend(["", f"Candidate shared library SHA-256 `{state['library']}`.", "",
        f"The CLI had {len({r['cli'] for r in jobs})} distinct executable hashes, recorded per worker in [runs.json](runs.json). "
        "The candidate shared library matched across all workers. The admin and layout comparisons use that "
        "library. The binary checks do not claim bit-for-bit reproducible CLI builds.", "",
        "The first 14 studies cover the locked controls and additional cross-binding checks. Their reviews "
        "finished before the paired admin and layout studies started. [Remote recheck](RECHECK.md) records "
        "a parser correction. [Fresh-process follow-up](FOLLOWUP.md) covers every slower signal.",
        "", "[Driver and archive verification](provenance060.py) · [Source audit](summary.json)"])
    return "\n".join(lines)+"\n"


def performance(state,cells,builds,direct,signals,fixed,readers):
    summary = state["layouts"]
    prior = [r for r in cells if r["reference"]=="rc-skv"]
    same = [r for r in cells if r["reference"]==r["target"]]
    over = [r for r in signals if r["previous"] and r["result"]=="loss"]
    matched = [r for r in signals if r["same_layout"] and r["result"]=="loss"]
    panels = [("Default vs previous SKV",prior), ("Direct vs previous Direct",direct),
              ("Default vs its exact fixed recipe",same),
              ("Of those, default vs delta128",[r for r in same if r["target"]=="delta128"]),
              ("Default vs explicit auto",[r for r in cells if r["reference"]=="auto"])]
    panels += [(f"Default vs {k} on every grid",[r for r in cells if r["reference"]==k])
               for k in ("delta128","delta256","band256")]
    lines = [
        "# Automatic SKV layouts on 6f90496", "",
        "[Decision](README.md) · [Methods](METHODS.md) · [Public jobs](RUNS.md) · [Original layout study](../../../v06/LAYOUTS.md)", "",
        f"**The default selected the expected layout in all 72 settings.** "
        f"Median per-setting query time changed by {summary['old_auto']['median_change']:+.2f}% against `c49fa75`. "
        f"{sum(r['ratio']>1.05 for r in prior)} paired speedups exceeded 1.05×. "
        f"{sum(r['slower_5'] for r in prior)} paired slowdowns exceeded 5%. "
        f"Across SKV and Direct, {len(over)} previous-build losses and {len(matched)} same-layout losses "
        "cleared the 5% threshold again with simultaneous confidence on fresh processes.", "",
        "## What was measured", "",
        "Nine workloads on seven source rasters used four selections each and both one and four CPUs. "
        "Each setting ran eight readers for one discarded warm-up and 61 measured queries. "
        f"Every answer passed the independent oracle and matched its archived digest across {summary['queries']:,} calls "
        f"and {summary['fields']:,} result fields including warm-ups. "
        f"The largest scaled error was {summary['worst']:.3g}. Each verified SKV reader used the third of three builds. "
        "Conversion is outside the query clock.", "",
        "Positive time changes mean **slower**. Percent change comes from the median paired ratio, reference / candidate. "
        "A ratio above 1 favors the candidate. A supported win requires the entire interval above 1.05. "
        "A supported loss requires it below 20/21. Equivalence requires the whole interval inside the margin. "
        "The remaining intervals are uncertain. The initial limits cover all 360 SKV comparisons together, "
        "and all 72 Direct comparisons separately. Summary rows overlap.", "",
        row("Initial comparison","Settings","Median change","Over 5% slower","Exclude >5% slower","Win / equivalent / uncertain / loss"),
        row("---","---:","---:","---:","---:","---")]
    for label,subset in panels:
        lines.append(row(label,len(subset),f"{median(r['change_pct'] for r in subset):+.2f}%",
                         sum(r["slower_5"] for r in subset),sum(r["excludes_5"] for r in subset),counts(subset)))
    lines.extend(["","[Every SKV comparison](layouts.csv) · [Direct](direct.csv) · [Per-reader measurements](readers.csv)", "",
        "## All nine workloads", "",
        "Changes below compare new default SKV with previous auto SKV. Each cell gives the paired percentage "
        "change for **one CPU / four CPUs**. First uses the first four bands, or the first two for Landsat. "
        "Spread uses a noncontiguous selection in the order recorded in the CSV. Last uses the last band alone.", "",
        row("Workload","Resolved","All","Last","First","Spread"),
        row("---","---","---:","---:","---:","---:")])
    for case in dict.fromkeys(r["case"] for r in prior):
        settings = {(r["shape"],r["cpus"]):r for r in prior if r["case"]==case}
        def paired(shape):
            return " / ".join(f"{settings[shape,cpu]['change_pct']:+.2f}%" for cpu in (1,4))
        lines.append(row(NAMES[case],settings["all",1]["target"],*map(paired,("all","last","first","spread"))))
    lines += details(signals)
    lines += choices(prior,fixed,readers)
    lines += conversions(builds)
    return "\n".join(lines)+"\n"


def details(signals):
    rows = sorted(signals, key=lambda r:(not r["previous"],not r["same_layout"],r["case"],r["cpus"],r["shape"],r["reference"]))
    lines = ["", "## Every slowdown above 5% and its repeat", "",
        f"All {len(rows)} first-pass signals were selected by the [published rule](FOLLOWUP.md), including "
        "uncertain estimates. On another public worker, each selection had 21 fresh pairs of processes with "
        "nine measured pairs per launch. Each launch has one vote. The new intervals control family error "
        f"over all {len(rows)} signals. The initial result describes a single pair of long-lived processes. "
        "The two samples stay separate. A signal that disappears on repeat can still reflect genuine run-to-run variability.", "",
        "Each time column shows **candidate / reference** marginal medians in milliseconds. Fresh times are "
        "medians of launch medians. Changes use within-pair timing ratios. The interval column uses the "
        "reference / candidate scale. The count is how many of the 21 launches were over 5% slower. "
        "The CSVs retain unrounded times, individual intervals and the order of every launch.", "",
        "[Selected comparisons](signals.csv) · [Every launch](launches.csv) · "
        "[Belgian selection](signals-belgium.json) · [Known](signals-known.json) · [Unseen](signals-unseen.json)"]
    for title,subset in [
        ("Compared with c49fa75",[r for r in rows if r["previous"]]),
        ("Compared with the same resolved layout on 6f90496",[r for r in rows if r["same_layout"]]),
        ("Compared with a different fixed layout on 6f90496",[r for r in rows if not r["same_layout"] and not r["previous"]])]:
        lines += ["", "### "+title, "",
            row("Workload","Bands","CPUs","Reference","Initial ms","Change","Initial","Fresh ms","Change","Fresh limits","Over 5%","Fresh"),
            row("---","---","---:","---","---:","---:","---","---:","---:","---:","---:","---")]
        for r in subset:
            ref = r["reference"]
            lines.append(row(NAMES[r["case"]],r["shape"],r["cpus"],REFS.get(ref,ref),
                f"{r['initial_ms']:.6f} / {r['initial_reference_ms']:.6f}",f"{r['initial_change']:+.2f}%",
                r["initial_result"],f"{r['current_ms']:.6f} / {r['reference_ms']:.6f}",
                f"{r['change_pct']:+.2f}%",f"{r['lower']:.4f}–{r['upper']:.4f}",
                f"{r['launches_over_5']}/21",r["result"]))
    lines += ["", "### Does launch order change the comparison with c49fa75?", "",
        "These descriptive splits use the first process launched, with 10 or 11 launches in each order. "
        "Measured requests within each launch used shuffled ordering. The decision still uses all 21 launches together.", "",
        row("Workload","Bands","CPUs","Method","New launched first","Previous launched first","Overall"),
        row("---","---","---:","---","---:","---:","---:")]
    for r in rows:
        if r["previous"]:
            lines.append(row(NAMES[r["case"]],r["shape"],r["cpus"],"Direct" if r["method"]=="direct" else "SKV",
                             f"{r['current_first_pct']:+.2f}%",f"{r['reference_first_pct']:+.2f}%",
                             f"{r['change_pct']:+.2f}%"))
    return lines


def choices(prior,fixed,readers):
    rows = sorted((r for r in prior if r["case"]=="brussels_20_stores"),
                  key=lambda r:(r["cpus"],("all","last","first","spread").index(r["shape"])))
    lines = ["", "## Why the Brussels store result matters", "",
        "These 256 areas share the same Belgian Float32 grid as the two single-polygon workloads. "
        "The new automatic layout is `delta128`. The previous default was `delta256`. "
        "Using the existing 61 rounds we compared a fixed `delta256` file on the new binary with the "
        "previous automatic file. This is an exploratory diagnostic, outside the decision rule. "
        "It uses a separate 72-comparison family. All three readers ran on the same VM.", "",
        row("Bands","CPUs","Previous ms","Default ms","Fixed 256 ms","Default change","Fixed change","Fixed limits","Default / 256 CPU ms"),
        row("---","---:","---:","---:","---:","---:","---:","---:","---:")]
    for r in rows:
        def group(src):
            return [q for q in src if all(q[k]==r[k] for k in ("case","cpus","shape"))]
        edge, = group(fixed)
        values = {t["method"]:t for t in group(readers)}
        lines.append(row(r["shape"],r["cpus"],f"{r['reference_ms']:.6f}",f"{r['default_ms']:.6f}",
            f"{edge['fixed_ms']:.6f}",f"{r['change_pct']:+.2f}%",f"{edge['change_pct']:+.2f}%",
            f"{edge['lower']:.4f}–{edge['upper']:.4f}",
            f"{values['default']['cpu_ms']:.3f} / {values['delta256']['cpu_ms']:.3f}"))
    lines += ["", "With all 20 bands, smaller chunks saved time at either CPU budget. For the last band alone, "
        "the 128-pixel files consumed more CPU at both budgets. On one CPU the median logical read counts "
        "were 2,853,026 bytes for default and 2,821,776 for `delta256`. More work per query fits the data. "
        "The measurements do not isolate decompression from per-chunk scheduling or geometry work.", "",
        "All eight fixed-256 paired time changes are within 1.7% of the earlier default. Some intervals "
        "are wider. [Every fixed-edge control](edge256.csv) includes the rest of the grids. "
        "An application dominated by a few bands can request `chunk_edge=256` and `predictor=\"byte_delta_v1\"` "
        "when compiling this grid. Changing the default back for everyone would sacrifice the all-band gains."]
    return lines


def conversions(builds):
    lines = ["","## Conversion and storage","",
        "Each build time is the median of three conversions, listed for **one CPU / four CPUs** in ms. "
        "Each size is for the verified file used by the reader. Both budgets produced the same size. "
        "A different build ID yields a different file hash even when layout, logical digest and byte length match.", "",
        row("File","Pixels","Bands","Type","New layout","Previous ms","New ms","Previous bytes","New bytes","Size change"),
        row("---","---:","---:","---","---","---:","---:","---:","---:","---:")]
    for name in dict.fromkeys(r["source"] for r in builds):
        rows = {(r["method"],r["cpus"]):r for r in builds if r["source"]==name}
        old,new = [rows[k,1] for k in ("rc-skv","default")]
        def cost(k):
            return " / ".join(f"{rows[k,cpu]['build_ms']:.3f}" for cpu in (1,4))
        lines.append(row(name,f"{new['width']} × {new['height']}",new["bands"],new["dtype"],new["explicit"],
            cost("rc-skv"), cost("default"), f"{old['file_bytes']:,}",f"{new['file_bytes']:,}",
            f"{(new['file_bytes']/old['file_bytes']-1)*100:+.2f}%"))
    lines += ["", "The smooth stack grew by more than half. The one-byte and weather files retained their size. "
        "The [build records](builds.csv) contain all recipes, including explicit `delta128`, `delta256` and "
        "`band256` with no predictor. The fixed recipes use band-planar storage, Deflate at level 3 and summaries.", "",
        "The new rule chooses 128 when there are multiple bands, each sample exceeds one byte, and both "
        "dimensions exceed 256. Other cases retain 256. The automatic predictor uses byte delta for "
        "multi-byte samples in this Deflate study. [Cross-version checks](review060.py) also cover "
        "single-band inputs, 256/257 boundaries, masks, reversed bands and nondefault settings."]
    return lines
