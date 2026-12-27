"""Bound what a prepared SKV could save across any mix of three requests.

The arithmetic uses the same prices as the dashboard, in nanoseconds.
It describes the sampled medians, without an inference on future costs.
"""
from __future__ import annotations

from collections import defaultdict
from fractions import Fraction
from itertools import combinations
from statistics import median

from costs import strict_window
from evidence import must
from workload_mix import evaluate, nanos, workloads


SKV = "skarve-skv"
COG = "skarve-cog"
MAP = "prefix-map"


def bound(target,left,right):
    """Minimize the largest of the componentwise ratios of two blended bills.

    min(L,R) <= w*L + (1-w)*R. A componentwise upper bound on this
    expression relative to the target also bounds the best alternative
    for *every* nonnegative combination of the components. No user has
    to buy both alternatives. This is just an inequality between costs.
    """
    must(len(target)==len(left)==len(right)>0 and all(type(t) is int and t>0 for t in target)
         and all(type(t) is int and t>=0 for t in (*left,*right)), "Invalid bill vectors")
    lines = [(Fraction(a-b,t),Fraction(b,t)) for t,a,b in zip(target,left,right)]
    # A maximum of affine functions is piecewise linear. It has a minimum
    # at an endpoint or an intersection, even with parallel or equal lines.
    weights = {Fraction(0),Fraction(1)}
    for (a,b),(c,d) in combinations(lines,2):
        if a!=c:
            w = (d-b)/(a-c)
            if 0<w<1:
                weights.add(w)
    return min((max(m*w+b for m,b in lines),w) for w in weights)


def omission_prices(raw):
    """Whole paired rounds. Doubled nanoseconds keep even-sample medians exact."""
    must(len(raw)==13 and all(type(x) is int and x>0 for x in raw),"Expected 13 paired prices")
    yield 2*median(raw)
    for i in range(len(raw)):
        selected=sorted(raw[:i]+raw[i+1:])
        yield selected[5]+selected[6]


def summarize(group,prices,calls):
    cases = group["cases"]
    must([s.split("_",1)[1] for s in cases]==["three","thirty","stores"] and group["cpus"]==4,
         "Unknown transfer mix")
    rows = {r["engine"]:[r["build_ns"],*r["query_ns"]] for r in group["readers"]}
    must(len(rows)==18 and set(prices)==set(rows) and all(None not in v for v in rows.values()),
         "Missing or unpriced transfer option")
    for k,bill in rows.items():
        must(median(prices[k])==bill[0],"Different build prices")
    ceiling,w = bound(rows[SKV],rows[MAP],rows[COG])
    # Deliberately favor SKV in the build sensitivity. Compare the fastest
    # SKV build to the slowest builds of the other methods on this host.
    optimistic = {k:2*(min(v) if k==SKV else max(v)) for k,v in prices.items()}
    def ratio(options):
        return (w*options[MAP]+(1-w)*options[COG])/options[SKV]
    upper = ratio(optimistic)
    checks = {}
    for j,case in enumerate(cases,1):
        estimates = {k:list(omission_prices([calls[case,k,t] for t in range(1,14)])) for k in rows}
        # The source tables print eight significant digits. The per-round
        # counter review retains integer ns. Require exact agreement for
        # all prices used in the bound and the published precision elsewhere.
        for key,bill in rows.items():
            residual = abs(2*bill[j]-estimates[key][0])
            limit = 0 if key in (MAP,COG,SKV) else 2*(0.51+5.1e-8*bill[j])
            must(residual<=limit,"Mismatch with the public trial clocks")
        undercut = []
        for i in range(14):
            amounts = {k:v[i] for k,v in estimates.items()}
            upper = max(upper,ratio(amounts))
            lines = {k:(optimistic[k],amounts[k]) for k in rows}
            window = strict_window(lines.pop(SKV),list(lines.values()))
            if window:
                undercut.append(dict(omit=i,first=window[0],last=window[1]))
        checks[case] = undercut
    # A concrete counterexample is stronger than failure to prove a bound.
    example = [4,1,0]
    trial = next(x for x in evaluate(group,example) if x["engine"]==SKV)
    return dict(series=group["series"],raster=group["raster"],cpus=group["cpus"],cases=cases,
                target=SKV,reader_a=MAP,reader_b=COG,price_unit="ns",
                target_prices=rows[SKV],prices_a=rows[MAP],prices_b=rows[COG],
                a_weight=str(w),ceiling=str(ceiling),ceiling_ratio=float(ceiling),
                sensitivity_ceiling=str(upper),sensitivity_ratio=float(upper),
                target_windows_favored_builds=checks,example=example,
                example_first=trial["first_mix"],example_last=trial["last_mix"])


def results(data):
    import public_calls
    sources = [s for s in data["series"] if s["study"]=="strips" and "counter_run" in s]
    if not sources:
        return
    study = dict(series=sources)
    raw = defaultdict(dict)
    for r in public_calls.export_rows(study):
        if r["rep"]==0:
            continue
        key = r["case"],r["engine"],r["rep"]
        table = raw[r["series"]]
        must(r["cpus"]==4 and r["status"]=="ok" and key not in table,"Invalid strip comparison")
        table[key] = r["elapsed_ns"]
    cost = {}
    for s in sources:
        for r in s["costs"]:
            key = s["name"],r["case"],r["target"]
            prices = tuple(nanos(x) for x in r["build_samples_ms"])
            must(len(prices)==3 and cost.setdefault(key,prices)==prices,"Inconsistent strip builds")
    for group in workloads(study):
        series = group["series"]
        prices = {}
        for reader in group["readers"]:
            key = reader["engine"]
            for case in group["cases"]:
                samples = cost.get((series,case,key),(0,0,0))
                must(prices.setdefault(key,samples)==samples,"Different builds in mixed requests")
        yield summarize(group,prices,raw[series])
