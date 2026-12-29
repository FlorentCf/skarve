"""Verify the frozen handoff, archive boundary, public runner identities and gate order."""
import hashlib
import json
from pathlib import Path
import subprocess

import records as rec
from round2 import handoff
from evidence import must, read_json
import session_inputs

ARCHIVE = "41f1b1c5ad360f0d04236c7ad809d8b87a41a57b"
PLAN = "3ac22a0f5a2c38689b46d3f507718910529107ec"
TIMING = "7349f303dfb433afc823023eed64f3224d66162f"
ADMIN = "5c5443758e67882051bb4c08e9497235e138d6f5"
EXTRA = {"round-identity":"7e6e878f029c1fdc70c0b48bdc74c61ab066e0aa",
         "round-step":"8199c8990771cc3bce1dec8e29d061fa36ebbcf5",
         "round-orthogonal":"616a552e0f43a1558dd6b2c62db306605287f3d7"}
DRIVERS = {**dict.fromkeys(rec.LEGACY,ARCHIVE),**dict.fromkeys(rec.REPLAY,PLAN),**EXTRA,
           **dict.fromkeys(rec.TIMED,TIMING),"round-admin":ADMIN}
PREFIX="benchmarks/competitive/"
WORKFLOW=".github/workflows/benchmark-sota.yml"
UPDATES={"study.py","audit_decisions.py","public_study.sh","public_review.py","public_record.py","v06/provenance.py",
         "README.md","data/manifest.json"}


def git(*args):
    return subprocess.check_output(["git",*args],cwd=rec.ROOT.parents[1])


def integrity():
    h=read_json(handoff.PATH)
    must(handoff.verify(h)==rec.SHA and h["base"]==handoff.BASE,"Wrong handoff")
    must(sum(j["conclusion"]=="success" for w in h["workflows"] for j in w["jobs"])==17,
         "Wrong CI job count")
    prior = read_json(rec.ARCHIVED/"handoff.json")
    must(prior["engine"]["commit"]==h["base"] and prior["base"]==rec.RC,"Wrong prior candidate")
    changed=git("diff","--name-only",ARCHIVE).decode().splitlines()
    must(all(p.startswith(PREFIX+"round2/") or p.startswith(PREFIX) and p[len(PREFIX):] in UPDATES
             for p in changed),"Modified historical evidence or out of scope")
    # Keep every past receipt, raw record and result byte-identical. The old
    # verifier permits only this additional evaluation folder.
    before=git("show",ARCHIVE+":"+PREFIX+"v06/provenance.py")
    must((rec.ARCHIVED/"provenance.py").read_bytes()==before.replace(
        b'p.startswith(PREFIX+"v06/")',b'p.startswith((PREFIX+"v06/", PREFIX+"round2/"))'),
        "Unexpected edit to the earlier scope check")
    for sha,path in ((PLAN,"PLAN.md"),(PLAN,"locked.py"),(PLAN,"handoff.json"),
                     (PLAN,"handoff.py"),(ADMIN,"ADMIN_PLAN.md")):
        must((rec.HERE/path).read_bytes()==git("show",sha+":"+PREFIX+"round2/"+path),"Changed "+path)
    workflow=git("show",ARCHIVE+":"+WORKFLOW)
    for job,mode in [("locked-study","study"),("study-review","review-study")]:
        req=f"  {job}:\n    if: inputs.intensity == '{mode}' && github.event.repository.private == false\n    runs-on: ubuntu-24.04"
        must(req.encode() in workflow,"Unexpected public workflow")
    return workflow,h


