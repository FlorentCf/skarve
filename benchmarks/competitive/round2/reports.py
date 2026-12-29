"""Generate review tables directly from the validated decisions and observations."""
from collections import Counter
from itertools import product

import records as rec
import measurements as m
from evidence import must
from tables import grid, number as num, tabulate, counts

NAMES={"skarve":"Direct","skarve-skv":"SKV","plan":"Plan","auto":"SKV",
       "direct":"Direct","plan-skv":"Plan on SKV","plan-disk":"Disk plan + ID check",
       "native-disk":"Native disk plan","terrio-reducer":"Terrio.ZonalReducer",
       "extractrs-ram":"extractrs RAM","geohalo-ram":"GeoHalo RAM",
       "rc-direct":"3071aa4 Direct","rc-skv":"3071aa4 SKV",
       "gdal-raster":"GDAL raster","gdal-feature":"GDAL feature"}
LIMITS=("win","loss","equivalent","inconclusive","excluded")
ACTION="https://github.com/FlorentCf/skarve/actions/runs/"


def name(x):
    return NAMES.get(x,x)


def md(parts):
    return "\n\n".join(parts)+"\n"


def interval(bounds):
    return "–".join(num(t,5) for t in bounds) if bounds else "—"


def link(run):
    return f"[{run}]({ACTION}{run})"


def table(rows,*,formal=True):
    if not rows:
        return "None."
    header=["Case","CPUs","Path","Rival","Clock","Calls","Path ms","Rival ms","Ratio",
            "Simultaneous limits" if formal else "Pointwise limits","Rounds","Decision" if formal else "Direction"]
    values=[]
    for r in rows:
        values.append([r["case"],r["cpus"],name(r["target"]),name(r["rival"]),r["clock"],
                       r.get("horizon") or "—",num(r.get("target_ms"),6),num(r.get("rival_ms"),6),
                       num(r.get("ratio"),7),interval(r.get("simultaneous" if formal else "pointwise")),
                       r["n"],r["verdict"] if formal else r.get("pointwise_direction","excluded")])
    return grid(header,values,text=(0,2,3,4,9,11))


