"""Recompute all 1,024 cumulative medians and every change of order from nanoseconds."""
from collections import defaultdict
from fractions import Fraction
from itertools import product
from statistics import median
import json

import design as d
from contract import HERE
from gate_review import authenticate
from agreement import CASES, MANIFEST
from evidence import must, read_json
import horizon
import ledger
import recount
from session_review import crossings


def runs(flag):
    """Inclusive runs of true values in a one-based sequence."""
    ranges=[]
    for i,x in enumerate(flag,1):
        if not x:
            continue
        if ranges and ranges[-1][-1]==i-1:
            ranges[-1][-1]=i
        else:
            ranges.append([i,i])
    return ranges


def verify(meta,raw):
    src=CASES["admin"]
    must(raw["raster"]==MANIFEST["rasters"][src["raster"]]["sha256"] and raw["geometry"]==src["geojson_sha256"]
         and raw["reference"]==read_json(HERE.parent/"data/definitions/planar.json")["admin"]["sha256"],
         "Changed admin answers")
    schedule=((cpu,i,pos,k) for cpu in (4,1) for i in range(14)
              for pos,k in enumerate(horizon.order(cpu,i)))
    groups=defaultdict(list)
    for (cpu,i,pos,key),record in zip(schedule,raw["trials"],strict=True):
        must((cpu,i,pos,key)==tuple(record[k] for k in ("cpus","round","position","engine")),
             "Unmatched long session")
        groups[cpu,key].append(record)
        if not record.get("ok"):
            continue
        times=record["times_ns"]
        must(record["rep"]==i and record["calls"]==len(times)==1024 and record["slots"]==416*1024 and
             record["open_inputs_after"]==0 and 0<=record["worst"]<=1e-5 and len(record["digests"])>=1 and
             record["observed"] and set(record["observed"])<=set(meta["cpu_ids"][:cpu]) and
             all(type(t) is int and s<t for s,t in zip([0]+times,times)),"Invalid sequence")
        costs=["build_ms"]
        if key in ("plan-disk","geohalo-npz"):
            costs+=["serialize_ms","load_ms","validation_ms"]
            must(record["file_bytes"]>0 and record["side_bytes"]>0,"Unpriced disk plan")
        must(all(record[k]>0 for k in costs) and sum(record[k] for k in costs)<times[0]/1e6,
             "Missing setup")
        if key.startswith("plan"):
            must(record["mapped"] and record["retained_bytes"]>0,"Wrong plan")
    must(len(groups)==12 and len(raw["trials"])==168,"Unexpected trajectories")
    return groups


def score():
    meta,raw=authenticate("next-horizon")
    groups=verify(meta,raw)
    out,table=[],[]
    for cpu,method in product((1,4),d.REUSE):
        if method=="plan":
            continue
        a,b=[groups[cpu,k] for k in ("plan",method)]
        bad=[r for r in a+b if not r.get("ok")]
        row=dict(panel="horizon",run=meta["run"],case="admin",selection="all",cpus=cpu,target="plan",rival=method,
                 kind="internal" if method=="plan-disk" else "external",clock="total",scope="pointwise")
        if bad:
            out.append(dict(**row,eligible=False,reason=bad[0]))
            continue
        indices=[]
        for i in range(1024):
            t,u=([r["times_ns"][i] for r in seq[1:]] for seq in (a,b))
            comp=ledger.pair([n/1e6 for n in t],[n/1e6 for n in u])
            ratios=sorted(Fraction(y,x) for x,y in zip(t,u,strict=True))
            band=recount.interval(ratios,1)
            must(recount.equivalent(comp["ratio"],ratios[6]) and
                 all(recount.equivalent(x,y) for x,y in zip(comp["pointwise"],band,strict=True)) and
                 recount.decision(*band)==comp["pointwise_direction"] and
                 (ratios[6]<recount.LIMIT)==comp["loss_over_5"], "Inconsistent cost direction")
            indices.append(dict(**row,horizon=i+1,**comp))
        table.extend(indices)
        leads=[r["ratio"]>1 for r in indices]
        losses=[r["loss_over_5"] for r in indices]
        first,sustained=crossings(leads)
        out.append(dict(**row,eligible=True,observed_first=first,observed_sustained=sustained,
                        lower_ranges=runs(leads),loss_ranges=runs(losses),loss_count=sum(losses),
                        switches=sum(x!=y for x,y in zip(leads,leads[1:])),
                        final_target_ms=indices[-1]["target_ms"],final_rival_ms=indices[-1]["rival_ms"],
                        final_ratio=indices[-1]["ratio"],final_direction=indices[-1]["pointwise_direction"],
                        target_build_ms=median(r["build_ms"] for r in a[1:]),
                        rival_build_ms=median(r["build_ms"] for r in b[1:])))
    return out,table


if __name__=="__main__":
    groups,rows=score()
    print(len(rows),"prefix comparisons")
    print(json.dumps(groups,indent=2))
