"""Record a specific release owner's handoff and CI on the same immutable object.

A branch update alone never selects the measurement target. The operator reads
the release discussion and supplies the exact comment and two cross-platform
run IDs. This program has no GitHub write operations.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import tempfile

import action_data
from agreement import ROOT
from candidate import CANDIDATE, FROZEN, INPUTS, LOCKS, changes, git
from evidence import must, read_json
from reproduce import check_revision

PROJECT="https://github.com/"+action_data.REPOSITORY
BRANCH="rc/v0.5.0"
RECHECK=ROOT/"data/recheck"
RUNNERS={
    ".github/workflows/ci.yml":{"windows","macos","linux (native)","linux (exactextract)"},
    ".github/workflows/build-wheels.yml":{
        "macos-arm64","windows-x86_64","alpine-x86_64","linux-arm64","alpine-arm64","npm package",
        "linux-x86_64","macos-x86_64","npm install on macos-arm64","npm install on macos-x86_64",
        "npm install on windows-x86_64","npm install on linux-arm64","npm install on linux-x86_64"}
}


def workflow(number):
    data=action_data.query(f"actions/runs/{number}")
    fields="id html_url path head_branch head_sha event run_attempt conclusion created_at updated_at"
    result=action_data.select(data,fields)
    must(result["id"]==number,"Wrong workflow run")
    page=action_data.query(f"actions/runs/{number}/jobs?per_page=100")
    must(page["total_count"]==len(page["jobs"]),"Missing CI jobs")
    result["jobs"]=[action_data.select(job,"id name conclusion head_sha completed_at") for job in page["jobs"]]
    return result


def git_identifiers(revision):
    """Match the registered file set with an independent extraction of the new source."""
    check_revision(revision)
    must(git("cat-file","-t",revision).strip()==b"commit","Expected a full commit ID")
    files=git("ls-tree","-rz",revision,"--",*INPUTS)
    must(files and files.endswith(b"\0"),"Missing tracked sources")
    records=files[:-1].split(b"\0")
    import io
    import tarfile
    with tempfile.TemporaryDirectory() as d:
        raw=git("archive",revision,"--",*INPUTS)
        with tarfile.open(fileobj=io.BytesIO(raw)) as archive:
            archive.extractall(d,filter="data")
        for item in records:
            text,path=item.split(b"\t",1)
            mode,kind,oid=text.split()
            target=Path(d)/path.decode()
            must(kind==b"blob" and mode in (b"100644",b"100755") and
                 target.is_file() and not target.is_symlink(),"Unexpected source file")
            body=target.read_bytes()
            must(hashlib.sha1(f"blob {len(body)}\0".encode()+body).hexdigest()==oid.decode(),
                 "Archive and Git contents differ")
    for name in LOCKS:
        must((ROOT/name).read_bytes()==git("show",f"{FROZEN}:benchmarks/competitive/{name}"),
             "Changed registration")
    return dict(commit=revision,tree=git("rev-parse",revision+"^{tree}").decode().strip(),
                tracked_files=len(records),git_listing_sha256=hashlib.sha256(files).hexdigest(),
                archive_compared=True,verified_locks=list(LOCKS),registration_commit=FROZEN,
                delta=changes(revision))


def validate(freeze,revision,*,compare_git=False):
    check_revision(revision)
    handoff=freeze["handoff"]
    must(handoff["html_url"]==PROJECT+"/pull/20#issuecomment-"+str(handoff["id"]) and
         handoff["commit"]==freeze["engine"]["commit"]==revision==freeze["branch_commit"] and
         freeze["branch"]==BRANCH and freeze["engine"]["registration_commit"]==FROZEN and
         freeze["engine"]["archive_compared"] and freeze["engine"]["verified_locks"]==list(LOCKS) and
         re.fullmatch("[a-f0-9]{64}",handoff["body_sha256"]),"Unidentified handoff")
    runs=freeze["workflows"]
    must(len(runs)==len(RUNNERS) and {r["path"] for r in runs}==set(RUNNERS) and
         len({r["id"] for r in runs})==len(runs),"Incomplete cross-platform runs")
    jobs=set()
    for r in runs:
        must(r["conclusion"]=="success" and r["head_branch"]==BRANCH and r["head_sha"]==revision
             and r["html_url"]==PROJECT+f"/actions/runs/{r['id']}","Different CI revision or failed run")
        passed=set()
        for job in r["jobs"]:
            optional=(r["path"]==".github/workflows/ci.yml" and job["name"]=="dependency-review")
            must(job["head_sha"]==revision and job["id"] not in jobs and
                 (job["conclusion"]=="success" or (optional and job["conclusion"]=="skipped")),
                 "Missing successful job on candidate")
            if job["conclusion"]=="success":
                passed.add(job["name"])
            jobs.add(job["id"])
        must(RUNNERS[r["path"]]<=passed,"Missing cross-platform job")
    if compare_git:
        must(git_identifiers(revision)==freeze["engine"],"Mismatched candidate archive")
    return revision


def capture(revision,comment,runs):
    check_revision(revision)
    message=action_data.query(f"issues/comments/{comment}")
    must(message["id"]==comment and re.search(r"(?<![a-f0-9])"+revision+r"(?![a-f0-9])",
         message["body"].lower()),"Comment does not identify this full SHA")
    handoff=action_data.select(message,"id html_url created_at updated_at")
    handoff.update(commit=revision,body_sha256=hashlib.sha256(message["body"].encode()).hexdigest())
    remote=git("ls-remote","--heads","origin","refs/heads/"+BRANCH).decode().split()
    must(len(remote)==2 and remote[0]==revision and remote[1]=="refs/heads/"+BRANCH,
         "Remote revision changed")
    result=dict(handoff=handoff,branch=BRANCH,branch_commit=remote[0],
                engine=git_identifiers(revision),workflows=[workflow(i) for i in runs])
    validate(result,revision)
    return result


def frozen(*,compare_git=False):
    record=read_json(RECHECK/"freeze.json")
    target=record["engine"]["commit"]
    must(target!=CANDIDATE,"Replacement must be a new engine object")
    return validate(record,target,compare_git=compare_git)


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("revision")
    p.add_argument("comment",type=int)
    p.add_argument("runs",type=int,nargs=2)
    p.add_argument("--out",type=Path,required=True)
    args=p.parse_args()
    record=capture(args.revision,args.comment,args.runs)
    body=json.dumps(record,indent=2,sort_keys=True,allow_nan=False)+"\n"
    action_data.check_public(body)
    args.out.parent.mkdir(parents=True,exist_ok=True)
    with args.out.open("x") as stream:
        stream.write(body)
    print(record["engine"]["commit"],record["engine"]["tree"])
