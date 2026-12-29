"""Verify workflow, handoff, archive boundaries, ordering, source and readback identities."""
import subprocess

from contract import HERE, HEAD, BASE, digest
import design as d
import handoff
from gate_review import authenticate
from legacy_checks import ADVERSARIAL
from evidence import must, read_json
import public_ledger

ARCHIVE="8947bc43bbe99f44df0835c53729b757c88d117d"
PLAN="d6ab090ccf4266450c2f9dda76361fd5eedc7373"
PAIRS="8c62f0be84d099c55555a1253566a36f6d09cd30"
ROOT=HERE.parents[2]
PREFIX="benchmarks/competitive/"
WORKFLOW=".github/workflows/benchmark-sota.yml"
FIRST=(*ADVERSARIAL,"next-gate")
TIMED=("family",*("next-"+p for p in d.CASES_BY_GROUP))
OTHER=("next-depth","next-metadata","next-extent","next-retention","next-horizon","next-factors","next-positions","next-indexes","next-smoke","next-blocks")
EXPERIMENTS=(*FIRST,*TIMED,*OTHER)
ALLOWED={"audit_decisions.py","study.py","public_study.sh","public_review.py","public_record.py",
         "data/manifest.json","README.md"}


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT)


def history():
    obj=read_json(HERE/"handoff.json")
    must(handoff.verify(obj)==HEAD and obj["base"]==BASE and len(obj["workflows"])==2,"Handoff changed")
    must(sum(j["conclusion"]=="success" for w in obj["workflows"] for j in w["jobs"])==17,"Missing CI jobs")
    changes=git("diff","--name-only",ARCHIVE).decode().splitlines()
    must(all(p.startswith((PREFIX+"v06/", PREFIX+"round2/")) or p.startswith(PREFIX) and p[len(PREFIX):] in ALLOWED
             for p in changes),"Evaluation escaped scope or changed a prior record")
    must(git("show",PLAN+":"+PREFIX+"v06/PLAN.md")== (HERE/"PLAN.md").read_bytes(),
         "Changed preregistration")
    for f in ("pairs.py","lifecycle.py","design.py","selections.py","stacks.py"):
        must(git("show",PAIRS+":"+PREFIX+"v06/"+f)==(HERE/f).read_bytes(),"Changed paired protocol")
    workflow=git("show",ARCHIVE+":"+WORKFLOW)
    for job,mode in [("locked-study","study"),("study-review","review-study")]:
        expected=f"  {job}:\n    if: inputs.intensity == '{mode}' && github.event.repository.private == false\n    runs-on: ubuntu-24.04"
        must(expected.encode() in workflow,"Expected public standard runner")
    return workflow


def incomplete_memory():
    """Keep the original adapter failure and check it against that driver's Git tree."""
    stopped=read_json(HERE/"attempts/52420291800.json")
    notices=read_json(HERE/"attempts/52420291800-annotations.json")
    must(stopped["id"]==52420291800 and stopped["head_branch"]=="codex/competitive-evaluation"
         and stopped["path"]==WORKFLOW and stopped["conclusion"]=="failure" and not stopped["artifacts"]
         and len(stopped["jobs"])==1 and stopped["jobs"][0]["name"]=="locked-study"
         and sorted(item["message"] for item in notices)==[
             "Failure during acquire registered inputs at public_study.sh line 268",
             *(f"Retry {n} after HTTPError 503" for n in (1,2,3))],"Missing aborted download")
    git("merge-base","--is-ancestor",stopped["head_sha"],"HEAD")
    must(git("show",stopped["head_sha"]+":"+PREFIX+"v06/retention.py")==(HERE/"retention.py").read_bytes(),
         "Changed diagnostic after input failure")
    folder=HERE/"attempts/52418431065"
    meta=public_ledger.validate(folder,HEAD)
    raw=read_json(folder/"probes.json")
    must(meta["study"]=="next-retention" and meta["run"]==52418431065 and
         raw["sha"]==HEAD and raw["base"]==BASE and
         raw["binaries"]=={HEAD:meta["binaries"]["libraster_engine.so"],BASE:meta["binaries"]["previous.so"]},
         "Different diagnostic retry")
    for k,fingerprint in raw["files"].items():
        src=(HERE/k).resolve().relative_to(ROOT).as_posix()
        must(src.startswith(PREFIX) and digest(git("show",meta["driver"]+":"+src))==fingerprint,
             "Wrong original memory driver")
    before=[r for r in raw["results"] if "check" not in r]
    good=[r for r in raw["results"] if r.get("check",{}).get("valid")]
    must(len(raw["results"])==108 and len(good)==72 and len(before)==36 and
         all(r["engine"].startswith("plan") and r["reason"]=="Cell is empty" for r in before),
         "Original inspection failures changed")
    return dict(study=meta["study"],run=meta["run"],driver=meta["driver"],download_failure=stopped["id"],
                review=read_json(folder/"review.json")["id"],adapter_errors=len(before),checked=len(good))


