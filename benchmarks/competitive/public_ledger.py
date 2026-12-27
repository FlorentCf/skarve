"""Recover exact public runner ledgers and verify them offline against workflow receipts."""
from __future__ import annotations

import argparse
import gzip
import json
from pathlib import Path
import re
import tempfile

import action_data
from agreement import ROOT
from evidence import must, read_json
import public_review
from reproduce import check_revision, CANDIDATE
from run import sha


def job_info(source,review,candidate):
    """Keep the original job IDs and artifact digest separate from the copied records."""
    check_revision(candidate)
    for obj in (source,review):
        must(obj["path"]==".github/workflows/benchmark-sota.yml" and
             obj["head_branch"]=="codex/competitive-evaluation" and obj["conclusion"]=="success"
             and obj["html_url"]==f"https://github.com/{action_data.REPOSITORY}/actions/runs/{obj['id']}"
             and all(j["conclusion"]=="success" for j in obj["jobs"]),"Unexpected public job")
    item,=source["artifacts"]
    must(item["name"]=="locked-study" and re.fullmatch("sha256:[a-f0-9]{64}",item["digest"]) and
         item["size_in_bytes"]>0 and source["updated_at"]<=review["created_at"] and
         source["id"]!=review["id"],"Missing study artifact or misordered review")
    original, = source["jobs"]
    notice, = [n for n in original["notices"] if n["title"]=="Verified study"]
    study,engine,checksum = notice["message"].split()
    must(original["name"]=="locked-study" and engine==candidate and
         re.fullmatch("[a-z][a-z0-9-]+",study) and re.fullmatch("[a-f0-9]{64}",checksum),
         "Wrong study or engine")
    headers = []
    for job in review["jobs"]:
        head, = [n for n in job["notices"] if n["title"]==public_review.HEADER]
        headers.append(json.loads(head["message"]))
    must(headers and sorted(h["part"] for h in headers)==list(range(len(headers))) and
         all(h["parts"]==len(headers) and h["study"]==study and h["candidate"]==candidate
             and h["source"]==source["id"] and h["driver"]==source["head_sha"] and
             h["receipt"]==checksum and h["sha256"]==headers[0]["sha256"] and
             h["records"]==headers[0]["records"] for h in headers),
         "Mismatched study readback")
    return headers[0]


def validate(folder,candidate):
    source,review=(read_json(folder/(k+".json")) for k in ("source","review"))
    info=job_info(source,review,candidate)
    tables=public_review.read_artifact(folder,source["id"],candidate)
    raw=json.dumps(tables,sort_keys=True,separators=(",",":"),ensure_ascii=False).encode()
    doc=json.loads(tables["receipt.json"])
    must(sha(folder/"receipt.json")==info["receipt"] and doc["study"]==info["study"] and
         doc["driver"]==info["driver"] and public_review.digest(raw)==info["sha256"] and
         doc["attempt"]==int(source["run_attempt"]) and
         sum(d["records"] for d in doc["files"].values())==info["records"] and
         doc["holdout"]==sha(ROOT/"holdout.json") and doc["registration"]==sha(ROOT/"registration.json") and
         len(doc["cpu_ids"])>=4 and doc["cpu_ids"]==sorted(set(doc["cpu_ids"])) and
         doc["cpu_model"] and doc["rust"].startswith("rustc 1.98.1 ") and doc["python"].startswith("3.12.") and
         {"skarve","libraster_engine.so"}<=doc["binaries"].keys() and
         all(re.fullmatch("[a-f0-9]{64}",h) for h in doc["binaries"].values()),
         "Changed public records or allocation")
    if doc["study"] in ("family","sessions"):
        from session_inputs import PAM
        must(doc["auxiliary"]==PAM,"Unverified auxiliary metadata")
    if doc["study"]=="formats":
        from session_inputs import PAM, TILES, COG_SHA, MANIFEST
        must(doc["session_inputs"]==dict(sidecar=PAM,encoded=TILES,owned=COG_SHA,
             clean=MANIFEST["rasters"]["pop-cog.tif"]["sha256"]),"Unexpected conversion profile")
    return doc


PROBES = {"edge_sweep":"edge_sweep","contact_probe":"contact","rank_classes":"rank_classes",
          "rank_table":"rank_table","check_candidate":"cli_check","open_policy":"open_policy",
          "shard_access":"shard_access_release","shard_operations":"shard_operations_release"}


def probes(folder,candidate):
    """Authenticate both observations, including nonzero exits with diagnostic outputs."""
    meta=validate(folder,candidate)
    entries=read_json(folder/"probes.json")
    must(meta["study"]=="probes" and meta["series"]==[] and entries["attempts"]==2
         and entries["cpu"]==min(meta["cpu_ids"]) and set(entries["first"])==set(PROBES)
         and set(entries["changed_repeats"])<=set(PROBES) and entries["complete"],
         "Incomplete public diagnostics")
    copies=[entries["first"],{**entries["first"],**entries["changed_repeats"]}]
    for run in copies:
        for key,row in run.items():
            obs=row["data"]
            status=int(key=="check_candidate" and bool(obs.get("failures")))
            must("error" not in row and row["exit"]==status and row["script"]==sha(ROOT/(key+".py")),
                 "Changed diagnostic protocol or invalid exit for "+key)
            for name in ("library","library_sha256","binary"):
                if name in obs:
                    product="skarve" if name=="binary" else "libraster_engine.so"
                    must(obs[name]==meta["binaries"][product],"Unexpected diagnostic binary")
    return copies


def baseline():
    """Require the independent public rebuild to reproduce all original observations."""
    definitions=ROOT/"data/definitions"
    copies=probes(ROOT/"data/rc/public/probes",CANDIDATE)
    for run in copies:
        for key,name in PROBES.items():
            before=read_json(definitions/(name+".json"))
            after=run[key]["data"]
            must(before.keys()==after.keys() and all(before[k]==after[k] for k in before
                 if k not in ("library","binary","library_sha256")), "Public baseline differs for "+key)
        with gzip.open(definitions/"open_ranges.json.gz") as stream:
            must(run["open_policy"]["ranges"]==json.load(stream),"Different HTTP range multiset")
    return copies[0]


def fetch(source_id,review_id,candidate,target):
    """No mutation of the measured branch or its artifact."""
    source=action_data.capture(source_id,True)
    review=action_data.capture(review_id,True)
    info=job_info(source,review,candidate)
    must(source["id"]==source_id and review["id"]==review_id,"Wrong run IDs")
    tables=public_review.recover(source,review,candidate)
    # The raw UTF-8 data below replace the text transport. Keep every header.
    for job in review["jobs"]:
        job["notices"]=[n for n in job["notices"] if not n["title"].startswith(public_review.LABEL)]
    destination=target/info["study"]
    if destination.exists():
        raise FileExistsError(destination)
    target.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as temp:
        path=Path(temp)/"ledger"
        public_review.save(tables,path)
        for k,r in (("source",source),("review",review)):
            text=json.dumps(r,sort_keys=True,ensure_ascii=False,indent=2,allow_nan=False)+"\n"
            action_data.check_public(text)
            (path/(k+".json")).write_text(text)
        doc=validate(path,candidate)
        path.rename(destination)
    print(info["study"],doc["cpu_model"],doc["candidate"],info["records"],"records")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("source",type=int)
    p.add_argument("review",type=int)
    p.add_argument("candidate")
    p.add_argument("destination",type=Path)
    args=p.parse_args()
    fetch(args.source,args.review,args.candidate,args.destination)
