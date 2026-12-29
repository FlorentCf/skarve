"""Generate all quantitative markdown from verified comparisons."""
from collections import Counter
from itertools import product

import design as d
import targets
from evidence import must

COLUMN_NAMES={"direct":"Direct","auto":"SKV","plan":"Plan","plan-skv":"Plan on SKV",
              "plan-disk":"Disk plan","direct-cog":"COG","plan-cog":"COG plan","skarve":"Direct","skarve-skv":"SKV"}
SCORES=("win","loss","equivalent","inconclusive","excluded")
HEADLINE=["Path","Wins","Losses","Equivalent","Uncertain","Excluded","Over 5% slower"]


def number(v,k=3):
    return "—" if v is None else f"{v:.{k}f}"


def span(ab):
    return "–".join(number(x,4) for x in ab) if ab else "—"


def clean(v):
    return "—" if v is None else str(v).replace("|","&#124;").replace("\n"," ")


def grid(header,rows,*,text=(0,)):
    body=["| "+" | ".join(map(clean,header))+" |",
          "|"+"|".join("---" if i in text else "---:" for i in range(len(header)))+"|"]
    for row in rows:
        must(len(row)==len(header),"Incomplete markdown row")
        body.append("| "+" | ".join(map(clean,row))+" |")
    return "\n".join(body)


def counts(rows):
    counter=Counter(r["verdict"] for r in rows)
    return [*(counter[k] for k in SCORES),sum(r["loss_over_5"] for r in rows)]


def tabulate(decisions,key):
    return grid([key.capitalize(),*HEADLINE[1:]],[[label,*counts([r for r in decisions if r[key]==label])]
                         for label in sorted({r[key] for r in decisions})]+[["All",*counts(decisions)]])


def registered(report):
    result=report["primary"]
    pairs=result["decisions"]
    rows=[r for r in pairs if r["kind"]=="external"]
    claims=result["claims"]
    blocks=result["blocks"]
    lines=["# Registered results on d4207ab",
           "[Selected decisions](export/registered-decisions.csv) · [Both stages](export/registered-stages.csv) · "
           "[Cells](export/registered-cells.csv) · [SKV payback](export/registered-costs.csv) · "
           "[Claims](export/registered-claims.csv) · [Exclusions](ELIGIBILITY.md) · "
           "[Decision changes](CHANGES.md) · [Reader keys](ROSTER.md) · [Raw records](public/family)",
           f"The primary family contains {len(rows)} external contrasts and {len(pairs)-len(rows)} internal "
           "SKV versus Direct controls. Each eligible metric comes from 21 paired rounds or the prespecified "
           "31-round confirmation. All intervals below use simultaneous limits. The over-5% column counts "
           "point estimates, including uncertain ones. It overlaps the other columns.",
           "## External settings",tabulate(rows,"target")]
    stage=sum(r["stage"]=="confirmation" for r in pairs)
    conflicts=sum(r["conflict"] for r in pairs)
    other=[r for r in result["stages"] if not r["selected"] and r["loss_over_5"]]
    note=(f"The confirmation rule selected {', '.join(sorted(blocks))} at four CPUs. "
          f"It supplied {stage} final contrasts. There were {conflicts} conflicts between established "
          "stage decisions." if blocks else
          "No contrast triggered confirmation. All eligible decisions use the 21-round stage.")
    if other:
        note+=f" Another {len(other)} over-5% observations in non-selected stages are shown below."
    lines += [note,
              "The table below gives supported wins over eligible external settings. A check mark "
              "requires every eligible contrast to be a supported win without a replication conflict. "
              "The final column lists all rivals with a paired median under 20/21, including uncertain results."]
    cells=[]
    for c in claims:
        tests=[r for r in rows if (r["case"],r["cpus"],r["target"])==(c["case"],c["cpus"],c["target"])]
        lost=[r["rival"] for r in tests if r["loss_over_5"]]
        cells.append([c["case"],c["cpus"],COLUMN_NAMES[c["target"]],
                      f"{c['counts'].get('win',0)}/{c['eligible']}"+(" ✓" if c["all_eligible"] else ""),
                      c["counts"].get("loss",0),", ".join(lost) or "—"])
    lines += [grid(["Workload","CPUs","Target","Wins","Losses","Over 5% faster"],cells,text=(0,2,5)),
              "## Every external loss signal",
              "Times are marginal medians in ms. The ratio is the median of the rival time divided by "
              "the target time **in each round**. Values below one favor the rival. For an exact lookup "
              "use [the full ledger](export/registered-decisions.csv)."]
    def show(issues):
        lines.append(grid(["Workload","CPUs","Target","Rival","Target ms","Rival ms","Ratio","Limits","n","Verdict"],
                          [[r["case"],r["cpus"],COLUMN_NAMES[r["target"]],r["rival"],number(r["target_ms"],6),
                            number(r["rival_ms"],6),number(r["ratio"],8),span(r["simultaneous"]),r["n"],r["verdict"]]
                           for r in issues],text=(0,2,3,7,9)))
    issues=sorted([r for r in rows if r["loss_over_5"]],key=lambda r:(d.PRIMARY.index(r["case"]),r["cpus"],r["target"],r["ratio"]))
    if issues:
        show(issues)
    else:
        lines.append("No registered external median crossed the loss threshold.")
    unsettled=[r for r in rows if r["verdict"]=="inconclusive" and not r["loss_over_5"]]
    if unsettled:
        lines.extend(["## Other inconclusive external results",
                      "These rivals did not reach the 5% median threshold. Their intervals leave the "
                      "size of the difference uncertain."])
        show(unsettled)
    lines.append("## Internal SKV versus Direct")
    internal=[r for r in pairs if r["kind"]=="internal"]
    lines.append(tabulate(internal,"target"))
    other_signals=[r for r in internal if r["loss_over_5"]]
    if other_signals:
        lines.append("The following cases favor Direct by over 5% at the paired median. The rival "
                     "key `skarve` is Direct on the same d4207ab build.")
        show(other_signals)
    failed=Counter(r["rival"] for r in rows if not r["n"])
    lines.append("## External exclusions")
    lines.append("Excluded external contrasts by setting were "+", ".join(f"{k} ({v})" for k,v in sorted(failed.items()))+
                 ". The unmodified terra definition remains ineligible. A reader refusal counts as an exclusion. "
                 "The planar terra control belongs to the separate paired extension.")
    lines.extend(["## When does the SKV build pay back?",
                  "Use the same 21-round stage for both alternatives. The model compares the "
                  "median build plus repeated median SKV queries with repeated median calls "
                  "to Direct or the eligible external setting with the smallest median. The "
                  "reported external minimum is descriptive. Observed columns use the actual "
                  "running difference through the 21 trials with one median build fee. Each "
                  "entry is the first strictly cheaper request count. A dash means no crossing "
                  "on that definition. A first crossing can reverse. The "
                  "[cost file](export/registered-costs.csv) includes the three build prices and "
                  "separate estimates from within-round savings."])
    data=[]
    for case,cpu in product(d.PRIMARY,(1,4)):
        costs=[r for r in result["costs"] if r["stage"]=="primary" and r["case"]==case and r["cpus"]==cpu]
        own,=[r for r in costs if r["alternative"]=="skarve"]
        external,=[r for r in costs if r["alternative"]!="skarve"]
        alternatives=[c for c in result["cells"] if c["stage"]=="primary" and
                      c["case"]==case and c["cpus"]==cpu and c["eligible"]
                      and c["engine"] in d.REG["primary"]["comparators"]]
        must(own["observed_n"]==external["observed_n"]==21 and
             own["build_ms"]==external["build_ms"] and own["indexed_ms"]==external["indexed_ms"] and
             min(c["ms"] for c in alternatives)==external["direct_ms"],"Wrong marginal comparison")
        data.append([case,cpu,number(own["build_ms"]),number(own["indexed_ms"]),number(own["direct_ms"]),
                     own["first"],own["first_observed"],external["alternative"],number(external["direct_ms"]),
                     external["first"],external["first_observed"]])
    lines.append(grid(["Workload","CPUs","Build ms","SKV ms","Direct ms","Model vs Direct",
                       "Observed vs Direct","Rival","Rival ms","Model vs rival","Observed vs rival"],
                      data,text=(0,7)))
    if other:
        lines.extend(["## Over 5% slower in a non-selected stage",
                      "These signals can overlap the selected results. They cannot change any decision.",
                      grid(["Workload","CPUs","Target","Rival","Stage","Target ms","Rival ms","Ratio","Limits"],
                           [[r["case"],r["cpus"],COLUMN_NAMES[r["target"]],r["rival"],r["stage"],
                             number(r["target_ms"],5),number(r["rival_ms"],5),number(r["ratio"],6),
                             span(r["simultaneous"])] for r in other],text=(0,2,3,4,8))])
    return "\n\n".join(lines)+"\n"


