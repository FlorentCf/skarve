"""Replay ordered band selections and their exact-build costs without calling a reader."""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import random
import re
from statistics import median
import tempfile

import band_probe as b
from agreement import finite_number
from evidence import must, read_json
from inference import paired, crossover
from public_ledger import validate
from reproduce import CANDIDATE

HASH=re.compile(r"[a-f0-9]{64}")
BASE=b.BASE


def build_groups(records,plans):
    expected={f:b.settings(b.MANIFEST["rasters"][f]["bands"]) for f in b.GRIDS}
    must(plans==expected,"Other build choices")
    iterator=iter(records)
    builds={}
    for raster in b.GRIDS:
        count=b.MANIFEST["rasters"][raster]["bands"]
        for cpu in b.CPUS:
            roster=expected[raster]
            for rep in range(1,b.BUILDS+1):
                for pos,key in enumerate(b.schedule(raster,cpu,rep)):
                    row=next(iterator,None)
                    must(row and tuple(row[k] for k in ("raster","cpus","rep","order","key"))==
                         (raster,cpu,rep,pos,key) and row["status"] in ("ok","timeout","failed"),
                         "Changed build session or order")
                    builds.setdefault((raster,cpu,key),[]).append(row)
                    if row["status"]!="ok":
                        continue
                    actual=row["actual"]
                    must(HASH.fullmatch(row["sha256"]) and row["bytes"]==row["fields"]["byte_length"]>0
                         and row["fields"]["bands"]==count and
                         all(finite_number(row[k]) and row[k]>0 for k in ("ms","cpu_ms","rss_mib"))
                         and all(type(row[k]) is int and row[k]>=0 for k in
                                 ("logical_read","logical_write","physical_read")),"Unverified build")
                    options=roster[key]
                    if options:
                        must(all(options[k]==actual[k] for k in
                                 ("chunk_edge","predictor","payload_layout","codec"))
                             and (options["payload_layout"]=="band" or actual["band_group"]==count),
                             "Retained layout differs from request")
    must(next(iterator,None) is None,"Extra build")
    result={}
    for k,batch in builds.items():
        valid=all(row["status"]=="ok" for row in batch)
        item=dict(raster=k[0],cpus=k[1],method=k[2],valid=valid,
                  statuses=dict(Counter(r["status"] for r in batch)))
        if valid:
            last=batch[-1]
            must(all(r["actual"]==last["actual"] for r in batch),"Changed physical settings")
            item.update(**last["actual"],bytes=last["bytes"],retained_sha256=last["sha256"],
                        ms=median(r["ms"] for r in batch),times=[r["ms"] for r in batch],
                        cpu_ms=median(r["cpu_ms"] for r in batch),rss_mib=max(r["rss_mib"] for r in batch))
        result[k]=item
    return result


def planned():
    for raster,names in b.GRIDS.items():
        for cpu in b.CPUS:
            for name in names:
                for shape in b.SHAPES:
                    label=b.request(name,shape)
                    keys=["direct",*b.settings(b.properties(name)[1]["bands"])]
                    for rep in range(b.REPS+1):
                        seed=f"{b.REG['seed']}/{label}/{b.BOUNDARY}/{cpu}/secondary/{rep}"
                        order=list(keys)
                        random.Random(seed).shuffle(order)
                        for pos,key in enumerate(order):
                            yield (raster,name,shape,cpu,key),(label,cpu,rep,pos,key)


def observations(report,work):
    answers={k:json.loads(raw) for k,raw in report["tables"].items()}
    refs=report["inputs"]
    must({k:b.sha256(v.encode()).hexdigest() for k,v in refs.items()}==b.references(),
         "Wrong complete answer keys")
    used=set()
    ids=report["cpus"]
    checks={}
    batches={}
    expected={n:{s:b.selection(b.properties(n)[1]["bands"],s) for s in b.SHAPES} for n in b.CASES}
    must(report["selectors"]==expected,"Different selection")
    for row,(tag,step) in zip(report["trials"],planned(),strict=True):
        raster,name,shape,cpu,key=tag
        must(tuple(row[k] for k in ("workload","cpus","rep","order","engine"))==step and
             row["stage"]=="secondary" and row["boundary"]==b.BOUNDARY and row["planned"]==b.REPS,
             "Unexpected query or evaluation order")
        batches.setdefault(tag,[]).append(row)
        if not row.get("ok"):
            must(row["status"] in ("failed","unavailable","timeout","unsupported"),
                 "Unreported query error")
            continue
        required=ids[:cpu]
        must(row["assigned_cpus"]==required and row["observed_cpus"] and
             set(row["observed_cpus"])<=set(required),"Different CPU allocation")
        must(all(finite_number(row[f]) and row[f]>0 for f in ("ms","client_ms","rss_mib"))
             and row["time_ms"]==row["ms"] and
             all(finite_number(row[f]) and row[f]>=0 for f in ("cpu_ms","logical_read","physical_read")),
             "Unusable counters")
        pair=name,shape
        if pair not in checks:
            checks[pair]=b.gate(work,name,shape,refs[name])
        h=row["check"].get("answer_sha256")
        must(h in answers,"Unrecorded table")
        used.add(h)
        verified=checks[pair].check(answers[h])
        must(verified==row["check"] and row["status"]==(
             "ok" if verified["valid"] and row["open_inputs_after"]==0 else "invalid"),
             "Wrong correctness decision")
    must(used==set(answers),"Orphan table")
    return batches


