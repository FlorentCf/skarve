"""Summarize the registered comparisons against any one eligible external setting."""
from __future__ import annotations

from collections import defaultdict
from math import isfinite

from evidence import must
from inference import PLAN


def smallest(tests):
    """Project a simultaneous confidence set onto its minimum coordinate.

    The minimum over fixed rivals is taken AFTER each within-round ratio
    distribution has been summarized by its median. Choosing a rival again in
    every round would be a different estimand.
    """
    must(len({p["rival"] for p in tests}) == len(tests), "Duplicate external setting")
    active = [p for p in tests if p["verdict"] != "excluded"]
    output = dict(eligible=len(active), excluded=[p["rival"] for p in tests if p not in active],
                  confirmation=[p["rival"] for p in active if p["stage"]=="confirmation"],
                  conflicts=[p["rival"] for p in active if p["conflict"]])
    if not active:
        return dict(output,ratio=None,simultaneous=None,minimum_at=[],possible=[],lower_at=[],upper_at=[])
    for p in active:
        bounds = p["simultaneous"]
        must(p["n"] > 0 and bounds and len(bounds)==2 and 0 < bounds[0] <= p["ratio"] <= bounds[1]
             and isfinite(bounds[1]), "Missing or inconsistent simultaneous interval")
    lo = min(p["simultaneous"][0] for p in active)
    hi = min(p["simultaneous"][1] for p in active)
    estimate = min(p["ratio"] for p in active)
    return dict(output,ratio=estimate,simultaneous=[lo,hi],
                minimum_at=[p["rival"] for p in active if p["ratio"]==estimate],
                possible=[p["rival"] for p in active if p["simultaneous"][0]<=hi],
                lower_at=[p["rival"] for p in active if p["simultaneous"][0]==lo],
                upper_at=[p["rival"] for p in active if p["simultaneous"][1]==hi])


def strongest(decisions):
    """Retain the complete external denominator and use only the selected stages."""
    if not decisions:
        return []
    groups = defaultdict(list)
    for p in decisions:
        if p["rival"] in PLAN["comparators"]:
            groups[p["case"],p["cpus"],p["target"]].append(p)
    result = []
    for case in PLAN["workloads"]:
        for budget in PLAN["cpu_budgets"]:
            for target in PLAN["targets"]:
                tests = groups.pop((case,budget,target),[])
                must({t["rival"] for t in tests}==set(PLAN["comparators"]), "Incomplete external group")
                result.append(dict(case=case,cpus=budget,target=target,**smallest(tests)))
    must(not groups, "Extra external groups")
    return result
