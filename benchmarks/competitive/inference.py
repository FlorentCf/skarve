"""Sign intervals and cost accounting. No third-party statistical dependency."""
from __future__ import annotations

from fractions import Fraction
import math
from statistics import median

from agreement import REG, finite_number


PLAN = REG["primary"]
LOW, HIGH = PLAN["equivalence"]
STAGES = ("primary", "confirmation")


def index(n, alpha=Fraction(1, 20)):
    """Largest one-based endpoint rank with equal binomial tails <= alpha."""
    alpha = Fraction(str(alpha))
    if not 0 < alpha < 1:
        raise ValueError("Invalid error level")
    if type(n) is not int or n < 0:
        raise ValueError("Invalid sample size")
    tail, best = 0, 0
    for i in range(1, n//2 + 1):
        tail += math.comb(n, i-1)
        if 2*tail*alpha.denominator > (1 << n)*alpha.numerator:
            break
        best = i
    return best


def bounds(values, alpha=Fraction(1, 20)):
    if not all(finite_number(x) for x in values):
        raise ValueError("Nonfinite observation")
    k = index(len(values), alpha)
    ordered = sorted(values)
    return [ordered[k-1], ordered[-k]] if k else None


def decision(interval):
    if not interval:
        return "inconclusive"
    lo, hi = interval
    if not (finite_number(lo) and finite_number(hi) and 0 < lo <= hi):
        raise ValueError("Invalid ratio interval")
    if lo > HIGH:
        return "win"
    if hi < LOW:
        return "loss"
    if lo >= LOW and hi <= HIGH:
        return "equivalent"
    return "inconclusive"


def savings(target, comparator):
    """Matched competitor minus target times. A positive value saves time on the target."""
    if not target or target.keys()!=comparator.keys():
        raise ValueError("Mismatched call schedules")
    values = [float(Fraction(str(comparator[i]))-Fraction(str(target[i]))) for i in target]
    return dict(paired_saving_ms=median(values),saving_pointwise=bounds(values))


def paired(target, comparator, stage, planned):
    """Only complete matched rounds qualify. Never drop malformed observations."""
    if stage in STAGES:
        expected = PLAN["repetitions"] if stage == "primary" else PLAN["extra_pairs"]
        if planned != expected:
            raise ValueError("Unexpected confirmatory sample size")
    if (planned < 1 or set(target) != set(range(1, planned+1)) or set(target) != set(comparator)
            or not all(type(k) is int for k in (*target, *comparator))
            or not all(finite_number(v) and v > 0 for v in (*target.values(), *comparator.values()))):
        return dict(n=0, verdict="excluded", reason="Incomplete, invalid or unmatched pairs")
    ratios = [comparator[i] / target[i] for i in range(1, planned+1)]
    if not all(finite_number(v) and v > 0 for v in ratios):
        return dict(n=0, verdict="excluded", reason="Nonfinite or zero ratio")
    pointwise = bounds(ratios)
    adjusted, verdict = None, "descriptive"
    if stage in STAGES:
        alpha = Fraction(str(PLAN["stage_alpha"][STAGES.index(stage)])) / PLAN["family_size"]
        adjusted = bounds(ratios, alpha)
        verdict = decision(adjusted)
    return dict(n=planned, ratio=median(ratios), pointwise=pointwise, simultaneous=adjusted,
                **savings(target,comparator),
                verdict=verdict, lower_time_pairs=sum(v > 1 for v in ratios))


def triggered(row):
    return (row.get("stage") == "primary" and row.get("cpus") == 4
            and row.get("case") in ("three", "thirty", "retail")
            and row.get("verdict") == "inconclusive" and .8 <= row["ratio"] <= 1.25)


def first_cheaper(build, indexed, direct):
    """Strictly lower total, even for an exactly integral break-even point."""
    if not (all(finite_number(x) for x in (build, indexed, direct)) and build >= 0 and min(direct, indexed) > 0):
        raise ValueError("Invalid cost")
    if direct <= indexed:
        return None
    b, i, d = (Fraction(str(x)) for x in (build, indexed, direct))
    return b // (d - i) + 1


def crossover(builds, indexed, direct):
    """Estimates from costs on one host. The min/max across builds is not a CI."""
    if not indexed or set(direct) != set(indexed) or set(direct) != set(range(1, len(indexed)+1)):
        raise ValueError("Unmatched samples")
    if not builds or any(not finite_number(t) or t <= 0 for t in (*builds, *indexed.values(), *direct.values())):
        raise ValueError("Invalid sampled cost")
    b, i, d = median(builds), median(indexed.values()), median(direct.values())
    paired_info = savings(indexed,direct)

    def at(saving):
        return Fraction(str(b))//Fraction(str(saving))+1 if saving>0 else None

    # This alternative estimand holds the build price fixed. It is separate
    # from the scenario using the difference between two marginal medians.
    pointwise = paired_info["saving_pointwise"]
    paired_info.update(paired_first=at(paired_info["paired_saving_ms"]),
                       paired_range=[at(pointwise[1]),at(pointwise[0])] if pointwise else None)
    running = -b
    earlier = []
    for k in sorted(indexed):
        running += direct[k]-indexed[k]
        if running > 0:
            earlier.append(k)
    return dict(build_ms=b, build_samples_ms=list(builds), indexed_ms=i, direct_ms=d,
                first=first_cheaper(b, i, d), **paired_info,
                by_build=[first_cheaper(cost, i, d) for cost in sorted(builds)],
                amortized_1=b+i, amortized_10=b/10+i, amortized_100=b/100+i,
                first_observed=earlier[0] if earlier else None, observed_n=len(direct),
                saving_at_n=running)
