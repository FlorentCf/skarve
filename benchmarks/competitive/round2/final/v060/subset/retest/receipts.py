"""Verify the frozen handoff, checks, protocol chronology and binary identity."""
from hashlib import sha256
from pathlib import Path
import sys
from unittest.mock import patch

from revision import BASE, BRANCH, HANDOFF, HERE, PARENT, PREV, RELEASE, ROOT, RUNS, SHA, START, earlier
from gates import TAGS, rec, read_json, must
import provenance516 as previous
from provenance516 import git, PREFIX, WORKFLOW, freeze, p

PATH = previous.PATH+"retest/"
CHECKS = "b955b993f0312bbc521a58f22e11d08ac7fe9e38"
PROTOCOL = "5de68c0d442c094e88dd22407a345e7f7cd248ba"
TAGS_MAIN = ("fresh-belgium","fresh-known","fresh-unseen")
STORES = ("fresh-stores-a","fresh-stores-b")
DIRECT = ("fresh-direct-a","fresh-direct-b")
GRID = ("fresh-grid-a","fresh-grid-b")
REPEAT = (*TAGS_MAIN,*STORES,*DIRECT,*GRID)
ENGINE_FILES = [
    "CHANGELOG.md","docs/skv-workflows.md","docs/skv.md","src/coverage.rs","src/coverage/tests.rs",
    "src/skv.rs","src/skv_deflate.rs","src/typed_reduce.rs","src/zonal/measure.rs",
    "src/zonal/pixels.rs","src/zonal/tests.rs","tests/test_header_cache.py",
]


def platform():
    source = read_json(HERE/"handoff.json")
    must(source["handoff"]["id"]==HANDOFF and tuple(r["id"] for r in source["workflows"])==RUNS,
         "Wrong handoff or builds")
    with patch.object(freeze,"BRANCH",BRANCH):
        freeze.validate(source,SHA,compare_git=True)
    for new,old in [(SHA,PARENT),(PARENT,earlier.PARENT),(earlier.PARENT,earlier.original.MID),
                    (earlier.original.MID,BASE)]:
        must(git("rev-list","--parents","-1",new).decode().split()==[new,old],"Different lineage")
    must(git("diff","--name-only",PARENT,SHA).decode().splitlines()==ENGINE_FILES,
         "Unexpected engine change")
    attempts = read_json(HERE/"ci-attempts.json")
    must([(a["id"],a["run_attempt"]) for a in attempts]==[(RUNS[0],1),(RUNS[1],1),(RUNS[1],2)],
         "Wrong CI attempt roster")
    gaps,passed = [],[]
    for a in attempts:
        wf, = (w for w in source["workflows"] if w["id"]==a["id"])
        must(a["head_sha"]==SHA and a["head_branch"]==BRANCH and
             a["event"]==wf["event"]=="workflow_dispatch" and a["path"]==wf["path"],
             "Unexpected CI target")
        good = [j for j in a["jobs"] if j["status"]=="success"]
        rest = [j for j in a["jobs"] if j["status"]!="success"]
        must(all(j["steps"]>0 for j in good) and all(j["steps"]==0 for j in rest),
             "Unexplained CI omission")
        if a["run_attempt"]==wf["run_attempt"]:
            must(a["conclusion"]=="success" and {j["name"] for j in good}==freeze.RUNNERS[wf["path"]]
                 and {(j["id"],j["name"],j["status"]) for j in a["jobs"]}==
                 {(j["id"],j["name"],j["conclusion"]) for j in wf["jobs"]},"Missing final CI jobs")
            passed.append(len(good))
        else:
            gap, = (j for j in rest if j["status"]!="skipped")
            must(a["conclusion"]=="failure" and gap["status"]=="cancelled" and gap["not_assigned"]
                 and gap["name"]=="macos-arm64" and len(good)==7 and len(rest)==2,
                 "Unexplained earlier attempt")
            gaps.append(dict(run=wf["id"],attempt=a["run_attempt"],job=gap["id"],name=gap["name"]))
    must(passed==[4,13] and len(gaps)==1,"Wrong release counts")
    with patch.multiple(p,HERE=HERE,RUNS=RUNS):
        distribution = p.distribution(source["workflows"][1])
    return dict(passed=passed,unassigned=gaps,delta=ENGINE_FILES,distribution=distribution,
                sources=source["engine"]["tracked_files"],handoff=source["handoff"]["created_at"])


def history():
    workflow = previous.history()
    allowed = {PREFIX+name for name in ("public_study.sh","public_review.py","data/manifest.json","README.md")}
    allowed.update(PREFIX+"round2/final/unified/"+name for name in (
        "README.md","app.js","build.py","history.js","results.js","release.js","style.css",
        "test_unified.py","test.cjs","skarve.html"))
    changes = git("diff","--name-only",START).decode().splitlines()
    must(all(k in allowed or k.startswith(PATH) for k in changes),"Outside the independent review")
    for rev,names in [
         (CHECKS,("PLAN.md","revision.py","driver.py","spans.py","span_oracle.py","span_score.py",
                  "gates.py","wire.py","handoff.json","ci-attempts.json","artifacts.json","build-steps.json")),
         (PROTOCOL,("FOLLOWUP.md","select_retest.py","grid.py","targets.json",
                   "stores/signals-belgium.json","direct/signals-unseen.json","grid/signals-unseen.json"))]:
        for name in names:
            must((HERE/name).read_bytes()==git("show",rev+":"+PATH+name),"Changed registration "+name)
    return workflow