def summarize(builds,batches):
    cells=[]
    pairs=[]
    valid={}
    for tag,group in batches.items():
        raster,name,shape,cpu,key=tag
        must([a["rep"] for a in group]==list(range(b.REPS+1)),"Incomplete band trial batch")
        statuses=Counter(r["status"] for r in group)
        build=builds[raster,cpu,key] if key!="direct" else None
        ok=set(statuses)=={"ok"} and (build is None or build["valid"])
        chosen=b.selection(b.properties(name)[1]["bands"],shape)
        c=dict(raster=raster,case=name,selection=shape,bands=chosen,cpus=cpu,method=key,
               eligible=ok,statuses=dict(statuses),completed=len(group))
        if ok:
            times={r["rep"]:r["ms"] for r in group[1:]}
            valid[tag]=times
            c["ms"]=median(times.values())
            c["answers"]=sorted({r["check"]["answer_sha256"] for r in group})
            c["max_scaled"]=max(r["check"]["max_scaled"] for r in group)
            for k in ("cpu_ms","rss_mib","logical_read","physical_read","client_ms"):
                c[k]=(max if k=="rss_mib" else median)(r[k] for r in group[1:])
            if build:
                c.update(build_ms=build["ms"],bytes=build["bytes"])
        cells.append(c)
    for tag in batches:
        raster,name,shape,cpu,key=tag
        for other in (b.REFERENCE,"default","direct"):
            if key==other:
                continue
            target,peer=valid.get(tag),valid.get((*tag[:-1],other))
            result=dict(case=name,selection=shape,cpus=cpu,target=key,other=other)
            if target and peer:
                result.update(paired(target,peer,"secondary",b.REPS))
                if other=="direct":
                    estimate=crossover(builds[raster,cpu,key]["times"],target,peer)
                    result.update(first_cheaper=estimate["first"],by_build=estimate["by_build"],
                                  observed=estimate["first_observed"],build_ms=estimate["build_ms"])
            else:
                result.update(n=0,verdict="excluded")
            pairs.append(result)
    return cells,pairs


def consistency(cells,tables):
    """Compare outputs with the same reader's complete table. Never change eligibility."""
    whole={(r["case"],r["cpus"],r["method"]):r["answers"] for r in cells
           if r["eligible"] and r["selection"]=="all"}
    for row in cells:
        key=row["case"],row["cpus"],row["method"]
        if not row["eligible"] or row["selection"]=="all" or key not in whole:
            continue
        width=len(b.properties(row["case"])[2])
        indices=[(n-1)*width+i for n in row["bands"] for i in range(width)]
        expected=set()
        for answer in whole[key]:
            table=json.loads(tables[answer])
            projected=dict(ids=table["ids"],columns=[table["columns"][j] for j in indices])
            raw=json.dumps(projected,separators=(",",":"),allow_nan=False)
            expected.add(b.sha256(raw.encode()).hexdigest())
        row["from_full"]=sorted(expected)
        row["identical_projection"]=row["answers"]==row["from_full"]


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="bands" and not meta["series"] and report["candidate"]==candidate
         and report["scripts"]==b.scripts() and report["cache_mib"]==128
         and report["library"]==meta["binaries"]["libraster_engine.so"] and
         report["cpus"]==meta["cpu_ids"] and report["boundary"]==b.BOUNDARY and
         report["reps"]==b.REPS,"Mixed inputs, clocks or code")
    builds=build_groups(report["builds"],report["plans"])
    with tempfile.TemporaryDirectory() as work:
        batches=observations(report,Path(work))
    cells,pairs=summarize(builds,batches)
    consistency(cells,report["tables"])
    return dict(candidate=candidate,run=meta["run"],reps=b.REPS,builds=list(builds.values()),
                cells=cells,pairs=pairs)


def coverage(pairs):
    """Report spread and direction on the same roster, including every incomplete cell."""
    for other in ("default",b.REFERENCE,"direct"):
        for key in ["direct",*b.settings(20)]:
            if other==key:
                continue
            batch=[r for r in pairs if r["target"]==key and r["other"]==other]
            grid={(r["case"],r["cpus"],r["selection"]) for r in batch}
            must(len(grid)==len(batch) and grid=={(n,c,s) for n in b.CASES for c in b.CPUS for s in b.SHAPES},
                 "Changed band comparison coverage")
            full=[r for r in batch if r["n"]==b.REPS]
            must(all(r["n"] in (0,b.REPS) for r in batch),"Partial band pair")
            yield dict(other=other,target=key,eligible=len(full),excluded=len(batch)-len(full),
                       above=sum(r["pointwise"][0]>1 for r in full),
                       below=sum(r["pointwise"][1]<1 for r in full),
                       least=min(full,key=lambda r:r["ratio"],default=None),
                       most=max(full,key=lambda r:r["ratio"],default=None))


