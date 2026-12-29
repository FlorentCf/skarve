"""Loss inventory and comparisons that preserve run, clock and eligibility boundaries."""
from collections import Counter, defaultdict

import design as d
import readers
from evidence import must
from ledger import csv_text, THRESHOLD


def priority(r):
    """Diagnostic starting points only. End-to-end clocks do not localize a cause."""
    group, t, peer, name = (r[k] for k in ("panel","target","rival","case"))
    if r["clock"]=="all-in" and r.get("target_preparation_ms",0):
        return "raster conversion", "Separate the compiler and verification, then check sustained crossover"
    if peer.endswith("-cog") and not t.endswith("-cog"):
        return "tiled GeoTIFF","Check the retile bill and the same reader on the matching COG"
    if peer in ("numpy-integral","prefix-map"):
        return "prepared sums","Charge the table, check the crossing and rebuild when values change"
    if group=="startup":
        return "cold startup","Split launch, reader imports, first open and shutdown"
    if group in ("fixed","arrivals","bundle","horizon"):
        if r["clock"] in ("reuse","increment"):
            return "fixed-polygon reuse","Count bytes, touched windows and time spent applying weights"
        if t=="plan-disk":
            return "persisted plan","Split ID validation, file write, reload and first application"
        return "fixed-polygon reuse","Compare stencil construction against each cumulative query"
    if group in d.BANDS or group in ("positions","blocks") or name=="landsat":
        if t.startswith("plan"):
            return "plan construction","Split stencil build from the selected-band reads"
        if t in ("auto","skarve-skv"):
            return "multi-band SKV layout","Compare the same selection with plain, grouped and smaller tiles"
        return "multi-band decode","Compare band subsets and decode CPU per sample"
    if t in ("plan","plan-skv"):
        return "plan construction","Separate geometry setup and application on this source"
    if name in ("three","thirty") and t in ("direct","skarve"):
        return "LZW/strip decode","Split directory and prefix work from polygon reduction"
    if r["cpus"]==4 and name in ("drive","retail","hex","admin","boxes"):
        return "multi-core scaling","Check 1 vs 4 CPU use, split balance and total reads"
    if peer=="burn-parquet-index":
        return "fixed-polygon reuse","Include BURN creation and compare full application trajectories"
    if name in ("retail","drive","hex","admin","boxes"):
        return "per-feature geometry/check","Separate feature input, validation, coverage and reduction"
    return "read and reduce","Separate source open, read volume and reduction on the same host"


def labels(rows):
    for r in rows:
        kind,action=priority(r)
        yield dict(**r,project=readers.project(r["rival"]),elapsed_reduction_over_5=r["ratio"]<.95,
                   profile_first=kind,test=action,
                   median_time_gap_ms=r["target_ms"]-r["rival_ms"],
                   paired_slowdown_percent=(1/r["ratio"]-1)*100)


def cell_key(row):
    return tuple(row[k] for k in ("panel","case","selection","cpus","target","clock","horizon"))


def outcomes(report):
    """Count all registered and supplemental contrasts, without mixing kinds or horizons."""
    groups=defaultdict(list)
    keys=("panel","scope","kind","target","clock","horizon")
    for r in (report["primary"]["decisions"] if report["primary"] else [])+report["comparisons"]:
        groups[tuple(r[k] for k in keys)].append(r)
    for idx,rows in groups.items():
        valid=[r for r in rows if r["n"]]
        losses=[r for r in valid if r["loss_over_5"]]
        direction=Counter(r["verdict"] if r["scope"]!="pointwise" else r["pointwise_direction"] for r in valid)
        yield dict(**dict(zip(keys,idx,strict=True)),slots=len(rows),eligible=len(valid),excluded=len(rows)-len(valid),
                   eligible_cells=len({cell_key(r) for r in valid}),losses_over_5=len(losses),
                   loss_cells_over_5=len({cell_key(r) for r in losses}),
                   **{k:direction[k] for k in ("win","loss","equivalent","inconclusive")})


