"""Recompute the original adversarial diagnostics from raw public observations.

These are deliberately difficult counterexamples, not samples of production
failure rates. A nonzero count is preserved even if the primary sums pass.
"""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path

from agreement import CASES, MANIFEST, ROOT
import check_candidate as cli
import contact_probe as contact
from edge_probe import OFFSETS, OPS
from evidence import must
import open_policy as remote
import public_ledger
import rank_classes as classes
import rank_table
from reproduce import CANDIDATE


def falls(trace):
    return sum(a>b for a,b in zip(trace,trace[1:]))


def edge_rows(sweep):
    must(sweep["delta"]==2**-31 and list(OPS)==sweep["operations"] and
         set(sweep["offsets"])==set(map(str,OFFSETS)),"Changed grid steps")
    for origin,paths in sweep["offsets"].items():
        must(set(paths)=={"direct","skv","direct-carve","skv-carve"},"Changed edge paths")
        for path,rows in paths.items():
            must(len(rows)==82,"Missing sweep rows")
            for direction in ("east","north"):
                trace=[rows[f"{direction}_{i}"] for i in range(41)]
                carve=path.endswith("-carve")
                must(all(len(r)==(3 if carve else 5) for r in trace),"Missing edge fields")
                maxima=[r[-1] for r in trace]
                witness=[i for i,v in enumerate(maxima) if v!=(8192 if i else 7)]
                yield dict(origin=int(origin),path=path,direction=direction,wrong_max=witness,
                           lost_support=falls([v==8192 for v in maxima]),
                           decreasing_sum=falls([v[0] for v in trace]),
                           decreasing_count=falls([v[1] for v in trace]))


def contact_rows(result):
    fields=contact.FIELDS
    must(set(result["fixtures"])==set(contact.GRIDS) and result["fields"]==list(fields) and
         result["nodata"]==contact.NODATA and
         result["values"]=={k:list(v) for k,v in contact.VALUES.items()},"Changed contact fixture")
    for name,evidence in result["fixtures"].items():
        cfg=contact.GRIDS[name]
        _,_,_,size,step,last=cfg
        refs={k:[contact.reference(v,i,step,size) for i in range(last+1)]
              for k,v in contact.VALUES.items()}
        must(evidence["grid"]==list(cfg) and contact.digest(refs)==evidence["reference_sha256"] and
             set(evidence["rows"])==set(refs) and
             set(evidence["checks"])=={f"{p}-{n}" for p in ("tif","skv") for n in (1,5,6)},
             "Changed grid or reference")
        for path,entry in evidence["checks"].items():
            length=int(path[-1])
            selected=fields[-1:] if length==1 else fields[:length]
            cols=[fields.index(f) for f in selected]
            nominal=[[r[j] for j in cols] for k in refs for r in evidence["rows"][k]]
            actual=entry.get("rows",nominal)
            must(all(len(r)==len(cols) for r in actual) and contact.digest(actual)==entry["sha256"] and
                 entry["same_as_direct_bundle"]==(actual==nominal) and
                 len(actual)==len(nominal)==len(refs)*(last+1),"Contact projection mismatch")
            for pos,(case,answers) in enumerate(refs.items()):
                rows=actual[pos*(last+1):(pos+1)*(last+1)]
                wrong=Counter()
                trends=Counter()
                onset=None
                for column,(field,j) in enumerate(zip(selected,cols,strict=True)):
                    trace=[r[column] for r in rows]
                    for cell,reference in zip(trace,answers,strict=True):
                        target=reference[j]
                        if field in ("min","max","median") or target is None or cell is None:
                            mismatch=cell!=target
                        else:
                            mismatch=((field=="count" and (target==0)!=(cell==0))
                                      or abs(cell-target)>1e-5*max(1,abs(target)))
                        wrong[field]+=int(mismatch)
                    if field in ("sum","count"):
                        trends[field]=falls([v for v in trace if v is not None])
                    if field=={"extreme":"max","masked":"mean","rank":"median"}[case]:
                        support=[v is not None if case=="masked" else v==8192 for v in trace]
                        trends[field]=falls(support)
                        onset=next((i for i,v in enumerate(support) if v),None)
                yield dict(grid=name,path=path,case=case,rows=len(rows),wrong=dict(wrong),
                           decreases=dict(trends),first_contact=onset)


def ranks(per_cell,tables):
    specs={k:v for k,v in classes.cases().items() if v[0] not in ("rotate","reverse")}
    must(set(per_cell["answers"])=={"tif","skv"},"Wrong rank inputs")
    results={}
    for path,values in per_cell["answers"].items():
        must(set(values)==set(specs),"Wrong geometry selection")
        rows=results[path]={}
        for key,(shape,w,h) in specs.items():
            expected=classes.decide(classes.masses(shape,w,h))
            row=values[key]
            must(row["truth"]==expected and all(len(row[m])==5 for m in ("observed","separate")),
                 "Wrong independent rank reference")
            totals=rows.setdefault(shape,Counter())
            totals["geometries"]+=1
            for field in ("observed","separate"):
                totals[field+"_ranks"]+=row[field][:4]!=expected[:4]
                totals[field+"_majority"]+=row[field][4]!=expected[4]
            totals["median"]+=row["median"]!=[expected[1]]*2
            totals["split_difference"]+=row["observed"]!=row["separate"]
            totals["readback_difference"]+=row["observed"]!=row["readback"]
    verified=rank_table.verify(tables)
    must(verified==tables["mismatches"],"Wrong table counts")
    return dict(carve=results,table=verified)


