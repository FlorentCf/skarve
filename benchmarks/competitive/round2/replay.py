"""Offline byte-for-byte regeneration of the 23155a0 evidence and results."""
import argparse
import json
from pathlib import Path
import tempfile

import records as rec
import gate_audit
import ledger
import measurements
import provenance2
import reports
import explorer2
from evidence import must
from round2 import handoff


def dump(path,contents):
    text=contents if isinstance(contents,str) else json.dumps(
        contents,sort_keys=True,allow_nan=False,indent=2,ensure_ascii=False)+"\n"
    must(text.endswith("\n") and not text.endswith("\n\n"),"Unexpected lines at end of "+path.name)
    with path.open("x",encoding="utf-8") as file:
        file.write(text)


def write_gates(dest,gates,workers):
    dump(dest/"runs.csv",ledger.csv_text(workers,("study","run","review","driver","cpu")))
    dump(dest/"step-failures.csv",ledger.csv_text(gates["step_failures"],("axis","role","ulp","path","fields")))
    dump(dest/"http.csv",ledger.csv_text(gates["http"],("case","policy","op","prior_gets","gets")))
    dump(dest/"gates.json",gates["gates"])


def report(dest):
    workers=provenance2.check()
    gates=gate_audit.replay()
    result,admin=measurements.collect()
    dest.mkdir(parents=True,exist_ok=True)
    export=dest/"export"
    state,diff,losses,excluded=measurements.write(export,result,admin)
    write_gates(export,gates,workers)
    state.update(engine=rec.SHA,previous=handoff.BASE,control=rec.RC,gate=gates["state"],
                 sources=len(workers),completed_reviews=len(workers),
                 incomplete_reviews=provenance2.review_attempts(),
                 library=workers[0]["candidate_sha256"])
    dump(export/"summary.json",state)
    dump(dest/"README.md",reports.overview(result,admin,state,diff))
    dump(dest/"REGISTERED.md",reports.registered(result,diff))
    dump(dest/"SPECIALISTS.md",reports.specialist(result,diff))
    dump(dest/"ADMIN.md",reports.admin_report(result,admin))
    dump(dest/"REUSE.md",reports.reuse(result))
    dump(dest/"LOSSES.md",reports.loss_report(result,admin,losses))
    dump(dest/"RUNS.md",reports.sources(workers))
    dump(dest/"explore.html",explorer2.render(result,admin,gates,diff))
    return state


def verify():
    with tempfile.TemporaryDirectory() as working:
        folder=Path(working)
        state=report(folder)
        files={p.relative_to(folder) for p in folder.rglob("*") if p.is_file()}
        actual={p.relative_to(rec.HERE) for p in (rec.HERE/"export").rglob("*") if p.is_file()}
        must(actual=={p for p in files if p.parts[0]=="export"},"Incomplete or unexpected export")
        for path in sorted(files):
            got=rec.HERE/path
            must(got.is_file() and not got.is_symlink() and (folder/path).read_bytes()==got.read_bytes(),
                 "Stale "+str(path))
    return dict(rebuilt=len(files),**state)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit",type=Path,help="Generate only in a new directory outside the repository")
    dest=parser.parse_args().emit
    if dest:
        must(not dest.exists() and not dest.resolve().is_relative_to(rec.ROOT.parents[1]),
             "Use a new directory outside the repository")
        result=report(dest)
    else:
        result=verify()
    print(json.dumps(result,indent=2,allow_nan=False))