def scaling(by):
    """Describe two allocations on one worker. Never match rounds across CPU budgets."""
    data=[]
    methods=("rc-direct","direct","rc-skv","auto","plan","plan-skv")
    for case in d.PRIMARY:
        row=[case]
        for method in methods:
            small,large=(by[case,n,method] for n in (1,4))
            must(small["run"]==large["run"] and small["panel"]==large["panel"]=="primary",
                 "Unmatched CPU comparison")
            if not (small["eligible"] and large["eligible"]):
                row.append("—")
                continue
            row.append(f'{small["ms"]/large["ms"]:.2f}× ({large["cpu_ms"]/large["ms"]:.2f})')
        data.append(row)
    return grid(["Workload","RC Direct","Direct","RC SKV","Auto","Plan","Plan on SKV"],data)


def primary(report):
    lines=["# Same-host comparisons with 3071aa4",
           "[All version comparisons](export/versions.csv) · [All timed cells](export/cells.csv) · "
           "[Build measurements](export/builds.csv) · [Ratios](export/comparisons.csv) · "
           "[Reader exclusions](ELIGIBILITY.md)",
           "Each row uses one worker and one ordered workload, with both engines in the same shuffled "
           "rounds. Marginal medians are in milliseconds. Each × value is the median paired ratio "
           "of the old time to the new time. Values above one favor d4207ab. "
           "Pointwise intervals are descriptive. See the [separate registered verdict](REGISTERED.md)."]
    for panel,title in (("primary","Primary nine"),("startup","Cold process")):
        if panel not in report["panels"]:
            continue
        data=report["panels"][panel]
        by={(r["case"],r["cpus"],r["engine"]):r for r in data["cells"]}
        cases=d.CASES_BY_GROUP[panel]
        changes={(r["case"],r["cpus"],r["target"]):r for r in targets.versions(report)
                 if r["panel"]==panel and r["clock"] in ("total","query")}
        rows=[]
        for case,cpu in product(cases,sorted(d.cpu_order(panel))):
            def cell(m,field="ms"):
                return number(by[case,cpu,m].get(field))
            def ratio(t):
                return number(changes.get((case,cpu,t),{}).get("ratio"))
            rows.append([case,cpu,cell("rc-direct"),cell("direct"),ratio("direct"),cell("rc-skv"),
                         cell("auto"),ratio("auto"),cell("plan"),cell("plan-skv"),cell("auto","paid_ms"),
                         cell("plan-skv","paid_ms")])
        lines.append("## "+title)
        if panel=="startup":
            lines.append("The parent clock spans launch through exit, including imports. "
                         "The machine and OS caches are warm.")
        lines.append("Plans include construction. SKV query columns assume an existing file. "
                     "Paid columns add the median raster conversion. A dash denotes an unavailable result.")
        lines.append(grid(["Workload","CPUs","RC Direct","Direct","×","RC SKV","Auto","×","Plan",
                           "Plan on SKV","Auto paid","Plan on SKV paid"],rows))
        detailed=[]
        for case,cpu in product(cases,sorted(d.cpu_order(panel))):
            for target in ("direct","auto","plan","plan-skv"):
                tests=[r for r in report["comparisons"] if (r["panel"],r["case"],r["cpus"],r["target"])==
                       (panel,case,cpu,target) and r["kind"]=="external" and r["clock"] in ("total","query") and r["n"]]
                if not tests:
                    continue
                r=min(tests,key=lambda x:x["ratio"])
                detailed.append([case,cpu,COLUMN_NAMES[target],number(r["target_ms"]),r["rival"],
                                number(r["rival_ms"]),number(r["ratio"],4),span(r["pointwise"]),
                                sum(t["loss_over_5"] for t in tests),len(tests)])
        lines.append("The smallest rival-to-target paired ratio is shown for orientation. The final columns "
                     "count rivals more than 5% faster and all eligible rivals, respectively. Choosing the "
                     "smallest observed ratio is descriptive.")
        lines.append(grid(["Workload","CPUs","Path","ms","Rival","Rival ms","Ratio","Pointwise","Faster","Eligible"],
                          detailed,text=(0,2,4,7)))
        if panel=="primary":
            lines.extend(["### What changes with four CPUs?",
                "Each multiplier is the median one-CPU wall time divided by the median four-CPU wall "
                "time for that same method on this worker. In parentheses is the ratio of median "
                "process CPU time to median wall time in the four-CPU setting. A value near 1 there "
                "indicates about one CPU’s worth of work per second. The CPU blocks were measured "
                "separately. These ratios of marginal medians describe scaling and have no paired "
                "decision. Plan construction is charged. SKV conversion is outside this table.",
                scaling(by)])
    return "\n\n".join(lines)+"\n"