def registered(result,diff):
    primary=result["primary"]
    decisions=primary["decisions"]
    rows=[r for r in decisions if r["kind"]=="external"]
    internal=[r for r in decisions if r["kind"]=="internal"]
    groups=primary["blocks"]
    note=("The confirmation rule selected "+", ".join(sorted(groups))+" at four CPUs. "
          f"{sum(r['stage']=='confirmation' for r in decisions)} decisions use the 31-round stage."
          if groups else "No pair triggered confirmation. All eligible pairs use the 21-round stage.")
    note+=f" Established decisions conflicted across stages in {sum(r['conflict'] for r in decisions)} cases."
    parts=["# Registered Direct and SKV on 23155a0",
           "[Selected decisions](export/registered-decisions.csv) · [Both stages](export/registered-stages.csv) · "
           "[Claims](export/registered-claims.csv) · [Settings](export/registered-cells.csv) · "
           "[Conversion](export/registered-costs.csv) · [Raw clocks](public/family) · [Methods](METHODS.md)",
           "Each comparison uses two readers in the same round. The paired ratio is rival time divided by "
           "Skarve time. Times in ms are separate medians. A ratio above one favors Skarve. The final column "
           "counts ratios below 20/21 and can overlap uncertain results. All 306 slots count toward the "
           "simultaneous limits, including failures and 18 internal comparisons.",
           "## External decisions",tabulate(rows,"target"),note,
           "The registered API clock includes opening the sources, evaluating the statistics and normalizing "
           "the table. SKV reads a previously converted raster. The build bill appears below. The check mark "
           "requires a supported win against every eligible setting at that budget."]
    claims=[]
    for c in primary["claims"]:
        data=[r for r in rows if (r["case"],r["cpus"],r["target"])==(c["case"],c["cpus"],c["target"])]
        good=[r for r in data if r["n"]]
        nearest=min(good,key=lambda r:r["ratio"])
        claims.append([c["case"],c["cpus"],name(c["target"]),
                       f"{c['counts'].get('win',0)}/{c['eligible']}"+(" ✓" if c["all_eligible"] else ""),
                       c["counts"].get("loss",0),c["counts"].get("inconclusive",0),name(nearest["rival"]),
                       num(nearest["ratio"],5),", ".join(name(r["rival"]) for r in data if r["loss_over_5"]) or "—"])
    parts.extend([grid(["Workload","CPUs","Target","Wins","Losses","Uncertain","Smallest ratio vs",
                        "Ratio","Rivals over 5% faster"],claims,text=(0,2,6,8)),
                  "## All eligible external results short of a supported win",
                  table([r for r in rows if r["n"] and r["verdict"]!="win"]),
                  "## By registered reader",tabulate(rows,"rival"),
                  "## Exclusions",
                  "The [setting list](export/exclusions.csv) records the first failure or definition mismatch. "
                  "The original terra reader uses ellipsoidal area on these geographic grids. Its definition "
                  "is outside the planar target. The cogzilla reader refused Landsat’s 1,060 source blocks "
                  "on both budgets. Each setting consumes one slot per target. See the [original rulings](../DECISIONS.md).",
                  "## Internal SKV versus Direct",
                  "Both readers use 23155a0. These comparisons price a query on an existing SKV against a "
                  "fresh TIFF call. The control also consumes a slot in the registered family.",
                  tabulate(internal,"target"),table(internal)])
    other=[dict(r,clock=r["stage"],horizon=1) for r in primary["stages"] if not r["selected"] and r["loss_over_5"]]
    if other:
        parts.extend(["## Over 5% in an unselected stage",
                      "These observations stay separate from the selected decisions. The clock column names the stage.",
                      table(other)])
    costs=[]
    for case,cpu in product(m.d.PRIMARY,(1,4)):
        subset=[r for r in primary["costs"] if r["stage"]=="primary" and r["case"]==case and r["cpus"]==cpu]
        own,=[r for r in subset if r["alternative"]=="skarve"]
        rival,=[r for r in subset if r["alternative"]!="skarve"]
        alternatives=[r for r in primary["cells"] if r["stage"]=="primary" and r["case"]==case
                      and r["cpus"]==cpu and r["eligible"] and r["engine"] in m.d.STANDARD+("terra",)]
        must(own["observed_n"]==rival["observed_n"]==21 and own["build_ms"]==rival["build_ms"] and
             own["indexed_ms"]==rival["indexed_ms"] and min(r["ms"] for r in alternatives)==rival["direct_ms"],
             "Mismatched conversion baseline")
        costs.append([case,cpu,num(own["build_ms"]),num(own["indexed_ms"]),num(own["direct_ms"]),
                      own["first"],own["first_observed"],rival["alternative"],num(rival["direct_ms"]),
                      rival["first"],rival["first_observed"]])
    parts.extend(["## SKV conversion and first cheaper request",
                  "One median build fee plus repeated queries competes with repeated fresh calls. Model "
                  "uses marginal medians. Seen uses accumulated savings in the 21 original matched rounds. "
                  "A dash means no crossing on that measure. A first crossing can reverse. The lowest median "
                  "among eligible external readers is a descriptive choice. The three build samples and "
                  "sensitivity to their spread are in the [cost file](export/registered-costs.csv).",
                  grid(["Case","CPUs","Build ms","SKV ms","Direct ms","Model vs Direct","Seen vs Direct",
                        "Rival","Rival ms","Model vs rival","Seen vs rival"],costs,text=(0,7)),
                  "## Changes from d4207ab",movement([r for r in diff if r["scope"]=="registered"])])
    return md(parts)


