"""Produce readable and auditable tables directly from the validated observations."""
import csv

from revision import PREV,HERE,SHA
from gates import must,read_json
from select_retest import key

CURRENT = SHA[:7]
EARLIER = "../" * len(HERE.relative_to(PREV).parts)
ORG = "https://github.com/FlorentCf/skarve"
BANDS = {"last":"Last","first":"First","spread":"Spread","all":"All"}
CASES = {"brussels_20_stores":"Brussels stores","brussels_20_three":"Brussels 3 km",
         "brussels_20_thirty":"Brussels 30 km","byte":"Byte","smooth":"Smooth","noise":"Noise",
         "weather":"Weather","landsat":"Landsat","stack":"20-band stack"}
PATHS = {"direct":"Direct","default":"SKV"}


def pct(v):
    return f"{v:+.2f}%".replace("-","−")


def interval(row):
    return pct(100*(1/row["upper"]-1))+" to "+pct(100*(1/row["lower"]-1))


def run(number):
    return f"[{number}]({ORG}/actions/runs/{number})"


def label(row,method=True):
    about = f'{CASES[row["case"]]} · {BANDS[row["shape"]]} · {row["cpus"]}c'
    return about+" · "+PATHS[row["method"]] if method else about


def table(title,rows):
    return ["| "+" | ".join(title)+" |","|"+"|".join("---" for _ in title)+"|",
            *["| "+" | ".join(str(f) for f in row)+" |" for row in rows]]


def finish(lines):
    return "\n".join(lines).rstrip()+"\n"


def setting(row):
    return (row["case"],row["shape"],int(row["cpus"]),row["method"],row["reference"])


def old_ledger():
    with (PREV/"ledger.csv").open(newline="") as src:
        return {setting(row):row for row in csv.DictReader(src)}


def targets_report(state):
    old = old_ledger()
    prior = {key(r):r for r in read_json(PREV/"summary.json")["primary"]["rows"]}
    stores,tests = state["primary"],state["targets"]
    main = stores["rows"][:1]+tests["rows"]
    lines = ["# Nine performance targets and five Brussels controls","",
             "[Verdict](README.md) · [Loss ledger](LOSSES.md) · [All timings](LAYOUTS.md) · [Rule](FOLLOWUP.md)","",
             "Each column compares its own candidate with `c49fa75` on the same worker. Lower is faster. "
             "The latest estimate combines 63 launch ratios. Its interval and each worker median must exclude a 5% slowdown. "
             "An open margin means the test did not establish that assurance.","",
             f'**{sum(r["cleared"] for r in main)} of 9 targets cleared.** '
             f'The original four Brussels checks cleared in {stores["cleared"]} cases. '
             "Brussels last on one CPU appears in both counts.",""]
    def prior_change(r):
        if key(r) in prior:
            return pct(prior[key(r)]["change_pct"])
        source = old[key(r)]
        must(source["regression"]=="True","Wrong archived target")
        if source["main_result"]=="loss":
            return pct(float(source["main_change_pct"]))
        return " / ".join(pct(float(source[k+"_change_pct"])) for k in ("a","b"))
    def first(rows):
        return table(["Query","516d5cc",CURRENT,"Simultaneous limits","Over +5%","Margin"],
             [[label(r),prior_change(r),pct(r["change_pct"]),interval(r),str(r["over"])+"/63",
               "Pass" if r["cleared"] else "Open"] for r in rows])
    lines += first(main)
    lines += ["","The two earlier estimates for byte spread are the two additional Direct workers. "
              "Both corresponding jobs are kept for every new small-grid test. "
              f"[Archived medians]({EARLIER}LOSSES.md) · [Archived store jobs]({EARLIER}LAYOUTS.md)","",
              "## Five other Brussels settings","",
              "Keep three 4-CPU queries that had recovered on the previous build. All bands at each CPU count are controls.",""]
    lines += first(stores["rows"][1:])
    lines += ["","## Each worker separately","",
              "Times are medians of the 21 process medians in milliseconds. "
              "The paired change uses nine matched ratios per launch and then the median across launches. "
              "Dividing the two time columns may produce a different number. "
              "Limits below use the same family size as the corresponding primary test. "
              "The release rule uses each worker’s median and the combined interval.",""]
    lines += table(["Query","Worker",CURRENT+" ms","c49fa75 ms","Paired change","Limits","Over +5%"],
          [[label(r),run(w["run"]),f'{w["current_ms"]:.6f}',f'{w["reference_ms"]:.6f}',
            pct(w["change_pct"]),interval(w),str(w["over"])+"/21"]
           for r in main+stores["rows"][1:] for w in r["workers"]])
    lines += ["","[Brussels CSV](stores.csv) · [Earlier losses CSV](margins.csv) · [Main launches](launches.csv) · "
              "[Other store launches](extra-launches.csv) · [Direct launches](direct-launches.csv) · [Default SKV launches](grid-launches.csv)"]
    return finish(lines)


