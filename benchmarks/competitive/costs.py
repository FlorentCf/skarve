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
            all_options = strict_window((build,query),[v for k,v in lines.items() if k!=engine])
            missing = sorted(k for k in group if k not in lines and not k.startswith("skarve"))
            scenarios = []
            for n in (1,10,100,1000):
                best = min(rivals,key=lambda k:rivals[k][0]+n*rivals[k][1])
                scenarios.append(dict(queries=n,engine=best,total_ms=rivals[best][0]+n*rivals[best][1],
                                      target_ms=build+n*query))
            yield dict(series=series,case=name,cpus=cpus,boundary=boundary,semantics=semantics,
                       target=engine,build_ms=build,indexed_ms=query,
                       first=window[0] if window else None,last=window[1] if window else None,
                       first_all=all_options[0] if all_options else None,
                       last_all=all_options[1] if all_options else None,
                       priced_all=sorted(lines),unpriced_all=sorted(group.keys()-lines.keys()),
                       alternatives=sorted(rivals),unpriced=missing,scenarios=scenarios)


def cheaper_counts(build, rival, saving):
    """Counts n with build - rival < n * saving at the given per-call difference."""
    if not all(finite_number(x) for x in (build,rival,saving)) or min(build,rival)<0:
        raise ValueError("Invalid format price")
    delta = Fraction(str(build))-Fraction(str(rival))
    rate = Fraction(str(saving))
    if rate>0:
        return [max(1,delta//rate+1),None]
    if rate==0:
        return [1,None] if delta<0 else [None,None]
    stop = math.ceil(delta/rate)-1
    return [1,stop] if stop>=1 else [None,None]


def format_choices(data):
    """Price all matched input formats, including competing Skarve options."""
    names = ("cog","tiles","retiled","strips","owned")
    for report in sorted((s for s in data["series"] if s.get("study") in names),
                         key=lambda r:names.index(r["study"])):
        owned = report["study"]=="owned"
        groups = defaultdict(dict)
        for c in report["cells"]:
            must(c["semantics"]=="Planar fractional" and c["boundary"]=="warm-files",
                 "Format comparison changed inclusion or clock")
            groups[c["case"],c["cpus"]][c["engine"]] = c
        for (case,cpu),cells in groups.items():
            def here(c):
                return c["case"]==case and c["cpus"]==cpu

            prices = {c["target"]:c for c in report["costs"] if here(c)}
            skv = "skarve-skv"
            cog = "skarve" if owned else "skarve-cog"
            must(cog in cells and cells[cog]["index"]!=owned and cells[skv]["index"],
                 "Inconsistent starting file")
            pair, = (r for r in report["pairs"] if here(r) and r["target"]==skv and r["rival"]==cog)
            active = {k:c for k,c in cells.items() if c["eligible"]}
            must(all(c["index"]==(k in prices) for k,c in active.items()), "Missing or unexpected charge")
            lines = {k:(prices[k]["build_ms"] if c["index"] else 0,c["ms"]) for k,c in active.items()}

            def window(a,others):
                if a not in lines or not others:
                    return [None,None]
                result = strict_window(lines[a],[lines[o] for o in others])
                return list(result) if result else [None,None]

            def first(choices):
                return min(choices,key=lambda k:active[k]["ms"],default=None)

            direct = first(k for k in active if not k.startswith("skarve") and not cells[k]["index"])
            best_cog = first(k for k in active if not k.startswith("skarve") and
                             (not cells[k]["index"] if owned else k.endswith("-cog")))
            row = dict(series=report["name"], study=report["study"], case=case, cpus=cpu,
                       source="Existing COG" if owned else "Original TIFF", cog_reader=cog,
                       direct_ms=active.get("skarve",{}).get("ms"),
                       rival=direct,rival_ms=active[direct]["ms"] if direct else None,
                       rival_cog=best_cog,rival_cog_ms=active[best_cog]["ms"] if best_cog else None,
                       n=pair["n"],ratio=pair.get("ratio"),pointwise=pair.get("pointwise"),
                       eligible=sorted(active),excluded=sorted(set(cells)-set(active)))
            for key,engine,other in (("skv",skv,cog),("cog",cog,skv)):
                cost = prices.get(engine,{})
                this = lines.get(engine)
                row[key+"_ms"] = this[1] if this else None
                row[key+"_build_ms"] = this[0] if this else None
                row[key+"_extra_bytes"] = cost.get("bytes",0 if engine in active else None)
                row[key+"_vs_other"] = window(engine,[other] if other in lines else [])
                row[key+"_vs_all"] = window(engine,[k for k in lines if k!=engine])
            if pair["n"]:
                row.update(paired_saving_ms=pair["paired_saving_ms"],saving_pointwise=pair["saving_pointwise"])
                low,high = pair["saving_pointwise"]
                for suffix,saving in (("low",low),("median",pair["paired_saving_ms"]),("high",high)):
                    row["skv_at_"+suffix]=cheaper_counts(row["skv_build_ms"],row["cog_build_ms"],saving)
            row["scenarios"] = []
            for n in (1,10,100,1000):
                totals = {k:b+n*q for k,(b,q) in lines.items()}
                lowest = min(totals.values(),default=None)
                row["scenarios"].append(dict(uses=n,ms=lowest,
                    engines=sorted(k for k,v in totals.items() if v==lowest)))
            yield row
