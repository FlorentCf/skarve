"""Verify the stored handoff, driver trees, artifact receipts, sequencing and archive boundary."""
from hashlib import sha256
from pathlib import Path
import subprocess

from controls import rec, read_json, must, GATES
from target import ARCHIVE, ROOT, ROUND, HERE
from release_gate import status

REPLAY = "9fbd7a667ae79250724282b3114730a5b4b056c2"
TRANSFER = "46aa2dbaa21b86479ada5934daaa5753552eee0c"
SPEED = "8f8d14f9047941ddf52560659d4fc2e77d13fa90"
CORRECTNESS = (*GATES,"final-transfer")
DRIVERS = {**dict.fromkeys(rec.LEGACY,ARCHIVE),**dict.fromkeys((*rec.REPLAY,*rec.NEW),REPLAY),
           "final-transfer":TRANSFER,"final-admin":SPEED}
WORKFLOW = ".github/workflows/benchmark-sota.yml"
PREFIX = "benchmarks/competitive/"
FOLDER = PREFIX+"round2/final/"


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT.parents[1])


def integrity():
    changes=git("diff","--name-only",ARCHIVE).decode().splitlines()
    allowed={PREFIX+p for p in ("public_study.sh","public_review.py","data/manifest.json","README.md")}
    must(all(p in allowed or p.startswith(FOLDER) for p in changes),"Outside evaluation or changed archive")
    for sha,driver in [(REPLAY,"PLAN.md"),(REPLAY,"locked_final.py"),(REPLAY,"target.py"),
                       (TRANSFER,"cases.py"),(TRANSFER,"mixed.mjs"),(TRANSFER,"transfer.py"),
                       (SPEED,"schedule.py"),(SPEED,"speed.py")]:
        must((HERE/driver).read_bytes()==git("show",sha+":"+FOLDER+driver),"Changed "+driver)
    workflow=git("show",ARCHIVE+":"+WORKFLOW)
    for job,mode in [("locked-study","study"),("study-review","review-study")]:
        req=f"  {job}:\n    if: inputs.intensity == '{mode}' && github.event.repository.private == false\n    runs-on: ubuntu-24.04"
        must(req.encode() in workflow,"Expected the standard public Ubuntu workflow")
    review=workflow.split(b"  study-review:\n",1)[1].split(b"  paired-review:\n",1)[0]
    must(b"digest-mismatch: error" in review and b"actions: read" in review and
         b"contents: read" in review and b"run-id: ${{ inputs.source_run }}" in review,
         "Unchecked artifact download")
    return workflow


def check(*,partial=False):
    workflow=integrity()
    handoff=read_json(HERE/"handoff.json")
    ci=status(handoff)
    public=rec.PUBLIC
    wanted=set(DRIVERS)
    actual={p.name for p in public.iterdir() if p.is_dir()}
    must(actual<=wanted and (partial or wanted==actual),"Incomplete or unexpected study set")
    rows=[]
    seen=set()
    prior=read_json(ROUND/"public/round-identity/receipt.json")["binaries"]["libraster_engine.so"]
    control=read_json(ROUND/"public/next-gate/receipt.json")["binaries"]["previous.so"]
    for tag,revision in DRIVERS.items():
        if tag not in actual:
            continue
        meta=rec.validated(tag)
        folder=public/tag
        must({p.name for p in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"}
             and not any(p.is_symlink() for p in folder.iterdir()),"Unexpected public records")
        a,b=[read_json(folder/(k+".json")) for k in ("source","review")]
        must(a["head_sha"]==revision==meta["driver"] and a["created_at"]>handoff["handoff"]["created_at"],
             "Unexpected driver or premature dispatch")
        for run in (a,b):
            commit=run["head_sha"]
            if commit not in seen:
                git("merge-base","--is-ancestor",ARCHIVE,commit)
                git("merge-base","--is-ancestor",commit,"HEAD")
                must(git("show",commit+":"+WORKFLOW)==workflow,"Workflow changed")
                seen.add(commit)
            must(run["head_branch"]=="codex/competitive-evaluation" and run["conclusion"]=="success"
                 and run["path"]==WORKFLOW and run["run_attempt"]==1,"Unexpected dispatch")
        previous=prior if tag.startswith("final-") else control if tag in rec.REPLAY else None
        must(previous==meta["binaries"].get("previous.so"),"Wrong previous.so")
        rows.append(dict(study=tag,source=a["id"],review=b["id"],driver=revision,reader=b["head_sha"],
                         start=a["created_at"],end=a["updated_at"],checked=b["updated_at"],
                         cpu=meta["cpu_model"],cpu_ids=meta["cpu_ids"],
                         library=meta["binaries"]["libraster_engine.so"],cli=meta["binaries"]["skarve"],
                         previous=previous,archive=a["artifacts"][0]["digest"],
                         receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest()))
    ids=[r[k] for r in rows for k in ("source","review")]
    must(len(set(ids))==len(ids) and len({r["library"] for r in rows})==1 and
         rows[0]["library"]!=prior,"Duplicate job or inconsistent engine")
    if "final-admin" in actual:
        must(wanted==actual and rows[-1]["start"]>max(r["checked"] for r in rows[:-1]),
             "Timing before correctness readback")
    return rows,ci


if __name__=="__main__":
    rows,ci=check(partial=True)
    print(len(rows),"verified public worker and review pairs")
    print("Release workflow status",ci)
