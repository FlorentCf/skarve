"""Expose every external advantage, including raw median reversals and cheaper builds.

Only study.resolve chooses which pairs count as registered evidence. This view
keeps both stages and all other studies visible without upgrading any of them.
"""
from __future__ import annotations

from costs import strict_window
from evidence import must
from inference import LOW

RESOURCES = ("rss_mib","cpu_ms","logical_read","physical_read","requests","transferred")


def signature(row):
    return tuple(row[k] for k in ("series","case","cpus","target","rival"))


def skarve(name):
    return name=="skarve" or name.startswith("skarve-")


def ledger(report):
    """Get same-clock intercepts without inventing costs for an unpriced index."""
    prices = {}
    for c in report["costs"]:
        key = c["case"],c["cpus"],c["target"]
        price = c["build_ms"],c["bytes"],c["cost_scope"]
        must(prices.setdefault(key,price)==price,"Conflicting preprocessing costs")
    return prices


def measured_cost(cell, prices):
    if cell.get("boundary")=="reuse":
        # A session already includes one build and many queries. Repeating
        # that total cannot recover the price of an individual future call.
        return (cell.get("build_ms",0 if not cell["index"] else None),cell.get("built_bytes"),
                "included in session")
    if not cell["index"]:
        return (0,0,"direct")
    return prices.get((cell["case"],cell["cpus"],cell["engine"]),(None,None,None))


def lower(a,b):
    if a is not None and b is not None:
        return b < a
    return None


def inspect_pair(pair, a, b, prices, resolved):
    used = signature(pair) in resolved
    paired = pair["n"]>0
    must(pair["boundary"]==a["boundary"]==b["boundary"],"Different clocks")
    comparable = a["semantics"]==b["semantics"]=="Planar fractional"
    must(not paired or (a["eligible"] and b["eligible"] and comparable),"Unmatched external pair")
    decision = pair["verdict"] if used else None
    pointwise = pair.get("pointwise")
    status = ("registered" if used else "additional stage" if pair["stage"] in ("primary","confirmation")
              else "exploratory")
    out = dict(pair,role=status,decision=decision,supported_loss=decision=="loss",
               rival_lower_median=lower(a["ms"],b["ms"]) if paired else None,
               rival_lower_paired=pair["ratio"]<1 if paired else None,
               upper_below_margin=pointwise[-1]<LOW if paired and pointwise else None,
               rival_only_valid=bool(comparable and not a["eligible"] and b["eligible"]),
               raster=a["raster"],target_semantics=a["semantics"],rival_semantics=b["semantics"])
    lines = []
    for tag,c in (("target",a),("rival",b)):
        build, size, scope = measured_cost(c,prices)
        out.update({f"{tag}_{k}":c.get(k) for k in ("ms","index","status","reason",*RESOURCES)})
        out.update({tag+"_build_ms":build,tag+"_extra_bytes":size,tag+"_cost_scope":scope})
        if paired and build is not None and c["boundary"]!="reuse":
            lines.append((build,c["ms"]))
    window = strict_window(lines[1],[lines[0]]) if len(lines)==2 else None
    out.update(priced=len(lines)==2,
               rival_cheaper_from=window[0] if window else None,
               rival_cheaper_through=window[1] if window else None)
    for n,key in [(1,"one"),(100,"100"),(1000,"1000")]:
        out["rival_cheaper_at_"+key] = (bool(window and window[0]<=n and
            (window[1] is None or n<=window[1])) if len(lines)==2 else None)
    # A wrapper's RSS alone is not the peak of a service, database, or child command.
    separate = any(c.get("server_rss_mib") is not None or c.get("command_rss_mib") is not None
                   or c.get("pool_upper_mib") is not None or c["engine"].startswith("postgis-") for c in (a,b))
    resources = []
    for k in RESOURCES:
        if paired and lower(a.get(k),b.get(k)):
            if separate and k in ("rss_mib","logical_read","physical_read"):
                continue
            resources.append(k)
    out.update(smaller_counters=resources,separate_process=separate)
    return out


def external(data):
    resolved = set(map(signature,data["decisions"]))
    seen = set()
    for report in data["series"]:
        cells = {(c["case"],c["cpus"],c["engine"]):c for c in report["cells"]}
        prices = ledger(report)
        expected = {(report["name"],case,cpu,target,rival) for case,cpu,target in cells if skarve(target)
                    for other,budget,rival in cells if not skarve(rival) and (case,cpu)==(other,budget)}
        for p in report["pairs"]:
            if not skarve(p["target"]) or skarve(p["rival"]):
                continue
            key = p["case"],p["cpus"]
            must(signature(p) not in seen,"Duplicate external comparison")
            seen.add(signature(p))
            a,b = (cells[(*key,p[k])] for k in ("target","rival"))
            yield dict(study=report["study"],**inspect_pair(p,a,b,prices,resolved))
        must(expected <= seen,"An external comparison is missing")
    missing = {x for x in resolved if not skarve(x[-1])} - seen
    must(not missing,"A registered comparison is absent from the log")


def faster(row):
    """Either direction measure is sufficient for listing, never for a verdict."""
    return bool(row["supported_loss"] or row["rival_lower_median"] or row["rival_lower_paired"])


def advantage(row):
    return bool(faster(row) or row["smaller_counters"] or row["rival_cheaper_from"] is not None
                or row["rival_only_valid"])