def movement(diff):
    lines=["These are independent decisions from separate runs. Each ratio comes from matched rounds "
           "within its own job. Only the [Rwanda diagnostic](ADMIN.md) pairs both experimental builds on "
           "one worker. The [transition file](export/changes.csv) includes unchanged decisions."]
    changed=[[r["panel"],r["case"],r["cpus"],name(r["target"]),name(r["rival"]),
              r["previous_verdict"],num(r["previous_ratio"],6),r["verdict"],num(r["ratio"],6)]
             for r in diff if r["changed"]]
    lines.append(grid(["Panel","Case","CPUs","Target","Rival","d4207ab","Ratio","23155a0","Ratio"],
                      changed,text=(0,1,3,4,5,7)) if changed else "No decision changed.")
    return "\n\n".join(lines)


def specialist(result,diff):
    rows=result["specialist"]
    parts=["# Four calls with setup included",
           "[All 54 decisions](export/specialist.csv) · [Builds and calls](REUSE.md) · "
           "[Crossings](export/crossovers.csv) · [Fixed raw data](public/next-fixed) · "
           "[Arrivals raw data](public/next-arrivals) · [Methods](METHODS.md)",
           "Each side starts with the input zones, constructs its operator, opens each raster and returns "
           "four checked tables. The Skarve target is the RAM plan applied to TIFF. The endpoint includes "
           "cleanup. Each eligible comparison has 21 measured rounds. The simultaneous limits cover the "
           "separate 54-slot family. Ratios divide rival time by plan time within each round.",
           tabulate(rows,"panel"),tabulate(rows,"rival")]
    costs={ (r["panel"],r["case"],r["cpus"],r["rival"]):r for r in result["crossovers"]
            if r["target"]=="plan" and r["clock"]=="total"}
    for panel,title in (("fixed","One source reopened four times"),("arrivals","Four different rasters in sequence")):
        data=[]
        for r in sorted([r for r in rows if r["panel"]==panel],key=lambda r:(r["case"],r["cpus"],r["rival"])):
            cross=costs.get((panel,r["case"],r["cpus"],r["rival"]),{})
            data.append([r["case"],r["cpus"],name(r["rival"]),num(r.get("target_ms"),6),
                         num(r.get("rival_ms"),6),num(r.get("ratio"),7),interval(r.get("simultaneous")),r["verdict"],
                         cross.get("observed_first"),cross.get("observed_sustained")])
        parts.extend(["## "+title,
                      "First gives the earliest cumulative call where the median paired ratio exceeds one. "
                      "Sustained requires that lead through call four. Both are descriptive.",
                      grid(["Case","CPUs","Rival","Plan ms","Rival ms","Ratio","Limits","Decision","First","Sustained"],
                           data,text=(0,2,6,7))])
    parts.extend(["## Changes from d4207ab",movement([r for r in diff if r["scope"]=="specialist"]),
                  "The [loss ledger](LOSSES.md) also covers earlier prefixes, later applications, "
                  "other Skarve paths and the separate four-layer bundle."])
    return md(parts)


def reuse(result):
    parts=["# Building, saving and reusing a plan",
           "[Specialist decisions](SPECIALISTS.md) · [Cells and memory](export/cells.csv) · "
           "[Every price](export/comparisons.csv) · [Payback](export/crossovers.csv) · "
           "[Native v2 without a sidecar](ADMIN.md)",
           "Each time below is a median in ms. The cumulative clocks include setup. The first call "
           "includes saving, validation and loading where applicable. A blank phase is unavailable or "
           "outside the method. These medians need not add. Subsequent calls reopen the raster. The last "
           "includes result assembly and cleanup. RSS in the CSV is process peak memory.",
           "The frozen disk driver also saves and checks an external ID file. Native SKZP v2 already "
           "persists these attributes. Use the independent [admin diagnostic](ADMIN.md) for a native "
           "round trip. The original SKV path assumes conversion has already been paid. All-in clocks "
           "in the comparison file charge the median of three conversions once per trajectory."]
    for group,title in (("fixed","Repeated source"),("arrivals","Sequential arrivals"),("bundle","Simultaneous bundle")):
        owner="fixed" if group=="fixed" else "arrivals"
        cells=[c for c in result["panels"][owner]["cells"] if c["panel"]==group]
        parts.append("## "+title)
        if group=="bundle":
            parts.append("All four rasters are available together. Only the complete request is priced.")
        for k in sorted({c["case"] for c in cells}):
            data=[]
            for c in sorted([a for a in cells if a["case"]==k],key=lambda a:(a["cpus"],a["engine"])):
                total=c.get("medians_ms",[])
                size=(c.get("file_bytes") or 0)+(c.get("side_bytes") or 0)
                data.append([c["cpus"],name(c["engine"]),*[num(c.get(b)) for b in m.audit.COSTS],
                             *([num(q) for q in total[:-1]] if total or group=="bundle" else [None]*3),
                             num(c.get("ms")),size or None,c.get("retained_bytes")])
            parts.extend(["### "+k+" · "+group,
                          grid(["CPUs","Engine","Build","Save","Check","Load",
                                *([] if group=="bundle" else ["Call 1","Through 2","Through 3"]),
                                "Total","File B","Plan B"],data,text=(1,))])
    return md(parts)


