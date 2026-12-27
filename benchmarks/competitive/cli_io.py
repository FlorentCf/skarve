"""Untimed, independently metered replays of the local native commands.

Keep these readings separate. They describe complete, checked calls made
after the timed experiments. They do not fill blanks in any timed series.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import json
import os
from pathlib import Path
import subprocess
import tempfile

from agreement import ROOT
from evidence import expected_order, must, read_json, rows
import million
import native_commands as native
from reproduce import CANDIDATE, check_revision
from run import check_case, sha


FIELDS = ("logical_read","logical_write","read_calls","write_calls",
          "physical_read","physical_write","cancelled_write")
CONTROL = (5100,1771,2,1,0,0,0)
TAGS = ("million","native-cli","features-cli")
REPLAYS = 2


def counters(text):
    values = tuple(map(int,text.split()))
    must(len(values)==len(FIELDS) and min(values)>=0,"Missing or inconsistent I/O counters")
    return dict(zip(FIELDS,values))


def schedule(meta):
    for case in meta["cases"]:
        for cpu in meta["cpus"]:
            for rep in range(1,REPLAYS+1):
                for engine in expected_order(meta,case,cpu,rep):
                    yield case,cpu,rep,engine


def key(r):
    return r["workload"],r["cpus"],r["engine"]


def matches(group,check,size,field):
    # Some tools return rows in varying order. Retain the match count
    # instead of claiming byte identity from tolerance agreement.
    must(group and len(group)==14 and [r["rep"] for r in group]==list(range(14)),
         "Expected warm-up and all paired calls")
    must(all(r["ok"] and r["check"]["valid"]==check["valid"] for r in group),
         "Different gate outcome")
    return sum(r["check"]==check and r[field]==size for r in group)


def verify(receipt,folder,*,candidate=CANDIDATE):
    """Check a replay against a published raw series without launching tools."""
    meta = read_json(folder/"host.json")
    tag = receipt["study"]
    field = "geojson_bytes" if tag=="features-cli" else "csv_bytes"
    must(tag in TAGS and receipt["candidate"]==meta["commit"]==check_revision(candidate) and
         receipt["series"]==folder.name and receipt["host"]==sha(folder/"host.json") and
         receipt["source"]==sha(ROOT/"cli_io.c") and
         receipt["control"]==dict(zip(FIELDS,CONTROL)),"Unexpected replay provenance")
    groups = defaultdict(list)
    for r in rows(folder/"trials.jsonl"):
        groups[key(r)].append(r)
    seen = set()
    for (case,cpu,rep,engine),r in zip(schedule(meta),receipt["calls"],strict=True):
        must(key(r)==(case,cpu,engine) and r["replay"]==rep,"Wrong I/O replay order")
        seen.add(key(r))
        must(all(type(r[name]) is int and r[name]>=0 for name in FIELDS) and
             r["logical_read"]>0 and r["logical_write"]>=r[field]>0 and
             r["read_calls"]>0 and r["write_calls"]>0,"Invalid command counters")
        n = matches(groups[key(r)],r["check"],r[field],field)
        must(n==r["matches"],"Different answer or output size")
    must(set(groups)==seen,"Omitted command from replay")


def export_rows(*,candidate=CANDIDATE):
    root=ROOT/"data/rc"
    tags=TAGS
    if candidate!=CANDIDATE:
        from freeze import RECHECK, frozen
        must(candidate==frozen(),"Unverified replacement I/O")
        # The million-feature comparison belongs to the first RC.
        root=RECHECK
        tags=("native-cli","features-cli")
    for tag in tags:
        if tag=="million":
            folder = ROOT/"data/rc"
            binary = read_json(ROOT/"env/rc.json")["local_artifacts"]["cli_io"]
            where = ROOT/"data/definitions"
        else:
            folder = where = root/"public/commands"
            binary = read_json(folder/"receipt.json")["binaries"]["cli_io"]
        receipt = read_json(where/f"io_{tag}.json")
        series = f"million-{CANDIDATE[:7]}" if tag=="million" else tag
        must(receipt["study"]==tag and receipt["series"]==series and receipt["meter"]==binary,
             "Different CLI experiment or meter")
        verify(receipt,folder/"measured"/series,candidate=candidate)
        for r in receipt["calls"]:
            yield dict(study=tag,series=series,source="untimed replay",case=r["workload"],
                       cpus=r["cpus"],engine=r["engine"],replay=r["replay"],
                       valid=r["check"]["valid"],matches=r["matches"],
                       answer_sha256=r["check"]["answer_sha256"],
                       output_bytes=r.get("csv_bytes",r.get("geojson_bytes")),
                       **{k:r[k] for k in FIELDS})


def settings(base,tag,bench,binary,meter,meta,*,candidate=CANDIDATE):
    scale = tag=="million"
    geo = tag=="features-cli"
    args = argparse.Namespace(work=base/("many" if scale else "frozen"),
                              reference=base/("scale-ref" if scale else "ref"),
                              skv=base/(f"million-{candidate[:7]}.skv" if scale else f"skv-{candidate[:7]}"),
                              exact=base/"cpp/build/exactextract",tbb=base/"cpp/tbb",
                              terrio=base/"terrio-release/terrio",bench=bench,meter=meter,binary=binary)
    must(meta["commit"]==check_revision(candidate) and meta["pairs"]==13 and
         meta["engines"]==(native.GEOMETRY_ROSTER if geo else native.ROSTER) and
         meta["cases"]==(list(million.SIZES) if scale else native.CASES_SUM) and
         meta["cpus"]==([4] if scale else [1,4]) and
         meta["cache_mib"]==(512 if scale else 128) and
         meta["boundary"]==("cli-geojson" if geo else "cli"),"Different CLI experiment")
    for name,p in (("binary",args.binary),("exact",args.exact),("gdal",bench/"bin/gdal"),
                   ("meter",base/("meter600" if scale else "meter"))):
        must(meta[name+"_sha256"]==sha(p),"Changed CLI executable")
    if geo:
        must(meta["terrio_sha256"]==sha(args.terrio),"Changed Terrio command")
    if scale:
        must(meta["inputs"]==million.manifest(args) and meta["index_sha256"]==sha(args.skv),
             "Different scale inputs")
    else:
        must(all(sha(args.skv/k)==v for k,v in meta["indexes"].items()) and
             all(sha(args.reference/f"{k}.json")==v for k,v in meta["reference"].items()),
             "Different holdout inputs")
    return args


def replay(base,tag,bench,binary,meter,*,candidate=CANDIDATE):
    if candidate!=CANDIDATE:
        from freeze import frozen
        must(candidate==frozen() and tag!="million","Unexpected I/O replay object")
    scale = tag=="million"
    geo = tag=="features-cli"
    folder = base/"raw"/(f"million-{CANDIDATE[:7]}" if scale else tag)
    meta = read_json(folder/"host.json")
    args = settings(base,tag,bench,binary,meter,meta,candidate=candidate)
    available = sorted(os.sched_getaffinity(0))
    must(len(available)>=4,"Four logical CPUs required")
    control = counters(subprocess.check_output([meter,"--control"],text=True))
    must(tuple(control.values())==CONTROL,"Reaped I/O counters failed calibration")
    log = dict(study=tag,series=folder.name,candidate=meta["commit"],host=sha(folder/"host.json"),
               meter=sha(meter),source=sha(ROOT/"cli_io.c"),control=control,calls=[])
    groups = defaultdict(list)
    for r in rows(folder/"trials.jsonl"):
        groups[key(r)].append(r)
    previous = None
    try:
        for name,cpu,rep,engine in schedule(meta):
            os.sched_setaffinity(0,available[:cpu])
            if name!=previous:
                if scale:
                    import numpy as np
                    expected = np.load(args.reference/f"{name}.npy",allow_pickle=False)
                else:
                    gate = check_case(args,name)
                    if geo:
                        geometry = native.polygons(args.work/"zones"/f"{name}.geojson")[1]
                previous = name
            with tempfile.TemporaryDirectory(dir=base/"tmp") as work:
                dest = Path(work)/("features.geojson" if geo else "table.csv")
                command,env = (million.launch if scale else native.command)(args,engine,name,cpu,dest)
                result = subprocess.run(command,env=env,capture_output=True,text=True,timeout=615,check=True)
                values = counters(result.stdout)
                if scale:
                    check = million.check_csv(dest,expected)
                elif geo:
                    check = gate.check(native.geojson_result(dest,engine,geometry))
                else:
                    check = gate.check(native.csv_result(dest))
                size = dest.stat().st_size
                field = "geojson_bytes" if geo else "csv_bytes"
                n = matches(groups[name,cpu,engine],check,size,field)
                log["calls"].append(dict(workload=name,cpus=cpu,engine=engine,replay=rep,
                                         check=check,matches=n,**{field:size},**values))
                print(name,cpu,rep,engine,n,values["logical_read"],flush=True)
    finally:
        os.sched_setaffinity(0,available)
    verify(log,folder,candidate=candidate)
    return log


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("study",choices=TAGS)
    p.add_argument("--sha",type=check_revision,default=CANDIDATE)
    for k in ("base","bench","binary","meter","out"):
        p.add_argument("--"+k,type=lambda x:Path(x).resolve(),required=True)
    args = p.parse_args()
    record = replay(args.base,args.study,args.bench,args.binary,args.meter,candidate=args.sha)
    with args.out.open("x") as stream:
        print(json.dumps(record,allow_nan=False,indent=2),file=stream)