def specialist(report):
    rows=report["specialist"]
    lines=["# Charging geometry construction",
           "[54 specialist comparisons](export/specialist.csv) · [Setup and persistence](TRAJECTORIES.md) · "
           "[Long reuse](LONG.md) · [Retention](RETENTION.md)",
           "The separately declared family compares the in-memory TIFF plan with three RAM operators. "
           "The endpoint includes building the operator and applying it four times. Each row has "
           "21 measured rounds if eligible. The simultaneous limits account for all 54 slots.",
           tabulate(rows,"panel"),tabulate(rows,"rival")]
    costs=report["crossovers"]
    cross={(r["panel"],r["case"],r["cpus"],r["rival"]):r for r in costs if r["target"]=="plan" and r["clock"]=="total"}
    for panel,title in (("fixed","Same source reopened four times"),("arrivals","Four different rasters in sequence")):
        data=[]
        for r in sorted([r for r in rows if r["panel"]==panel],key=lambda r:(r["case"],r["cpus"],r["rival"])):
            item=cross.get((panel,r["case"],r["cpus"],r["rival"]),{})
            data.append([r["case"],r["cpus"],r["rival"],number(r.get("target_ms"),4),number(r.get("rival_ms"),4),
                         number(r.get("ratio"),5),span(r.get("simultaneous")),r["verdict"],
                         item.get("observed_first"),item.get("observed_sustained")])
        lines.extend(["## "+title,
                      "First and sustained give the earliest cheaper cumulative request and the first "
                      "that stays cheaper through call four. A dash indicates no such observation or an exclusion.",
                      grid(["Workload","CPUs","Rival","Plan ms","Rival ms","Ratio","Limits","Verdict","First","Sustained"],
                           data,text=(0,2,6,7))])
    return "\n\n".join(lines)+"\n"


