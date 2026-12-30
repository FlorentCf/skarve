"""Verify the frozen handoff, approved reader, driver history and paired review records."""
from hashlib import sha256
import sys
from unittest.mock import patch

from candidate516 import BASE, BRANCH, HANDOFF, HERE, OLD, PARENT, RUNS, SHA, START, original
from review516 import must, rec, read_json
import provenance060 as p
from provenance060 import freeze, git, PREFIX, WORKFLOW
from select516 import REPLICAS

GATES = "80faf34c3b4f6adba998820fd14c74ebeba47ea0"
LOCAL = "5a107b4c10354b672e4fa7d3c785e63482ccee40"
PROTOCOL = "3466e59057fbe685ad94a7c4488f53470c027481"
QUERY = "72aa6550434f61e63d54eb97332b26b2ba4fc485"
TIMED = PROTOCOL
DIRECT = "a609497adc75d24926c6e9cac2c582607b3054dc"
EXTRA = ("fresh-direct-a","fresh-direct-b")
REPEAT = "764cbae108955d2cf20e1db325aa11919af7ea97"
FRESH = {"fresh-unseen":"2896fb7a3f5b5597a72337d153de825322093130",**dict.fromkeys(EXTRA,DIRECT),
         **dict.fromkeys(("fresh-belgium","fresh-known",*REPLICAS),REPEAT)}
REQUIRED = (*p.LOCKED,"surface060","remote-repeat","local516")
STUDIES = {**dict.fromkeys(rec.LEGACY,START),
           **dict.fromkeys((*rec.REPLAY,*rec.NEW,"final-transfer","surface060","remote-repeat"),GATES),
           "local516":LOCAL, "query516":QUERY, **dict.fromkeys(p.TIMING,TIMED), **FRESH}
PATH = p.FOLDER+"subset/"


REVIEW = "e8521b0261d829811e9a08a5a656de1985b99391"
REPLICATION = {"unseen-check-a":52736928251,"unseen-check-b":52736936626}


def folder_for(tag):
    if tag in REPLICATION:
        return HERE/"replication"/tag[-1]/"fresh-unseen"
    return rec.PUBLIC/tag


def verified(tag):
    if tag not in REPLICATION:
        return rec.validated(tag)
    doc = rec.public_ledger.validate(folder_for(tag),SHA)
    must(doc["study"]=="fresh-unseen" and doc["run"]==REPLICATION[tag] and doc["candidate"]==SHA
         and doc["cpu_ids"]==[0,1,2,3] and doc["driver"]==REPEAT,"Wrong additional measurement")
    return doc


def platform():
    source = read_json(HERE/"handoff.json")
    must(source["handoff"]["id"]==HANDOFF and tuple(r["id"] for r in source["workflows"])==RUNS,
         "Wrong handoff or builds")
    with patch.object(freeze,"BRANCH",BRANCH):
        freeze.validate(source,SHA,compare_git=True)
    for new,old in [(SHA,PARENT),(PARENT,original.MID),(original.MID,BASE)]:
        must(git("rev-list","--parents","-1",new).decode().split()==[new,old],"Wrong lineage")
    delta = git("diff","--name-only",PARENT,SHA).decode().splitlines()
    must(delta==["CHANGELOG.md","src/skv.rs","src/zonal/measure.rs","src/zonal/pixels.rs",
                 "src/zonal/tests.rs"],"Unexpected scope")
    attempts = read_json(HERE/"ci-attempts.json")
    must([(a["id"],a["run_attempt"]) for a in attempts]==[(RUNS[0],1),(RUNS[1],1),(RUNS[1],2)],
         "Wrong attempt roster")
    gaps,passed = [],[]
    for attempt in attempts:
        wf, = (r for r in source["workflows"] if r["id"]==attempt["id"])
        must(attempt["head_sha"]==SHA and attempt["head_branch"]==BRANCH and
             attempt["event"]==wf["event"]=="workflow_dispatch" and attempt["path"]==wf["path"],
             "Unexpected CI target")
        good = [j for j in attempt["jobs"] if j["status"]=="success"]
        rest = [j for j in attempt["jobs"] if j["status"]!="success"]
        must(all(j["steps"]>0 for j in good) and all(j["steps"]==0 for j in rest),
             "Unexplained CI omission")
        if attempt["run_attempt"]==wf["run_attempt"]:
            must(attempt["conclusion"]=="success" and {j["name"] for j in good}==freeze.RUNNERS[wf["path"]]
                 and {(j["id"],j["name"],j["status"]) for j in attempt["jobs"]}==
                 {(j["id"],j["name"],j["conclusion"]) for j in wf["jobs"]},"Missing final CI jobs")
            passed.append(len(good))
        else:
            gap, = rest
            must(attempt["conclusion"]=="failure" and gap["status"]=="cancelled" and gap["not_assigned"]
                 and gap["name"]=="npm install on macos-arm64" and len(good)==12,"Unexplained earlier attempt")
            gaps.append(dict(run=wf["id"],attempt=attempt["run_attempt"],job=gap["id"],name=gap["name"]))
    must(passed==[4,13] and len(gaps)==1,"Wrong release counts")
    with patch.multiple(p,HERE=HERE,RUNS=RUNS):
        distribution = p.distribution(source["workflows"][1])
    return dict(passed=passed,unassigned=gaps,delta=delta,distribution=distribution,
                sources=source["engine"]["tracked_files"],handoff=source["handoff"]["created_at"])


