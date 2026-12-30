"""Recompute the independent v0.6.0 decision and every public evidence table."""
import argparse
import importlib.util
import csv
from io import StringIO
import json
from pathlib import Path
import tempfile

from candidate060 import BASE, FINAL, HERE, ROOT, SHA
from controls060 import checks, must, read_json, speed_review
import layout_score060
import diagnostic060
import report060
import fresh_score
import provenance060
import remote_review
import review060

# Both round2/ and round2/final/ contain replay.py. Pin the signed-off admin
# decision and CSV writer by file, independent of legacy sys.path side effects.
spec = importlib.util.spec_from_file_location("approved_review", FINAL/"replay.py")
previous = importlib.util.module_from_spec(spec)
spec.loader.exec_module(previous)
must(previous.HERE==FINAL and previous.SHA==SHA and previous.PREVIOUS==BASE,
     "Unexpected review or engine binding")
dump = previous.dump


def csv_rows(rows):
    sink = StringIO(newline="")
    writer = csv.DictWriter(sink, fieldnames=list(rows[0]), lineterminator="\n")
    writer.writeheader()
    for row in rows:
        writer.writerow({k:json.dumps(v, separators=(",",":")) if isinstance(v,(dict,list)) else v
                         for k,v in row.items()})
    return sink.getvalue()


def http_history(data):
    """Compare the original HTTP costs directly against the approved c49fa75 evidence."""
    def rows(arch):
        return arch["locked"]["probes"]["passes"][0]["pairs"]
    before = read_json(FINAL/"gates.json")["baseline"]["data"]
    result = []
    for old,new in zip(rows(before),rows(data),strict=True):
        must((old["case"],old["policy"])==(new["case"],new["policy"]) and
             new["same_answer"] and new["same_bytes"], "Changed HTTP profile")
        for op in ("carve","table"):
            a,b = old[op],new[op]
            counts = {k:b[k] for k in ("gets","heads","body","duplicate")}
            must(counts=={k:a[k] for k in counts},"Changed remote costs against c49fa75")
            result.append(dict(case=new["case"],policy=new["policy"],op=op,**counts))
    must(len(result)==50,"Incomplete HTTP policy roster")
    # Include the 15 URL and baseline profiles outside the 25 API pair comparisons.
    before, current = [read_json(f/"public/probes/probes.json")["first"]["open_policy"]["data"]
                       for f in (FINAL,HERE)]
    must(before["policies"]==current["policies"] and before["measurements"]==current["measurements"],
         "Changed HTTP profile, range digest, cost or answer vs c49fa75")
    all_profiles = [dict(case=k, **r) for k,records in current["measurements"].items() for r in records]
    must(len(all_profiles)==65 and sum(bool(r["duplicated"]) for r in all_profiles)==9,
         "Wrong open-policy denominator")
    return all_profiles


def decide(locked, extra, admin, surface, remote, layouts, fresh, ci):
    state = previous.decide(locked,extra,admin,dict(ready=ci["passed"]==[4,13]))
    reasons = state["issues"][:]
    reasons.extend(surface["errors"])
    reasons.extend(fresh["issues"])
    for run in remote:
        reasons.extend(run["errors"])
    must(remote[-1]["wire_comparison"],"Corrected ETag check missing")
    if layouts["matched"]["simultaneous"].get("loss"):
        reasons.append("Initial single-process losses against the matching explicit layout")
    if layouts["byte"]["simultaneous"].get("loss"):
        reasons.append("One-byte default regressed against c49fa75")
    return dict(verdict="HOLD" if reasons else "GO",issues=reasons,
                admin_slower_over_5=state["slower_over_5"])


def generate(dest):
    ci = provenance060.platform()
    audit = provenance060.publication()
    jobs = provenance060.studies(ci)
    locked, extra = checks()
    costs = http_history(locked["baseline"]["data"])
    timing, pairs = speed_review.score()
    surface = review060.surface()
    first, repeat = (remote_review.score(k) for k in ("remote060","remote-repeat"))
    layouts, cells, builds, direct = layout_score060.score()
    fresh,signals,launches = fresh_score.score(cells,direct)
    equal, readers, fixed = diagnostic060.score(builds)
    decision = decide(locked, extra, timing, surface, [first,repeat], layouts, fresh, ci)
    keys = locked["keys"]
    state = dict(candidate=SHA, baseline=BASE, **decision, release=ci, audit=audit,
                 study_count=len(jobs), library=jobs[0]["library"], steps=locked["steps"],
                 identity=dict(unique=keys["node_unique"],keys=keys["node_keys"],
                     budget={k:sum(keys[k].values()) for k in ("cap_python","cap_node")},
                     damage=keys["damage"],ceiling=keys["ceiling"]),
                 blocks=locked["orthogonal"]["checked"], controls=locked["baseline"]["counts"],
                 extra=extra, admin=timing, surface=surface, remote=repeat, initial_remote=first,
                 layouts=layouts, fresh=fresh, exploratory_256=equal, http_overlap=sum(bool(r["duplicated"]) for r in costs))
    dest.mkdir(parents=True,exist_ok=True)
    dump(dest/"summary.json",state)
    dump(dest/"gates.json",dict(**locked,additional=extra))
    dump(dest/"runs.json",jobs)
    dump(dest/"pairs.csv",previous.csv_text(pairs))
    dump(dest/"layouts.csv",csv_rows(cells))
    dump(dest/"builds.csv",csv_rows(builds))
    dump(dest/"direct.csv",csv_rows(direct))
    dump(dest/"signals.csv",csv_rows(signals))
    dump(dest/"readers.csv",csv_rows(readers))
    dump(dest/"edge256.csv",csv_rows(fixed))
    dump(dest/"launches.csv",csv_rows(launches))
    dump(dest/"http.csv",csv_rows(costs))
    remote_rows = [dict(run=r["source"],**row) for r in [first,repeat] for row in r["cold"]]
    dump(dest/"cold.csv", csv_rows(remote_rows))
    dump(dest/"RUNS.md",report060.ledger(state,jobs))
    dump(dest/"LAYOUTS.md",report060.performance(state,cells,builds,direct,signals,fixed,readers))
    return {k:state[k] for k in ("candidate","verdict","issues","study_count","admin_slower_over_5")}


def verify():
    with tempfile.TemporaryDirectory() as working:
        folder = Path(working)
        state = generate(folder)
        files = list(folder.iterdir())
        for path in files:
            stored = HERE/path.name
            must(stored.is_file() and not stored.is_symlink() and path.read_bytes()==stored.read_bytes(),
                 "Stale file "+path.name)
        return dict(rebuilt=len(files),**state)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit",type=Path,help="Generate in a new directory outside the repository")
    dest = parser.parse_args().emit
    if dest:
        must(not dest.exists() and not dest.resolve().is_relative_to(ROOT.parents[1]),
             "Use a different directory outside the repository")
        result = generate(dest)
    else:
        result = verify()
    print(json.dumps(result,indent=2))