def trajectories(report):
    lines=["# Setup, reuse and persistence",
           "[Specialist decisions](SPECIALISTS.md) · [Per-path costs](export/reuse-cells.csv) · "
           "[Observed and modeled crossings](export/reuse-crossovers.csv) · [Fresh-process memory](RETENTION.md)",
           "All times are medians in ms. The build, save, validation and load columns are charged "
           "in the first total. Later columns are cumulative. Blank charges mean the phase is absent "
           "or unavailable. They do not price a missing serialization API at zero. "
           "RSS is peak process memory. Retained bytes are the plan counter. File bytes include the "
           "sidecar. SKV rows assume the raster is already converted. Use the all-in clocks to add conversion."]
    for panel,title in (("fixed","Fixed sums"),("arrivals","Sequential arrivals"),("bundle","Four-layer bundles")):
        owner="arrivals" if panel=="bundle" else panel
        if owner not in report["panels"]:
            continue
        data=[r for r in report["panels"][owner]["cells"] if r["panel"]==panel]
        lines.append("## "+title)
        if panel=="bundle":
            lines.append("All four rasters are available from the start. Only the total is comparable.")
        else:
            lines.append("The final increment includes output assembly and teardown. "
                         "The [machine-readable table](export/reuse-cells.csv) also gives the three increments.")
        for name in sorted({r["case"] for r in data}):
            costs=[]
            for r in sorted([a for a in data if a["case"]==name],key=lambda x:(x["cpus"],x["engine"])):
                total=r.get("medians_ms",[])
                setup=[number(r.get(k+"_ms")) for k in ("build","serialize","validation","load")]
                path=r["engine"]+("" if r["eligible"] else " (excluded)")
                billed=[number(t) for t in total] if total else ["—"]*(1 if panel=="bundle" else 4)
                size=(r.get("file_bytes") or 0)+(r.get("side_bytes") or 0)
                costs.append([r["cpus"],path,*setup,*billed,number(r.get("rss_mib"),1),r.get("retained_bytes"),size or None])
            labels=["Total"] if panel=="bundle" else ["1","2","3","4"]
            lines.extend(["### "+name,
                          grid(["CPUs","Engine","Build","Save","Validate","Load",*labels,"RSS MiB","Retained B","File B"],
                               costs,text=(1,))])
    return "\n\n".join(lines)+"\n"


def retention(rows):
    lines=["# Memory and persistent bytes",
           "[Every measurement in bytes](export/retention.csv) · [Raw observations](public/next-retention) · "
           "[First attempts](attempts/README.md) · [Timed paths](TRAJECTORIES.md)",
           "Each method starts a new process for each CPU budget and workload. The diagnostic "
           "checks all four answers. It supplies no timings to the main study. Peak RSS includes "
           "imports, validation, native libraries and returned results through the fourth call. "
           "Private growth compares the first result with the state immediately before operator "
           "construction. The before, prepared, first, fourth and released snapshots are in the CSV. "
           "Some libraries defer construction into their first call. The released snapshot still "
           "contains the outputs and can include allocator state.",
           "## Ranges across fixed and changing inputs"]
    def limits(items,key,*,mib=False):
        x=[r[key] for r in items if r.get(key) is not None]
        if not x:
            return "—"
        def display(a):
            return number(a/1048576,2) if mib else f"{a:,}"
        return display(min(x)) if min(x)==max(x) else display(min(x))+"–"+display(max(x))
    data=[]
    for engine in d.REUSE:
        cohort=[r for r in rows if r["engine"]==engine]
        ok=[r for r in cohort if r["eligible"]]
        data.append([engine,f"{len(ok)}/{len(cohort)}",limits(ok,"live_retained_bytes"),
                     limits(ok,"live_csr_bytes"),limits(ok,"file_bytes"),limits(ok,"side_bytes"),
                     limits(ok,"first_minus_before_private",mib=True),limits(ok,"fourth_peak",mib=True)])
    lines.extend([grid(["Engine","Valid","Counter B","CSR B","File B","Sidecar B","Private growth MiB",
                        "Peak MiB"],data),
                  "The Skarve counter covers the native plan. It excludes the external ID mapping. "
                  "Terrio.ZonalReducer reported zero retained bytes after first use on every case. "
                  "Its process still used memory. GeoHalo exposes the CSR data, indices and row "
                  "pointers, a lower bound for its whole operator. The extractrs coverage cache "
                  "exposes feature IDs and basin count without a public byte counter. A dash means "
                  "the item was absent or unmeasured. Neither this Terrio reducer nor the extractrs "
                  "cache exposes a native persistence method in the tested interface.",
                  "## Largest retained plan by case",
                  "Numbers below use the larger of the two CPU budgets for each metric. File and "
                  "sidecar sizes are from a separate round trip. A disk plan here includes a "
                  "checked ID sidecar because native SKZP loses identity. Its adapter imports an "
                  "additional vector reader, which affects resident memory."])
    sizes=[]
    for panel,case in sorted({(r["panel"],r["case"]) for r in rows}):
        def observed(method,field):
            return max((r[field] for r in rows if (r["panel"],r["case"],r["engine"])==(panel,case,method)
                        and r["eligible"]),default=None)
        sizes.append([panel,case,observed("plan","live_retained_bytes"),observed("plan-disk","live_retained_bytes"),
                      observed("plan-disk","file_bytes"),observed("plan-disk","side_bytes"),
                      observed("geohalo-ram","live_csr_bytes"),observed("geohalo-npz","file_bytes"),
                      observed("geohalo-npz","side_bytes")])
    lines.append(grid(["Study","Case","RAM B","Reloaded B","SKZP B","ID sidecar B","CSR B","NPZ B",
                       "Grid sidecar B"],sizes,text=(0,1)))
    return "\n\n".join(lines)+"\n"


