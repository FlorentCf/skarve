"""Verify the frozen SHA, chronology and reuse of the unchanged public workflow."""
from pathlib import Path
import sys
from unittest.mock import patch

from revision import BASE, BRANCH, HANDOFF, HERE, PARENT, RETEST, ROOT, RUNS, SHA, START, earlier, old
from gates import TAGS, must, read_json
import receipts as parent
from receipts import git, PREFIX, WORKFLOW, freeze, p

PATH = parent.PATH+"cursor/"
CHECKS = "d452a6f96e4dc5ed5ef9cfbfc3e9898cfb7168b3"
PROTOCOL = "d452a6f96e4dc5ed5ef9cfbfc3e9898cfb7168b3"
FILES = ["src/typed_reduce.rs"]


def platform():
    source = read_json(HERE/"handoff.json")
    must(source["handoff"]["id"]==HANDOFF and tuple(r["id"] for r in source["workflows"])==RUNS,
         "Wrong handoff or builds")
    with patch.object(freeze,"BRANCH",BRANCH):
        freeze.validate(source,SHA,compare_git=True)
    chain = [SHA,PARENT,old["PARENT"],
             earlier.PARENT,earlier.original.MID,BASE]
    for new,before in zip(chain,chain[1:]):
        must(git("rev-list","--parents","-1",new).decode().split()==[new,before],"Different lineage")
    must(git("diff","--name-only",PARENT,SHA).decode().splitlines()==FILES,"Unexpected engine change")
    attempts = read_json(HERE/"ci-attempts.json")
    roster = [(w["id"],n) for w in source["workflows"] for n in range(1,w["run_attempt"]+1)]
    must([(a["id"],a["run_attempt"]) for a in attempts]==roster,"Wrong CI attempts")
    passed,gaps,timeouts = [],[],[]
    for a in attempts:
        wf, = (w for w in source["workflows"] if w["id"]==a["id"])
        must(a["head_sha"]==SHA and a["head_branch"]==BRANCH and
             a["event"]==wf["event"]=="workflow_dispatch" and a["path"]==wf["path"],
             "Unexpected CI target")
        good = [j for j in a["jobs"] if j["status"]=="success"]
        rest = [j for j in a["jobs"] if j["status"]!="success"]
        must(all(j["steps"]>0 for j in good) and
             all(j["steps"]==0 for j in rest if j["status"]=="skipped"),"Unexplained CI omission")
        if a["run_attempt"]==wf["run_attempt"]:
            must(a["conclusion"]=="success" and {j["name"] for j in good}==freeze.RUNNERS[wf["path"]]
                 and {(j["id"],j["name"],j["status"]) for j in a["jobs"]}==
                 {(j["id"],j["name"],j["conclusion"]) for j in wf["jobs"]},"Missing final CI jobs")
            passed.append(len(good))
        else:
            failed = [j for j in rest if j["status"]!="skipped"]
            must(a["conclusion"]=="failure" and failed and
                 all(j["status"]=="cancelled" for j in failed),"Unexplained unsuccessful attempt")
            for j in failed:
                reason = dict(run=wf["id"],attempt=a["run_attempt"],job=j["id"],name=j["name"])
                if j["not_assigned"]:
                    must(not j["runner"] and j["steps"]==0 and not j["cancelled_steps"] and
                         j["name"] in ("macos","macos-arm64"),"Unexpected unassigned job")
                    gaps.append(reason)
                else:
                    must(j["runner"] and j["timeout"] and j["name"]=="linux (exactextract)" and
                         j["cancelled_steps"]==["Install declared build and test prerequisites"],
                         "Unexpected interruption in a job that started")
                    timeouts.append(reason)
    must(any(r["job"]==163418815127 for r in gaps) and
         any(r["job"]==163418815068 for r in timeouts),"Omitted the initial cancellations")
    must(passed==[4,13],"Wrong release counts")
    with patch.multiple(p,HERE=HERE,RUNS=RUNS):
        distribution = p.distribution(source["workflows"][1])
    return dict(passed=passed,unassigned=gaps,timeouts=timeouts,delta=FILES,distribution=distribution,
                sources=source["engine"]["tracked_files"],handoff=source["handoff"]["created_at"])


