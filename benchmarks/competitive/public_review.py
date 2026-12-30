"""Verify the Actions artifact and export its exact public JSON records for offline review.

Only the allowlisted benchmark tables in the signed-off measurement receipt
are eligible. Standard XZ and URL-safe base64 keep the copy lossless and fit
the bounded, text-only annotation fields, including long session trajectories.
"""
from __future__ import annotations

import argparse
import base64
import gzip
from hashlib import sha256
import json
import lzma
from pathlib import Path
import re

from action_data import check_public
from collect import check_fields
from evidence import must
from reproduce import SERIES, check_revision, raw_path

HEADER = "Locked study record"
LABEL = "Study JSON (xz+base64url) "
PART, PER_STEP, STEPS = 3700, 9, 9
# GitHub stores 50 notices per job, including our header and any runner notices.
PER_JOB = 48
SPLITS = (1,2,3,4,5,6,8,12)
LIMIT = 64 << 20
# The RC indexes use this exact roster to check for missing workers.
DIAGNOSTICS=("probes","challenge","effects","versions","reopens","footprint","imports","affine","bands","partitions","prefixes")

EXPERIMENTS=("fresh-grid-a","fresh-grid-b","spans-check","fresh-direct-a","fresh-direct-b","local516","query516","fresh-stores-a","fresh-stores-b","fresh-known","fresh-belgium","fresh-unseen",
             "surface060","layout-belgium","layout-known","layout-unseen",
             "final-admin","final-transfer","round-admin","next-gate","next-depth","next-extent","next-metadata","next-primary","next-fixed","next-horizon","next-retention","next-arrivals","next-coverage","next-sparse",
             "next-startup","next-belgium","next-known","next-unseen","next-factors","next-positions","next-indexes","next-smoke",
             "next-blocks")

# Keep the round-two single-library roster stable. The release-specific recorder
# adds its two HTTP studies only for that evaluation. Both use the same receipt checks.
PROBE_STUDIES=DIAGNOSTICS+EXPERIMENTS+("round-identity","round-step","round-orthogonal")
RELEASE_HTTP=("remote060","remote-repeat")
# A later retest added an explicit 128-pixel control to the automatic HTTP study.
RETEST_HTTP=("remote-128",)
ALL_PROBES=PROBE_STUDIES+RELEASE_HTTP+RETEST_HTTP


def digest(b):
    return sha256(b).hexdigest()


def verify(tables,source,candidate):
    raw = tables["receipt.json"]
    meta = json.loads(raw)
    must(meta["candidate"]==check_revision(candidate) and meta["run"]==source and
         meta["programs"]=={s:SERIES[s]["driver"] for s in meta["series"]},
         "Different candidate, run or program")
    require = {"receipt.json"}
    if meta["study"] in ALL_PROBES:
        require.add("probes.json")
        must(digest(tables["probes.json"].encode())==meta["probes"], "Changed probe outputs")
    if meta["study"]=="commands":
        for name in ("io_native-cli.json","io_features-cli.json"):
            require.add(name)
            must(digest(tables[name].encode())==meta["io"][name],"Changed I/O counters")
    names = {"/".join(raw_path(step,candidate[:7])):tag for tag in meta["series"]
             for step in SERIES[tag]["steps"]}
    missing = {names[name] for name in set(names)-meta["files"].keys()}
    must(missing<= {"confirm"} and set(meta["files"])<=set(names),"Unexpected benchmark tables")
    for folder,info in meta["files"].items():
        area = folder.split("/")[0]
        must(names[folder]==info["tag"] and re.fullmatch("(build|measured)/[a-z0-9-]+",folder),
             "Unexpected study path")
        host = folder+"/host.json"
        lines = folder+("/trials.jsonl" if area=="measured" else "/builds.jsonl")
        require.update((host,lines))
        must(digest(tables[host].encode())==info["host"] and
             digest(tables[lines].encode())==info["sha256"],"Record digest changed")
        env = json.loads(tables[host])
        must(env.get("commit") in (candidate,None) and
             env.get("library_sha256") in (meta["binaries"]["libraster_engine.so"],None),
             "Observation on another engine")
        records = tables[lines].splitlines()
        must(len(records)==info["records"]>0,"Wrong trial count")
        for record in records:
            check_fields(json.loads(record),area)
    must(set(tables)==require,"Unexpected file in study export")
    for text in tables.values():
        check_public(text)
    return meta


def read_artifact(folder,source,candidate):
    target = folder/"receipt.json"
    must(not target.is_symlink() and target.stat().st_size<1<<20,"Invalid measurement receipt")
    payload = {"receipt.json":target.read_text(encoding="utf-8")}
    info = json.loads(payload["receipt.json"])
    if info["study"] in ALL_PROBES:
        probes=folder/"probes.json"
        must(not probes.is_symlink() and probes.stat().st_size<=LIMIT,"Invalid probe table")
        payload["probes.json"]=probes.read_text(encoding="utf-8")
    if info["study"]=="commands":
        for name in ("io_native-cli.json","io_features-cli.json"):
            path=folder/name
            must(not path.is_symlink() and path.stat().st_size<=LIMIT,"Invalid I/O record")
            payload[name]=path.read_text(encoding="utf-8")
    for name in info["files"]:
        must(re.fullmatch("(build|measured)/[a-z0-9-]+",name) is not None,"Unexpected subfolder")
        for suffix in ("host.json","builds.jsonl.gz" if name.startswith("build/") else "trials.jsonl.gz"):
            path = folder/name/suffix
            must(path.resolve().is_relative_to(folder.resolve()),"Invalid measurement path")
            opener = gzip.open if suffix.endswith(".gz") else open
            with opener(path,"rb") as stream:
                raw = stream.read(LIMIT+1)
            must(len(raw)<=LIMIT,"Unexpected record length")
            payload[f"{name}/{suffix}".removesuffix(".gz")] = raw.decode()
    verify(payload,source,candidate)
    return payload


