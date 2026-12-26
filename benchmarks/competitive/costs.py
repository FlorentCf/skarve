"""Supplementary all-in cost envelopes. Each line is a separate build plus n queries."""
from collections import defaultdict
from fractions import Fraction
import math

from agreement import finite_number
from evidence import must


def strict_window(target, competitors):
    """Integer n >= 1 with a strictly cheaper total than *each* competing line.

    Returns None if there is no such count, or (first,last) with last=None for
    an unlimited upper end. A more expensive build and a faster steady-state
    query can displace an index that was initially cheaper.
    """
    def line(pair):
        if not (all(finite_number(x) for x in pair) and pair[0]>=0 and pair[1]>0):
            raise ValueError("Invalid cost line")
        return tuple(Fraction(str(x)) for x in pair)

    if not competitors:
        raise ValueError("At least one alternative is required")
    base,query = line(target)
    lower,upper = 1,None
    for other in competitors:
        ob,oq = line(other)
        advantage = oq-query
        delta = base-ob
        if advantage>0:
            lower = max(lower,math.floor(delta/advantage)+1)
        elif advantage<0:
            end = math.ceil(delta/advantage)-1
            upper = end if upper is None else min(upper,end)
        elif delta>=0:
            return None
    return None if upper is not None and lower>upper else (lower,upper)


def envelopes(report):
    """Scope is one series, case, CPU budget, clock and inclusion convention.

    Keep medians in the report's own precision. Do not rank timeouts or
    alternate operations. Report a partial comparison when builds are absent.
    """
    def cohort(r):
        return r["series"],r["case"],r["cpus"],r["boundary"]
    prices = {}
    groups = defaultdict(dict)
    for cost in report["costs"]:
        ref = (*cohort(cost),cost["target"])
        price = cost["build_ms"],cost["indexed_ms"]
        must(prices.setdefault(ref,price)==price,"Conflicting price lines")
    for row in report["cells"]:
        if row["eligible"]:
            groups[(*cohort(row),row["semantics"])][row["engine"]] = row

    for keys, group in groups.items():
        series,name,cpus,boundary,semantics = keys
        lines = {}
        for engine,c in group.items():
            if not c["index"]:
                lines[engine] = (0,c["ms"])
            elif keys[:-1]+(engine,) in prices:
                lines[engine] = prices[keys[:-1]+(engine,)]
        for engine,(build,query) in lines.items():
            if not group[engine]["index"]:
                continue
            # A competing configuration from the same package is informative
            # for non-Skarve methods too. State the actual roster each time.
            rivals = {k:v for k,v in lines.items() if k!=engine and not k.startswith("skarve")}
            if not rivals:
                continue
            window = strict_window((build,query),list(rivals.values()))
            missing = sorted(k for k in group if k not in lines and not k.startswith("skarve"))
            scenarios = []
            for n in (1,10,100,1000):
                best = min(rivals,key=lambda k:rivals[k][0]+n*rivals[k][1])
                scenarios.append(dict(queries=n,engine=best,total_ms=rivals[best][0]+n*rivals[best][1],
                                      target_ms=build+n*query))
            yield dict(series=series,case=name,cpus=cpus,boundary=boundary,semantics=semantics,
                       target=engine,build_ms=build,indexed_ms=query,
                       first=window[0] if window else None,last=window[1] if window else None,
                       alternatives=sorted(rivals),unpriced=missing,scenarios=scenarios)
