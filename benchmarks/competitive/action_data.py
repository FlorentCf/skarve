"""Capture public run identities, artifact digests and human review notes, without private runner state."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess

REPOSITORY = "FlorentCf/skarve"
ROOT = Path(__file__).resolve().parent


def query(url):
    return json.loads(subprocess.check_output(["gh","api",f"repos/{REPOSITORY}/"+url]))


def select(source, fields):
    return {f:source[f] for f in fields.split()}


def capture(number, notes=False):
    base = f"actions/runs/{number}"
    data = select(query(base),"html_url head_branch head_sha created_at updated_at run_attempt conclusion id path")
    if data["path"] != ".github/workflows/benchmark-sota.yml" or data["conclusion"] is None:
        raise ValueError(f"{number} is not a finished benchmark run")
    artifacts = query(base+"/artifacts?per_page=100")
    if len(artifacts["artifacts"]) != artifacts["total_count"]:
        raise ValueError("Uncollected artifacts")
    data["artifacts"] = [select(a, "name digest size_in_bytes expires_at id") for a in artifacts["artifacts"]]
    if notes:
        jobs = query(base+"/jobs?per_page=100")
        if len(jobs["jobs"]) != jobs["total_count"]:
            raise ValueError("Uncollected jobs")
        data["jobs"] = []
        for j in jobs["jobs"]:
            if j["conclusion"] == "skipped":
                continue
            if j["head_sha"] != data["head_sha"]:
                raise ValueError("Conflicting driver revisions")
            job = select(j,"id name conclusion started_at completed_at")
            entries = query(f"check-runs/{job['id']}/annotations?per_page=100")
            if len(entries) >= 100:
                raise ValueError("Possible truncation of review entries")
            job["notices"] = [select(n,"title message") for n in entries if n["annotation_level"]=="notice" and n["title"]]
            data["jobs"].append(job)
    return data


def check_public(text):
    markers = ("authorization:", "bearer ", "/workspace/", "/home/", "/users/",
               "x-amz-", "x-goog-signature", "?sig=", "&sig=")
    if any(s in text.lower().replace(chr(92), "/") for s in markers):
        raise ValueError("Review possible local paths or credential-like strings")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out",type=Path,default=ROOT/"data/actions")
    parser.add_argument("--notes",action="store_true")
    parser.add_argument("run",type=int,nargs="+")
    args = parser.parse_args()
    args.out.mkdir(exist_ok=True,parents=True)
    for number in args.run:
        result = capture(number,args.notes)
        data = json.dumps(result,ensure_ascii=False,indent=2,allow_nan=False)+"\n"
        check_public(data)
        (args.out/f"{number}.json").write_text(data)
        print(number,result["conclusion"],len(result["artifacts"]),sum(len(j["notices"]) for j in result.get("jobs",[])),
              flush=True)


if __name__ == "__main__":
    main()