def review_attempts():
    """Only one failed readback. Its completed worker saw the identical artifact."""
    folder=rec.HERE/"attempts"
    number=52507549438
    must({p.name for p in folder.iterdir()}=={f"{number}.json"},"Unexpected attempt")
    failed=read_json(folder/f"{number}.json")
    group="next-arrivals"
    root=rec.PUBLIC/group
    review=read_json(root/"review.json")
    source=read_json(root/"source.json")
    must(failed["id"]==number and failed["conclusion"]=="cancelled" and failed["study"]==group and
         failed["source_run"]==source["id"]==52498969818 and review["id"]==52509291640 and
         failed["path"]==review["path"]==WORKFLOW and failed["head_sha"]==review["head_sha"] and
         failed["head_branch"]==review["head_branch"]=="codex/competitive-evaluation" and
         source["updated_at"]<failed["created_at"]<failed["updated_at"]<review["created_at"] and
         not failed["artifacts"],"Different or unrecorded review")
    done,missed=failed["jobs"]
    must(done["conclusion"]=="success" and missed["conclusion"]=="cancelled" and
         any("exceeded the maximum execution time of 10m0s" in e for e in missed["errors"]) and
         missed["steps"][2]["name"].startswith("Run actions/checkout@") and
         missed["steps"][2]["conclusion"]=="cancelled" and missed["steps"][3]["conclusion"]=="skipped",
         "Unexpected review failure")
    short,=done["notices"]
    info=json.loads(short["message"])
    redo=rec.public_ledger.job_info(source,review,rec.SHA)
    must(info==dict(redo,part=0) and info["parts"]==2,"The retry did not read the identical artifact")
    return [number]


def check(*,partial=False):
    workflow,receipt=integrity()
    checked=set()
    rows={}
    known={d.name for d in rec.PUBLIC.iterdir() if d.is_dir()}
    must(set(rec.GATES)<=known<=set(DRIVERS) and (partial or known==set(DRIVERS)),"Incomplete run list")
    for tag,expected in DRIVERS.items():
        if tag not in known:
            continue
        folder=rec.PUBLIC/tag
        if tag.startswith("next-"):
            meta,_=rec.archived(tag)
        elif tag.startswith("round-"):
            meta,_=rec.extra(tag)
        else:
            meta=rec.validated(tag)
        source,review=(read_json(folder/(k+".json")) for k in ("source","review"))
        must(meta["driver"]==source["head_sha"]==expected and source["created_at"]>
             max(w["updated_at"] for w in receipt["workflows"]) and
             source["created_at"]>=receipt["handoff"]["created_at"],"Wrong driver or premature dispatch")
        for record in (source,review):
            driver=record["head_sha"]
            if driver not in checked:
                git("merge-base","--is-ancestor",ARCHIVE,driver)
                git("merge-base","--is-ancestor",driver,"HEAD")
                must(git("show",driver+":"+WORKFLOW)==workflow,"Workflow changed")
                checked.add(driver)
            must(record["head_branch"]=="codex/competitive-evaluation" and record["path"]==WORKFLOW and
                 record["conclusion"]=="success","Unexpected dispatch")
        rows[tag]=dict(study=tag,run=meta["run"],review=review["id"],driver=expected,review_driver=review["head_sha"],
                       start=source["created_at"],finish=source["updated_at"],review_end=review["updated_at"],
                       cpu=meta["cpu_model"],cpu_ids=meta["cpu_ids"],kernel=meta["kernel"],
                       archive=source["artifacts"][0]["digest"],receipt_sha256=rec.contract.digest(
                           (folder/"receipt.json").read_bytes()),candidate_sha256=meta["binaries"]["libraster_engine.so"],
                       previous_sha256=meta["binaries"].get("previous.so"),
                       cli_sha256=meta["binaries"]["skarve"])
    ids=[r[k] for r in rows.values() for k in ("run","review")]
    must(len(set(ids))==len(ids) and len({r["candidate_sha256"] for r in rows.values()})==1,
         "Duplicate jobs or mixed candidate binaries")
    old_meta=read_json(rec.ARCHIVED/"public/next-fixed/receipt.json")
    for tag,r in rows.items():
        want=old_meta["binaries"]["libraster_engine.so"] if tag=="round-admin" else (
            old_meta["binaries"]["previous.so"] if tag.startswith("next-") else None)
        must(r["previous_sha256"]==want,"Unexpected control binary in "+tag)
    if "next-arrivals" in rows:
        review_attempts()
    end=max(rows[k]["review_end"] for k in rec.GATES)
    must(all(r["start"]>end for t,r in rows.items() if t in rec.TIMED),"Performance before gate readback")
    return list(rows.values())


if __name__=="__main__":
    print(len(check(partial=True)), "public worker and review pairs verified")
