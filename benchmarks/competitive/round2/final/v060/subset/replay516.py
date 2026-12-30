"""Reconstruct the 516d5cc decision and all numeric exports from reviewed public artifacts."""
import argparse
import json
from pathlib import Path
import tempfile

from candidate516 import BASE, HERE, PARENT, ROOT, SHA
from review516 import correctness, ctr, must, prior
from query_review import bindings
import provenance516 as provenance
import repeats516
import diagnostic060
import diagnose516
import layout_score060
import reports516
import portability516
import losses516


def decide(locked,extra,timing,api,remote,local,query,layouts,fresh,primary,release,screen):
    status = prior.decide(locked,extra,timing,api,[remote],layouts,fresh,release)
    reasons = status["issues"]+local["errors"]+query["errors"]+primary["issues"]+screen["issues"]
    if primary["cleared"]!=4 and not primary["issues"]:
        reasons.append("Incomplete Brussels clearance")
    return dict(verdict="HOLD" if reasons else "GO",issues=reasons,
                admin_slower_over_5=status["admin_slower_over_5"])


def generate(dest,arrays=False):
    release = provenance.platform()
    audit = provenance.p.publication()
    jobs = provenance.studies(release)
    locked,extra,costs,api,remote,local,errors = correctness(arrays)
    query = bindings()
    timing,pairs = ctr.speed_review.score()
    layouts,cells,builds,direct = layout_score060.score()
    fresh,signals,launches,supplemental,blocks,primary = repeats516.score(cells,direct)
    screen,additional,samples,work = diagnose516.score(direct,signals)
    historical = diagnose516.parent()
    portability,checks,check_blocks,check_work = portability516.score(signals)
    equal,readers,fixed = diagnostic060.score(builds)
    losses,ledger = losses516.score(cells,direct,signals,additional,checks,jobs)
    decision = decide(locked,extra,timing,api,remote,local,query,layouts,fresh,primary,release,screen)
    must(not losses["blocking_comparisons"] or decision["verdict"]=="HOLD","Unreported loss")
    must(losses["confirmed_main"]==fresh["result"].get("loss",0) and
         losses["extra_only"]+losses["overlap"]==screen["both"],"Unexpected worker union")
    must(set(errors+query["errors"])<=set(decision["issues"]), "Missing correctness issue")
    keys = locked["keys"]
    state = dict(candidate=SHA,baseline=BASE,parent=PARENT,**decision,release=release,audit=audit,
                 study_count=len(jobs),library=jobs[0]["library"],steps=locked["steps"],
                 identity=dict(unique=keys["node_unique"],keys=keys["node_keys"],
                     budget={k:sum(keys[k].values()) for k in ("cap_python","cap_node")},
                     damage=keys["damage"],ceiling=keys["ceiling"]),
                 blocks=locked["orthogonal"]["checked"],controls=locked["baseline"]["counts"],
                 extra=extra,admin=timing,surface=api,remote=remote,local=local,bindings=query,
                 layouts=layouts,fresh=fresh,primary=primary,direct_screen=screen,portability=portability,losses=losses,exploratory_256=equal,
                 http_overlap=sum(bool(r["duplicated"]) for r in costs))
    dest.mkdir(parents=True,exist_ok=True)
    # The archived challenge scorer annotates whether the current replay ran
    # NumPy. Check the mode here. Persist only the invariant observations.
    challenge = locked["baseline"]["data"]["locked"]["challenge"]
    must(challenge.pop("arrays") is arrays,"Unexpected array validation mode")
    for name,obj in [("summary",state),("gates",dict(**locked,additional=extra)),("runs",jobs)]:
        prior.dump(dest/(name+".json"),obj)
    prior.dump(dest/"pairs.csv",prior.previous.csv_text(pairs))
    for name,rows in [("ledger",ledger),("layouts",cells),("builds",builds),("direct",direct),("signals",signals),
                      ("direct-repeats",additional),("direct-launches",samples),("direct-costs",work),
                      ("parent-direct",historical),("portability",checks),
                      ("portability-launches",check_blocks),("portability-costs",check_work),
                      ("launches",launches),("supplemental",supplemental),("extra-launches",blocks),
                      ("readers",readers),("edge256",fixed),("http",costs),("stores",primary["rows"]),
                      ("cold",[dict(run=remote["source"],**r) for r in remote["cold"]])]:
        prior.dump(dest/(name+".csv"),prior.csv_rows(rows))
    prior.dump(dest/"RUNS.md",reports516.ledger(state,jobs))
    prior.dump(dest/"LAYOUTS.md",reports516.performance(state,cells,direct,signals,fixed,readers))
    prior.dump(dest/"DIRECT_RESULTS.md",reports516.direct_results(state,additional,work,historical))
    prior.dump(dest/"PORTABILITY.md",reports516.portability(state,check_work))
    prior.dump(dest/"LOSSES.md",reports516.losses(state,ledger))
    prior.dump(dest/"REMOTE.md",reports516.http(state,costs))
    return dict(candidate=SHA,verdict=decision["verdict"],issues=decision["issues"],
                array_replay=arrays,studies=len(jobs),store_checks=primary["cleared"],fresh=fresh["result"])


def verify(arrays=False):
    with tempfile.TemporaryDirectory() as working:
        folder = Path(working)
        state = generate(folder,arrays)
        files = list(folder.iterdir())
        for path in files:
            stored = HERE/path.name
            must(stored.is_file() and not stored.is_symlink() and path.read_bytes()==stored.read_bytes(),
                 "Stale file "+path.name)
        return dict(rebuilt=len(files),**state)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit",type=Path,help="Generate outside the repository")
    parser.add_argument("--arrays",action="store_true",help="Reconstruct additional NumPy oracles")
    args = parser.parse_args()
    if args.emit:
        must(not args.emit.exists() and not args.emit.resolve().is_relative_to(ROOT.parents[1]),
             "Use a new folder outside the repository")
        result = generate(args.emit,args.arrays)
    else:
        result = verify(args.arrays)
    print(json.dumps(result,indent=2))