def history():
    # Keep every original driver and result under the previous review intact.
    workflow = p.history()
    allowed = {PREFIX+name for name in ("public_study.sh","public_review.py","data/manifest.json","README.md")}
    allowed.update(PREFIX+"round2/final/unified/"+name for name in (
        "README.md","app.js","build.py","history.js","results.js","release.js","style.css",
        "test_unified.py","test.cjs","skarve.html"))
    changes = git("diff","--name-only",START).decode().splitlines()
    must(all(k in allowed or k.startswith(PATH) for k in changes),"Outside the independent review")
    for rev,names in [(GATES,("PLAN.md","candidate516.py","run516.py","handoff.json","ci-attempts.json")),
                      (LOCAL,("LOCAL.md","local516.py","stamp.rs")),
                      (QUERY,("QUERY.md","query516.py","query516.mjs")),
                      (DIRECT,("DIRECT.md","direct516.py","direct/signals-unseen.json")),
                      (PROTOCOL,("FOLLOWUP.md","select516.py","fresh516.py","stores/signals-belgium.json",
                                 "artifacts.json","build-steps.json"))]:
        for name in names:
            must((HERE/name).read_bytes()==git("show",rev+":"+PATH+name),"Changed driver "+name)
    for tag,rev in FRESH.items():
        name = ("stores/signals-belgium.json" if tag in REPLICAS else
                "direct/signals-unseen.json" if tag in EXTRA else "signals-"+tag[6:]+".json")
        must((HERE/name).read_bytes()==git("show",rev+":"+PATH+name),"Unpublished selection")
    return workflow