def section(data):
    from reporting import DASH,number,interval,table
    revised=data.get("recheck")
    report=data["diagnostics"]["bands"] if revised else analyze()
    must(report["candidate"]==data["candidate"],"Unrelated band report")
    folder="../data/recheck/export" if revised else "../data/export"
    yield "# Selected bands and the cost of smaller chunks"
    yield (f"[Public measurement](https://github.com/FlorentCf/skarve/actions/runs/{report['run']}) · "
           f"[Query results]({folder}/band_cells.csv) · [Paired comparisons]({folder}/band_pairs.csv) · "
           f"[Builds]({folder}/band_builds.csv) · [Design](../DECISIONS.md#27-december--can-the-multiband-advice-transfer-to-a-subset)")
    yield ("All opens the full raster without specifying bands. Last asks for the final band only. "
           "First asks for bands 1 through 4 on a 20-band file, or 1 and 2 on Landsat. "
           "Spread asks for 20, 1, 14 and 7 in that order, or 4 then 1 on Landsat. "
           "Direct reads the source TIFF. Default uses a fresh SKV built with no options. "
           "The other names give the chunk width. Band means independent bands without prediction, "
           "delta adds byte prediction and row combines this prediction with all-band row groups. "
           "The explicit independent recipes compile four bands at a time.")
    yield "## Can any recipe replace the reference everywhere?"
    yield ("Read each ratio as reference time divided by reader time, paired within each round. "
           "Above counts 95% pointwise intervals entirely above one, favoring the reader. "
           "Below counts intervals entirely below one, favoring the reference. "
           "Other includes one. Extremes sort the 48 median ratios over six workloads, "
           "four requests and two CPU budgets. Each names the case, request and CPU count. "
           "The cases share inputs and one machine. These counts describe the selected cases only. "
           "There is no adjustment for comparing multiple readers or selecting extremes here.")
    def extreme(x):
        if not x:
            return DASH
        return (number(x["ratio"],3)+" "+interval(x["pointwise"])+
                f" · {x['case']} · {x['selection']} · {x['cpus']}")
    yield table(["Reference","Reader","Above","Below","Other","Excluded","Smallest ratio","Largest ratio"],
                [[r["other"],r["target"],r["above"],r["below"],r["eligible"]-r["above"]-r["below"],
                  r["excluded"],extreme(r["least"]),extreme(r["most"])] for r in coverage(report["pairs"])])
    yield "## Query medians in milliseconds"
    comparable=[r["identical_projection"] for r in report["cells"] if "identical_projection" in r]
    yield (f"Of {len(comparable)} eligible subset settings with a complete all-band control, "
           f"{sum(comparable)} returned exactly the corresponding columns. This compares the set "
           "of serialized answer digests including row order for the same reader, case and CPU budget, "
           "including warm-up. It is an extra check after the accuracy gate and does not change eligibility.")
    yield ("Each number uses 13 measured calls after a warm-up. Files reopen on every call. "
           "A dash indicates an excluded configuration. The paired file also gives the first modeled "
           "call cheaper than the direct reader after adding a full build and the first observed "
           "crossing within the 13 rounds, when either exists.")
    readers=["direct",*b.settings(20)]
    latency={(r["case"],r["selection"],r["cpus"],r["method"]):r.get("ms") for r in report["cells"]}
    yield table(["Case","CPUs","Query",*readers],
                [[n,c,s,*(number(latency[n,s,c,k],3) for k in readers)]
                 for n in b.CASES for c in b.CPUS for s in b.SHAPES])
    yield "## Preparation and retained size"
    yield ("The median covers three builds. Disk is the third build used by all the queries. "
           "Stored group refers to the inspected physical layout. It can differ from the build group. "
           "Each build is verified outside its construction clock.")
    build={(r["raster"],r["cpus"],r["method"]):r for r in report["builds"]}
    def info(row):
        if not row["valid"]:
            return ["Excluded"]+[DASH]*6
        return [number(row["ms"]),number(row["bytes"]/(1<<20)),number(row["rss_mib"]),
                row["chunk_edge"],row["predictor"],row["payload_layout"],row["band_group"]]
    yield table(["Raster","CPUs","Reader","Build ms","Disk MiB","Peak MiB","Width","Predictor",
                 "Payload","Stored group"],
                [[n,c,key,*info(build[n,c,key])] for n in b.GRIDS for c in b.CPUS for key in readers[1:]])


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--folder",type=Path,default=BASE)
    p.add_argument("--candidate",default=CANDIDATE)
    p.add_argument("--out",type=Path)
    args=p.parse_args()
    result=analyze(args.folder,args.candidate)
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(result,sort_keys=True,allow_nan=False),file=stream)
    print(result["run"],Counter(b["valid"] for b in result["builds"]),"valid build groups",
          Counter(r["eligible"] for r in result["cells"]),"eligible configurations")
