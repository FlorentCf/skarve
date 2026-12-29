"""Audit the exact handoff, archive and published CI status without launching package jobs."""
from hashlib import sha256
import json
import re
import subprocess
import sys

from target import BRANCH, CI, COMMENT, HERE, PREVIOUS, ROOT, SHA

sys.path.insert(0,str(ROOT))
import action_data
from action_data import query, select
from evidence import must
import freeze

ORIGIN = freeze.PROJECT
FILE = HERE/"handoff.json"


def git(*args):
    return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()


def status(data):
    """Report missing, failed and successful jobs separately, including skipped matrices."""
    handoff=data["handoff"]
    must(handoff["id"]==COMMENT and handoff["html_url"]==ORIGIN+f"/pull/20#issuecomment-{COMMENT}" and
         re.fullmatch("[a-f0-9]{64}",handoff["body_sha256"]) and data["public"] is True,
         "Wrong handoff or visibility")
    must(handoff["commit"]==data["branch_commit"]==data["engine"]["commit"]==SHA and
         data["branch"]==BRANCH and data["base"]==PREVIOUS==git("rev-parse",SHA+"^") and
         git("rev-list","--parents","-1",SHA).split()==[SHA,PREVIOUS],"Wrong engine or parent")
    must(freeze.git_identifiers(SHA)==data["engine"] and
         data["delta"]==git("diff","--name-only",PREVIOUS,SHA).splitlines(),"Source archive changed")
    runs=data["workflows"]
    must([w["id"] for w in runs]==list(CI) and {w["path"] for w in runs}==set(freeze.RUNNERS),
         "Wrong workflow pair")
    summary=[]
    all_ids=set()
    for item in runs:
        n=item["id"]
        must(item["head_sha"]==SHA and item["head_branch"]==BRANCH and
             item["html_url"]==ORIGIN+f"/actions/runs/{n}" and item["event"]=="workflow_dispatch",
             "CI on a different revision")
        expected=freeze.RUNNERS[item["path"]]
        actual=set()
        incomplete=[]
        unassigned=[]
        for job in item["jobs"]:
            must(job["head_sha"]==SHA and job["id"] not in all_ids and
                 job["run_attempt"]==item["run_attempt"],"Unrelated or stale job")
            all_ids.add(job["id"])
            if job["name"]=="dependency-review" and job["conclusion"]=="skipped":
                continue
            if job["conclusion"]=="success":
                must(job["steps"]>0,"Empty successful job")
                actual.add(job["name"])
            else:
                incomplete.append(job["id"])
                if job["conclusion"]=="cancelled" and job["steps"]==0 and any(
                        "not acquired by Runner" in a["message"] for a in job.get("annotations",[])):
                    unassigned.append(dict(name=job["name"],id=job["id"],completed_at=job["completed_at"]))
        summary.append(dict(workflow=item["path"],run=n,attempt=item["run_attempt"],
            conclusion=item["conclusion"],passed=len(actual&expected),required=len(expected),
            missing=sorted(expected-actual),incomplete=incomplete,unassigned=unassigned))
    ready=all(r["conclusion"]=="success" and not r["missing"] and not r["incomplete"] for r in summary)
    if ready:
        previous=freeze.BRANCH
        try:
            freeze.BRANCH=BRANCH
            must(freeze.validate(data,SHA,compare_git=True)==SHA,"Cross-platform validation failed")
        finally:
            freeze.BRANCH=previous
    return dict(ready=ready,checks=summary)