def history():
    workflow = parent.previous.history()
    allowed = {PREFIX+name for name in ("public_study.sh","public_review.py","data/manifest.json","README.md")}
    allowed.update(PREFIX+"round2/final/unified/"+name for name in (
        "README.md","app.js","build.py","history.js","results.js","release.js","style.css",
        "test_unified.py","test.cjs","skarve.html"))
    changes = git("diff","--name-only",START).decode().splitlines()
    must(all(k in allowed or k.startswith(PATH) for k in changes),"Outside the independent cursor review")
    for name in ("PLAN.md","STABILITY.md","revision.py","driver.py","spans.py","grid.py","cursor_pairs.py",
                 "source_cursor.py","handoff.json","ci-attempts.json","artifacts.json","build-steps.json",
                 "stores/signals-belgium.json","direct/signals-unseen.json","grid/signals-unseen.json","targets.json"):
        must((HERE/name).read_bytes()==git("show",CHECKS+":"+PATH+name),"Changed registration "+name)
    must(git("show",START+":"+WORKFLOW)==workflow,"Workflow changed")
    return workflow


def transport():
    from public_ledger import job_info
    directory = HERE/"public/fresh-known"
    source = read_json(directory/"source.json")
    first = read_json(HERE/"attempts/52818930652-review.json")
    second = read_json(directory/"review.json")
    original, recovered = [job_info(source,record,SHA) for record in (first,second)]
    must(source["id"]==52815327593 and first["id"]==52818930652 and
         first["head_sha"]=="c61748765b02597ec4f508d240558f480eadc8d8" and
         first["unusable_pages"]=={"147":2127} and
         first["updated_at"]<second["created_at"] and second["id"]==52819404618 and
         second["head_sha"]=="a18853504355771e3c8a7c0c16d15fb721a58288" and
         original["pages"]==277 and original["pages"]!=recovered["pages"] and
         all(original[k]==recovered[k] for k in ("receipt","source","sha256","candidate","driver","study","records")),
         "Different measurements after fresh-known review retry")
    return recovered


def studies(ci,partial=False):
    with patch.multiple(parent,history=history,PATH=PATH,CHECKS=CHECKS,PROTOCOL=PROTOCOL):
        rows = parent.studies(ci,partial)
    must(all(r["library"]!=read_json(RETEST/"summary.json")["library"] for r in rows),
         "Reused an earlier binary")
    if any(r["study"]=="fresh-known" for r in rows):
        transport()
    return rows


def control_table(jobs):
    from tables_retest import table,finish,run
    controls = [r for r in jobs if r["study"] in TAGS]
    must([j["study"] for j in controls]==list(TAGS),"Missing controls")
    latest = max(j["checked"] for j in controls)
    return finish(["# Public correctness jobs for "+SHA[:7],"",
        "[Review](CHECKS.md) · [Plan](PLAN.md) · [Platform jobs](handoff.json) · [Receipts](public)","",
        f'All {len(controls)} studies use the same release library with SHA-256 `{controls[0]["library"]}`. '
        f'The last artifact review finished at {latest}. Each review reads the original public records on '
        'a separate runner. The timing jobs must start after these reviews.',"",
        *table(["Study","Measurement","Review","Processor","Reviewed UTC"],
          [[f'[{r["study"]}]({r["folder"]})',run(r["source"]),run(r["review"]),r["cpu"],r["checked"]]
            for r in controls])])


if __name__=="__main__":
    ci = platform()
    print("Release jobs",ci["passed"],"Distribution",ci["distribution"])
    if "--audit" in sys.argv:
        print("Source audit",p.publication())
    print("Verified pairs",len(studies(ci,"--partial" in sys.argv)))