def horizon(rows):
    lines=["# Actual break-even over 1,024 requests",
           "[Follow-up specification](HORIZON.md) · [Every interval and median](export/horizon.csv) · "
           "[All loss prefixes](export/horizon-losses.csv) · [Changes of lead](export/long-crossings.csv) · "
           "[Raw observations](public/next-horizon)",
           "The same 416 admin zones and TIFF are queried with a new operator for every trajectory. "
           "One warm-up and 13 shuffled measured sequences per reader and CPU budget. The sequence "
           "includes creation and any disk round trip. The original source reopens on each call. "
           "The comparisons below are conditional on this follow-up runner. It was chosen to test "
           "the projected changes in lead from the shorter study."]
    def ranges(series):
        return ", ".join(str(a) if a==b else f"{a}–{b}" for a,b in series) or "—"
    body=[]
    for r in rows:
        if not r["eligible"]:
            body.append([r["cpus"],r["rival"],"excluded"]+[None]*8)
            continue
        body.append([r["cpus"],r["rival"],r["observed_first"],r["observed_sustained"],ranges(r["lower_ranges"]),r["switches"],
                     number(r["final_target_ms"]),number(r["final_rival_ms"]),number(r["final_ratio"],5),
                     r["final_direction"],ranges(r["loss_ranges"])])
    lines.extend(["First and sustained are the first cheaper prefix and first cheaper prefix without a "
                  "later reversal through 1,024. The final interval decision is pointwise. The last column "
                  "lists all inclusive ranges at which Skarve was over 5% slower on the paired median.",
                  grid(["CPUs","Rival","First","Sustained","Plan leads","Switches","Plan ms","Rival ms","Final ratio",
                        "Final direction","Loss prefixes"],body,text=(1,4,9,10)),
                  "These prefixes overlap. The original [54 decisions](SPECIALISTS.md) stay fixed at four calls. "
                  "Long-run ratios do not apply to a sequence of unknown future rasters."])
    return "\n\n".join(lines)+"\n"


def recipe_counts(report,panel):
    """Keep the seven explicit options separate and group the two auto aliases as controls."""
    data=[r for r in report["layouts"] if r["panel"]==panel]
    estimates={(r["case"],r["cpus"],r["selection"],r["rival"],r["clock"]):r
               for r in report["comparisons"] if r["panel"]==panel and r["target"]=="auto"}
    identity=("case","cpus","selection")
    key=lambda r:tuple(r[k] for k in identity)
    auto={key(r):r for r in data if r["engine"]=="auto"}
    groups={}
    same=("chunk_edge","predictor","payload_layout","band_group","codec")
    for r in data:
        name=r["engine"]
        if name in ("auto","rc-skv"):
            continue
        ref=auto[key(r)]
        must(ref["eligible"] and r["eligible"],"A measured layout is missing")
        if all(r[k]==ref[k] for k in same):
            name="Auto aliases"
        rows=groups.setdefault(name,{"query":[],"all-in":[]})
        for clock in rows:
            row=estimates[(*key(r),r["engine"],clock)]
            must(row["n"]==13,"Missing paired estimates")
            rows[clock].append(row)
    must(len(auto)==24 and sum(len(g["query"]) for g in groups.values())==192
         and len(groups["Auto aliases"]["query"])==48,"Incorrect controls")

    def counts(values):
        faster=sum(r["loss_over_5"] for r in values)
        slower=sum(r["ratio"]>1.05 for r in values)
        above=sum(r["pointwise_direction"]=="win" for r in values)
        below=sum(r["pointwise_direction"]=="loss" for r in values)
        must(below<=faster and above<=slower and faster+slower<=len(values),"Reversed layout contrast")
        return [f"{faster} ({below})",f"{slower} ({above})"]
    for name in sorted(groups,key=lambda x:(x=="Auto aliases",x)):
        query=groups[name]["query"]
        yield [panel,name,len(query),*counts(query),*counts(groups[name]["all-in"])]