def admin_report(result,admin):
    pairs=admin["comparisons"]
    one=[r for r in m.decisions(result) if r["case"]=="admin" and r["cpus"]==1 and r["kind"]=="external"]
    parts=["# Rwanda admin · one CPU",
           "[Registered](REGISTERED.md) · [Four calls](SPECIALISTS.md) · [Supplement design](ADMIN_PLAN.md) · "
           "[Clocks](export/admin-cells.csv) · [Pairs](export/admin-pairs.csv) · "
           "[Conversions](export/admin-builds.csv) · [Raw records](public/round-admin)",
           "This case uses the registered 416 Rwanda reporting areas with 136,704 vertices on the "
           "population grid. The handoff describes a separate local fixture. Every ratio below uses "
           "matched calls within one job. Values above one favor 23155a0.",
           "## Release comparison panels",
           "Direct and SKV appear under the registered rule. The plan has its own setup-paid family. "
           "The two families use separate jobs and separate simultaneous limits.",
           table(one),
           "## Direct version comparisons on the same worker",
           "This diagnostic pairs 23155a0 with d4207ab in the same shuffled rounds. The raw "
           "`rc-*` labels here alone denote d4207ab. The export relabels them `prior-*`. "
           "Each process mapped the designated library. There are 13 measured single requests "
           "and 21 four-call trajectories per eligible method and budget. One warm-up precedes "
           "each block. Pointwise limits are descriptive. No decision above uses these observations.",
           "Conversion is separate in query rows. Build compares the initial plan construction phases. "
           "Reuse compares each trajectory’s median increment over calls two through four, including "
           "cleanup in the last. The total or query clock for the plan always charges construction."]
    rows=[r for r in pairs if r["same_method"] and (r["horizon"] in (0,1 if r["panel"]=="primary" else 4)
          or r["n"]==0)]
    parts.append(table(sorted(rows,key=lambda r:(r["cpus"],r["panel"]!="primary",r["target"],r["clock"])),formal=False))
    parts.extend(["## Setup and native persistence",
                  "Native disk includes preparation, save, close, load and all four applications. Ordered "
                  "zone IDs come from the v2 file. No external ID check or sidecar is used. Each application "
                  "reopens TIFF. File length and SHA-256 are read outside the clock. The earlier "
                  "[Node finding](IDENTITY.md) applies to wide integer keys. This panel uses the original "
                  "reporting-area IDs. Phase values are separate medians in ms."])
    details=[]
    for c in sorted(admin["cells"],key=lambda r:(r["cpus"],r["engine"])):
        if c["panel"]!="fixed":
            continue
        t=c.get("medians_ms",[None]*4)
        details.append([c["cpus"],name(c["engine"]),num(c.get("build_ms")),num(c.get("serialize_ms")),
                        num(c.get("load_ms")),num(t[0]),num(c.get("later_ms")),num(c.get("ms")),
                        c.get("retained_bytes"),c.get("file_bytes")])
    parts.append(grid(["CPUs","Reader","Build","Save","Load","First","Later","Total","Plan B","File B"],
                      details,text=(1,)))
    parts.extend(["## Single requests on one CPU",
                  "All eligible file-to-table rivals on that worker. The original SKV is already present "
                  "for query comparisons. See the [admin CSV](export/admin-pairs.csv) for conversion-inclusive "
                  "versions, plans on both sources and both budgets.",
                  table([r for r in pairs if r["cpus"]==1 and r["panel"]=="primary" and r["kind"]=="external"
                         and r["target"] in ("direct","auto") and r["clock"]!="all-in"],formal=False),
                  "## Four requests on one CPU",
                  table([r for r in pairs if r["cpus"]==1 and r["panel"]=="fixed" and r["kind"]=="external"
                         and r["target"] in ("plan","native-disk") and r["horizon"] in (4,None)],formal=False)])
    return md(parts)


