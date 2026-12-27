"""Preserve the complete native-scale trials in inspectable runner tables.

Two cases times fourteen rounds, plus host, builds and the two input receipts.
Each of four workflow steps emits eight bounded tables. A checksum binds
the expanded, ordered observations and host to the originals in the artifact.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import platform
import re
import tempfile

from action_data import check_public, REPOSITORY
from agreement import REG, ROOT
from evidence import expected_order, must, read_json, rows
from million import analyze_scale, CORES, ROSTER, SIZES
from public_integrity import environment, expected, HASH, LIMIT, OBJECT
from run import sha


DRIVER = read_json(ROOT/"series.json")["million"]["driver"]
SCRIPTS = read_json(ROOT/"data/definitions/public_drivers.json")[DRIVER]
ROUNDS = REG["secondary"]["repetitions"]+1
PAGE = 8
ABSENT = "<absent>"
HOST = "Native scale · host and toolchain"
BUILDS = "Native scale · SKV builds"


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",",":"), allow_nan=False)


def digest(meta,records):
    return hashlib.sha256(encode([meta,records]).encode()).hexdigest()


def table(records):
    # Distinguish an absent clock (a failed launch) from a recorded null.
    keys = sorted(set().union(*(r.keys() for r in records)))
    checks = sorted(set().union(*(r.get("check",{}).keys() for r in records)))
    def values(row,columns):
        must(ABSENT not in row.values(),"Reserved missing field marker")
        return [row.get(k,ABSENT) for k in columns]
    calls = []
    for row in records:
        if "check" in row:
            row = dict(row,check=values(row["check"],checks))
        calls.append(values(row,keys))
    return dict(columns=keys, check_columns=checks, calls=calls)


def unpack(group):
    def row(keys,values):
        must(keys==sorted(set(keys)) and len(keys)==len(values),"Invalid native scale row")
        return {k:v for k,v in zip(keys,values) if v!=ABSENT}
    for values in group["calls"]:
        record = row(group["columns"],values)
        if "check" in record:
            record["check"] = row(group["check_columns"],record["check"])
        yield record


def validate(meta,records):
    ids = meta["cpu_ids"]
    must(len(ids)>=CORES and ids==sorted(set(ids)) and all(type(i) is int and i>=0 for i in ids)
         and meta["scripts"]==SCRIPTS and meta["category"]=="many-zones"
         and meta["engines"]==ROSTER and meta["cases"]==list(SIZES)
         and meta["stage"]=="scale" and meta["boundary"]=="cli"
         and all(HASH.fullmatch(meta[k+"_sha256"]) for k in ("library","binary","meter","exact","gdal","index")),
         "Unexpected scale assignment or programs")
    for name in SIZES:
        frozen = read_json(ROOT/f"data/scale/{name}.json")
        actual = meta["inputs"][name]
        must(all(actual[k]==frozen[k] for k in ("generator","oracle","reference","identity","radius",
                                                "count","empty","geos_zones"))
             and HASH.fullmatch(actual["zones"]) and HASH.fullmatch(actual["raster"])
             and actual["geos_max_scaled"]<1e-10,"Inconsistent source data or oracle")
    plan = [(name,rep,j,engine) for name in SIZES for rep in range(ROUNDS)
            for j,engine in enumerate(expected_order(meta,name,CORES,rep))]
    observed = [(r["workload"],r["rep"],r["order"],r["engine"]) for r in records]
    must(observed==plan and all(r["cpus"]==CORES for r in records),
         "Missing or out-of-order native scale observations")


def pages(meta,records,info,cpu,paths):
    validate(meta,records)
    body = {k:v for k,v in meta.items() if k not in ("inputs","builds")}
    items = [(HOST,dict(metadata=body, environment=info, cpu=cpu, files=paths,
                        original_driver=DRIVER, canonical_sha256=digest(meta,records))),
             (BUILDS,meta["builds"])]
    items.extend((f"Native scale · {name} input",meta["inputs"][name]) for name in SIZES)
    for start in range(0,len(records),len(ROSTER)):
        group = records[start:start+len(ROSTER)]
        items.append((f"Native scale · {group[0]['workload']} · round {group[0]['rep']}",table(group)))
    must(len(items)==4*PAGE,"Unexpected scale review length")
    for title,value in items:
        message = encode(value)
        check_public(message)
        must(len(message.encode())<=LIMIT,"Native scale table too long")
        yield dict(title=title,message=message)


def recover(notes,candidate,driver):
    blocks = {n["title"]:json.loads(n["message"]) for n in notes}
    must(len(blocks)==len(notes)==4*PAGE,"Missing or duplicate native scale tables")
    header = blocks[HOST]
    meta = dict(header["metadata"],builds=blocks[BUILDS],
                inputs={name:blocks[f"Native scale · {name} input"] for name in SIZES})
    info = header["environment"]
    must(header["original_driver"]==DRIVER and all(HASH.fullmatch(header["files"][k])
         for k in ("host.json","trials.jsonl")) and header["cpu"].strip()
         and meta["commit"]==candidate==info["engine"] and info["driver"]==driver
         and OBJECT.fullmatch(candidate) and OBJECT.fullmatch(driver)
         and info["library"]==meta["library_sha256"] and info["packages"]==expected(False)
         and re.fullmatch(r"3\.12\.\d+",info["python"]) and re.fullmatch(r"\d+\.\d+\.\d+",info["rustc"]),
         "Wrong native scale driver, artifact, dependencies or release")
    records = [r for name in SIZES for i in range(ROUNDS)
               for r in unpack(blocks[f"Native scale · {name} · round {i}"])]
    must(digest(meta,records)==header["canonical_sha256"],"Native scale checksum mismatch")
    validate(meta,records)
    return meta,records,header


def decode(receipt,candidate):
    jobs = receipt["jobs"]
    artifacts = receipt["artifacts"]
    must(receipt["conclusion"]=="success" and len(jobs)==len(artifacts)==2
         and len({j["id"] for j in jobs})==2 and all(j["conclusion"]=="success" for j in jobs)
         and {j["name"] for j in jobs}=={f"holdout-replication ({i})" for i in (1,2)}
         and {a["name"] for a in artifacts}=={f"holdout-replica-{i}" for i in (1,2)}
         and all(re.fullmatch("sha256:[0-9a-f]{64}",a["digest"]) and a["size_in_bytes"]>0 for a in artifacts),
         "Missing native scale replica or artifact")
    for job in jobs:
        meta,records,header = recover(job["notices"],candidate,receipt["head_sha"])
        yield f"gha-{receipt['id']}-{job['id']}",job["id"],meta,records,header


def load(path,candidate):
    run = read_json(path)
    reports = []
    for name,job,meta,records,header in decode(run,candidate):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)/name
            folder.mkdir()
            (folder/"trials.jsonl").write_text("".join(encode(r)+"\n" for r in records))
            report = analyze_scale(folder,meta)
        report.update(machine=f"{header['cpu']} • CPUs {meta['cpu_ids'][:CORES]}",
                      source=f"https://github.com/{REPOSITORY}/actions/runs/{run['id']}/job/{job}",
                      environment=header["environment"],raw_files=header["files"])
        reports.append(report)
    return reports


def export_rows(data):
    from scale_replay import verify
    audit = read_json(ROOT/"data/definitions/scale_replay.json")
    def flatten(name,run,job,r):
        trial = dict(series=name,run=run,job=job,**{k:v for k,v in r.items() if k!="check"},
                     **r.get("check",{}))
        if r["workload"]=="million" and r["engine"] in audit["runs"]:
            same = trial.get("answer_sha256")==audit["runs"][r["engine"]]["answer"]
            trial["matches_replayed_table"] = same
            if same:
                must(trial["status"]=="invalid" and trial["mismatches"]==4,
                     "Different verdict on identical values")
        return trial
    originals=[s for s in data["series"] if s["study"]=="million"]
    if data.get("recheck"):
        must(not originals,"Local scale runs are confined to the initial study")
    else:
        local,=originals
        folder = ROOT/local["source"]
        verify(audit,folder)
        for r in rows(folder/"trials.jsonl"):
            yield flatten(local["name"],None,None,r)
    runs = {s["run"]:s["commit"] for s in data["series"] if s["study"]=="scale"}
    must(len(runs)==1 and set(runs.values())=={data["candidate"]},"Mismatched public scale replicas")
    for run,candidate in runs.items():
        for name,job,meta,records,header in decode(read_json(ROOT/f"data/actions/{run}.json"),candidate):
            for r in records:
                yield flatten(name,run,job,r)


def publish(folder,part):
    from runner_review import notice
    raw = folder/"paired"
    meta = read_json(raw/"host.json")
    records = list(rows(raw/"trials.jsonl"))
    files = {f:sha(raw/f) for f in ("host.json","trials.jsonl")}
    model = next(x.split(":",1)[1].strip() for x in Path("/proc/cpuinfo").read_text().splitlines()
                 if x.startswith("model name"))
    info = environment(folder,dict(meta,python=platform.python_version()),meta["commit"])
    notes = list(pages(meta,records,info,model,files))
    recover(notes,meta["commit"],info["driver"])
    for item in notes[part*PAGE:(part+1)*PAGE]:
        notice(item["title"],item["message"])


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder",type=Path)
    parser.add_argument("--part",type=int,required=True,choices=range(4))
    args = parser.parse_args()
    publish(args.folder,args.part)
