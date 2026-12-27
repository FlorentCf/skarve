"""Quantify how changing pixel inclusion changes answers, independently of timing."""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
from statistics import median

from agreement import CASES, ROOT
from verify_inputs import check

DEFINITIONS=ROOT/"data/definitions"


def compare(reference, other):
    if list(reference)!=list(other) or not reference:
        raise ValueError("Membership tables need the same ordered zone IDs")
    expected=[]
    observed=[]
    changed=[]
    lost=gained=empty=0
    for name in reference:
        a,=reference[name]
        b,=other[name]
        if (min(a["count"],b["count"])<0 or
                not all(math.isfinite(x[k]) for x in (a,b) for k in ("sum","count")) or
                any(x["count"]==0 and x["sum"]!=0 for x in (a,b))):
            raise ValueError("Invalid membership reference")
        has_a,has_b=a["count"]>0,b["count"]>0
        empty+=not has_b
        lost+=has_a and not has_b
        gained+=has_b and not has_a
        expected.append(a["sum"])
        observed.append(b["sum"])
        if has_a or has_b:
            distance=abs(b["sum"]-a["sum"])
            changed.append((distance/max(1.,abs(a["sum"])),distance,name,a["sum"],b["sum"]))
    if not changed:
        raise ValueError("No supported zones on either side")
    scaled=sorted(x[0] for x in changed)
    worst=max(changed,key=lambda t:t[1])
    denom=math.fsum(map(abs,expected))
    total=math.fsum(x[1] for x in changed)
    return dict(zones=len(reference),empty=empty,lost=lost,gained=gained,union=len(changed),
                reference_sum=math.fsum(expected),observed_sum=math.fsum(observed),
                total_abs_difference=total,normalized_abs=total/denom if denom else None,
                scaled_median=median(scaled),scaled_p95=scaled[math.ceil(.95*len(scaled))-1],
                scaled_max=max(scaled),above_1e_5=sum(d>1e-5 for d in scaled),
                largest_absolute=dict(zone=worst[2],difference=worst[1],reference=worst[3],observed=worst[4]))


def report(work):
    refs=json.loads((DEFINITIONS/"planar.json").read_bytes())
    rules=json.loads((DEFINITIONS/"discrete.json").read_bytes())
    results={}
    for name in ("hex","boxes"):
        path=work/"ref"/(name+".json")
        check(path,refs[name]["sha256"])
        target=json.loads(path.read_bytes())
        if len(target)!=CASES[name]["count"]:
            raise ValueError("Unexpected count")
        result=dict(fractional_empty=sum(r[0]["count"]==0 for r in target.values()))
        for rule in ("center","touch","hybrid"):
            src=work/"discrete"/rule/(name+".json")
            check(src,rules[rule][name])
            result[rule]=compare(target,json.loads(src.read_bytes()))
        results[name]=result
    return json.dumps(results,indent=2,allow_nan=False)+"\n"


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--work",required=True,type=Path)
    p.add_argument("--check",action="store_true")
    args=p.parse_args()
    observed=report(args.work)
    if args.check:
        if observed!=(DEFINITIONS/"membership.json").read_text():
            raise SystemExit("Different pixel inclusion effects")
    else:
        print(observed,end="")
