"""What if several request shapes share the same source between updates?"""
from __future__ import annotations

from collections import defaultdict
from decimal import Decimal, ROUND_HALF_UP

from agreement import finite_number
from costs import strict_window
from evidence import must

# Restrict the calculator to shared-file experiments with one verified bill per
# method. A fixed polygon operator cannot be shared across different geometries.
STUDIES = ("primary", "full", "temporal", "planar", "recipes", "rust", "tiles", "retiled",
           "owned", "population", "layouts", "transfer", "strips", "nested")
GRIDS = {"pop.tif", "pop-cog.tif", "worldpop_bel_100m", "worldpop_bel_20band",
         "cri_ppp_2020_UNadj", "lka_ppp_2020_UNadj", "mwi_ppp_2020_UNadj"}
LIMIT = 1_000_000


def nanos(ms):
    must(finite_number(ms) and ms > 0, "Invalid price")
    ns = int((Decimal(str(ms))*1_000_000).to_integral_value(rounding=ROUND_HALF_UP))
    must(0 < ns < 2**53, "Price outside the exact dashboard input range")
    return ns


def workloads(data):
    for report in sorted((s for s in data["series"] if s["study"] in STUDIES),
                         key=lambda r: STUDIES.index(r["study"])):
        costs = {}
        for price in report["costs"]:
            k = price["case"], price["cpus"], price["target"]
            amount = nanos(price["build_ms"]), price["bytes"], nanos(price["indexed_ms"])
            must(costs.setdefault(k, amount) == amount, "Conflicting preparation prices")
        groups = defaultdict(list)
        for c in report["cells"]:
            if report["study"]=="nested" and c["cpus"]!=4:
                # All query budgets use the same four-CPU prepared files.
                continue
            if c["raster"] in GRIDS:
                must(c["series"] == report["name"] and c["boundary"] == "warm-files",
                     "Unexpected source or clock for a mixed workload")
                groups[c["raster"], c["cpus"]].append(c)
        for (raster, n), group in groups.items():
            cases = list(dict.fromkeys(c["case"] for c in group))
            if len(cases) < 2:
                continue
            engines = list(dict.fromkeys(c["engine"] for c in group))
            table = {(c["case"], c["engine"]): c for c in group}
            must(len(group) == len(table) == len(cases)*len(engines), "Incomplete mixed roster")
            options = []
            for engine in engines:
                lines = []
                errors = []
                prices = set()
                for case in cases:
                    row = table[case, engine]
                    ms = None
                    error = None
                    if not row["eligible"]:
                        error = row.get("reason") or row["status"]
                    else:
                        must(row["semantics"] == "Planar fractional", "Unexpected inclusion rule")
                        bill = costs.get((case, n, engine))
                        if row["index"] and bill is None:
                            error = "Missing preparation price"
                        else:
                            ms = nanos(row["ms"])
                            must(bool(bill) == row["index"] and (not bill or bill[2] == ms),
                                 "Unexpected preparation or mismatched clock")
                            prices.add(bill[:2] if bill else (0, 0))
                    lines.append(ms)
                    errors.append(error)
                must(len(prices) <= 1, "Cannot share different builds across requests")
                build, size = next(iter(prices), (None, None))
                options.append(dict(engine=engine, build_ns=build, bytes=size, query_ns=lines, errors=errors))
            yield dict(series=report["name"], study=report["study"], raster=raster, cpus=n,
                       cases=cases, readers=options)


def evaluate(group, counts):
    """Price one reader for the whole mix. A window is in repetitions of this mix."""
    must(len(counts)==len(group["cases"]) and all(type(n) is int and 0<=n<=LIMIT for n in counts)
         and any(counts), "Supply a positive mix of whole calls")
    selected = [(i,n) for i,n in enumerate(counts) if n]
    lines = {}
    excluded = {}
    for item in group["readers"]:
        costs = item["query_ns"]
        errors = [group["cases"][i]+": "+item["errors"][i] for i,n in selected if costs[i] is None]
        if errors:
            excluded[item["engine"]] = errors
        else:
            lines[item["engine"]] = (item["build_ns"], sum(costs[i]*n for i,n in selected))
    for item in group["readers"]:
        engine = item["engine"]
        bill, queries = lines.get(engine, (None, None))
        priced = queries is not None
        window = None
        if priced and len(lines)>1:
            window = strict_window(lines[engine], [v for k,v in lines.items() if k!=engine])
        yield dict(series=group["series"], case_counts=dict(zip(group["cases"],counts)),
                   cpus=group["cpus"], raster=group["raster"], engine=engine,
                   available=priced, reasons=excluded.get(engine,[]), bytes=item["bytes"] if priced else None,
                   build_ns=bill, queries_ns=queries, total_ns=bill+queries if priced else None,
                   first_mix=window[0] if window else None, last_mix=window[1] if window else None)


def examples(data):
    for group in workloads(data):
        yield from evaluate(group, [1]*len(group["cases"]))