def runs_report(state,jobs):
    ci=state["release"]
    lines=["# Public evidence for 8a91b07","",
           "[Handoff]("+ORG+"/pull/20#issuecomment-8226682483) · [Commit]("+ORG+"/commit/"+SHA+") · "
           "[Platform jobs](handoff.json) · [Attempts](ci-attempts.json) · [Distribution steps](build-steps.json) · "
           "[Artifact records](artifacts.json) · [Checksums and dates](runs.json)","",
           f"All 4 CI jobs in {run(52780891060)} and all 13 distribution jobs in {run(52780895469)} passed. "
           f"The first macOS ARM job received no runner and ran zero steps. The second attempt completed. "
           f'The review verified {ci["distribution"]["records"]} artifact records across seven platforms using SHA, names, sizes and digests. '
           "It did not inspect the binary archive contents. The source audit found zero issues across "
           f'{state["audit"]["locations"]:,} locations.',"",
           f'The {len(jobs)} independent measurements and their read-only artifact reviews used the existing public Ubuntu workflow. '
           "Study links point to complete preserved results. A job success alone cannot establish answer agreement or speed.","",
           f'All candidate jobs loaded `libraster_engine.so` with SHA-256 `{state["library"]}`.',""]
    lines+=table(["Study","Measurement","Review","Driver","Reader","CPU"],
         [[f'[{r["study"]}]({r["folder"]})',run(r["source"]),run(r["review"]),
           f'[{r["driver"][:7]}]({ORG}/commit/{r["driver"]})',f'[{r["reader"][:7]}]({ORG}/commit/{r["reader"]})',
           r["cpu"]] for r in jobs])
    lines+=["",f'{state["stability"]["runs"]} additional [single-process diagnostics](STABILITY_RESULTS.md) '
            'have independent measurement and review jobs. These are separate from the 33 studies above.',"",
            "[Decision](README.md) · [Reproduce](METHODS.md) · [Review all receipts](receipts.py)"]
    return finish(lines)


def measures(rows,initial=False):
    a,b = ("default_ms","reference_ms") if initial else ("current_ms","reference_ms")
    return table(["Query","Opponent","Worker",CURRENT+" ms","Opponent ms","Paired change","Limits","Result"],
        [[label(row),row["reference"],run(row["run"]),f'{row[a]:.6f}',f'{row[b]:.6f}',
          pct(row["change_pct"]),interval(row),row["result"].replace("inconclusive","uncertain")]
         for row in rows]) if rows else ["None."]