def encode(tables,source,candidate,parts):
    meta = verify(tables,source,candidate)
    plain = json.dumps(tables,sort_keys=True,separators=(",",":"),ensure_ascii=False).encode()
    must(len(plain)<=LIMIT,"Oversized trial set")
    # GitHub shortened pages for next-horizon and fresh-direct-a. Recompress
    # only their transport copies. Every review still has to match the
    # original measurement receipt and the digest of uncompressed records.
    preset = 6 if meta["study"] in ("next-horizon","fresh-direct-a") else 5
    # Page 147 was shortened in review 52818930652. Repack this same artifact only.
    if source == 52815327593 and meta["study"] == "fresh-known":
        preset = 6
    payload = base64.urlsafe_b64encode(lzma.compress(plain,preset=preset)).decode()
    pages = [payload[j:j+PART] for j in range(0,len(payload),PART)]
    must(len(pages)<=parts*PER_JOB,"Choose more review parts")
    summary = dict(source=source,candidate=candidate,driver=meta["driver"],study=meta["study"],
                   sha256=digest(plain),receipt=digest(tables["receipt.json"].encode()),
                   pages=len(pages),parts=parts,records=sum(r["records"] for r in meta["files"].values()))
    return summary,pages


def announce(folder,source,candidate,part,parts):
    must(0 <= part < parts and parts in SPLITS, "Unexpected portion")
    tables = read_artifact(folder,source,candidate)
    info,pages = encode(tables,source,candidate,parts)
    print(f"::notice title={HEADER}::{json.dumps(dict(info,part=part),sort_keys=True)}")
    for step in range(STEPS):
        lines = [f"::notice title={LABEL}{i}::{v}" for i,v in enumerate(pages)
                 if i%parts==part and i//parts//PER_STEP==step]
        (folder/f"review-{step}.txt").write_text("".join(line+"\n" for line in lines))


def recover(source,review,candidate):
    must(source["conclusion"]==review["conclusion"]=="success" and
         source["id"]!=review["id"] and source["updated_at"]<=review["created_at"],
         "Missing measurement or review")
    job, = source["jobs"]
    must(job["conclusion"]=="success" and job["name"]=="locked-study","Unrecognized measurement")
    receipt, = [n["message"] for n in job["notices"] if n["title"]=="Verified study"]
    manifest = None
    parts, chunks = set(),{}
    for job in review["jobs"]:
        must(job["conclusion"]=="success","Incomplete part")
        head, = [json.loads(n["message"]) for n in job["notices"] if n["title"]==HEADER]
        p = head.pop("part")
        must(0<=p<head["parts"] and head["parts"] in SPLITS and p not in parts and (not manifest or manifest==head),
             "Conflicting trial review headers")
        manifest = head
        parts.add(p)
        for n in job["notices"]:
            if n["title"].startswith(LABEL):
                i=int(n["title"][len(LABEL):])
                must(0<=i<head["pages"] and i%head["parts"]==p and i not in chunks and
                     0<len(n["message"])<=PART,"Unexpected page")
                chunks[i] = n["message"]
    must(manifest and manifest["parts"]==len(parts) and
         0<manifest["pages"]==len(chunks)<=PER_JOB*len(parts) and
         manifest["source"]==source["id"] and manifest["candidate"]==candidate and
         manifest["driver"]==source["head_sha"],"Unmatched source or missing pages")
    encoded = "".join(chunks[i] for i in range(len(chunks)))
    stream=lzma.LZMADecompressor(format=lzma.FORMAT_XZ,memlimit=128<<20)
    raw = stream.decompress(base64.b64decode(encoded,altchars=b"-_",validate=True),max_length=LIMIT+1)
    must(len(raw)<=LIMIT and stream.eof and not stream.unused_data and digest(raw)==manifest["sha256"],
         "Damaged trial copy")
    tables = json.loads(raw)
    meta = verify(tables,source["id"],candidate)
    must(meta["driver"]==source["head_sha"] and int(source["run_attempt"])==meta["attempt"] and
         meta["study"]==manifest["study"] and manifest["receipt"]==digest(tables["receipt.json"].encode()) and
         manifest["records"]==sum(r["records"] for r in meta["files"].values()) and
         receipt==f"{meta['study']} {candidate} {manifest['receipt']}","Unmatched measurement receipt")
    return tables


def save(tables,target):
    target.mkdir(parents=True,exist_ok=False)
    for name, body in sorted(tables.items()):
        must(name in {"receipt.json","probes.json","io_native-cli.json","io_features-cli.json"} or
             re.fullmatch(r"(build|measured)/[a-z0-9-]+/(host\.json|builds\.jsonl|trials\.jsonl)",name),
             "Unexpected output path")
        path = target/name
        path.parent.mkdir(parents=True,exist_ok=True)
        if name.endswith(".jsonl"):
            with path.with_suffix(".jsonl.gz").open("xb") as dest:
                with gzip.GzipFile(filename="",mode="wb",mtime=0,fileobj=dest) as fp:
                    fp.write(body.encode())
        else:
            path.write_bytes(body.encode())


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("folder",type=Path)
    p.add_argument("run",type=int)
    p.add_argument("engine")
    p.add_argument("part",type=int)
    p.add_argument("parts",type=int)
    args=p.parse_args()
    announce(args.folder,args.run,args.engine,args.part,args.parts)
