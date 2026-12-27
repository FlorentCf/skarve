"""Rebuild the result appendices from typed observations using only the standard library."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
from html import escape
from pathlib import Path

from agreement import ROOT
from costs import format_choices
from evidence import must
from export_study import BOUNDARIES, FIELDS, RASTERS, SHORT, label
from inference import PLAN
from method_index import counted
from study import gather
from stability import diagnostics, host_checks, replication_checks
from strongest import strongest
from payback import payback
from tradeoffs import external, faster, skarve

DASH = "—"
DIRECT, INDEX = PLAN["targets"]


def number(x, places=2):
    if x is None:
        return DASH
    if 0 < abs(x) < 10**-places:
        return f"{x:.3g}"
    return f"{x:,.{places}f}"


def interval(xs):
    if not xs:
        return DASH
    return "[" + ", ".join(number(x,3) for x in xs) + "]"


def word(x):
    return escape(str(x),quote=False).replace("|",r"\|").replace("\n"," ")


def table(headers, rows):
    def line(values):
        must(len(values)==len(headers),"Wrong column count")
        return "| "+" | ".join(word(x) for x in values)+" |"
    return "\n".join([line(headers),line(["---"]*len(headers)),*map(line,rows)])


def page(contents):
    return "\n\n".join(s.strip() for s in contents if s.strip())+"\n"


def group(report):
    result = defaultdict(dict)
    for c in report["cells"]:
        result[c["case"],c["cpus"]][c["engine"]] = c
    return result


def quickest(cells,indexed=False):
    return min((c for c in cells.values() if c["eligible"] and c["index"]==indexed and
                not skarve(c["engine"]) and c["semantics"]=="Planar fractional"),
               key=lambda c:c["ms"],default=None)


def time(cell):
    if cell is None:
        return DASH
    return number(cell["ms"]) if cell["eligible"] else cell["status"]


def outcome(c):
    return ("all" if c["all_eligible"] else
            "lost to "+", ".join(c["losses"]) if c["losses"] else "open")


def ordered():
    for name in PLAN["workloads"]:
        for cpu in PLAN["cpu_budgets"]:
            yield name,cpu


def target_name(target):
    return {DIRECT:"Direct",INDEX:"SKV"}.get(target,target)


def registered(data):
    reports = {r["study"]:r for r in data["series"]}
    first = reports["primary"]
    groups = group(first)
    claims = {(d["case"],d["cpus"],d["target"]):d for d in data["claims"]}
    decisions = data["decisions"]
    yield "# Registered results"
    yield ("[Report](../COMPETITIVE_RESULTS.md) · [Decision rule](../BENCHMARK_METHODOLOGY.md) · "
           "[Every pair and both intervals](../data/export/pairs.csv) · "
           "[Selected stages](../data/export/decisions.csv)")
    machine=word(first["machine"]) if "worker_receipt" in first else "local Xeon"
    yield ("All latencies are median milliseconds for one complete call from file paths to a numeric table. "
           "Each process imports its packages in advance and reopens its inputs. One or four logical CPUs "
           f"on the same {machine} are available to each method. The OS page cache can be warm. "
           "The indexed clock starts with a built SKV. Its construction is charged below.")
    counts = []
    for target,inside in ((DIRECT,False),(INDEX,False),(INDEX,True)):
        chosen = [p for p in decisions if p["target"]==target and skarve(p["rival"])==inside]
        rates = Counter(p["verdict"] for p in chosen)
        counts.append([target_name(target),"Direct Skarve" if inside else "External settings",
                       *[rates[k] for k in ("win","loss","equivalent","inconclusive","excluded")],len(chosen)])
    yield table(["Skarve","Against","Win","Loss","Equivalent","Inconclusive","Excluded","Total"],counts)
    yield ("The same library can contribute multiple strategies. Counts are decisions about "
           "settings on these workloads. They do not estimate a market share or a probability of success. "
           "“All” requires a simultaneous material win against every eligible external setting in the registered "
           "roster. “Open” has no supported loss but insufficient evidence to clear all settings. "
           "The excluded terra settings use a different area rule. The additional Landsat exclusions come "
           "from Cogzilla's block limit. The current planar terra comparison is a separate study.")
    rows = []
    for key in ordered():
        cells = groups[key]
        name,cpu = key
        best = quickest(cells)
        a,b = [claims[name,cpu,t] for t in (DIRECT,INDEX)]
        rows.append([SHORT[name],cpu,time(cells[DIRECT]),time(cells[INDEX]),
                     best["engine"] if best else DASH,time(best),a["eligible"],outcome(a),outcome(b)])
    yield "## Lowest rival median and decisions"
    yield ("Stage-one times stay together. The fastest rival is selected after measurement for orientation. "
           "The decision columns use **all** eligible rivals and the registered confirmation rule. "
           "A supported loss can be to a different engine from the one with the lowest median.")
    yield table(["Workload","CPUs","Direct","SKV","Rival","ms","Eligible","Direct decision","SKV decision"],rows)
    yield "## The strongest eligible external setting"
    yield ("For each rival take the median of its time divided by the target time within each round. "
           "Use the registered stage for that pair. Now take the minimum over eligible external settings. "
           "This measures the toughest comparison against **one fixed reader**. Selecting a different "
           "reader on every round, comparing marginal medians or including preprocessing changes the question.")
    yield ("The minimum paired ratio is an estimate selected from several measurements. "
           "If all the simultaneous intervals cover, the true minimum lies between the smallest lower "
           "endpoint and the smallest upper endpoint. Different readers can supply the estimate and "
           "either bound. The last column retains every reader whose lower endpoint is at most that "
           "smallest upper endpoint. This is a derived summary of the original intervals. It supplies "
           "no additional verdicts or proof of equivalence among those readers. "
           "[Full precision, endpoints, exclusions and confirmation stages](../data/export/strongest.csv)")
    yield table(["ID","CPUs","Target","Eligible","Minimum at","Ratio","Simultaneous bounds","Possible minimizers"],
                [[r["case"],r["cpus"],target_name(r["target"]),r["eligible"],", ".join(r["minimum_at"]),
                  number(r["ratio"],3),interval(r["simultaneous"]),", ".join(r["possible"])]
                 for r in strongest(decisions)])
    yield "## Individual rival times"
    engines = PLAN["comparators"]
    yield ("The two exact columns are exactextract Python. A separate command experiment evaluates C++ and TBB. "
           "F and R denote feature and raster traversal. A successful answer to a different mathematical "
           "question is shown by its status. Its clock remains in the raw export.")
    yield table(["ID","CPUs","Exact F","Exact R","GDAL F","GDAL R","exactextractr","terra","Terrio","Cogzilla"],
                [[*k,*[time(groups[k][e]) for e in engines]] for k in ordered()])
    yield "## Confirmation"
    a = {tuple(p[k] for k in ("case","cpus","target","rival")):p for p in first["pairs"]}
    chosen = [p for p in decisions if p["triggered"]]
    if chosen:
        yield ("Only the following pairs triggered the independent 31-pair stage. Both stages show the "
               "paired median of rival time divided by target time, with the simultaneous interval. "
               "Values above one favor Skarve. A supported win requires the entire interval above 1.05. "
               "A loss requires the entire interval below 1/1.05. Rounding is for display only.")
        rows = []
        for p in chosen:
            old = a[p["case"],p["cpus"],p["target"],p["rival"]]
            rows.append([p["case"],target_name(p["target"]),p["rival"],number(old["ratio"],3),
                         interval(old["simultaneous"]),number(p.get("ratio"),3),
                         interval(p.get("simultaneous")),p["verdict"]])
        yield table(["ID","Target","Rival","21 pairs","Interval","31 pairs","Interval","Decision"],rows)
    else:
        yield "No confirmation was triggered."
    yield f"The full repeat roster had {sum(p['conflict'] for p in decisions)} conflicts between established results."
    yield "## Cost of building SKV"
    yield ("Build is the median of three local compilations in ms. Extra disk is MiB in addition to the "
           "original raster. Each line assumes a fresh build for the stated workload, even when several "
           "workloads share a raster. Count one complete batch as one query. "
           "The first integer n with B + nI < nD is a scenario from stage-one medians. "
           "The final two columns replay the original timed sequence with the median build charged once. "
           "An early crossing can be temporary. Positive savings mean that SKV cost less after all 21 calls.")
    costs = defaultdict(dict)
    for c in first["costs"]:
        costs[c["case"],c["cpus"]][c["alternative"]]=c
    rows = []
    for key in ordered():
        x = costs[key]
        direct = x[DIRECT]
        peer = x[quickest(groups[key])["engine"]]
        rows.append([*key,number(peer["build_ms"]),number(peer["bytes"]/2**20),direct["first"] or "never",
                     peer["alternative"],peer["first"] or "never",peer["first_observed"] or "none",
                     number(peer["saving_at_n"])])
    yield table(["ID","CPUs","Build","MiB","vs direct","Fastest rival","vs rival",
                 "First observed vs rival","Saved ms vs rival"],rows)
    yield ("[Crossover records](../data/export/costs.csv) also show sensitivity to the three individual builds "
           "and average total cost at 1, 10 and 100 requests. The [full scenarios](../data/export/all_in.csv) "
           "compare against all priced alternatives, including other indexes in the supplemental studies.")
    yield "## How uncertain is payback?"
    yield ("Against direct Skarve, the least expensive external reader, or the cheaper of those two, "
           "how long might a new SKV need? Take the lowest eligible marginal median query time. "
           "The fastest reader can change across plausible times. Each range gives the first strict "
           "saving in complete calls. An open end includes the possibility that the build never pays back.")
    yield ("This [separate sensitivity analysis](../payback.py) takes the third and nineteenth of 21 "
           "times for each of the 180 stage-one slots. Two-sided sign bounds with a 5% family budget "
           "give at least 95% simultaneous coverage under the stated sampling assumptions. "
           "Subtract the upper SKV endpoint from the lowest rival lower endpoint to bound savings below. "
           "Use the lowest rival upper endpoint and lower SKV endpoint to bound them above. "
           "The final column also varies construction time over its observed minimum and maximum. "
           "Three builds give no useful 95% interval for construction time. Eligibility is held fixed.")
    def span(r,extra=""):
        if r["crossing"]=="unavailable":
            return DASH
        start,end=r["earliest"+extra],r["latest"+extra]
        if not start:
            return "never"
        return f"{start}–{end}" if end else f"{start} to never"
    prices={(r["case"],r["cpus"],r["against"]):r for r in payback(data)}
    rows=[]
    for key in ordered():
        direct,external,both=[prices[(*key,g)] for g in ("direct","external","all")]
        rows.append([*key,span(direct),span(external),both.get("first") or "never",
                     span(both),span(both,"_with_builds")])
    yield table(["ID","CPUs","vs direct","vs external","vs either, estimate",
                 "vs either, fixed build","vs either, varying build"],rows)
    measured="Measured sessions including fresh builds"
    yield ("[All endpoints and possible fastest readers](../data/export/payback.csv) · "
           f"[{measured}](SESSIONS.md). These calculations use "
           "differences of marginal medians. The pointwise paired saving in the dashboard "
           "instead takes the median difference within rounds.")
    yield "## Precision sensitivity"
    yield ("Per eligible setting across both budgets, show the largest absolute and scaled errors and "
           "how many workload × budget cells had at least one error above 1e-9 × max(1, |reference|). "
           "The last column counts cells whose answer digests changed across timed rounds. "
           "The acceptance bound is 1e-5 with separate support, ID and extrema checks.")
    rows = []
    for engine in PLAN["targets"]+PLAN["comparators"]:
        xs = [c for c in first["cells"] if c["engine"]==engine and c["eligible"]]
        if xs:
            rows.append([engine,len(xs),f"{max(x['max_abs'] for x in xs):.4g}",
                         f"{max(x['max_scaled'] for x in xs):.4g}",sum(x["tighter"]>0 for x in xs),
                         sum(x["answer_count"]>1 for x in xs)])
    yield table(["Engine","Eligible","Max abs","Max scaled","Over tighter bound","Digest changed"],rows)
    if "imports-warm" in reports or data.get("recheck"):
        yield from stability(data)
    yield "## Throughput and resource counters"
    access="startup and memory checks"
    yield ("Zones/s counts whole reported zones and divides by median elapsed seconds. CPU is median "
           "process CPU time in ms. Peak is the highest process high-water mark in MiB across timed rounds. "
           f"**Skarve includes an unnecessary pandas import here.** See the [{access}]"
           "(ACCESS.md) for identical records without that dependency and the [audit log](../DECISIONS.md). "
           "Logical reads can include repeated cached reads. Physical read counters may be zero on a warm cache.")
    rows = []
    for key in ordered():
        cells = groups[key]
        for c in [cells[DIRECT],cells[INDEX],quickest(cells)]:
            if c and c["eligible"]:
                rows.append([*key,c["engine"],number(c["throughput"],1),number(c["cpu_ms"]),
                             number(c["rss_mib"],1),number(c["logical_read"]/2**20),number(c["physical_read"]/2**20)])
    yield table(["ID","CPUs","Engine","Zones/s","CPU","Peak","Logical MiB","Physical MiB"],rows)


def stability(data):
    observed = diagnostics(data)
    checks=observed["pairs"]
    firm=[r for r in checks if r["verdict"] in ("win","loss")]
    counts=Counter(r["kept_margin_in_all_splits"] for r in firm)
    minimum=min((min(r["target_first_n"],r["rival_first_n"]) for r in firm), default=0)
    yield "## Post-hoc checks of ordering and output stability"
    yield (f"Of {len(firm)} supported directions, {counts[True]} kept a median beyond the same material "
           f"margin in each of four subsets. {counts[False]} did not and {counts[None]} were unavailable. "
           "Use the selected stage for each pair. Compare early and late halves without the middle round. "
           "Separately compare rounds when the target ran before its rival with the opposite order. "
           f"The smallest order subset had only {minimum} rounds. This check can reveal a reversal. "
           "The subsets overlap, give no new significance decision and cannot establish independence. "
           "[All complete pairs](../data/export/sensitivity.csv) include inconclusive cases.")
    extra=" and the warm import controls, including workers that preload pandas" if any(
        s["study"]=="imports-warm" for s in data["series"]) else ""
    yield ("The [answer digests](../data/export/answers.csv) cover the direct and SKV paths in the primary "
           f"and any fresh confirmation blocks{extra}. Only successful timed calls enter this diagnostic. A digest covers the "
           "serialized numeric columns and IDs in output order. Stability alone cannot establish accuracy.")
    yield table(["ID","Answers","Distinct digests"],
                [[c["case"],c["answers"],c["unique"]] for c in observed["answers"]])
    panel = host_checks(data)
    if panel:
        active = [r for r in panel if r["eligible"]]
        selected = {(r["case"],r["engine"]):r["common_sha256"] for r in active if r["identical"]}
        matches = sum(bool(selected.get((k,"skarve"))) and
                      selected[k,"skarve"] == selected.get((k,"skarve-skv"))
                      for k in PLAN["workloads"])
        yield "## Did the same method return the same table across machines?"
        yield (f"The [full panel](../data/export/host_answers.csv) covers {len(panel)} case and method "
               "combinations. It checks all timed calls on one and four CPUs in the initial and later "
               "samples and both complete public replicas. Each combination must be eligible in all eight "
               "settings. The selected confirmation block and warm-ups have no part in this comparison. "
               f"Of {len(active)} eligible combinations, {sum(r['identical'] for r in active)} returned a "
               f"single digest throughout. Direct and SKV also matched each other on {matches} of "
               f"{len(PLAN['workloads'])} cases. These checks cover the serialized outputs of each adapter. "
               "A different digest can reflect row order or numeric formatting. A shared error can repeat.")
        values = []
        for engine in PLAN["targets"] + PLAN["comparators"]:
            items = [r for r in active if r["engine"] == engine]
            values.append([engine, len(items), len(PLAN["workloads"])-len(items),
                           sum(r["successful"] for r in items), sum(r["identical"] for r in items)])
        yield table(["Setting","Eligible cases","Excluded cases","Eligible answers","Identical cases"],values)
    yield "## Which directions held on repetition?"
    yield ("[One row per original slot and applicable job](../data/export/replications.csv) records the "
           "later sample and the separate public jobs for each roster. Count only previously "
           "supported directions here. A missing setting or excluded replication cannot support the result. "
           "The last column counts entire pointwise sign intervals beyond the same 5% margin. "
           "These are descriptive checks. Repeated settings and hosts are not independent experiments "
           "in a single larger significance test.")
    checks=list(replication_checks(data))
    cases=[]
    later="Later public" if any(r["study"]=="temporal" and "worker_receipt" in r
                                for r in data["series"]) else "Later local"
    for label,tags in [("Seven settings",("replica","remaining")),("Full public",("full",)),
                       (later,("temporal",))]:
        for verdict in ("win","loss"):
            tests=[r for r in checks if r["study"] in tags and r["verdict"]==verdict]
            if not tests:
                continue
            counts=Counter(r["status"] for r in tests)
            included=[r for r in tests if r["n"]]
            unique={(r["case"],r["cpus"],r["target"],r["rival"]) for r in included}
            cases.append([label,verdict,len(unique),len(included),len(tests)-len(included),
                          counts["same margin"],counts["inside margins"],counts["opposite margin"],
                          sum(r["interval_kept_margin"] for r in included)])
    if cases:
        yield table(["Sample","Original","Distinct repeated","Observations","Absent or excluded",
                     "Same margin","Inside margins","Opposite","Interval beyond"],cases)


def losses(data,rows):
    confirmed = [r for r in rows if r["supported_loss"]]
    cells = sum(len(r["cells"]) for r in data["series"])
    yield "# Where competitors lead"
    yield ("[Report](COMPETITIVE_RESULTS.md) · [Every comparison with an external method](data/export/tradeoffs.csv) · "
           "[Configuration details](data/export/cells.csv) · [Every preprocessing scenario](data/export/all_in.csv)")
    yield ("## Supported material losses")
    yield (f"**{len(confirmed)} supported losses** against registered settings. "
           "Each row met the simultaneous criterion after accounting for both stages and all 306 slots. "
           "The ratio is the median of paired rival / Skarve times. Lower favors the rival. "
           "The full adjusted interval must be below 1/1.05. Times are medians in ms. "
           "The SKV time excludes compilation, so a supported loss there is particularly consequential.")
    yield table(["ID","CPUs","Skarve","ms","Faster rival","ms","Paired ratio","Simultaneous interval"],
                [[r["case"],r["cpus"],target_name(r["target"]),number(r["target_ms"]),r["rival"],
                  number(r["rival_ms"]),number(r["ratio"],4),interval(r["simultaneous"])] for r in confirmed])
    yield "## How to find every other advantage"
    yield (f"The [trade-off ledger](data/export/tradeoffs.csv) covers {len(rows):,} external comparisons "
           f"from {cells:,} configuration records, including excluded slots, repeated stages and distinct "
           "clocks on the same calls. Counts across those rows have no win-rate interpretation. "
           "Keep series, case, CPUs, clock and both engine IDs together.")
    yield table(["Filter in tradeoffs.csv","What the matching rows mean"],[
        ["supported_loss","Only the registered losses above."],
        ["speed_signal","At least one lower marginal median, lower paired median ratio than 1, or supported loss."],
        ["role = additional stage","First stage replaced by a trigger, or repeat used as a control only."],
        ["upper_below_margin","Upper pointwise limit below 1/1.05, with no adjustment for multiple searches."],
        ["rival_only_valid","Skarve was unavailable or failed for an otherwise comparable peer."],
        ["smaller_counters","Available counters lower for the rival. No resource significance test."],
        ["rival_cheaper_from","First call count when the rival costs less including builds."],
        ["any_signal","At least one query, resource, availability or total-cost advantage."]])
    yield ("Blank price windows mean no cheaper count when priced is true, or missing prices otherwise. "
           "A start with no end stays cheaper. Cost scenarios assume reusable inputs and ignore "
           "storage rent, network fees and invalidation. A stored-weights solution needs the same zones and grid. "
           "RSS and read counters are omitted from the smaller-counter flags for separate servers and "
           "child executables. Compare the individual processes in the detailed records. "
           "Alternative definitions never count as a faster exact calculation.")
    yield ("[Process and query clocks](tables/CLOCKS.md) also lists the paired comparisons on fresh "
           "Python and R file or network workers under both clocks. It flags cases where the "
           "direction changes and preserves the second clock even when it disadvantages Skarve.")
    yield "## Every workload with a lower observed time"
    yield ("These are leads for investigation. The **lowest rival time** is the smallest eligible rival median "
           "among the rows listed for that target. The last column also retains every rival with a paired "
           "median ratio below one, even if the two individual medians point the other way. "
           "A † marks an upper pointwise bound below 1/1.05. The word “loss” marks a supported loss. "
           "A rival followed by (P) requires preprocessing. “Paired only” means that the paired ratio favors "
           "the rival but its individual time median is not lower. This section includes repeats that carry no "
           "decision weight. Different clocks, outputs, budgets or hosts stay in separate groups.")
    signals = defaultdict(lambda:defaultdict(list))
    for r in rows:
        if faster(r):
            signals[r["series"]][r["case"],r["cpus"],r["target"]].append(r)
    for s in data["series"]:
        if s["name"] not in signals:
            continue
        yield f"### {s['title']} · [{s['name']}]({s['source']})"
        details = []
        for (case,cpu,target),grouped in signals[s["name"]].items():
            peers = sorted(grouped,key=lambda r:r["rival_ms"])
            annotated = []
            for r in peers:
                mark = " (loss)" if r["supported_loss"] else "†" if r.get("upper_below_margin") else ""
                if not r["rival_lower_median"]:
                    mark += " (paired only)"
                annotated.append(r["rival"]+(" (P)" if r["rival_index"] else "")+mark)
            top = peers[0]
            details.append([case,cpu,target_name(target),number(top["target_ms"]),number(top["rival_ms"]),
                            ", ".join(annotated)])
        yield table(["ID","CPUs","Skarve","ms","Lowest rival ms","Rivals in median-time order"],details)


SECTIONS = {
    "ACCESS":("Startup, handle reuse, memory and scaling",
              ("defaults","default-geo","default-satellite","prepared","resident","interactive","cold","imports-cold","imports-warm",
               "scale-cpu","rss","carve","carve-interactive","service","sessions",
               "decoded","decoded-five","decoded-r","repeat-tiles","repeat-owned","batch-readers","pip-readers","response","nested")),
    "TRANSPORT":("Metered remote reads and Zarr stores",
                 ("http-0","http-tuned-0","http-20","http-tuned-20","zarr-v2","zarr-v3","zarr-shard",
                 "zarr-http-v2","zarr-http-v3","zarr-http-shard","zarr-default-shard","live")),
    "REPLICAS":("Later replication and additional public hosts",
                ("temporal","replica","remaining","full","recipes","native","features","retiled","fixed","transfer","strips","rust")),
    "BELGIUM":("Established suite and Belgian applications",("population","layouts","terrain","belgium")),
    "FILES":("Environmental data, source versions and large batches",
             ("native-cli","features-cli","page-cache","million","scale","environment","stress","higher","percentiles","bundle","arrivals",
              "zonal-bundle","zonal-arrivals",
              "dev","more-r","more-r-five","satellite")),
    "ALTERNATIVES":("Alternative algorithms and prepared representations",
                    ("rectangles","sparse","operators","planar","cog","tiles","owned","saga-radius","saga-batches",
                     "geotrellis","sql")),
    "DEFINITIONS":("Separate definitions and discrete controls",
                   ("center","touch","hybrid","spark-center","spark-touch","julia","sql-first","sql-touch","sampling")),
}
KEYS = {
    "three":"3 km radius","thirty":"30 km radius","retail":"256 stores","visit":"25 different stores",
    "return":"25 visits to one store","http":"Population COG via HTTP",
}


def source(s):
    return s["source"] if "://" in s["source"] else "../"+s["source"]


def small_headers(s):
    cells = s["cells"]
    extras = []
    for key, desc, scale in [
        ("client_ms","Client ms",1),("first_ms","First ms",1),("next_ms","Later ms",1),
        ("opened_ms","Open ms",1),
        ("build_ms","Build ms",1),("first_total_ms","Through 1st ms",1),("verification_ms","Verify ms",1),
        ("output_bytes","Output KiB",1024),
        ("query_p95_ms","p95 in session",1),("service_requests","Service calls",1),
        ("setup_rss_mib","Setup MiB",1),("server_rss_mib","Server MiB",1),("command_rss_mib","Child MiB",1),
        ("pool_start_ms","Pool setup ms",1),("pool_upper_mib","Pool bound MiB",1),
        ("requests","Requests",1),("transferred","Body KiB",1024)]:
        if key=="client_ms" and not any(c["boundary"].startswith("http") for c in cells):
            continue
        if any(c.get(key) is not None for c in cells):
            extras.append((key,desc,scale))
    if any(c["boundary"]=="cold" for c in cells):
        extras.insert(0,("compute_ms","Query ms",1))
    return extras


def compare_time(pair):
    if not pair or not pair.get("n"):
        return DASH
    return number(pair["ratio"],3)+" "+interval(pair.get("pointwise"))


def oriented_pair(peers, target, row):
    direct = peers.get((target,row))
    if direct is not None:
        return direct
    reverse = peers.get((row,target))
    # Odd samples have a single median. Their reciprocals reverse the exact
    # order-statistic interval, including for within-Skarve contrasts.
    if not reverse or not reverse.get("n") or reverse["n"] % 2 == 0:
        return None
    ci = reverse.get("pointwise")
    return dict(n=reverse["n"],ratio=1/reverse["ratio"],pointwise=[1/v for v in reversed(ci)] if ci else None)


def method(c):
    return c["engine"]+(" (P)" if c["index"] else "")


def cell_rows(cells,extra,peers,targets):
    for c in cells.values():
        comparison = [compare_time(oriented_pair(peers,t,c["engine"])) for t in targets]
        amount = [number(c[k]/scale) if c.get(k) is not None else DASH for k,_,scale in extra]
        remark = c["status"]
        if c.get("reason"):
            remark += " · "+c["reason"].replace(chr(96),"'")
        if c["status"]=="different definition" and c.get("max_scaled") is not None:
            remark += f" · max scaled error {c['max_scaled']:.3g}"
        if c["eligible"] and c["semantics"]!="Planar fractional":
            remark = c["semantics"]
        yield [method(c),number(c.get("ms")), *comparison, number(c.get("cpu_ms"),1),number(c.get("rss_mib"),1),
               *amount,remark]


def report_rows(s):
    groups = group(s)
    peers = defaultdict(dict)
    for p in s["pairs"]:
        peers[p["case"],p["cpus"]][p["target"],p["rival"]] = p
    extra = small_headers(s)
    yield f"## {s['title']} · [{s['name']}]({source(s)})"
    clocks = {c["boundary"] for c in s["cells"]}
    must(len(clocks)==1,"Multiple clocks")
    yield f"{word(s['machine'])} · {BOUNDARIES[clocks.pop()]} · [driver](https://github.com/FlorentCf/skarve/commit/{s['driver']})"
    if "worker_receipt" in s:
        yield (f"[Workflow {s['run']}](https://github.com/FlorentCf/skarve/actions/runs/{s['run']}) · "
               f"[Measured build and worker](../{s['worker_receipt']})")
    if s["study"]=="response":
        yield ("The 25 sequential requests use prepared individual vector objects. First and Later start "
               "after opening. Through 1st includes opening, any in-memory setup and the first result. "
               "The full median includes closing. SKV and mapped prefixes already exist. "
               "[Every delivery](../data/export/responses.csv) · [Disk build costs](../data/export/costs.csv)")
    if s["study"]=="batch-readers":
        yield ("Each pool opens files afresh on four workers. Startup is separate. CPU includes all workers. "
               "For multiple processes the memory bound sums the coordinator and worker high-water marks. "
               "Peaks may occur at different times and include shared pages. Leave single-process RSS blank.")
    if s["study"] in ("sessions","repeat-owned","repeat-tiles"):
        start = "existing COG" if s["study"]=="repeat-owned" else "original TIFF"
        loops = "three" if s["study"]=="sessions" else "two"
        yield ("**Whole-session clock.** The median includes a new build on each prepared path. "
               "The verification column is a separate measurement after the last call. "
               f"All readers start with the {start}. Through 1st includes construction when applicable. "
               f"Visit cycles the same 25 stores {loops} "
               "times, one per call. [Every prefix](../data/export/sessions.csv) is priced separately.")
    if s["study"] in ("cog","tiles","retiled","strips"):
        yield ("The original TIFF is the common starting file. The -cog suffix denotes the costed "
               "conversion to a lossless tiled COG. SKV is also compiled from the original file.")
    if s.get("owned_cog"):
        yield ("All methods start with the same existing COG. The only preparation charged here is "
               "compiling a new SKV from that COG. Compare the conversion rows separately.")
    if s["study"] in ("bundle","arrivals","zonal-bundle","zonal-arrivals"):
        yield ("All inputs start closed. Each repetition includes preparing any coverage operator. "
               "The four source files contain count, perimeter, surface and volume. Each uses its own valid mask. "
               "Bundle permits a single multi-source call. Arrivals requires an answer before opening the "
               "next raster. See [the observed arrival curves](../data/export/arrivals.csv).")
    if "weight_preparation" in s:
        info = s["weight_preparation"]
        yield (f"Both weighted workloads use the same aligned weight file ({number(info['bytes']/2**20)} MiB). "
               f"Charge its {number(info['ms'])} ms preparation once to each method, including direct access. "
               "The shared cost cancels when comparing the break-even points. An SKV replaces only the value TIFF.")
    if "common_conversion" in s:
        info=s["common_conversion"]
        yield (f"All methods read the same Zarr store of {info['files']} files "
               f"({number(info['bytes']/2**20)} MiB). Converting the source TIFF took "
               f"{number(info['ms'])} ms at the median of three builds. Charge this once for every "
               "method when starting with the TIFF. No upload is included.")
    for (name,cpu),cells in groups.items():
        example = next(iter(cells.values()))
        info = label(example)
        title = info["label"] if example["boundary"]=="reuse" else KEYS.get(name,info["label"])
        yield "### "+word(name)+" · "+word(title)+f" · {cpu} CPU"+("s" if cpu!=1 else "")
        notes = [RASTERS[example["raster"]],f"{info['zones']:,} zone"+("s" if info["zones"]!=1 else ""),
                 f"{info['bands']} band"+("s" if info["bands"]!=1 else ""),FIELDS[info["profile"]]]
        for k in ("transport","cache"):
            if example.get(k):
                notes.append(example[k])
        if example.get("rtt_ms") is not None:
            notes.append(f"{example['rtt_ms']:g} ms delay")
        yield " · ".join(map(word,notes))
        targets = [k for k in (DIRECT,"skarve-native","skarve-native-mt",INDEX,"skarve-skv-mt",
                               "skarve-array","skarve-https-default","skarve-https-tuned","skarve-cog") if k in cells]
        if not targets and "rasterio" in cells:
            targets.append("rasterio")
        headers = ["Setting","ms",*("vs "+target_name(t) for t in targets),"CPU ms","Peak MiB",
                   *(name for _,name,_ in extra),"Gate"]
        yield table(headers,cell_rows(cells,extra,peers[name,cpu],targets))
        costs = [r for r in s["costs"] if r["case"]==name and r["cpus"]==cpu]
        if costs:
            yield table(["Preparation","Build ms","MiB","Compared with","First cheaper call","Observed by end",
                         "Saving ms at end"],
                        [[b["target"],number(b["build_ms"]),number(b["bytes"]/2**20),b["alternative"],
                          b["first"] or "no finite", b["first_observed"] or "none",number(b["saving_at_n"])]
                         for b in costs])


def section(title,reports):
    yield "# "+title
    yield ("[Report](../COMPETITIVE_RESULTS.md) · [Settings and limitations](../DECISIONS.md) · "
           "[All configurations](../data/export/cells.csv) · [Paired records](../data/export/pairs.csv) · "
           "[Preprocessing](../data/export/costs.csv)")
    yield ("**Descriptive only.** Each row is a setting in one workload, CPU budget, clock and series. "
           "Time is the median in milliseconds over 13 planned calls. Each “vs” column shows the median of "
           "**row time divided by the named target time** on matching rounds, with a pointwise 95% sign "
           "interval. Above one favors the named target. Selection among many settings invalidates a "
           "winner interpretation. Missing comparisons and incompatible definitions have no ratio. "
           "Any time shown beside a failed or incompatible gate is diagnostic only. See the gate and the "
           "[complete reasons](../data/export/cells.csv).")
    yield ("(P) indicates preparation. Its time is separate except in the whole-session experiment. "
           "The first cheaper call is estimated "
           "from build and query medians. Observed gives the first cumulative crossing of the measured "
           "sequence with the build charged once. An early crossing can be temporary. Savings at the end can "
           "be negative. Storage rent, upload charges, hardware changes and data invalidations "
           "are outside the model. CPU and memory are process observations where available. "
           "A subprocess or server can have its own high-water mark. Missing counters are unknown. "
           "MiB for a prepared object refers to its file or table size, or its working representation "
           "for an explicitly in-memory cache.")
    if any(s["study"]=="belgium" for s in reports):
        review, = {s["review"].rsplit("/",1)[1] for s in reports if s["study"]=="belgium"}
        yield ("Compute and process are two clocks on the same calls. The established suite has its own "
               "validation protocol and measures one index build per shard. The "
               f"[artifact review](../data/actions/{review}.json) retains the original identifiers.")
    if any(s["study"]=="layouts" for s in reports):
        from layouts import LAYOUTS
        yield ("### How to read the matched storage experiment")
        yield ("These settings apply **only to the two layout jobs**. The first row uses the default SKV "
               "settings. The 128d1 and 128r20 rows reproduce the established per-band and grouped "
               "file recipes at the warm file-call boundary. See [settings](../layouts.py).")
        yield table(["Engine ID","Edge px","Predictor","Layout","Band group","Work MiB"],
                    [[e,a["chunk_edge"],a["predictor"],a["payload_layout"],a["band_group"],
                      a["working_bytes"]//2**20] for e,a in LAYOUTS.items()])
    if any(s["study"]=="center" for s in reports):
        yield ("A center, all-touched or hybrid answer can be correct for that policy. It does not enter the "
               "planar fractional comparison. The sampling block reports deviation from planar overlap "
               "and has separate labels even when a value happens to agree.")
    for report in reports:
        yield from report_rows(report)


def span(window):
    if not window or window[0] is None:
        return "none"
    first,last = window
    return f"{first:,}+" if last is None else f"{first:,}–{last:,}"


def formats(data):
    yield "# Should I retile the source or build SKV?"
    yield ("[Report](../COMPETITIVE_RESULTS.md) · [Settings](../DECISIONS.md) · "
           "[All prices and exclusions](../data/export/formats.csv) · "
           "[Every reader](ALTERNATIVES.md) · [Public readers](REPLICAS.md)")
    yield ("A COG here is a lossless tiled GeoTIFF with 256² blocks and Deflate, no overviews and no "
           "predictor. The clock reopens both files in a warm process. All queries are single-band "
           "planar fractional sums. These additional comparisons have 13 pairs and pointwise intervals. "
           "Use them for planning. No layout selection changes the registered verdicts.")
    yield ("**Conversion** starts from the original TIFF on both routes. A reader using the converted COG "
           "pays for retile once. SKV pays for its own build from the original. **Already tiled** starts "
           "from a COG for every implementation, so its original conversion and bytes are sunk. SKV is then "
           "built afresh from that COG. Both builds exclude later verification. Price one call per complete "
           "batch. A changed raster can reset the calculation.")
    yield ("The first table per study gives median ms. Rival is the eligible external direct reader with "
           "the lowest median on the starting file. COG rival selects only COG readers. COG/SKV is the "
           "median **paired** ratio between Skarve on the COG and SKV. Above one favors SKV. "
           "Intervals are pointwise 95%. Medians in the next two tables use the same host.")
    yield ("The cost windows give the integer calls with lower build plus query time using marginal "
           "medians. “All” includes the other Skarve options and every eligible priced competitor in "
           "that group. A plus means from that count onward. None means no such count in this model. "
           "A dash means missing evidence. The last table checks sensitivity. Hold both build prices "
           "fixed and use the lower endpoint, center or upper endpoint of the paired per-call savings "
           "estimate. These can move a crossing by thousands of queries or remove it entirely. "
           "The intervals omit uncertainty in build price, caching, updates and the future request mix.")
    groups = defaultdict(list)
    for r in format_choices(data):
        groups[r["series"]].append(r)
    for name,rows in groups.items():
        s = next(a for a in data["series"] if a["name"]==name)
        task = "Already tiled" if s.get("owned_cog") else "Conversion"
        yield f"## {task} · {name}"
        yield f"[Source]({source(s)}) · {s['title']} · {word(s['machine'])}"
        yield table(["Case","CPUs","Skarve start","Rival","ms","COG rival","ms","Skarve COG","SKV","COG/SKV","95%"],
                    ([r["case"],r["cpus"],number(r["direct_ms"]),r["rival"] or DASH,number(r["rival_ms"]),
                      r["rival_cog"] or DASH,number(r["rival_cog_ms"]),number(r["cog_ms"]),number(r["skv_ms"]),
                      number(r["ratio"],3),interval(r["pointwise"])] for r in rows))

        def prices(r):
            for k in ("cog","skv"):
                size = r[k+"_extra_bytes"]
                yield number(r[k+"_build_ms"])
                yield number(size/2**20 if size is not None else None)

        yield table(["Case","CPUs","COG ms","Extra MiB","SKV ms","Extra MiB","SKV vs COG","COG vs all","SKV vs all"],
                    ([r["case"],r["cpus"],*prices(r),span(r["skv_vs_other"]) if r["n"] else DASH,
                      span(r["cog_vs_all"]) if r["cog_ms"] else DASH,span(r["skv_vs_all"]) if r["skv_ms"] else DASH]
                     for r in rows))
        yield table(["Case","CPUs","COG − SKV ms","95%","SKV at low","At median","At high"],
                    ([r["case"],r["cpus"],number(r.get("paired_saving_ms"),3),
                      interval(r.get("saving_pointwise")),
                      *(span(r["skv_at_"+k]) if r["n"] else DASH for k in ("low","median","high"))]
                     for r in rows))


def methods(data):
    rows = list(counted(data))
    by_id, by_study = defaultdict(list), defaultdict(list)
    for r in rows:
        by_id[r["engine"]].append(r)
        by_study[r["study"]].append(r)
    yield "# What ran, what failed and how to find it"
    yield ("[Report](COMPETITIVE_RESULTS.md) · [Inventory](COMPETITIVE_LANDSCAPE.md) · "
           "[Versions](ENVIRONMENT.md) · [Settings](DECISIONS.md) · [Complete ledger](data/export/status.csv)")
    yield (f"**{len(by_id):,} configuration IDs** appear in {len(rows):,} settings. "
           "Use an ID in the [dashboard](dashboard.html) or the CSV engine column. An ID is a recipe. "
           "It can mean a project, traversal strategy, input layout, binding, or combination of tools. "
           "Use the execution boundary, study and CPU columns alongside it. "
           "The inventory describes projects, including options that were only investigated. "
           "The presence of one adapter here does not cover every mode of that project.")
    yield "## Completion by study"
    clocks=("The initial study's two Belgian clocks count once in the scope comparison below. "
            if data.get("recheck") else
            "The established Belgian suite has two clocks for the same executions. "
            "This ledger counts them once after checking that the records match. ")
    yield ("A setting means one workload, CPU budget, configuration and series. "
           f"{clocks}"
           "Separate confirmation and replication runs are distinct observations. "
           "The pilot, untimed diagnostics and abandoned setup jobs stay outside this denominator.")
    yield ("**Eligible** means the setting passed its own measurement and numerical gates, including "
           "center or touch experiments in their respective groups. **Other** means a different definition "
           "that cannot compete for the requested result. **Blocked** includes unsupported operations, "
           "wrong answers, resource limits and unavailable workers. A missing scheduled measurement "
           "counts against completion. A failed warm-up can block an entire schedule. The last column "
           "measures unfilled or unusable slots, not the probability of a crash per execution. "
           "Recorded 'unavailable' counts identify skipped slots explicitly. A dash means the counter was "
           "not recorded. A valid answer under another definition may fill a slot without ranking.")

    def totals(group):
        eligible = sum(r["eligible"] for r in group)
        other = sum(r["status"]=="different definition" for r in group)
        blocked = len(group)-eligible-other
        missed = sum(r["failed"] for r in group)
        n = sum(r["planned"] for r in group)
        skipped = [r["unavailable"] for r in group]
        return [eligible,other,blocked,n,missed,DASH if None in skipped else sum(skipped),f"{100*missed/n:.2f}%"]

    yield table(["Study","Where","Eligible","Other","Blocked","Slots","Missing","Unavailable","Missing %"],
                ([tag,group[0]["location"],*totals(group)] for tag,group in by_study.items()))
    yield "## Problems by configuration"
    yield ("For each incomplete or blocked result see the full [reason and status counts](data/export/status.csv). "
           "“Warm-up” counts settings with explicit first-round evidence. An absent marker cannot certify "
           "that warm-up succeeded. Different definitions have their own column above.")
    problems = defaultdict(list)
    for r in rows:
        if r["failed"] or r["status"] not in ("ok","different definition"):
            problems[r["engine"],r["study"],r["status"]].append(r)
    yield table(["ID","Study","Status","Affected settings","Warm-up","Workloads"],
                ([*key,len(g),sum(r["warmup_issue"] is True for r in g),
                  ", ".join(sorted(set(r["case"] for r in g)))] for key,g in sorted(problems.items())))
    yield "## Configuration key"
    yield ("Use the name in the first column to look up release and source information. "
           "Multiple drivers can implement a recipe. The [series manifest](series.json) and "
           "[public job receipts](data/actions/) pin the actual versions and commands.")
    yield table(["Project or component","ID","Setting","Eligible","Other","Blocked"],
                ([group[0]["project"],code,group[0]["recipe"],*totals(group)[:3]]
                 for code,group in sorted(by_id.items(),key=lambda x:(x[1][0]["project"].casefold(),x[0]))))


def session_table(outcomes):
    yield "# When did the build pay for itself?"
    yield ("[Session totals](ACCESS.md) · [Every call count and comparison](../data/export/sessions.csv) · "
           "[Design](../DECISIONS.md)")
    yield ("Each session starts with the original TIFF, except repeat-owned which starts with an existing "
           "COG. For each prepared option the clock includes creating a fresh file before the first call. "
           "Each query includes opening the files, computing coverage, producing a table and closing inputs. "
           "Visits cycle through 25 locations. Each of the other cases repeats the whole named request.")
    yield ("First is the first call count with median paired cumulative rival time / target time above one. "
           "Sustained is the earliest such count without a later reversal through the observed horizon. "
           "A dash indicates no observed crossing of that kind. A later unobserved reversal is possible. "
           "Last gives the final paired ratio, pointwise 95% interval and number of cheaper target "
           "sessions among 13. A crossing alone does not establish a statistically supported win.")
    yield ("Each fixed direct rival is the eligible external setting with the lowest median full-session "
           "time among plans requiring no build. The two per-round controls take the lowest cumulative "
           "external time at each prefix within the round, without switching plans inside that prefix. "
           "The second permits priced preparation, excluding the target. These are optimistic retrospective "
           "comparisons. The CSV also gives each fixed alternative, including other prepared plans.")
    for tag in dict.fromkeys(r["series"] for r in outcomes):
        yield "## "+tag
        rows=[]
        for r in outcomes:
            if r["series"]!=tag:
                continue
            rival=r["rival"]
            if rival not in ("skarve",r["best_direct"],"best-per-round","best-paid-per-round",
                             "skarve-cog","skarve-skv"):
                continue
            rows.append([r["case"],r["cpus"],r["target"],rival,r["horizon"],r["first"] or DASH,
                         r["sustained"] or DASH,number(r["ratio"],3),interval(r["pointwise"]),
                         f"{r['cheaper']}/{r['n']}"])
        yield table(["Case","CPUs","Target","Rival","Calls","First","Sustained","Last","Interval",
                     "Cheaper at end"],rows)


def clock_table(records):
    yield "# Does including startup change which reader was faster?"
    yield ("Each line reuses 13 measured calls per side. The query opens both inputs and returns "
           "the numeric result. The process clock starts before the worker launches and ends after "
           "it exits. It includes imports, conversion for transport and communication with the parent. "
           "The ordinary fresh-process study uses the process clock. The HTTP and S3 studies use "
           "the query clock. Building indexes, building Zarr stores and uploading files are separate.")
    yield ("Times are median milliseconds for target / rival. Ratios divide rival by target within "
           "each round. Above 1 favors the target. Brackets give pointwise 95% intervals. "
           "A change means that the two median ratios fall on opposite sides of one. It need not "
           "be statistically clear. These are exploratory readings of existing trials. "
           "The [machine-readable table](../data/export/clocks.csv) includes per-setting status, "
           "paired savings and time outside the query. The [live S3 calls](../data/export/live_calls.csv.gz) "
           "include the actual five returned values and the warm-ups.")
    grouped = defaultdict(list)
    for r in records:
        grouped[r["series"]].append(r)
    for name,group in grouped.items():
        yield f"## {name}"
        details = []
        for r in group:
            row = [r["case"],r["cpus"],r["target"],r["rival"]]
            for clock in ("query","process"):
                if r["eligible"]:
                    row.extend([number(r[clock+"_target_ms"])+" / "+number(r[clock+"_rival_ms"]),
                                number(r[clock+"_ratio"],3)+" "+interval(r[clock+"_pointwise"])])
                else:
                    row.extend([r["target_status"]+" / "+r["rival_status"],DASH])
            details.append(row+["Yes" if r.get("opposite_directions") else "No" if r["eligible"] else DASH])
        yield table(["Case","CPUs","Target","Rival","Query ms","Ratio","Process ms","Ratio","Changed?"],details)


def render(data):
    import public_index
    result = {"tables/PRIMARY.md":page(registered(data)),"LOSSES.md":page(losses(data,list(external(data))))}
    workers=public_index.workers(data)
    if workers:
        result["tables/WORKERS.md"]=page(public_index.section(workers))
        if not data["pending"]:
            import verification
            import band_review
            result["tables/VALIDATION.md"]=verification.output(verification.load(data))
            result["tables/BANDS.md"]=page(band_review.section(data))
    result["METHODS.md"] = page(methods(data))
    result["tables/FORMATS.md"] = page(formats(data))
    from paired_clocks import compare
    _, comparisons = compare(data)
    if comparisons:
        result["tables/CLOCKS.md"] = page(clock_table(comparisons))
    from session_review import recorded_prefixes
    outcomes=[r for r in recorded_prefixes(data) if r["calls"]==r["horizon"]]
    if outcomes:
        result["tables/SESSIONS.md"] = page(session_table(outcomes))
    studies = {s["study"] for s in data["series"]}-{"primary","confirm"}
    assigned = [k for _,tags in SECTIONS.values() for k in tags]
    must(len(set(assigned))==len(assigned) and studies<=set(assigned),
         f"Unclaimed or duplicated study {studies-set(assigned)}")
    for filename,(title,tags) in SECTIONS.items():
        reports = [s for tag in tags for s in data["series"] if s["study"]==tag]
        if reports:
            result["tables/"+filename+".md"] = page(section(title,reports))
    return result


def write(data, destination):
    destination = Path(destination)
    if data["pending"]:
        must(not destination.resolve().is_relative_to(ROOT.parent.parent),"Do not publish partial tables")
    result = render(data)
    for name,body in result.items():
        path = destination/name
        path.parent.mkdir(parents=True,exist_ok=True)
        if data["pending"]:
            body = "**Development copy with missing experiments**\n\n"+body
        path.write_text(body,encoding="utf-8")
    return len(result)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--development",type=Path,help="Local test directory outside the checkout")
    args = p.parse_args()
    data = gather(args.development is not None)
    print("Tables written",write(data,args.development or ROOT))