def layouts(report,extra):
    lines=["# Automatic SKV layout and its alternatives",
           "[Every build](export/builds.csv) · [Per-selection cost and crossover](export/layouts.csv) · "
           "[All fallback signals](export/fallbacks.csv) · [Per-reader measurements](export/cells.csv) · "
           "[Cheapest intervals](WINDOWS.md) · [Cogzilla recheck](COLUMNS.md)",
           "The default and explicit auto choices agree on the resolved layout. A new build and "
           "the third verified file are used for each setting. A build is charged once. "
           "All query and paid comparisons are within a selection, CPU budget and worker. The "
           "explicit choices are plain 64, 128 and 256, byte delta 128 and 256, and grouped row "
           "payloads with byte delta at 64 or 128. Grouped controls use all bands in a group. "
           "The old version uses its default. Each setting has three independent builds.",
           "The first subset takes the leading bands. Spread requests a noncontiguous order. "
           "Exact one-based selections are in the data. A masked synthetic stack and the two "
           "NoData stacks test transfer outside the original grids. They have 647 × 389 cells and "
           "28 features each. The requested projections were checked against independent answers.",
           "## Conversion and storage",
           "The table gives median construction ms, third-file bytes and the resolved predictor. "
           "Query CPU and I/O counts, peak RSS, physical reads, logical bytes and construction "
           "samples for every selection are in [layouts.csv](export/layouts.csv)."]
    builds=[]
    signals=extra["fallbacks"]
    for p in d.BANDS:
        if p not in report["panels"]:
            continue
        for b in sorted(report["panels"][p]["builds"],key=lambda x:(x["source"],x["cpus"],x["method"])):
            if b["method"] not in ("auto","rc-skv","band256"):
                continue
            builds.append([p,b["source"],b["cpus"],b["method"],b.get("predictor"),number(b.get("ms")),
                           b.get("bytes"),number(b.get("cpu_ms")),number(b.get("rss_mib"),1)])
    sensitivity=[r for panel in d.BANDS if panel in report["panels"] for r in recipe_counts(report,panel)]
    lines.extend([grid(["Panel","Source","CPUs","Setting","Predictor","Build ms","Bytes","CPU ms","Peak MiB"],
                       builds,text=(0,1,3,4)),
                  "## What would a single fallback change?",
                  "Each row takes the same preselected setting across the whole panel. Faster and slower "
                  "refer to that setting relative to auto. The first count uses the paired 5% margin "
                  "in either direction. The count in parentheses also clears its pointwise interval. "
                  "Paid includes one conversion and one request on both sides. A conversion appears in "
                  "many rows because the same raster serves multiple workloads or selections. The counts "
                  "describe settings. They cannot be treated as independent trials.",
                  "The two matching recipes per case are the no-options default and the explicit "
                  "256-pixel choice with the same predictor. Their own build and query timings form "
                  "a separate control for variation with identical resolved layouts. Only distinct "
                  "choices enter the other rows. A 256-pixel alternative may therefore cover fewer "
                  "than 24 settings or be absent.",
                  grid(["Panel","Choice","Settings","Query faster","Query slower","Paid faster","Paid slower"],
                       sensitivity,text=(0,1)),
                  "## Query and payback by selection",
                  "First is the first integer query count where one auto conversion plus that many "
                  "queries costs less than Direct at marginal medians. A dash in that column on "
                  "an eligible row means no crossover. The observed and paired alternatives are "
                  "preserved separately. Explicit fallbacks are shown only when the median "
                  "control-to-auto ratio is below 20/21. They are ex post signals. A list of "
                  "every qualifying setting is in [fallbacks.csv](export/fallbacks.csv)."])
    for panel in d.BANDS:
        if panel not in report["panels"]:
            continue
        records=[]
        group=[r for r in signals if r["panel"]==panel]
        fast={(r["case"],r["cpus"],r["selection"],r["clock"]):r for r in group if r["eligible"]}
        for x in sorted([r for r in report["layouts"] if r["panel"]==panel and r["engine"]=="auto"],
                        key=lambda r:(r["case"],r["cpus"],d.shapes(panel).index(r["selection"]))):
            def fallback(clock):
                f=fast.get((x["case"],x["cpus"],x["selection"],clock))
                return (f["fastest_ratio_control"]+" "+number(f["control_over_auto"],4)
                        if f and f["loss_over_5"] else "—")
            records.append([x["case"],x["cpus"],x["selection"],number(x.get("direct_ms")),number(x.get("query_ms")),
                            number(x.get("rc_skv_over_query"),4),x.get("first"),fallback("query"),fallback("paid")])
        lines.extend(["### "+panel.capitalize(),
                      grid(["Case","CPUs","Selection","Direct ms","Auto ms","RC SKV ÷ auto","First",
                            "Query fallback","Paid fallback"],records,text=(0,2,7,8))])
    return "\n\n".join(lines)+"\n"


def endpoint_signals(rows):
    """Partition all warm external loss signals at the requested endpoints, once each."""
    for r in rows:
        if r["kind"]!="external":
            continue
        group=r["panel"]
        end=4 if group in ("fixed","arrivals","bundle") else 1
        if r["clock"]=="reuse" and r["target"] in ("plan","plan-disk","plan-skv"):
            yield "main",r
        elif r["clock"] in ("total","query") and r["horizon"]==end:
            if group in (*d.BANDS,"positions","blocks"):
                yield "stacks",r
            elif (r["rival"] in ("burn-parquet-index","numpy-integral","prefix-map")
                  or r["rival"].endswith("-cog") or r["target"].endswith("-cog")):
                yield "prepared",r
            else:
                yield "main",r


def extra_losses(lines,selected,all_rows):
    """Display the price of changing the input representation beside each warm loss."""
    def key(r):
        return tuple(r[k] for k in ("panel","case","selection","cpus","target","rival","horizon"))
    paid={key(r):r for r in all_rows if r["kind"]=="external" and r["clock"]=="all-in"}
    for family,title,explanation in [
            ("stacks","Stack selections","The screen covers four selections and both Cogzilla follow-ups. "
             "The plan clock includes preparation on its first and only use. "
             "See [layout options](LAYOUTS.md) for all internal controls."),
            ("prepared","Prepared files and value indexes",
             "The mapped integral tables, [tiled inputs](CONVERSIONS.md) and BURN Parquet operator "
             "all take work to create. The BURN operator stores polygon intersections on a particular "
             "grid. An integral table also depends on the raster values.")]:
        data=[]
        for label,r in selected:
            if label!=family:
                continue
            bill=paid.get(key(r))
            must((bill is not None)==(r["clock"]=="query"),"Missing paired conversion price")
            data.append([r["panel"],r["case"],r["cpus"],r["selection"],r["target"],r["rival"],
                         number(r["target_ms"],6),number(r["rival_ms"],6),number(r["ratio"],6),
                         r["pointwise_direction"],number(bill["ratio"],6) if bill else "—"])
        if data:
            lines.extend(["## "+title,explanation+" Each row is an external loss signal before "
                          "conversion pricing. The last column gives the paired ratio after each "
                          "side pays its own conversion once. A dash means neither reader requires "
                          "a conversion. Directions use pointwise intervals on the original clock.",
                          grid(["Panel","Workload","CPUs","Bands","Path","Rival","Target ms","Rival ms",
                                "Ratio","Direction","Paid ratio"],sorted(data),text=(0,1,3,4,5,9))])