def previous_attempts(data,records):
    """Match the failed assignment history to its own job IDs and attempts."""
    by_run={w["id"]:w for w in data["workflows"]}
    expected=[(k,i) for k,w in by_run.items() for i in range(1,w["run_attempt"])]
    must([(r["id"],r["run_attempt"]) for r in records]==expected,"Missing earlier CI attempts")
    failed=[]
    for r in records:
        w=by_run[r["id"]]
        must(all(r[k]==w[k] for k in ("head_sha","head_branch","path")) and
             r["conclusion"]=="failure" and r["updated_at"]<=w["updated_at"],
             "Unrelated CI history")
        rows=[j for j in r["gaps"] if j["conclusion"]=="cancelled"]
        wheels=w["path"].endswith("build-wheels.yml")
        name="macos" if not wheels else "macos-arm64" if r["run_attempt"]<=3 else "npm install on macos-arm64"
        must(len(rows)==1 and rows[0]["name"]==name and
             rows[0]["steps"]==0 and any("not acquired by Runner" in a["message"]
             for a in rows[0]["annotations"]),"Missing runner evidence")
        other=[j for j in r["gaps"] if j not in rows]
        must(len(other)==int(name=="macos-arm64") and all(j["name"].startswith("npm install on ") and
             j["conclusion"]=="skipped" and j["steps"]==0 for j in other),"Additional CI failure")
        if wheels and r["run_attempt"]==4:
            prior=r["successful"]
            roster=freeze.RUNNERS[w["path"]]-{name}
            must(len(prior)==len(roster) and {j["name"] for j in prior}==roster and all(
                 j["head_sha"]==SHA and j["run_attempt"]==4 and j["conclusion"]=="success"
                 and j["steps"]>0 for j in prior),"Unverified previous distribution jobs")
            for j in prior:
                latest,=[v for v in w["jobs"] if v["name"]==j["name"]]
                must(all(j[k]==latest[k] for k in ("head_sha","steps","completed_at","conclusion")),
                     "An earlier job was replaced in the install retry")
        failed.append(rows[0]["id"])
    must(len(set(failed))==len(failed),"Duplicate failed job")
    return failed


def workflow(number):
    data=query(f"actions/runs/{number}")
    fields="id html_url path head_branch head_sha event run_attempt conclusion created_at updated_at"
    result=select(data,fields)
    jobs=query(f"actions/runs/{number}/attempts/{data['run_attempt']}/jobs?per_page=100")
    must(result["id"]==number and len(jobs["jobs"])==jobs["total_count"],"Incomplete job list")
    result["jobs"]=[]
    for j in jobs["jobs"]:
        row=select(j,"id name conclusion head_sha completed_at run_attempt")
        row["steps"]=len(j["steps"])
        if j["conclusion"] not in ("success","skipped"):
            notes=query(f"check-runs/{j['id']}/annotations?per_page=100")
            row["annotations"]=[select(s,"annotation_level message") for s in notes]
        result["jobs"].append(row)
    return result


def capture():
    message=query(f"issues/comments/{COMMENT}")
    must(SHA in message["body"] and all(f"runs/{n}" in message["body"] for n in CI),
         "Unrelated PR handoff")
    handoff=select(message,"id html_url created_at updated_at")
    handoff.update(commit=SHA,body_sha256=sha256(message["body"].encode()).hexdigest())
    branch=git("ls-remote","origin","refs/heads/"+BRANCH).split()
    repo=query("git/ref/heads/"+BRANCH)
    must(repo["object"]["sha"]==SHA and branch==[SHA,"refs/heads/"+BRANCH],"Branch moved")
    runs=[workflow(n) for n in CI]
    visibility=json.loads(subprocess.check_output(["gh","api","repos/"+action_data.REPOSITORY]))
    data=dict(public=visibility["visibility"]=="public" and visibility["private"] is False,
              branch=BRANCH,branch_commit=SHA,base=PREVIOUS,engine=freeze.git_identifiers(SHA),
              handoff=handoff,workflows=runs,delta=git("diff","--name-only",PREVIOUS,SHA).splitlines())
    status(data)
    output=json.dumps(data,sort_keys=True,indent=2,allow_nan=False)+"\n"
    action_data.check_public(output)
    with FILE.open("x",encoding="utf-8") as handle:
        handle.write(output)


if __name__=="__main__":
    if sys.argv[1:]==["--capture"]:
        capture()
    print(json.dumps(status(json.loads(FILE.read_bytes())),indent=2))