def losses_report(state,index,signals,sup,fixed):
    totals = state["losses"]
    extra = [r for k in ("direct","grid") for r in sup[k][0]]
    lookup = {key(r):r for r in index}
    old = old_ledger()
    def is_loss(r): return r["result"]=="loss"
    lines = ["# Every slower comparison","",
             "[Decision](README.md) · [Nine targets](TARGETS.md) · [432 comparisons](ledger.csv) · "
             "[All main repeats](signals.csv) · [New Direct checks](direct-repeats.csv) · [New SKV checks](grid-repeats.csv)","",
             f'**{totals["regressions"]} confirmed regressions against `c49fa75`** '
             f'({totals["direct"]} Direct, {totals["skv"]} SKV). '
             f'The candidate also lost {totals["matching"]} comparisons to the same resolved recipe and '
             f'{totals["alternative"]} to a different recipe on its own binary. '
             "A setting counts once, even if it lost on three machines.","",
             "The main repeat adjusts over "+str(len(signals))+" comparisons. A and B adjust over 24 per worker. "
             "A main repeat loss or two extra workers confirming a loss counts. The nine targeted margin checks "
             "also require positive evidence excluding a 5% slowdown. A failure to exclude it is separate from a loss. "
             "In this report `rc-skv` and `rc-direct` mean the approved Skarve build. Other opponent names are "
             "storage choices on the candidate. A positive change means more elapsed time.",""]
    check_count=state["stability"]["runs"]
    lines+=["## Initial comparisons with a separate release rule","",
            "The original rules also check the first 61 pairs against the matching explicit layout and the "
            "one-byte default against the earlier build. A failure here can hold the release without adding "
            "a confirmed regression to the repeat ledger. "
            + ("[Additional workers](STABILITY_RESULTS.md) measure how consistently this occurs." if check_count
               else "All these initial checks passed. [Previous failure retested](STABILITY_RESULTS.md)."),""]
    initial_gate = [r for r in signals if lookup[key(r)]["first_blocks"]]
    lines+=table(["Query","Opponent","Initial change","Repeat change","Repeat decision"],
             [[label(r),r["reference"],pct(r["initial_change"]),pct(r["change_pct"]),r["result"]]
              for r in initial_gate])+[""] if initial_gate else []
    for tag,title in [("baseline","Regressions against the approved version"),
                      ("matching","Losses to the same recipe or explicit auto"),
                      ("alternative","Losses to another layout on this build")]:
        group=[r for r in signals+extra if is_loss(r) and lookup[key(r)]["category"]==tag
               and lookup[key(r)]["confirmed_by"]]
        group.sort(key=lambda r:(label(r),r["reference"],r["run"]))
        lines+=["## "+title,""]+measures(group)+[""]
    warnings=[r for r in extra if is_loss(r) and not lookup[key(r)]["confirmed_by"]]
    lines+=["## Losses seen on only one additional worker",""]+measures(warnings)+[""]
    over=[r for r in signals+extra if r["change_pct"]>5 and not is_loss(r)]
    lines+=["## Repeat medians over +5% without a supported loss on that worker","",
            "A different worker can still confirm a loss. The ledger records the combined classification.",""]
    lines+=measures(sorted(over,key=lambda r:-r["change_pct"]))+[""]
    lines+=["## First-pass signals and repeat decisions","",
            "Every first-pass median over +5% received a fresh main comparison. All timing samples remain in the archive.",""]
    initial = sorted((r for r in signals if r["initial_change"]>5),key=lambda r:-r["initial_change"])
    lines+=table(["Query","Opponent",CURRENT+" ms","Opponent ms","Initial","Initial result","Repeat","Repeat result","Confirmed by"],
            [[label(r),r["reference"],f'{r["initial_ms"]:.6f}',f'{r["initial_reference_ms"]:.6f}',
              pct(r["initial_change"]),r["initial_result"],pct(r["change_pct"]),r["result"],
              lookup[key(r)]["confirmed_by"] or "—"] for r in initial]) if initial else ["None."]
    lines+=["","## Forcing both builds to 256 pixels","",
            "The [72 exploratory comparisons](edge256.csv) keep the previous edge even where the new default "
            "chooses 128. They reuse the initial rounds, so the results stay separate from the 432 comparisons "
            "and all repeat decisions. Every fixed-edge median over +5% is below. The last column shows how the "
            "actual default did on the same initial worker.",""]
    def default(t):
        k = t["case"],t["shape"],t["cpus"],"default","rc-skv"
        return pct(lookup[k]["initial_change"])
    lines+=table(["Query","Chosen","Worker","Fixed ms","c49fa75 ms","Change","Limits","Result","Default change"],
            [[label(t,False),t["chosen"],run(t["run"]),f'{t["fixed_ms"]:.6f}',f'{t["reference_ms"]:.6f}',
              pct(t["change_pct"]),interval(t),t["result"],default(t)] for t in fixed if t["slower_5"]])
    lines+=["","## Previously slower settings","",
            "All eight losses on the prior candidate have three fresh measurements. [Combined margins](TARGETS.md)",""]
    lines+=measures([r for r in signals+extra if old[key(r)]["regression"]=="True"])
    return finish(lines)