def loss_index(report,extra):
    all_rows=targets.combined(report)
    signals=extra["losses"]
    lines=["# Where rivals are more than 5% faster",
           "[All signals](export/losses.csv) · [All denominators](export/outcomes.csv) · "
           "[All supplemental pairs](export/comparisons.csv) · [Registered decisions](export/registered-decisions.csv)",
           "Each signal has one run, workload, selection, CPU count, target, rival, accounting "
           "boundary and horizon. The cutoff is a median rival-to-target ratio below 20/21. "
           "CSV files contain the marginal medians and the paired ratio at full recorded precision. "
           "A measured difference can be too uncertain to support a formal loss. "
           "[Every registered stage](export/registered-stages.csv) also gives the non-selected "
           "replications and their flags. The rows below count only the selected stage. "
           "The profile columns are hypotheses to test. See the [admin and boxes cost controls](COSTS.md) "
           "for evidence on decoding, geometry and reuse.",
           "## External rivals",
           "Open a panel name for all its qualifying rival rows. The eligible column counts comparisons, "
           "including separately priced alternatives where applicable. A cell holds the target, "
           "clock and horizon fixed. Reuse and cumulative clocks overlap. The four-application "
           "specialist endpoint is included in fixed and arrivals. The separate "
           "[long diagnostic](LONG.md) has its own complete prefix ledger."]
    panels=[]
    for name in ["registered",*d.CASES_BY_GROUP,"bundle","positions","indexes","blocks"]:
        tests=[r for r in all_rows if r["panel"]==name and r["kind"]=="external"]
        if not tests:
            continue
        lost=[r for r in signals if r["kind"]=="external" and r["panel"]==name]
        link=f"[{name}](export/losses-{name}.csv)" if lost else name
        strongest=min(lost,key=lambda r:r["ratio"]) if lost else None
        detail="—" if not strongest else "{} · {}c · {} · {} · {} · {}".format(
            strongest["case"],strongest["cpus"],strongest["selection"],strongest["target"],
            strongest["clock"],strongest["rival"])
        panels.append([link,sum(bool(r["n"]) for r in tests),len(lost),len({targets.cell_key(r) for r in lost}),
                       detail,number(strongest["ratio"],5) if strongest else "—"])
    lines.append(grid(["Panel","Eligible","Over 5%","Cells","Smallest ratio in this panel","Ratio"],panels,text=(0,4)))
    for title,key in [("Prior engine","previous"),("Internal paths and layouts","internal")]:
        losses=extra.get("losses-"+key,[])
        link=f"[every row](export/losses-{key}.csv)" if losses else "no qualifying rows"
        lines.extend(["## "+title,f"{len(losses):,} qualifying ratios across "
                      f"{len({targets.cell_key(r) for r in losses}):,} cells, with {link}. "
                      "Controls can have different preparation requirements. "
                      "For the same-path order only, see [version pairs](export/versions.csv)."])
    selected=list(endpoint_signals(signals))
    show=[r for label,r in selected if label=="main"]
    lines.extend(["## One-shot and four-call settings",
                  "The detailed tables list every external loss signal on the query or total clock "
                  "for a single request or the full four-call sequence. The registered comparison "
                  "uses its selected stage. Additional rows cover steady reuse of a fixed plan. "
                  "See the panel links above for earlier prefixes, incremental clocks and losses "
                  "that appear only with conversion fees. Stack selections and prepared files have "
                  "their own tables below. An asterisk marks a pointwise direction."])
    displayed=0
    for panel in ("registered","primary","coverage","sparse","indexes","startup","fixed","arrivals","bundle"):
        subset=sorted((r for r in show if r["panel"]==panel),
                      key=lambda x:(x["case"],x["cpus"],x["target"],x["clock"],x["ratio"]))
        if not subset:
            continue
        displayed+=len(subset)
        data=[[r["case"],r["cpus"],r["target"],r["clock"],r["rival"],number(r["target_ms"],6),
               number(r["rival_ms"],6),number(r["ratio"],6),
               r["verdict"] if r["scope"]!="pointwise" else r["pointwise_direction"]+"*"] for r in subset]
        lines.extend(["### "+panel.capitalize(),
                      grid(["Workload","CPUs","Path","Clock","Rival","Target ms","Rival ms","Ratio","Evidence"],
                           data,text=(0,2,3,4,8))])
    must(displayed==len(show),"Unlisted external signal")
    extra_losses(lines,selected,all_rows)
    return "\n\n".join(lines)+"\n"