def layout_choices(report):
    """Ex post cost and query sensitivity, including every explicit fallback beating auto by >5%."""
    groups=defaultdict(dict)
    for row in report["layouts"]:
        k=tuple(row[f] for f in ("panel","case","selection","cpus"))
        groups[k][row["engine"]]=row
    for (panel,name,selection,cpu),entries in groups.items():
        auto=entries["auto"]
        identity=dict(panel=panel,case=name,selection=selection,cpus=cpu,run=auto["run"],bands=auto["bands"])
        if not auto["eligible"]:
            yield dict(**identity,eligible=False)
            continue
        base=entries["default"]
        if base["eligible"]:
            must(all(auto[k]==base[k] for k in ("codec","predictor","chunk_edge","payload_layout","band_group",
                                                "logical_digest","bytes")),"Default and explicit auto differ")
        # A default alias or the old engine is not an explicit tuning choice.
        pool=[v for method,v in entries.items() if method not in ("rc-skv","auto","default") and
              v["eligible"] and any(v[k]!=auto[k] for k in ("chunk_edge","predictor","payload_layout","band_group"))]
        for clock in ("query","paid"):
            key="auto_over_"+clock
            best=max(pool,key=lambda v:v[key],default=None)
            matched=[v["engine"] for v in pool if 1/v[key]<THRESHOLD]
            fee=clock=="paid"
            result=dict(**identity,eligible=True,clock=clock,predictor=auto["predictor"],
                        auto_ms=auto["query_ms"]+fee*auto["build_ms"],
                        auto_bytes=auto["bytes"],auto_vs_direct_first=auto.get("first"),
                        controls=len(pool),faster_controls=matched,loss_over_5=bool(matched))
            if best:
                result.update(fastest_ratio_control=best["engine"],control_over_auto=1/best[key],
                              control_ms=best["query_ms"]+fee*best["build_ms"],
                              control_bytes=best["bytes"],control_vs_direct_first=best.get("first"))
            yield result


def versions(report):
    """Same-path, same-host head-to-head comparisons, keeping the raster bill visible."""
    for r in report["comparisons"]:
        if (r["target"],r["rival"]) not in (("direct","rc-direct"),("auto","rc-skv"),("direct-cog","rc-direct-cog")):
            continue
        if r["clock"] not in ("unavailable","total","query","all-in","increment","reuse"):
            continue
        yield r


def combined(report):
    rows=report["comparisons"][:]
    if report["primary"]:
        rows+=report["primary"]["decisions"]
    return rows


def summary(report):
    all_rows=combined(report)
    def total(rows):
        statuses=Counter(r["verdict"] for r in rows)
        return dict(total=len(rows),eligible=sum(r["n"]>0 for r in rows),status=dict(statuses),
                    over5=sum(r["loss_over_5"] for r in rows),
                    cells_over5=len({cell_key(r) for r in rows if r["loss_over_5"]}))
    return dict(panels={g:dict(run=p["meta"]["run"],calls=p["slots"],builds=p["build_slots"],
                               cells=len(p["cells"]),eligible=sum(c["eligible"] for c in p["cells"]))
                        for g,p in report["panels"].items()},
                decisions={s:{k: total([r for r in all_rows if r["kind"]==k and r["scope"]==s])
                              for k in ("external","internal","previous")}
                           for s in ("registered","specialist","pointwise")})


def write(dest,report):
    first=("panel","case","selection","cpus","target","rival","engine","clock","horizon","kind",
           "target_ms","rival_ms","ratio","loss_over_5","scope","verdict","pointwise_direction",
           "pointwise","simultaneous","n","run","profile_first")
    files={"outcomes":list(outcomes(report)),"versions":list(versions(report)),
           "fallbacks":list(layout_choices(report)),"losses":list(labels(report["losses"]))}
    # Small, individually browsable files in addition to the lossless combined download.
    compact=(*first,"project","elapsed_reduction_over_5","target_preparation_ms","rival_preparation_ms",
             "paired_slowdown_percent","test","stage","conflict")
    sections=defaultdict(list)
    for r in files["losses"]:
        section=r["kind"] if r["kind"]!="external" else r["panel"]
        sections[section].append({k:r.get(k) for k in compact})
    for key,rows in sections.items():
        files["losses-"+key]=rows
    for name,rows in files.items():
        (dest/(name+".csv")).write_text(csv_text(rows,first))
    return files