def loss_report(result,admin,losses):
    formal=[r for r in losses if r["scope"] in ("registered","specialist")]
    parts=["# All median losses above 5%",
           "[All qualifying comparisons](export/losses.csv) · [Registered stages](export/registered-stages.csv) · "
           "[Four-call details](export/comparisons.csv) · [Admin details](export/admin-pairs.csv) · "
           "[Exclusions](export/exclusions.csv)",
           "A rival qualifies where the paired median rival time divided by target time is below 20/21. "
           "This includes inconclusive signals. A formal loss needs the simultaneous upper limit below 20/21. "
           "Prefix, reuse, build, conversion-inclusive and bundle observations can overlap the same physical "
           "trials. Counts for those clocks describe different questions and cannot be summed as workloads.",
           "## Registered and specialist external losses",
           table([r for r in formal if r["kind"]=="external"]),
           "## Registered internal losses",
           table([r for r in formal if r["kind"]=="internal"]),
           "SKV versus Direct compares one query with the conversion already paid. "
           "The [registered report](REGISTERED.md) lists any additional observations on unselected stages.",
           "## Other TIFF plan signals",
           "These pointwise results cover early calls, steady reuse, arrivals and four-layer bundles. "
           "A zero horizon denotes the median of increments two through four. Increment prices one "
           "additional layer on the sequential arrivals panel. The formal four-call comparisons above "
           "are omitted from this table.",
           table([r for r in losses if r["scope"]=="pointwise" and r["kind"]=="external" and r["target"]=="plan"],
                 formal=False)]
    paid=[r for r in result["conversion"] if r["kind"]=="external"]
    count=sum(r["loss_over_5"] for r in paid)
    parts.extend(["## What if the first request pays for SKV?",
                  f"Charging conversion once puts {count} of {sum(bool(r['n']) for r in paid)} eligible "
                  "external pairs below 20/21. These are descriptive first-use prices on the 21-round "
                  "stage. They reuse the registered query observations and do not enter the formal ledger. "
                  "The [sensitivity file](export/conversion.csv) includes every rival, the separate build "
                  "samples’ range and the first request that sustains a lead through the observed horizon.",
                  "Loss signals by workload appear below. The numerator counts rivals that meet the threshold. "
                  "The worst ratio is the lowest paired ratio among eligible rivals, charging one median build fee."])
    cells=[]
    for case,cpu in product(m.d.PRIMARY,(1,4)):
        good=sorted([r for r in paid if r["n"] and r["case"]==case and r["cpus"]==cpu],key=lambda r:r["ratio"])
        fastest=good[0]
        signals=[name(r["rival"]) for r in good if r["loss_over_5"]]
        cells.append([case,cpu,f"{len(signals)}/{len(good)}",num(fastest["target_ms"],5),name(fastest["rival"]),
                      num(fastest["rival_ms"],5),num(fastest["ratio"],6),", ".join(signals) or "—"])
    parts.append(grid(["Case","CPUs","Signals","Paid SKV ms","Rival","Rival ms","Worst ratio","Faster by over 5%"],
                      cells,text=(0,4,7)))
    for scope,title in (("pointwise","Additional fixed, sequential and bundle comparisons"),
                        ("admin","Same-worker Rwanda diagnostic")):
        selected=[r for r in losses if r["scope"]==scope]
        parts.extend(["## "+title,
                      "The complete file includes controls against other Skarve paths and previous builds. "
                      "The table gives every external signal grouped by price. Each group links back to a "
                      "unique set of rows via scope, panel, target and clock in the [loss file](export/losses.csv)."])
        count=Counter((r["panel"],r["target"],r["clock"]) for r in selected if r["kind"]=="external")
        rows=[]
        for (panel,target,clock),size in sorted(count.items()):
            group=[r for r in selected if r["kind"]=="external" and
                   (r["panel"],r["target"],r["clock"])==(panel,target,clock)]
            worst=min(group,key=lambda r:r["ratio"])
            rows.append([panel,name(target),clock,size,sum(r["pointwise_direction"]=="loss" for r in group),
                         ", ".join(sorted({name(r["rival"]) for r in group})),worst["case"],worst["cpus"],
                         worst["horizon"],name(worst["rival"]),num(worst["ratio"],6)])
        if rows:
            parts.append(grid(["Panel","Target","Clock","Signals","Pointwise losses","Readers",
                               "Worst case","CPUs","Call","Rival","Ratio"],rows,text=(0,1,2,5,6,9)))
        else:
            parts.append("None.")
        parts.append("Internal signals by path or earlier object are included in the CSV. "
                     f"Other 23155a0 paths account for {sum(r['kind']=='internal' for r in selected)} rows. "
                     f"Earlier builds account for {sum(r['kind']=='previous' for r in selected)} rows.")
    four=[r for r in losses if r["scope"]=="pointwise" and r["kind"]=="external" and
          r["horizon"]==4 and r["clock"] in ("total","query") and r["target"]!="plan"]
    parts.extend(["## Four-call signals on other paths",
                  "These totals use the existing file. They cover reopening the source without a plan, "
                  "plans on SKV and the archived disk adapter. See the [loss CSV](export/losses.csv) for "
                  "each separate conversion-inclusive signal.",table(four,formal=False)])
    parts.extend(["## Single-call admin and four-call admin totals",
                  "The diagnostic uses pointwise limits and a separate worker. All-in adds one median conversion. "
                  "The totals below include any native-disk losses.",
                  table([r for r in losses if r["scope"]=="admin" and r["kind"]=="external"
                         and r["horizon"]==(1 if r["panel"]=="primary" else 4)],formal=False)])
    return md(parts)