def overlap(segments):
    """Partition an object by exact range multiplicity. Intervals are half open."""
    events=Counter()
    for start,stop,_ in segments:
        must(type(start) is int and type(stop) is int and 0<=start<stop,"Invalid range")
        events[start]+=1
        events[stop]-=1
    counts=Counter()
    last=active=0
    for offset,change in sorted(events.items()):
        if active:
            counts[active]+=offset-last
        active+=change
        last=offset
    must(counts and active==0,"Missing or unclosed ranges")
    return counts


def transfers(result,ranges):
    used=set()
    must(result["policies"]==remote.POLICIES and set(result["measurements"])==set(remote.NAMES),
         "Changed HTTP scenarios")
    for case,rows in result["measurements"].items():
        size=MANIFEST["rasters"][CASES[case]["raster"]]["bytes"]
        must([(r["api"],r["policy"]) for r in rows]==remote.PROFILES,"Missing HTTP setting")
        for r in rows:
            key=r["ranges_sha256"]
            used.add(key)
            gets=ranges[key]
            must(remote.digest(gets)==key and gets==sorted(gets) and
                 all(0<=a<b<=size for a,b,c in gets),"Corrupt HTTP ranges")
            union=remote.intervals(gets)
            unique=sum(b-a for a,b in union)
            actual=sum(b-a for a,b,_ in gets)
            levels=overlap(gets)
            must(sum(levels.values())==unique and sum(k*n for k,n in levels.items())==actual,
                 "HTTP coverage integral disagrees")
            must(len(gets)==r["gets"] and sum(c for a,b,c in gets)==r["conditional_gets"] and
                 remote.digest(union)==r["union_sha256"] and len(union)==r["segments"] and
                 actual==r["body_bytes"] and unique==r["unique_bytes"] and
                 actual-unique==r["duplicated"] and 0<=r["max_scaled"]<=1e-5,
                 "HTTP bytes or answer inconsistent")
            yield dict(case=case,api=r["api"],policy=r["policy"],gets=len(gets),heads=r["heads"],
                       body=actual,duplicate=actual-unique,size=size,distinct=unique,
                       twice=sum(v for k,v in levels.items() if k>=2),
                       thrice=sum(v for k,v in levels.items() if k>=3),peak=max(levels),
                       united=r["union_sha256"],ranges=key,answer=r["answer_sha256"],
                       conditional=r["conditional_gets"],max_scaled=r["max_scaled"])
    must(used==set(ranges),"Unused HTTP traces")


def shards(data,operations):
    base=public_ledger.baseline()
    original=base["shard_access"]["data"]
    must(all(data[k]==original[k] for k in ("expected","store","zarr")),"Different Zarr fixture")
    rows=[]
    for trial,earlier in zip(data["trials"],original["trials"],strict=True):
        reader,limit=trial["reader"],trial["request_limit"]
        must((reader,limit)==(earlier["reader"],earlier["request_limit"]) and
             (len(trial["queries"])==2 or
              (len(trial["queries"])==1 and limit and trial["queries"][0].get("limit_reached"))),
             "Different access plan")
        for q in trial["queries"]:
            must((q.get("sum")==data["expected"]) != bool(limit and q.get("limit_reached")),
                 "Different Zarr answer")
            must(not limit or q["total_requests"]<=limit,"Request ceiling breached")
        rows.append(dict(reader=reader,limit=limit,gets=[q["get_requests"] for q in trial["queries"]],
                         requests=[q["total_requests"] for q in trial["queries"]],
                         body=[q["body_bytes"] for q in trial["queries"]],
                         completed=sum(q.get("sum")==data["expected"] for q in trial["queries"])))
    before=base["shard_operations"]["data"]
    must(all(operations[k]==before[k] for k in before if k not in ("checks","library_sha256")),
         "Different sharded inputs")
    trials=0
    for new,old in zip(operations["checks"],before["checks"],strict=True):
        must(new["sharded"]==old["sharded"] and new["store"]==old["store"],"Different sharding")
        for a,b in zip(new["tests"],old["tests"],strict=True):
            must(all(a[k]==b[k] for k in ("policy","operation","selection")),"Missing operation")
            for q,v in zip(a["calls"],b["calls"],strict=True):
                must(q["answer"]==v["answer"] and q["total_requests"]==q["head_requests"]+q["get_requests"]
                     ==sum(q["status_counts"].values()),"Changed raw window or registered sum")
                trials+=1
    return dict(trials=rows,verified_operations=trials)


def review(run):
    records={k:r["data"] for k,r in run.items()}
    demo=records["check_candidate"]
    must(demo["steps"]==list(cli.STEPS) and
         all(set(demo["observed"][fn.__name__][fmt])==
             {z["properties"]["key"] for z in fn()[1]} for fn in (cli.contact,cli.diamonds)
             for fmt in ("tif","skv")) and
         list(cli.problems(demo["observed"]))==demo["failures"],"CLI failures not reproducible")
    return dict(cli=demo["failures"],edges=list(edge_rows(records["edge_sweep"])),
                contact=list(contact_rows(records["contact_probe"])),
                ranks=ranks(records["rank_classes"],records["rank_table"]),
                transfers=list(transfers(records["open_policy"],run["open_policy"]["ranges"])),
                shards=shards(records["shard_access"],records["shard_operations"]))


def analyze(folder,candidate):
    copies=public_ledger.probes(folder,candidate)
    a,b=map(review,copies)
    return dict(candidate=candidate,identical_raw=copies[0]==copies[1],first=a,
                changed={k:v for k,v in b.items() if a[k]!=v})


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--folder",type=Path,default=ROOT/"data/rc/public/probes")
    p.add_argument("--candidate",default=CANDIDATE)
    p.add_argument("--out",type=Path,required=True)
    args=p.parse_args()
    report=analyze(args.folder,args.candidate)
    with args.out.open("x") as stream:
        print(json.dumps(report,indent=2,allow_nan=False),file=stream)