def layout_report(state,builds,signals):
    top,fresh = state["layouts"],state["fresh"]
    lines = ["# Release comparisons on all nine stacks","",
             "[Decision](README.md) · [Targeted checks](TARGETS.md) · [Slowdowns](LOSSES.md) · "
             "[All first-pass readers](readers.csv) · [Fresh launches](launches.csv) · [Recipes](builds.csv)","",
             f'The initial screen checked {top["queries"]:,} queries over {top["fields"]:,} output fields. '
             f'It retained {top["conversions"]} SKV builds. Each setting has 61 measured rounds after warm-up. '
             f'The main repeat covers {len(signals)} comparisons, including every initial median over 5% slower. '
             'Reported times are separate medians in milliseconds. Each change uses matched ratios from one worker. '
             'Negative means faster. Columns headed `rc-skv` and `rc-direct` use the approved `c49fa75` on that worker.',"",
             "## Same method on the approved version",""]
    lines+=table(["Candidate path","Wins","Equivalent","Uncertain","Losses","5% slowdown excluded","Median change across settings"],
           [[label_,*[fresh[k]["result"].get(n,0) for n in ("win","equivalent","inconclusive","loss")],
             str(fresh[k]["excludes_5"])+"/72",pct(fresh[k]["median_change"])]
            for k,label_ in (("rc-direct","Direct"),("rc-skv","Automatic SKV"))])
    lines+=["","## Physical layouts","",
            "Build medians use all three conversions. Timings below use existing files. "
            "The 72 comparisons at a fixed 256-pixel edge are [separate diagnostics](edge256.csv). "
            "All forced choices, actual digests and sizes are in [builds.csv](builds.csv).",""]
    lookup = {(r["source"],r["cpus"],r["method"]):r for r in builds}
    pairs = [(r,lookup[r["source"],r["cpus"],"rc-skv"]) for r in builds if r["method"]=="default"]
    lines+=table(["File","Dimensions","Bands","CPU","Auto",CURRENT+" bytes","c49fa75 bytes",CURRENT+" build ms","c49fa75 build ms"],
          [[a["source"],str(a["width"])+" × "+str(a["height"]),a["bands"],a["cpus"],a["explicit"],
            a["file_bytes"],b["file_bytes"],f'{a["build_ms"]:.3f}',f'{b["build_ms"]:.3f}'] for a,b in pairs])
    for panel,title in (("belgium","Brussels"),("known","Landsat, weather and stack"),("unseen","Byte, smooth and noise")):
        lines+=["","## "+title,""]
        for method,path in (("default","Default SKV"),("direct","Direct TIFF")):
            group=[r for r in signals if r["panel"]==panel and r["method"]==method and r["previous"]]
            must(len(group)==24,"Missing panel repeat")
            lines+=["### "+path,""]+measures(group)+[""]
    lines+=["## Other storage comparisons","","[All 360 SKV comparisons](layouts.csv) · [Direct](direct.csv) · "
            "[Main repeats](signals.csv) · [Resolved recipe comparisons](ledger.csv)",""]
    lines+=measures([r for r in signals if not r["previous"]])
    return finish(lines)


def diagnostics_report(state,signals,sup,costs):
    index = {(r["run"],*key(r)):r for r in costs}
    lines = ["# Direct reads and small-grid SKV","",
             f"[Decision](README.md) · [Earlier worker medians]({EARLIER}DIRECT_RESULTS.md) · [Eight former regressions](TARGETS.md) · "
             "[All counters](counters.csv) · [Unabridged main repeats](signals.csv)","",
             "The main repeat, A and B all measured the same 24 settings on each path. The extra workers are "
             "independent allocations for Direct and SKV. Each set of 24 has its own simultaneous intervals. "
             "Read bytes are the process’s logical reads, including hits. The counters alone cannot identify a disk "
             "bottleneck or establish the number of tile decodes. CPU time is total process time across workers.","",
             "## Did the extra 31.79% of logical reads persist?","",
             "On the earlier build the main repeat read 10,186,345 vs 7,729,468 bytes for each of three "
             "four-CPU pixel-interleaved LZW queries. The corresponding observations follow.",""]
    path = [(r,index[(r["run"],*key(r))]) for r in signals+sup["direct"][0]
            if r["method"]=="direct" and r["case"]=="noise" and r["cpus"]==4 and r["shape"]!="last"]
    must(len(path)==9,"Missing Direct counter")
    lines+=table(["Noise query","Worker",CURRENT+" bytes","c49fa75 bytes","Read change","Time change"],
        [[BANDS[r["shape"]],run(r["run"]),int(t["current_logical_read"]),int(t["reference_logical_read"]),
          pct((t["current_logical_read"]/t["reference_logical_read"]-1)*100),pct(r["change_pct"])] for r,t in path])
    for method,group in (("direct","direct"),("default","grid")):
        title = "Direct TIFF" if method=="direct" else "Automatic SKV"
        matrix = [r for r in signals if r["panel"]=="unseen" and r["method"]==method and r["previous"]]
        matrix.extend(sup[group][0])
        matrix.sort(key=lambda r:(label(r),r["run"]))
        must(len(matrix)==72,"Incomplete grid")
        lines+=["","## "+title,""]
        rows=[]
        for r in matrix:
            t = index[(r["run"],*key(r))]
            must((r["current_ms"],r["reference_ms"])==(t["current_ms"],t["reference_ms"]),"Counter mismatch")
            rows.append([label(r,False),run(r["run"]),f'{r["current_ms"]:.6f}',f'{r["reference_ms"]:.6f}',
                         pct(r["change_pct"]),interval(r),r["result"],
                         f'{t["current_cpu_ms"]:.4f} / {t["reference_cpu_ms"]:.4f}',
                         f'{int(t["current_logical_read"])} / {int(t["reference_logical_read"])}'])
        lines+=table(["Query","Run",CURRENT+" ms","c49fa75 ms","Paired change","Limits","Result",
                      "CPU ms, new / old","Read bytes, new / old"],rows)
    return finish(lines)