def sources(rows):
    parts=["# Public worker and readback records",
           "[Full hashes, CPU IDs, kernel and UTC times](export/runs.csv) · [Handoff](handoff.json) · "
           "[Verification](METHODS.md)",
           "Each row links the original measurement and its separate artifact readback. The complete "
           "public JSON is retained with the receipt and the workflow metadata. All rows use "
           "the same candidate binary. The control column identifies the second engine, if any."]
    data=[]
    parts.append("The [first arrivals readback](attempts/52507549438.json) timed out at checkout "
                 "on its second worker. The completed worker saw the same source, receipt, page count "
                 "and full record digest as the successful retry. The measurement ran once.")
    for row in rows:
        tag=row["study"]
        control="d4207ab" if tag=="round-admin" else "3071aa4" if row["previous_sha256"] else None
        data.append([f"[{tag}](public/{tag})",link(row["run"]),link(row["review"]),
                     f"[`{row['driver'][:7]}`](https://github.com/FlorentCf/skarve/commit/{row['driver']})",
                     row["cpu"],control,row["start"],row["review_end"]])
    parts.append(grid(["Study","Run","Review","Driver","CPU model","Control","Start UTC","Readback UTC"],
                      data,text=tuple(range(8))))
    return md(parts)


def overview(result,admin,state,diff):
    """Keep the headline and all handoff-target numbers on the same recomputation path."""
    must(state["gate"]["verdict"]=="HOLD" and len(state["gate"]["blockers"])==2 and
         state["specialist"]["win"]==54,"Reassess findings before writing the release decision")
    rows=m.decisions(result)
    ext=[r for r in rows if r["kind"]=="external"]
    score=[]
    for label,items in (("Registered Direct",state["paths"]["skarve"]),("Registered SKV",state["paths"]["skarve-skv"]),
                        ("Registered external",state["registered"]),("SKV vs Direct",state["internal"]),
                        ("Fixed plan",state["specialist_panels"]["fixed"]),
                        ("Sequential layers",state["specialist_panels"]["arrivals"]),
                        ("Specialist total",state["specialist"])):
        score.append([label,items["eligible"],*[items[k] for k in LIMITS],items["over_5"]])
    selected=[]
    for r in ext:
        focus=r["rival"] in ("gdal-feature","gdal-raster","extractrs-ram","geohalo-ram","terrio-reducer")
        if r["case"]=="admin" and r["cpus"]==1 and focus:
            was,=[item for item in diff if m.key(item)==m.key(r)]
            selected.append([name(r["target"]),name(r["rival"]),num(r["target_ms"],6),num(r["rival_ms"],6),
                             num(r["ratio"],6),interval(r["simultaneous"]),was["previous_verdict"],r["verdict"]])
    must(len(selected)==7,"Incomplete handoff target")
    prior=[r for r in admin["comparisons"] if r["same_method"] and r["cpus"]==1]
    direct,=[r for r in prior if r["panel"]=="primary" and r["target"]=="direct"]
    plan,=[r for r in prior if r["panel"]=="fixed" and r["target"]=="plan" and r["horizon"]==4]
    disk,=[r for r in admin["cells"] if r["engine"]=="native-disk" and r["cpus"]==1]
    signals=[r for r in ext if r["loss_over_5"]]
    reuse_only=[r for r in result["comparisons"] if r["clock"]=="reuse" and r["kind"]=="external"
                and r["target"]=="plan" and r["loss_over_5"]]
    paid=state["conversion"]
    formal=state["registered"]
    sweeps=state["sweeps"]
    internal,=[r for r in rows if r["kind"]=="internal" and r["verdict"]=="loss"]
    withheld=Counter(r["rival"] for r in ext if r["verdict"]=="excluded")
    must(withheld=={"terra":36,"cogzilla":4} and not state["confirmation"],
         "Reassess exclusions and confirmation")
    must(len(reuse_only)==7 and all(r["panel"]=="fixed" for r in reuse_only),"Reassess reuse evidence")
    parts=["# Independent release decision for 23155a0",
           "**HOLD.** A horizontal step over NoData still changes a valid result. Loading a "
           "Python-written plan in Node can silently bind two features to one ID. Both failures "
           "reproduce on the frozen candidate despite [17 successful CI and distribution jobs](handoff.json). "
           "Fix both before release.",
           "[Handoff on PR #20](https://github.com/FlorentCf/skarve/pull/20#issuecomment-8176557797) · "
           "[Correctness](GATES.md) · [Registered](REGISTERED.md) · [Four calls](SPECIALISTS.md) · "
           "[Rwanda admin](ADMIN.md) · [All losses](LOSSES.md) · [Reproduce](METHODS.md)",
           "## What still fails",
           "1. **[Local support](STEP.md).** At five ULPs the masked maximum goes from 8192 to null "
           "and a rank control drops from 8192 to 7. Exact clipping confirms the same valid areas. "
           "The far step fails in 528 of 9,504 rows at 5–8 ULPs, on TIFF, SKV, RAM and disk plans and carve. "
           "Apply the rounding bound only to edges through each pixel. [Small reproducer](check_step.py)",
           "2. **[SKZP v2 identity in Node](IDENTITY.md).** Six distinct integers on disk become "
           "four keys in both records and columns. Two sums, 16 and 18, share one key. Python loads the "
           "correct integers. Preserve exact values throughout or refuse unrepresentable IDs before returning "
           "rows. [Original file reproducer](check_keys.py)",
           "The earlier standalone release check and all 7,800 padding and endpoint rows pass. "
           "The 54 byte-limit checks and the separate 132,480 multi-block orthogonal rows also pass. "
           "The [gate review](GATES.md) covers ranks, affine and partition checks, masks, partial strips, "
           "SKV layouts, remote byte overlap and band-planar requests.",
           "## Verified results",
           grid(["Panel","Eligible","Wins","Losses","Equivalent","Uncertain","Excluded","Over 5% slower"],score),
           f"Direct cleared every eligible reader on **{sweeps['skarve']}/18** workload and CPU combinations. "
           f"Existing SKV cleared **{sweeps['skarve-skv']}/18**. The registration includes "
           f"{formal['slots']} external slots plus 18 internal controls. We excluded 36 comparisons because "
           "terra uses an ellipsoidal cell fraction. Four more failed because cogzilla's Landsat request "
           "spanned 1,060 blocks against a limit of 512. No pair triggered confirmation. The four-call "
           "plan won all 54 comparisons including setup. Each family uses separate simultaneous sign limits.",
           "The last column counts median signals, including any inconclusive ones. Each ratio divides "
           "rival time by Skarve time within a matched round. Marginal times are in milliseconds. "
           "A supported win needs the entire interval above 1.05. A supported loss needs it below 20/21.",
           "## Admin · 1 CPU",
           grid(["Path","Rival","Path ms","Rival ms","Ratio","Limits","d4207ab","23155a0"],selected,text=(0,1,5,6,7)),
           f"The [separate version comparison](ADMIN.md) measured d4207ab/23155a0 at **{direct['ratio']:.3f}×** "
           f"for Direct and **{plan['ratio']:.3f}×** for the four-call plan on one worker. "
           f"Native save, close, load and four applications, including construction, took **{disk['ms']:.3f} ms**. "
           "The frozen disk adapter also charges an external ID file.",
           "## Limits to the performance claim",
           ("External median losses over 5% in the two formal families appear below.\n\n"+table(signals)
            if signals else "No eligible external median in either formal family favored a rival by more than 5%."),
           f"* The sole supported internal loss was **{internal['case']} · {internal['cpus']} CPU**. "
           f"Existing SKV took {internal['target_ms']:.6f} ms against Direct at {internal['rival_ms']:.6f} ms. "
           f"The paired Direct/SKV ratio was {internal['ratio']:.6f} "
           f"({interval(internal['simultaneous'])}).\n"
           f"* SKV conversion is separate. Charging one build to one request made SKV over 5% slower "
           f"in **{paid['over_5']} of {paid['eligible']}** eligible comparisons with external readers. "
           "See [conversion sensitivity](export/conversion.csv) and [payback](REGISTERED.md).\n"
           "* On the fixed worker, **seven** later-application medians favored a rival by over 5%. "
           "Terrio led on admin at both budgets and drive at one CPU. GeoHalo RAM and NPZ led on "
           "thirty and drive at four CPUs. These clocks isolate reuse after setup. "
           "[Costs by call](REUSE.md) · [Every price over 5%](export/losses.csv)",
           "## Evidence",
           "All 13 correctness readbacks preceded the four timing jobs on standard public Ubuntu workers. "
           "The [source and readback index](RUNS.md) includes the one review checkout timeout. The retry "
           "read the original artifact. [Offline replay](replay.py) checks the source, schedules, actual "
           "answers and raw clocks, then regenerates the reports. Download [the offline viewer](explore.html) "
           "to filter the data or inspect the two failing controls.",
           "[Decision changes](export/changes.csv) · [Exclusions](export/exclusions.csv) · "
           "[Machine-readable summary](export/summary.json) · [Earlier evaluation](../v06/README.md)"]
    return md(parts)
