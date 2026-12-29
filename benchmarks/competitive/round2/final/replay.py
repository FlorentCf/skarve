"""Reconstruct the decision on c49fa75 from the archived public measurements."""
import argparse
import csv
from io import StringIO
import json
from pathlib import Path
import tempfile

import controls
from controls import must, read_json
import provenance_final
from release_gate import previous_attempts
from target import HERE, PREVIOUS, ROOT, SHA
from schedule import PATHS, ROUNDS
import transfer_review
import speed_review
import report_final


def decide(checks,additional,timing,ci):
    issues=checks["issues"][:]
    if additional["geometry"]["issues"]:
        issues.append("Additional support geometry")
    for record in additional["nodes"]:
        issues.extend(record["version"]+" "+issue for issue in record["issues"])
    if not ci["ready"]:
        issues.append("Incomplete cross-platform validation")
    results=timing["results"]
    must(list(results)==list(PATHS) and timing["ranks"]==[21,41]
         and timing["slots"]==372 and timing["fields"]==309504,"Wrong timing denominators")
    for method,row in results.items():
        if row["identical"]!=ROUNDS+1 or not timing["matches_archive"][method]:
            issues.append("Answer drift on "+method)
        if not row["excludes_over_5"]:
            issues.append("A slowdown over 5% remains possible on "+method)
    return dict(verdict="HOLD" if issues else "GO",issues=issues,
                slower_over_5=[k for k,r in results.items() if r["over_5"]])


def summary(jobs,ci,checks,extra,timing):
    past=previous_attempts(read_json(HERE/"handoff.json"),read_json(HERE/"queue.json"))
    state=decide(checks,extra,timing,ci)
    blocks=checks["orthogonal"]
    keys=checks["keys"]
    distribution=sum(r["passed"] for r in ci["checks"])
    return dict(**state,candidate=SHA,parent=PREVIOUS,release=ci,ci_passed=distribution,
                earlier_unassigned=past,study_count=len(jobs),review_count=len(jobs),
                library=jobs[0]["library"],cli_builds=sorted({r["cli"] for r in jobs}),
                steps=checks["steps"],identity=dict(unique=keys["node_unique"],keys=keys["node_keys"],
                collisions=keys["collisions"],budget={k:sum(keys[k].values())
                for k in ("cap_python","cap_node")},damage=keys["damage"],ceiling=keys["ceiling"]),
                blocks=dict(zones=blocks["cases"],queries=blocks["queries"],rows=blocks["checked"]),
                controls=checks["baseline"]["counts"],extra=extra,admin=timing)


def csv_text(rows):
    sink=StringIO(newline="")
    cols=["method","rep","warmup","first","previous_ms","candidate_ms","ratio",
          "identical","previous_build_ms","candidate_build_ms"]
    writer=csv.DictWriter(sink,fieldnames=cols,lineterminator="\n")
    writer.writeheader()
    for r in rows:
        writer.writerow(dict(r,warmup=r["rep"]==0))
    return sink.getvalue()


def dump(path,contents):
    body=contents if isinstance(contents,str) else json.dumps(
        contents,sort_keys=True,allow_nan=False,indent=2,ensure_ascii=False)+"\n"
    must(body.endswith("\n") and not body.endswith("\n\n"),"Unexpected line endings")
    with path.open("x",encoding="utf-8",newline="") as f:
        f.write(body)


def generate(dest):
    jobs,ci=provenance_final.check()
    checks=controls.score()
    extra=transfer_review.score()
    timing,pairs=speed_review.score()
    state=summary(jobs,ci,checks,extra,timing)
    dest.mkdir(parents=True,exist_ok=True)
    dump(dest/"runs.json",jobs)
    dump(dest/"gates.json",dict(**checks,additional=extra))
    dump(dest/"summary.json",state)
    dump(dest/"pairs.csv",csv_text(pairs))
    dump(dest/"admin.svg",report_final.plot(timing))
    dump(dest/"RUNS.md",report_final.index(jobs,state))
    dump(dest/"README.md",report_final.verdict(jobs,state,checks))
    return {k:state[k] for k in ("candidate","verdict","issues","slower_over_5","ci_passed",
                                 "study_count","review_count")}


def verify():
    with tempfile.TemporaryDirectory() as working:
        folder=Path(working)
        state=generate(folder)
        files=list(folder.iterdir())
        for path in files:
            stored=HERE/path.name
            must(stored.is_file() and not stored.is_symlink() and path.read_bytes()==stored.read_bytes(),
                 "Stale file "+path.name)
        return dict(rebuilt=len(files),**state)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit",type=Path,help="Generate in a new directory outside the repository")
    dest=parser.parse_args().emit
    if dest:
        must(not dest.exists() and not dest.resolve().is_relative_to(ROOT.parents[1]),
             "Use a different directory outside the repository")
        result=generate(dest)
    else:
        result=verify()
    print(json.dumps(result,indent=2))
