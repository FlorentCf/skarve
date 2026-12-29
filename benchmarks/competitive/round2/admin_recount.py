"""Price every eligible Rwanda comparison independently from the recorded decimals."""
from collections import defaultdict
from fractions import Fraction
import json
from pathlib import Path

from recount import mid, interval, equivalent, decision, LIMIT, require

HERE=Path(__file__).resolve().parent
ALIASES={"rc-direct":"prior-direct","rc-skv":"prior-auto","rc-plan":"prior-plan","rc-plan-skv":"prior-plan-skv"}
SKV={"auto":"auto","plan-skv":"auto","prior-auto":"prior-auto","prior-plan-skv":"prior-auto"}
PLANS={"plan","plan-skv","native-disk","prior-plan","prior-plan-skv"}
OPS=PLANS|{"terrio-reducer","geohalo-ram","extractrs-ram"}


def clocks():
    data=json.loads((HERE/"public/round-admin/probes.json").read_bytes(),parse_float=Fraction)["results"]
    groups=defaultdict(dict)
    fees=defaultdict(list)
    for row in data["builds"]:
        name=ALIASES.get(row["key"],row["key"])
        require(row["status"]=="ok" and row["ms"]>0,"conversion")
        fees[row["cpus"],name].append(row["ms"])
    require(len(fees)==4 and all(len(times)==3 for times in fees.values()),"fees")
    for row in data["trials"]:
        panel=row["stage"].split("/")[-1]
        name=ALIASES.get(row["engine"],row["engine"])
        group=groups[panel,row["cpus"],name]
        require(row["rep"] not in group and row["ok"] and row["status"]=="ok" and
                row["check"]["valid"] and row["check"]["mismatches"]==row["check"]["null_mismatches"]==0 and
                row["check"]["max_scaled"]<=Fraction(1,100000),"complete valid admin row")
        group[row["rep"]]=row
    require(len(groups)==62,"admin settings")
    results={}
    for key,rows in groups.items():
        panel,cpu,name=key
        n=13 if panel=="primary" else 21
        require(rows.keys()==set(range(n+1)),key)
        build=mid(fees[cpu,SKV[name]]) if name in SKV else 0
        data=[rows[i] for i in range(1,n+1)]
        times=[r.get("query_ms",[])+[r["ms"]] for r in data]
        require(all(len(s)==(1 if n==13 else 4) and all(t>p for p,t in zip([0]+s,s)) for s in times),key)
        results[key]=(times,build,[r.get("build_ms") for r in data])
    return results


def price(record,clock,h):
    times,fee,build=record
    if clock=="reuse":
        return [mid([b-a for a,b in zip(s,s[1:])]) for s in times]
    if clock=="build":
        return build
    return [s[h-1]+(fee if clock=="all-in" else 0) for s in times]


def check(rows):
    by=clocks()
    expected=set()
    for (group,cpu,target),left in by.items():
        if target not in ("plan","plan-skv","direct","auto","native-disk"):
            continue
        for (g,c,right),other in by.items():
            if (group,cpu)!=(g,c) or target==right:
                continue
            k=group,cpu,target,right
            for clock in (("query","all-in") if left[1] or other[1] else ("total",)):
                for h in range(1,5 if g=="fixed" else 2):
                    expected.add((*k,clock,h))
            if group=="fixed":
                expected.add((*k,"reuse",0))
            if target in PLANS and right in OPS:
                expected.add((*k,"build",0))
    for row in rows:
        key=tuple(row[k] for k in ("panel","cpus","target","rival","clock","horizon"))
        require(key in expected,key)
        expected.remove(key)
        group,cpu,target,rival,clock,h=key
        a,b=[price(by[group,cpu,k],clock,h) for k in (target,rival)]
        ratios=sorted(Fraction(y)/Fraction(x) for x,y in zip(a,b,strict=True))
        bounds=interval(ratios,1)
        require(len(a)==row["n"] and row["verdict"]=="descriptive" and
                equivalent(mid(a),row["target_ms"]) and equivalent(mid(b),row["rival_ms"]) and
                equivalent(mid(ratios),row["ratio"]) and (mid(ratios)<LIMIT)==row["loss_over_5"] and
                decision(*bounds)==row["pointwise_direction"] and
                all(equivalent(x,y) for x,y in zip(bounds,row["pointwise"],strict=True)),key)
    require(not expected and len(rows)==1108,"missing admin pairs")
    return len(rows)
