"""Replay both real HTTPS jobs, retaining every warm-up, paired clock and per-zone answer."""
from __future__ import annotations

import json
from pathlib import Path
import re
from tempfile import TemporaryDirectory

from agreement import Check, finite_number
from evidence import contrast, expected_order, must, read_json, rows, summarize
from live import (BANDS, BOUNDARY, DEFINITION, DESIGN, ENGINES, N, RIVALS, ROOT,
                  SOURCE, TARGETS, digest, encode, sha)
from terrain import WORLD_DIGEST

PROGRAM = "Direct HTTPS programs and host"
INPUTS = "Direct HTTPS objects and independent answers"
COUNTERS = ("ms","client_ms","cpu_ms","rss_mib","logical_read","physical_read")


def title(name,i):
    return f"Direct HTTPS · {name} · {i+1}"


def pack(group, affinity):
    """Deduplicate identical numerical outputs. Keep indices in chronological order."""
    out = dict(values=[],runs=[],errors=[])
    for r in group:
        row = [r["rep"],r["order"]]
        if r["ok"] and "aggregate" in r:
            must(r["affinity"]==affinity, "Worker CPU assignment mismatch")
            value = r["aggregate"]
            token = encode(value)
            index = next((i for i,v in enumerate(out["values"]) if encode(v)==token),None)
            if index is None:
                index = len(out["values"])
                out["values"].append(value)
            row.extend((r["status"],index))
            for key in COUNTERS:
                x = r[key]
                row.append(float(f"{x:.8g}") if type(x) is float else x)
        else:
            error = r.get("error","No answer")[:140]
            if error not in out["errors"]:
                out["errors"].append(error)
            row.extend((r["status"],out["errors"].index(error)))
        out["runs"].append(row)
    return out