def columns(result):
    """Keep the original observations and the naming and one-band retries distinct."""
    methods=("cogzilla-columns","cogzilla-per-band")
    checks=result["panels"]["positions"]["cells"]
    by={(r["case"],r["cpus"],r["engine"]):r for r in checks}
    old={(r["case"],r["cpus"]):r for p in d.BANDS for r in result["panels"][p]["cells"]
         if r["engine"]=="cogzilla" and r["selection"]=="spread"}
    must(len(old)==18 and len(by)==144,"Incomplete nonconsecutive requests")
    errors=[r for r in old.values() if not r["eligible"] and
            "KeyError" in str(r["first_failure"])]
    lines=["# Cogzilla band order and native block limits",
           "[Follow-up specification](POSITIONS.md) · [Raw follow-up](public/next-positions) · "
           "[Answers and column names](export/cells.csv) · [All failures](ELIGIBILITY.md)",
           f"The original adapter expected source-numbered multi-band columns. In {len(errors)} "
           "of 18 original spread settings a missing column prevented verification. These remain "
           "excluded. The follow-up reran all 18 selections with two configurations, both Skarve "
           "objects and plans. All medians in the table come from this second worker alone. "
           "The old column is only the eligibility status on the original worker.",
           "The multi-band call tries complete source numbers first, then complete positional "
           "numbers. The second method requests each band in order on one reader. Both paths "
           "check IDs, order and all requested statistics. The observed calls, schema and naming "
           "mode for each eligible result are in the cell export. A dash means no eligible median.",
           "## Query medians in milliseconds"]
    out=[]
    for case,cpu in sorted(old):
        def row(m):
            return by[case,cpu,m]
        def time(m):
            return number(row(m).get("ms"))
        out.append([case,cpu,",".join(map(str,row("direct")["bands"])),
                    "pass" if old[case,cpu]["eligible"] else "excluded",time("direct"),time("auto"),
                    time("plan"),time("plan-skv"),row(methods[0]).get("column_mode"),*map(time,methods)])
    lines.append(grid(["Case","CPUs","Order","Old","Direct","Auto","Plan","Plan on SKV","Labels","Multi","Per band"],
                      out,text=(0,2,3,8)))
    records=[r for r in result["comparisons"] if r["panel"]=="positions" and r["kind"]=="external"]
    eligible=[r for r in checks if r["engine"] in methods and r["eligible"]]
    rejected=[r for r in checks if r["engine"] in methods and not r["eligible"]]
    queries=[r for r in records if r["n"] and r["clock"]!="all-in"]
    must(len(eligible)==32 and len(rejected)==4 and
         all(r["case"]=="landsat" and "1060 source blocks" in str(r["first_failure"]) for r in rejected)
         and Counter((r["column_mode"],r["api_calls"]) for r in eligible)==
             Counter({("position",1):16,("single",4):16}) and
         len(queries)==128 and all(r["pointwise_direction"]=="win" for r in queries),
         "Different eligibility, schema, call counts or direction on the column recheck")
    lines.append("All 16 successful multi-band settings returned positional names. The same 16 "
                 "settings also passed when reading each band individually. Both approaches hit "
                 "the 1,060-block limit on Landsat at both CPU budgets. Each of the 128 valid "
                 "comparisons before conversion pricing favored Skarve by the pointwise rule.")
    counts=[]
    for name in methods:
        good=sum(c["eligible"] for c in checks if c["engine"]==name)
        for t in ("direct","auto","plan","plan-skv"):
            valid=[r for r in records if r["target"]==t and r["rival"]==name and r["n"]]
            lost=[r for r in valid if r["loss_over_5"]]
            must(len([r for r in valid if r["clock"]!="all-in"])==good,"Missing order comparison")
            counts.append([name,t,good,sum(r["clock"]!="all-in" for r in lost),
                           sum(r["clock"]=="all-in" for r in lost) if "skv" in t or t=="auto" else "—"])
    lines.extend(["## External median signals",
                  "The warm column counts paired rival-to-target medians below 20/21. The paid "
                  "column additionally bills each SKV conversion once. A plan always includes setup.",
                  grid(["Rival","Target","Eligible out of 18","Warm over 5%","Paid over 5%"],
                       counts,text=(0,1))])
    block=result["panels"]["blocks"]
    obs={(r["case"],r["selection"],r["cpus"],r["engine"]):r for r in block["cells"]}
    counts=[]
    for case,shape,cpu in product(("landsat","stack"),d.shapes("known"),(1,4)):
        base=case,shape,cpu
        rival=obs[(*base,"cogzilla-blocks")]
        times=[number(obs[(*base,m)].get("ms"))
               for m in ("direct","auto","plan","plan-skv","cogzilla-blocks")]
        counts.append([case,shape,cpu,rival.get("source_windows"),rival.get("api_calls"),*times])
    comparisons=[r for r in result["comparisons"] if r["panel"]=="blocks" and r["kind"]=="external"]
    valid=[r for r in comparisons if r["n"] and r["clock"]!="all-in"]
    paid=[r for r in comparisons if r["n"] and r["clock"]=="all-in"]
    must(len(obs)==112 and len(counts)==16,"Missing partition controls")
    must(len(valid)==64 and all(r["pointwise_direction"]=="win" for r in valid)
         and len(paid)==32 and sum(r["pointwise_direction"]=="loss" for r in paid)==30
         and {(r["case"],r["selection"],r["cpus"],r["target"]) for r in paid if not r["loss_over_5"]}
             =={("landsat","all",4,t) for t in ("auto","plan-skv")},"Changed block cost results")
    lines.extend(["## Native block partitions",
                  "[Separate specification](BLOCKS.md) · [Raw observations](public/next-blocks) · "
                  "[Paired comparisons](export/comparisons.csv)",
                  "The original all-band requests span 1,060 interleaved strips on Landsat and "
                  "720 band tiles on the stress image. Cogzilla can accept 512 per request. "
                  "The partitioned control includes clipping where needed, serial calls and "
                  "merging partial results. A single context serves each complete query. "
                  "The two inputs and all selections are compared on a new worker. The table "
                  "reports marginal ms on that worker. Both plans include construction. "
                  "The SKVs are available at query time.",
                  grid(["Case","Selection","CPUs","Pieces","Calls","Direct","Auto","Plan","Plan on SKV",
                        "Cogzilla"],counts,text=(0,1)),
                  f"Partitioned Cogzilla cleared the 5% median margin against {sum(r['loss_over_5'] for r in valid)} "
                  f"of {len(valid)} eligible comparisons on these clocks and {sum(r['loss_over_5'] for r in paid)} "
                  f"of {len(paid)} when either SKV path is charged its conversion. "
                  "Only the all-band four-CPU Landsat requests escaped this conversion penalty. "
                  "All 64 comparisons before conversion pricing cleared the pointwise margin "
                  "for Skarve. The earlier refusals remain in the original records."])
    return "\n\n".join(lines)+"\n"