def followup(tag):
    if tag in STORES:
        return "belgium","stores/signals-belgium.json"
    if tag in DIRECT or tag in GRID:
        return "unseen",("direct" if tag in DIRECT else "grid")+"/signals-unseen.json"
    must(tag in TAGS_MAIN,"Unknown follow-up")
    panel = tag[6:]
    return panel,"signals-"+panel+".json"


def studies(ci,partial=False):
    workflow = history()
    actual = {f.name for f in rec.PUBLIC.iterdir()}
    roster = (*TAGS,*p.TIMING,*REPEAT)
    must(actual<=set(roster) and (partial or actual==set(roster)),"Missing or extra public study")
    must(len(set(roster))==len(roster)==33,"Duplicate study")
    base = read_json(earlier.original.FINAL/"public/final-admin/receipt.json")["binaries"]["libraster_engine.so"]
    bug = read_json(earlier.original.ROUND/"public/round-identity/receipt.json")["binaries"]["libraster_engine.so"]
    rc = read_json(earlier.original.ROUND/"public/next-gate/receipt.json")["binaries"]["previous.so"]
    rows,seen = [],set()
    for tag in roster:
        if tag not in actual:
            continue
        meta = rec.validated(tag)
        folder = rec.PUBLIC/tag
        must({q.name for q in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"}
             and not any(q.is_symlink() for q in folder.iterdir()),"Unexpected evidence files")
        a,b = [read_json(folder/(k+".json")) for k in ("source","review")]
        revision = meta["driver"]
        if tag in TAGS:
            must(revision==(START if tag in rec.LEGACY else CHECKS),"Wrong correctness driver")
        else:
            git("merge-base","--is-ancestor",PROTOCOL,revision)
            for name in ("public_study.sh","public_review.py"):
                must(git("show",revision+":"+PREFIX+name)==git("show",PROTOCOL+":"+PREFIX+name),
                     "Dispatch code changed")
        if tag in REPEAT:
            _,name = followup(tag)
            must(git("show",revision+":"+PATH+name)==(HERE/name).read_bytes(),"Unpublished selection")
        must(a["head_sha"]==revision and a["created_at"]>ci["handoff"] and
             a["updated_at"]<=b["created_at"],"Wrong driver, order or handoff")
        for r in (a,b):
            commit = r["head_sha"]
            if commit not in seen:
                git("merge-base","--is-ancestor",START,commit)
                git("merge-base","--is-ancestor",commit,"HEAD")
                must(git("show",commit+":"+WORKFLOW)==workflow,"Workflow changed")
                seen.add(commit)
            must(r["head_branch"]=="codex/competitive-evaluation" and r["conclusion"]=="success"
                 and r["path"]==WORKFLOW and r["run_attempt"]==1,"Unexpected dispatch")
        control = (bug if tag=="final-transfer" else rc if tag in rec.REPLAY else
                   base if tag in (*p.TIMING,"surface060","local516","query516","spans-check",*REPEAT) else None)
        must(meta["binaries"].get("previous.so")==control,"Wrong control binary on "+tag)
        rows.append(dict(study=tag,folder=str(folder.relative_to(HERE)),source=a["id"],review=b["id"],
                         driver=revision,reader=b["head_sha"],start=a["created_at"],end=a["updated_at"],
                         checked=b["updated_at"],cpu=meta["cpu_model"],library=meta["binaries"]["libraster_engine.so"],
                         cli=meta["binaries"]["skarve"],previous=control,artifact=a["artifacts"][0]["digest"],
                         receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest()))
    ids = [r[k] for r in rows for k in ("source","review")]
    must(len(set(ids))==len(ids) and len({r["library"] for r in rows})==1 and
         rows[0]["library"] not in (base,bug,rc),"Duplicate run or inconsistent candidate binary")
    indexed = {r["study"]:r for r in rows}
    timed = [r["start"] for r in rows if r["study"] in (*p.TIMING,*REPEAT)]
    if timed:
        must(set(TAGS)<=actual and min(timed)>max(indexed[tag]["checked"] for tag in TAGS),
             "Measurement before correctness review")
    for tag in set(REPEAT)&actual:
        panel,_ = followup(tag)
        must(indexed["layout-"+panel]["checked"]<indexed[tag]["start"],"Repeat without prior review")
    return rows


if __name__=="__main__":
    ci = platform()
    print("Release jobs",ci["passed"],"Distribution",ci["distribution"])
    if "--audit" in sys.argv:
        print("Source audit",p.publication())
    print("Verified pairs",len(studies(ci,"--partial" in sys.argv)))