def remote_report(state):
    lines = ["# HTTP receipts for both tile sizes","",
             "[Decision](README.md) · [Correctness](CHECKS.md) · [Original profiles](http.csv) · "
             f"[Both cold-open series](cold.csv) · [Corrected HTTP method]({EARLIER}../RECHECK.md)","",
             "The two loopback panels use a 512 × 512 raster with 20 bands, one COG and one SKV. "
             "Each HTTP response has 12 ms of simulated latency. Plain URLs and synthetic signed URLs are tested. "
             "Times are medians over five starts. The 256 and 128 panels ran on different machines. "
             "They check request behavior and do not provide paired tile-speed comparisons.","",
             f'All 65 historical profiles agreed with the approved version, including {state["http_overlap"]} '
             'that still read overlapping payloads. Normal queries retain a final identity check. '
             'Only use the opt-in immutable setting with objects that will never change. A fully cached answer '
             'can otherwise be stale. Changes during physical reads and HTTP 412 refusals were checked separately.',""]
    for k,label_ in (("remote","Revised default"),("fixed_remote","Explicit size")):
        t = state[k]
        lines += [f'## {label_} · {t["edge"]} pixels',"",f'Run {run(t["source"])}. '
                  'The tables separate opening with no header, using a saved header and using it with the immutable option.',""]
        lines += table(["Source","File bytes","Header bytes","Charged bytes","Invalid cases","Mutations","HTTP 412 cases","Transactions"],
             [[kind,r["file_bytes"],r["header_bytes"],r["cache_charge"],r["rejected_cases"],
               r["mutation_cases"],r["mutation_412"],r["explicit"]] for kind,r in t["formats"].items()])
        lines += [""]+table(["Source","URL","Policy","Open","Payload GETs","Final probe","Repeat","Open ms","Query ms","Combined ms"],
          [[r["kind"],"Signed" if r["signed"] else "Plain",r["mode"],r["open_requests"],r["payload_gets"],
            r["verification"],r["repeat_requests"],r["open_ms"],r["query_ms"],r["total_ms"]] for r in t["cold"]])+[""]
    return finish(lines)


def admin_report(state):
    t = state["admin"]
    labels = {"direct":"Direct","auto":"Existing SKV","plan":"Construction and four calls"}
    cols = ["Path",CURRENT+" ms","c49fa75 ms","Change","Simultaneous limits","5% check"]
    lines = ["# Rwanda admin · one CPU","",
             f'[Decision](README.md) · [All pairs](pairs.csv) · {run(t["source"])}',"",
             f'The worker checked {t["fields"]:,} fields in {t["slots"]} trials. Each path used one warm-up and '
             '61 measured pairs on 416 areas. The construction clock includes setup and four calls. '
             'The first row for each method in the CSV is its unscored warm-up. Negative means faster.',""]
    lines+=table(cols,[[labels.get(k,k),f'{r["candidate_ms"]:.6f}',f'{r["previous_ms"]:.6f}',
                         pct(r["change_percent"]),pct(r["change_lower"])+" to "+pct(r["change_upper"]),
                         "Pass" if r["excludes_over_5"] else "Open"] for k,r in t["results"].items()])
    out = t["conversions"]
    lines += ["",f'The six single-band SKV conversions retained {out["actual"]["chunk_edge"]}-pixel chunks '
              f'and {out["bytes"]:,} bytes each. '
              f'{sum(r["identical"] for r in t["results"].values())} of 186 paired answer digests matched, including warm-ups.',
              "", "Build and retained-plan details are in [the machine-readable summary](summary.json)."]
    return finish(lines)


def reports(record,jobs,index,costs,builds,signals,sup,fixed):
    return {"TARGETS":targets_report(record),"RUNS":runs_report(record,jobs),
            "LOSSES":losses_report(record,index,signals,sup,fixed),"LAYOUTS":layout_report(record,builds,signals),
            "DIRECT_RESULTS":diagnostics_report(record,signals,sup,costs),"REMOTE":remote_report(record),
            "ADMIN":admin_report(record)}