def compare_readbacks(folder, attempts):
    """Unusable annotations must still bind the same source, receipt and uncompressed bytes."""
    source=read_json(folder/"source.json")
    accepted=public_ledger.job_info(source,read_json(folder/"review.json"),HEAD)
    for r in attempts:
        old=read_json(HERE/f"attempts/{r}-review.json")
        must(old["id"]==r and old["unusable_pages"],"Incomplete annotation history")
        prior=public_ledger.job_info(source,old,HEAD)
        must(all(accepted[k]==prior[k] for k in ("receipt","source","sha256","candidate","driver","study","records")),
             "Different raw evidence on repeat readback")
        git("merge-base","--is-ancestor",old["head_sha"],"HEAD")


def audit(require_all=True):
    workflow=history()
    public=HERE/"public"
    roster={p.name for p in public.iterdir() if p.is_dir()}
    must(roster<=set(EXPERIMENTS) and (not require_all or set(EXPERIMENTS)==roster),"Unexpected dispatch roster")
    rows={}
    checked=set()
    for tag in EXPERIMENTS:
        if tag not in roster:
            continue
        folder=public/tag
        if tag.startswith("next-"):
            meta,data=authenticate(tag)
            names=data["files"].keys()
            # All the named measurement files must have existed at the pinned driver.
            paths=[(HERE/name).resolve().relative_to(ROOT).as_posix() for name in names]
            must(all(p.startswith(PREFIX) for p in paths),"Driver outside benchmark tree")
            must(not git("diff","--name-only",meta["driver"],"--",*paths),"Changed measurement script")
            del data
        else:
            meta=public_ledger.validate(folder,HEAD)
        source,review=(read_json(folder/(k+".json")) for k in ("source","review"))
        must(meta["study"]==tag and meta["driver"]==source["head_sha"] and
             meta["cpu_ids"]==[0,1,2,3] and meta["candidate"]==HEAD,"Unexpected reader")
        for record in (source,review):
            driver=record["head_sha"]
            if driver not in checked:
                git("merge-base","--is-ancestor",ARCHIVE,driver)
                git("merge-base","--is-ancestor",driver,"HEAD")
                must(git("show",driver+":"+WORKFLOW)==workflow,"Runner selection changed")
                checked.add(driver)
            must(record["head_branch"]=="codex/competitive-evaluation" and
                 record["path"]==WORKFLOW and record["conclusion"]=="success","Unapproved branch or job")
        if tag in TIMED:
            git("merge-base","--is-ancestor",PLAN,meta["driver"])
            if tag!="family":
                must(meta["driver"]==PAIRS,"Different paired driver")
        rows[tag]=dict(study=tag,run=meta["run"],review=review["id"],driver=meta["driver"],
                       start=source["created_at"],finish=source["updated_at"],review_end=review["updated_at"],
                       review_driver=review["head_sha"],cpu=meta["cpu_model"],cpu_ids=meta["cpu_ids"],
                       kernel=meta["kernel"],source_sha256=source["artifacts"][0]["digest"],
                       receipt_sha256=digest((folder/"receipt.json").read_bytes()),
                       candidate_sha256=meta["binaries"]["libraster_engine.so"],
                       previous_sha256=meta["binaries"].get("previous.so"))
    ids=[r[k] for r in rows.values() for k in ("run","review")]
    must(len(set(ids))==len(ids),"Duplicate runs")
    must(len({r["candidate_sha256"] for r in rows.values()})==1 and
         len({r["previous_sha256"] for r in rows.values() if r["previous_sha256"]})==1,
         "Different builds across hosts")
    end=max(rows[k]["review_end"] for k in FIRST)
    must(all(r["start"]>end for t,r in rows.items() if t in TIMED),"Timings before gate readback")
    if "next-horizon" in rows:
        must(rows["next-horizon"]["start"]>rows["next-fixed"]["review_end"],"Follow-up timing changed")
        compare_readbacks(public/"next-horizon",[52421597788,52423273917])
    if "next-factors" in rows:
        must(rows["next-factors"]["start"]>max(rows[k]["review_end"] for k in ("next-coverage","next-horizon")),
             "Wrong diagnostic order")
    if "next-positions" in rows:
        must(rows["next-positions"]["start"]>rows["next-unseen"]["review_end"]
             and rows["next-positions"]["driver"]=="de673d0883e8c11afc73c499cac87f10d6d022ee",
             "Incorrect Cogzilla diagnostic order or code")
    if "next-indexes" in rows:
        must(rows["next-indexes"]["start"]>rows["next-primary"]["review_end"]
             and rows["next-indexes"]["driver"]=="09c1e080169a9edb7d246a1f3742b2acdec01f7a",
             "Incorrect file alternative order or code")
    if "next-smoke" in rows:
        must(rows["next-smoke"]["start"]>rows["next-extent"]["review_end"]
             and rows["next-smoke"]["driver"]=="23f9559cff6cc825ee675044b8e827d72912b57a",
             "Incorrect spot check order or driver")
    if "next-blocks" in rows:
        must(rows["next-blocks"]["start"]>rows["next-primary"]["review_end"]
             and rows["next-blocks"]["driver"]=="52a575a7aadd8850e9a44ec96a0696faee229961",
             "Incorrect partition study order or driver")
    return list(rows.values())


if __name__=="__main__":
    for r in audit(False):
        print(r["study"],r["run"],r["review"],r["driver"][:7],r["cpu"])