def studies(ci,partial=False):
    workflow = history()
    actual = {f.name for f in rec.PUBLIC.iterdir()}
    if not partial:
        must(set(FRESH)=={"fresh-belgium","fresh-known","fresh-unseen",*REPLICAS,*EXTRA} and
             set(STUDIES)==actual and len(actual)==29,"Missing independent evaluation")
    must(actual<=STUDIES.keys() and len(set(REQUIRED))==17,"Unexpected study")
    record = HERE/"replication/registration.json"
    must(sha256(record.read_bytes()).hexdigest()=="5a7f4bf1c293aa21066ee4344b98bfc4589e4e4e0e7cf04deb1fe29f307a98e8",
         "Changed supplemental protocol")
    timestamp = read_json(record)["created_at"]
    extra = {tag for tag in REPLICATION if folder_for(tag).is_dir()}
    if not partial:
        must(extra==set(REPLICATION),"Unreported auxiliary replication")
    actual.update(extra)
    base = read_json(original.FINAL/"public/final-admin/receipt.json")["binaries"]["libraster_engine.so"]
    bug = read_json(original.ROUND/"public/round-identity/receipt.json")["binaries"]["libraster_engine.so"]
    rc = read_json(original.ROUND/"public/next-gate/receipt.json")["binaries"]["previous.so"]
    rows,seen = [],set()
    for tag,revision in {**STUDIES,**dict.fromkeys(REPLICATION,REPEAT)}.items():
        if tag not in actual:
            continue
        meta = verified(tag)
        folder = folder_for(tag)
        must({q.name for q in folder.iterdir()}=={"source.json","review.json","receipt.json","probes.json"}
             and not any(q.is_symlink() for q in folder.iterdir()),"Unexpected evidence files")
        a,b = [read_json(folder/(k+".json")) for k in ("source","review")]
        must(a["head_sha"]==revision==meta["driver"] and a["created_at"]>ci["handoff"] and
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
                   base if tag in (*p.TIMING,"surface060","local516","query516",*FRESH,*REPLICATION) else None)
        must(meta["binaries"].get("previous.so")==control,"Wrong control binary on "+tag)
        rows.append(dict(study=tag,folder=str(folder.relative_to(HERE)),source=a["id"],review=b["id"],driver=revision,reader=b["head_sha"],
                         start=a["created_at"],end=a["updated_at"],checked=b["updated_at"],
                         cpu=meta["cpu_model"],library=meta["binaries"]["libraster_engine.so"],
                         cli=meta["binaries"]["skarve"],previous=control,artifact=a["artifacts"][0]["digest"],
                         receipt=sha256((folder/"receipt.json").read_bytes()).hexdigest()))
    ids = [r[k] for r in rows for k in ("source","review")]
    must(len(set(ids))==len(ids) and len({r["library"] for r in rows})==1 and
         rows[0]["library"] not in (base,bug,rc),"Duplicate run or inconsistent candidate binary")
    indexed = {r["study"]:r for r in rows}
    timed = [r["start"] for r in rows if r["study"] in (*p.TIMING,*FRESH)]
    if timed:
        must(set(REQUIRED)<=actual and min(timed)>max(indexed[tag]["checked"] for tag in REQUIRED),
             "Measurement before correctness review")
    if "query516" in indexed:
        must(indexed["local516"]["checked"]<indexed["query516"]["start"],"Wrong callback order")
    for tag in FRESH.keys() & actual:
        panel = "belgium" if tag in REPLICAS else "unseen" if tag in EXTRA else tag[6:]
        must(indexed["layout-"+panel]["checked"]<indexed[tag]["start"],"Missing review before follow-up")
    for tag in extra:
        must(indexed["fresh-unseen"]["checked"]<timestamp<indexed[tag]["start"] and
             indexed[tag]["reader"]==REVIEW,"Supplementary check out of order")
    if "fresh-direct-a" in actual:
        directory = folder_for("fresh-direct-a")
        source = read_json(directory/"source.json")
        original_review = read_json(HERE/"attempts/52737225032-review.json")
        accepted_review = read_json(directory/"review.json")
        first,accepted = [rec.public_ledger.job_info(source,r,SHA) for r in (original_review,accepted_review)]
        must(source["id"]==52734624175 and original_review["id"]==52737225032 and
             original_review["head_sha"]==REPEAT and original_review["unusable_pages"]=={"113":2003} and
             original_review["updated_at"]<accepted_review["created_at"] and
             accepted_review["id"]==52737653846 and accepted_review["head_sha"]==REVIEW and
             all(first[k]==accepted[k] for k in ("receipt","source","sha256","candidate","driver","study","records")),
             "Changed original Direct observations on transport retry")
    if not partial:
        must(len(rows)==31 and len(ids)==62,"Wrong run count")
    return rows


if __name__=="__main__":
    ci = platform()
    print("Release jobs",ci["passed"],"Distribution",ci["distribution"])
    if "--audit" in sys.argv:
        print("Source audit",p.publication())
    print("Verified pairs",len(studies(ci,"--partial" in sys.argv)))