def messages(folder):
    meta = read_json(folder/"host.json")
    trials = list(rows(folder/"trials.jsonl"))
    must(len(trials)==(N+1)*len(ENGINES)*len(DESIGN),"Missing live calls")
    yield PROGRAM,dict(meta,trials=sha(folder/"trials.jsonl"))
    yield INPUTS,read_json(folder/"sources.json")
    for name in DESIGN:
        for i in range(0,len(ENGINES),2):
            content = {}
            for key in ENGINES[i:i+2]:
                selected = [r for r in trials if r["workload"]==name and r["engine"]==key]
                must(all(r["cpus"]==1 and r["boundary"]==BOUNDARY and r["stage"]=="secondary"
                         and r["planned"]==N for r in selected),"Mixed measurement")
                content[key] = pack(selected,meta["cpu_ids"])
            yield title(name,i//2),content


def announce(folder):
    from runner_review import notice
    tables = dict(messages(folder))
    validate(tables, tables[PROGRAM]["commit"])
    for key,content in tables.items():
        raw = json.dumps(content,separators=(",",":"),allow_nan=False)
        must(len(raw.encode())<=4060,f"Split the live results for {key}")
        notice(key,raw)


def check_program(meta, commit):
    must(meta["commit"]==commit and meta["cases"]==list(DESIGN) and meta["engines"]==list(ENGINES)
         and meta["boundary"]==BOUNDARY and meta["pairs"]==N and meta["stage"]=="secondary"
         and meta["cpus"]==[1] and len(meta["cpu_ids"])==1 and type(meta["cpu_ids"][0]) is int
         and meta["cpu_ids"][0]>=0 and meta["cache_mib"]==128
         and meta["registration"]==sha(ROOT/"registration.json") and meta["python"].startswith("3.12.")
         and meta["scripts"]=={key:sha(ROOT/key) for key in SOURCE}
         and meta["gdal_lock"]==sha(ROOT/"env/gdal-linux-64.lock")
         and meta["cogzilla"]=="0.18.0" and meta["source"]==read_json(ROOT/"env/sources.json")["cogzilla"]["sha256"]
         and all(re.fullmatch("[a-f0-9]{64}",meta[k]) for k in ("library_sha256","trials","module")),
         "Inconsistent live program receipt")


def check_inputs(receipts,meta):
    must(set(receipts)==set(DESIGN)==set(meta["reference"]),"Incomplete object metadata")
    locked = read_json(DEFINITION)
    must(receipts["live_cover"]["sha256"]==WORLD_DIGEST,"WorldCover input changed")
    for name,r in receipts.items():
        src = r["source"]
        must(0 < src["bytes"] < 1<<30 and re.fullmatch(r'"[0-9a-f]{32}(-[0-9]+)?"',src["etag"])
             and re.fullmatch("[0-9a-f]{64}",r["sha256"])
             and locked[name]==dict(**DESIGN[name],geometry=r["geometry"])
             and digest(encode(r["reference"]))==meta["reference"][name]
             and list(r["reference"])==[name],"Invalid grid, object or geometry identity")
        ref,=r["reference"][name]
        must(set(ref)==set(BANDS) and all(finite_number(x) for x in ref.values())
             and ref["count"]>0 and ref["min"]<=ref["mean"]<=ref["max"], "Unusable answer key")


def unpack(entry, name, engine, gate, meta):
    items = entry["runs"]
    must([r[0] for r in items]==list(range(N+1)),"Incomplete live query sequence")
    for i,position,status,index,*numbers in items:
        must(type(index) is int and index>=0 and position==expected_order(meta,name,1,i).index(engine),
             "Wrong request order or answer key")
        record = dict(rep=i,order=position,status=status,boundary=BOUNDARY,stage="secondary",planned=N)
        if numbers:
            must(len(numbers)==len(COUNTERS) and index<len(entry["values"])
                 and all(finite_number(x) and x>=0 for x in numbers)
                 and 0<numbers[0]<=numbers[1] and numbers[3]>0,"Invalid clock")
            test = gate.check(entry["values"][index])
            must(status==("ok" if test["valid"] else "invalid"),"Report disagrees with replayed answer")
            record.update(ok=True,check=test,time_ms=numbers[0],**dict(zip(COUNTERS,numbers)))
        else:
            must(index<len(entry["errors"]) and status in ("unsupported","failed","timeout","unavailable","invalid"),
                 "Missing reason for excluded request")
            record.update(ok=False,error=entry["errors"][index])
        yield record


def validate(tables, commit, series="test"):
    meta, inputs = tables[PROGRAM],tables[INPUTS]
    check_program(meta,commit)
    check_inputs(inputs,meta)
    must(set(tables)=={PROGRAM,INPUTS}|{title(case,i) for case in DESIGN for i in range(len(ENGINES)//2)},
         "Missing or unexpected cloud receipt")
    cells, pairs = [],[]
    with TemporaryDirectory() as work:
        for name,spec in DESIGN.items():
            ref = Path(work)/"reference.json"
            ref.write_bytes(encode(inputs[name]["reference"]))
            gate = Check(ref,BANDS)
            batch = dict(profile="standard5",width=5,count=1,raster=spec["raster"])
            summary = {}
            for i,key in enumerate(ENGINES):
                group = tables[title(name,i//2)]
                start = i//2*2
                must(set(group)==set(ENGINES[start:start+2]),"Unexpected live method")
                trials = list(unpack(group[key],name,key,gate,meta))
                result = summarize(series,meta,name,1,key,trials,batch=batch)
                result[0].update(label=spec["label"],zones=1,bands=1,profile="standard5",mode="single",
                                 transport="live_s3_https",source_bytes=inputs[name]["source"]["bytes"])
                cells.append(result[0])
                summary[key]=result
            for key in TARGETS:
                for other in RIVALS + (TARGETS[:1] if key==TARGETS[1] else ()):
                    pairs.append(contrast(summary[key],summary[other],"secondary"))
    return dict(name=series,commit=commit,machine=f"{meta['cpu_model']} • CPUs {meta['cpu_ids']}",
                cells=cells,pairs=pairs,confirmation=[],costs=[])


def load(path,commit):
    run=read_json(path)
    must(run["conclusion"]=="success" and len(run["jobs"])==2 and len({j["id"] for j in run["jobs"]})==2,
         "Expected two completed independent HTTPS jobs")
    results,inputs = [],[]
    for job in run["jobs"]:
        notes=job["notices"]
        tables={n["title"]:json.loads(n["message"]) for n in notes}
        must(len(tables)==len(notes) and job["conclusion"]=="success","Duplicate or incomplete HTTPS replay")
        report = validate(tables,commit,f"gha-{run['id']}-{job['id']}")
        report["source"]=f"https://github.com/FlorentCf/skarve/actions/runs/{run['id']}/job/{job['id']}"
        inputs.append(tables[INPUTS])
        results.append(report)
    must(inputs[0]==inputs[1],"Different object versions or answer keys")
    return results
