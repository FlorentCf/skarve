"""Model strict total cost windows for eligible formats on one workload, host and CPU."""
from collections import defaultdict
from fractions import Fraction
from itertools import groupby
from math import ceil

import design as d
import ledger
from tables import grid, number
from evidence import must

PROPERTIES=("predictor","chunk_edge","payload_layout","band_group","codec")
KEY=("panel","case","selection","cpus","run")


def price(build,query):
    """The same exact-decimal clock convention as inference.first_cheaper."""
    fee,unit=Fraction(str(build)),Fraction(str(query))
    must(fee>=0 and unit>0,"Invalid conversion or request time")
    return fee,unit


def window(own,others):
    """Integers n≥1 where own[0]+n*own[1] is strictly below ALL alternatives."""
    low,high=1,None
    for fee,unit in others:
        diff=fee-own[0]
        slope=own[1]-unit
        if slope==0:
            if diff<=0:
                return None,None
        elif slope<0:
            low=max(low,diff//slope+1)
        else:
            last=ceil(diff/slope)-1
            high=last if high is None else min(high,last)
        if high is not None and low>high:
            return None,None
    return low,high


def independently_check(pool,answers):
    """Every extreme, neighbor and diagnostic request volume by direct substitution."""
    points={1,2,4,10,50,100,500,1000,10000,1000000}
    for lo,hi in answers.values():
        for edge in (lo,hi):
            if edge:
                points.update([max(edge-1,1),edge,edge+1])
    for n in points:
        totals={k:a+n*b for k,(a,b) in pool.items()}
        best=min(totals.values())
        leaders=[k for k,t in totals.items() if t==best]
        claimed=[k for k,(a,b) in answers.items() if a and a<=n and (not b or n<=b)]
        must(claimed==(leaders if len(leaders)==1 else []),"Cost envelope disagreement")


def ranges(pool):
    out={m:window(cost,(v for k,v in pool.items() if k!=m)) for m,cost in pool.items()}
    independently_check(pool,out)
    return out


def bounds(a,b):
    if a is None:
        return "—"
    if b is None:
        return f"{a}+"
    return str(a) if b==a else f"{a}–{b}"


def order(rows):
    by=sorted((r["first"],r["engine"]+" "+bounds(r["first"],r["last"])) for r in rows if r["first"])
    return ", ".join(label for step,label in by) or "—"


def volumes(report):
    """For SKV layout sensitivity, collapse recipe aliases by the *resolved* header."""
    out=[]
    for panel in (*d.BANDS,"indexes"):
        if panel not in report["panels"]:
            continue
        data=report["panels"][panel]
        bills={(r["source"],r["cpus"],r["method"]):r for r in data["builds"]}
        groups=defaultdict(dict)
        for c in data["cells"]:
            key=tuple(c[k] for k in KEY)
            method=c["engine"]
            if not c["eligible"] or ledger.mark(method)=="previous":
                continue
            if panel in d.BANDS and method not in ("direct",*d.recipes(panel,len(c["bands"]))):
                continue
            groups[key][method]=c
        for key,cells in groups.items():
            ident=dict(zip(KEY,key,strict=True))
            src=data["sources"][ident["case"]]["source"]
            cpu=ident["cpus"]
            must({"auto","direct"}<=cells.keys(),"Missing comparator")
            seen={}
            prices={}
            for method in sorted(cells,key=lambda k:(k!="auto",k)):
                c=cells[method]
                if panel in d.BANDS and method!="direct":
                    b=bills[src,cpu,method]
                    signature=tuple(b[k] for k in PROPERTIES)
                    if signature in seen:
                        canonical=bills[src,cpu,seen[signature]]
                        must(all(b[k]==canonical[k] for k in ("bytes","logical_digest","encoded_payload_bytes","physical_payloads","leaf_chunks")),
                             "Unexpected change in nominal aliases")
                        continue
                    seen[signature]=method
                prices[method]=price(c["setup_external_ms"],c["ms"])
            leaders=ranges(prices)
            for method,(start,end) in leaders.items():
                fee,unit=prices[method]
                row=dict(**ident,source=src,engine=method,build_ms=float(fee),query_ms=float(unit),
                         first=start,last=end,alternatives=len(prices)-1)
                for other in ("direct","auto"):
                    lo,hi=window((fee,unit),[prices[other]])
                    row["first_vs_"+other]=lo
                    row["last_vs_"+other]=hi
                out.append(row)
    return out


def layout_report(report,rows):
    """Show every cheapest interval, including cases where auto never pays off."""
    lines=["# How many identical requests justify a new layout?",
           "[Query costs and rival ratios](LAYOUTS.md) · [All modeled windows](export/windows.csv) · "
           "[Every fallback signal](export/fallbacks.csv) · [Reconstruction](frontier.py)",
           "Each interval gives the calls per raster build for which one choice is strictly cheapest "
           "on the observed marginal medians. A range like 12–20 includes both endpoints. "
           "A plus sign extends without a modeled upper bound. An exact tie leaves a gap. "
           "For each CPU and selection the options are Direct, auto and the explicit layouts "
           "of d4207ab. The no-options default and any explicit recipe with the same resolved "
           "layout, logical digest, payload sizes and file length as auto are aliases. "
           "Whole-file hashes can differ because [the build ID](https://github.com/FlorentCf/skarve/blob/"
           "d4207abdd091f4b67aad7f8b9edd692af6289c0a/src/skv.rs#L4490-L4501) includes the clock, process and options. "
           "Use the auto measurements for aliases. "
           "The old version, plans and rival projects stay outside this layout model.",
           "The cost is one conversion plus the number of calls times query latency. Each call "
           "reads files again with a warm process. A change to raster values requires a new file. "
           "These are estimates selected after measurement. They are sensitive to small timing "
           "differences and cannot establish superiority on new inputs. Compare the three "
           "build samples, paired savings and pointwise ranges in [layouts.csv](export/layouts.csv) "
           "before applying an extreme crossing. The original 13 rounds also have an observed "
           "prefix check, which never extrapolates beyond those rounds."]
    layouts={(r["case"],r["cpus"],r["selection"],r["engine"]):r for r in report["layouts"] if r["eligible"]}
    for panel in d.BANDS:
        if panel not in report["panels"]:
            continue
        pools=[list(group) for _,group in groupby((r for r in rows if r["panel"]==panel),
                                                key=lambda r:tuple(r[k] for k in KEY))]
        display=[]
        selected=0
        for pool in sorted(pools,key=lambda g:(g[0]["case"],g[0]["cpus"],d.shapes(panel).index(g[0]["selection"]))):
            case,cpu,shape=[pool[0][k] for k in ("case","cpus","selection")]
            for r in pool:
                if r["engine"]=="direct":
                    continue
                other=layouts[case,cpu,shape,r["engine"]]
                must(r["first_vs_direct"]==other["first"],"Different modeled crossing")
                selected+=int(r["engine"]=="auto" and bool(r["first"]))
            display.append([case,cpu,shape,order(pool)])
        lines.extend(["## "+panel.capitalize(),
                      f"Auto is the lowest modeled cost for at least one request count in {selected} "
                      f"of {len(display)} settings. It can beat Direct and still lose to another layout.",
                      grid(["Case","CPUs","Selection","Lowest total cost by call count"],display,text=(0,2,3))])
    return "\n\n".join(lines)+"\n"


def conversion_report(report,rows):
    """Report the full per-case lower envelope and keep conditional costs visible."""
    data=report["panels"]["indexes"]
    pairs=[p for p in report["comparisons"] if p["panel"]=="indexes" and p["kind"]=="external"]
    settings=data["cells"]
    lines=["# Prepared alternatives and reader choices",
           "[Follow-up specification](INDEXES.md) · [Raw records](public/next-indexes) · "
           "[Every measurement](export/cells.csv) · [All conversions](export/builds.csv) · "
           "[Modeled windows](export/windows.csv) · [Ratio inventory](TARGETS.md)",
           "This contributing study uses its own worker. Both versions use the same nine inputs "
           "in each round. The historical exactextract Python wheel is measured with GDAL "
           "and with Rasterio paired with Fiona, Pyogrio or Arrow. For the seven sums, "
           "the row integral either starts with a window of the source or opens a verified "
           "memory-mapped table. For boxes the two-dimensional integral is measured both "
           "ways as well. A separate tiled GeoTIFF is shared by the COG paths.",
           "The query clock assumes that any required file already exists. The paid clock "
           "adds one preparation on each side requiring it. A ratio is paired rival time "
           "divided by target time. Intervals are pointwise. This exploratory comparison "
           "cannot change either of the simultaneous decisions.",
           "## What a conversion costs",
           "Three conversions per setting, in shuffled order. The table shows median wall and "
           "process time in ms, peak MiB and the size of the third verified file. For array "
           "indexes the size includes the matching metadata file. Each repeated value grid "
           "shares the prepared file across the relevant cases at that CPU budget."]
    builds=sorted(data["builds"],key=lambda r:(r["source"],r["cpus"],r["method"]))
    lines.append(grid(["Grid","CPUs","Index","Wall","CPU","Peak MiB","Bytes"],
                      [[r["source"],r["cpus"],r["method"],number(r.get("ms")),number(r.get("cpu_ms")),
                        number(r.get("rss_mib"),1),r.get("bytes")] for r in builds],text=(0,2)))
    groups=[list(group) for _,group in groupby((r for r in rows if r["panel"]=="indexes"),
                                              key=lambda r:tuple(r[k] for k in KEY))]
    sample={tuple(r[k] for k in ("case","cpus","engine")):r for r in settings}
    intervals=[]
    paid=[]
    for group in sorted(groups,key=lambda g:(d.PRIMARY.index(g[0]["case"]),g[0]["cpus"])):
        name,cpu=group[0]["case"],group[0]["cpus"]
        intervals.append([name,cpu,order(group)])
        def clock(k):
            return number(sample.get((name,cpu,k),{}).get("ms"))
        pool=[r for r in pairs if r["case"]==name and r["cpus"]==cpu and r["target"]=="direct" and r["n"]]
        def smallest(kinds):
            ranked=[r for r in pool if r["clock"] in kinds]
            if not ranked:
                return ["—"]*3
            best=min(ranked,key=lambda r:r["ratio"])
            return [best["rival"],number(best["rival_ms"]),number(best["ratio"],4)]
        paid.append([name,cpu,clock("direct"),clock("direct-cog"),clock("auto"),*smallest(("query","total")),
                     *smallest(("all-in","total"))])
    lines.extend(["## Original TIFF, COG and SKV",
                  "The three Skarve columns show query medians. The external reader with the smallest "
                  "paired ratio to Direct is selected for each cost boundary separately. The two "
                  "reported rival medians and ratios use that boundary. Selection is descriptive. "
                  "A dash means no such measurement.",
                  grid(["Case","CPUs","Direct","COG","SKV","Warm rival","ms","Ratio","Paid rival","ms","Ratio"],
                       paid,text=(0,5,8)),
                  "## Lowest estimated total by number of repeat queries",
                  "The following windows are conditional on this study's eligible paths, excluding "
                  "the previous object. Each cost is one conversion plus the number of queries "
                  "times median query latency, including geometry setup on every plan request. "
                  "Only the on-disk input is reusable here. Each interval includes both endpoints. "
                  "A plus sign extends without a modeled upper bound and exact ties are unassigned. "
                  "The original and COG clocks are different storage options. "
                  "See the [layout model](WINDOWS.md) for all SKV recipes on stack workloads.",
                  grid(["Case","CPUs","Least costly path and call count"],intervals,text=(0,2)),
                  "## External median signals by target",
                  "Each count compares paired medians with 20/21. The warm row combines total and "
                  "query. The paid row combines total and all-in. An unconverted comparison "
                  "therefore appears twice, once in each view. These counts must stay separate."])
    counts=[]
    for target in ("direct","auto","plan","plan-skv","direct-cog","plan-cog"):
        for clock,kinds in [("warm",("query","total")),("paid",("all-in","total"))]:
            subset=[r for r in pairs if r["target"]==target and r["clock"] in kinds and r["n"]]
            lost=[r for r in subset if r["loss_over_5"]]
            cells=len({(r["case"],r["cpus"]) for r in lost})
            worst=min(lost,key=lambda r:r["ratio"]) if lost else None
            detail=f'{worst["case"]} · {worst["cpus"]}c · {worst["rival"]}' if worst else "—"
            counts.append([target,clock,len(subset),len(lost),cells,detail,number(worst and worst["ratio"],5)])
    lines.append(grid(["Target","Clock","Eligible","Over 5%","Cells","Smallest ratio","Ratio"],
                      counts,text=(0,1,5)))
    return "\n\n".join(lines)+"\n"
