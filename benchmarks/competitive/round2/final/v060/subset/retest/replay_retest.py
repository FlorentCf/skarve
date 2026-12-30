"""Rebuild the independent decision and numeric evidence from the reviewed public studies."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import tempfile

from revision import BASE,HERE,PARENT,ROOT,SHA
from gates import audit,ctr,must,prior
import receipts
import paired
import diagnostic060
import stability_retest as stability
import tables_retest as tables


def source_check():
    """Bind the manual review to exactly the loops discussed on PR #20."""
    body = receipts.git("show",SHA+":src/typed_reduce.rs")
    src = body.decode()
    segments = src.split("fn reduce_u8_strided_spans_nomask<")[1].split(
        "fn reduce_f32_strided_spans_portable_nomask<")[0]
    must(segments.count("p = unsafe { p.add(stride * 4) };")==3 and
         segments.count("p = unsafe { p.add(stride) };")==3, "Source observation needs re-review")
    return dict(status="open",comment=8226600237,path="src/typed_reduce.rs",digest=sha256(body).hexdigest(),
                issue="Rust strided loops advance beyond the last read without a trailing allocation guarantee")


def decide(checks,ci,admin,layouts,fresh,stores,targets,screens,losses,source):
    core = prior.decide(checks["locked"],checks["extra"],admin,checks["api"],
                        list(checks["remote"].values()),layouts,fresh,ci)
    issues = list(dict.fromkeys(core["issues"]+checks["errors"]+stores["issues"]+targets["issues"]+
                 screens["direct"]["issues"]+screens["grid"]["issues"]))
    must((stores["cleared"]==4 or stores["issues"]) and
         (targets["cleared"]==8 or targets["issues"]) and
         (not losses["blocking_comparisons"] or issues),"Missing issue")
    if source["status"]!="resolved":
        issues.append(source["issue"])
    return dict(verdict="HOLD" if issues else "GO",issues=issues,
                admin_slower_over_5=core["admin_slower_over_5"])


def generate(dest,arrays=False,*,archive=receipts,manual=source_check,diagnostics=stability,reports=tables.reports):
    ci = archive.platform()
    publication = archive.p.publication()
    jobs = archive.studies(ci)
    checks = audit(arrays)
    source = manual()
    locked = checks["locked"]
    admin,pairs = ctr.speed_review.score()
    layouts,cells,builds,direct = paired.layout.score()
    fresh,signals,launches,sup,stores,targets,screens = paired.samples(cells,direct)
    equal,readers,fixed = diagnostic060.score(builds)
    losses,index = paired.ledger(cells,direct,signals,sup,jobs)
    stability.annotate(index,cells,losses)
    decision = decide(checks,ci,admin,layouts,fresh,stores,targets,screens,losses,source)
    must(losses["confirmed_main"]==fresh["result"].get("loss",0) and
         losses["extra_only"]+losses["overlap"]==sum(s["both"] for s in screens.values()),
         "Inconsistent count across workers")
    extra_checks,followups,debug = diagnostics.score(jobs,cells,direct,readers)
    must(losses["first_blocking"]==extra_checks["original"]==
         sum(layouts[k]["simultaneous"].get("loss",0) for k in ("matched","byte")),
         "First-pass gates did not reconcile")
    keys = locked["keys"]
    record = dict(candidate=SHA,baseline=BASE,parent=PARENT,**decision,release=ci,audit=publication,
            study_count=len(jobs),stability=extra_checks,library=jobs[0]["library"],steps=locked["steps"],
            identity=dict(unique=keys["node_unique"],keys=keys["node_keys"],
                budget={k:sum(keys[k].values()) for k in ("cap_python","cap_node")},
                damage=keys["damage"],ceiling=keys["ceiling"]),
            blocks=locked["orthogonal"]["checked"],controls=locked["baseline"]["counts"],
            extra=checks["extra"],admin=admin,surface=checks["api"],remote=checks["remote"]["remote-repeat"],
            fixed_remote=checks["remote"]["remote-128"],local=checks["local"],bindings=checks["bindings"],
            spans=checks["spans"],source_review=source,control_errors=checks["errors"],
            layouts=layouts,fresh=fresh,primary=stores,targets=targets,direct_screen=screens["direct"],
            grid_screen=screens["grid"],losses=losses,exploratory_256=equal,
            http_overlap=sum(bool(r["duplicated"]) for r in checks["costs"]))
    dest.mkdir(parents=True,exist_ok=True)
    # This field describes the local validation mode, not a measurement.
    challenge = locked["baseline"]["data"]["locked"]["challenge"]
    must(challenge.pop("arrays") is arrays,"Unexpected array validation mode")
    for name,obj in [("summary",record),("gates",dict(**locked,additional=checks["extra"])),("runs",jobs)]:
        prior.dump(dest/(name+".json"),obj)
    prior.dump(dest/"stability-runs.json",followups)
    if debug:
        prior.dump(dest/"stability.csv",prior.csv_rows(debug))
    prior.dump(dest/"STABILITY_RESULTS.md",diagnostics.report(extra_checks,followups,debug,signals))
    prior.dump(dest/"pairs.csv",prior.previous.csv_text(pairs))
    costs = paired.counters(launches+[v for _,block in sup.values() for v in block])
    http = [dict(run=r["source"],edge=r["edge"],**q) for r in checks["remote"].values() for q in r["cold"]]
    for name,rows in [("ledger",index),("layouts",cells),("builds",builds),("direct",direct),
                ("signals",signals),("launches",launches),("counters",costs),
                ("direct-repeats",sup["direct"][0]),("direct-launches",sup["direct"][1]),
                ("grid-repeats",sup["grid"][0]),("grid-launches",sup["grid"][1]),
                ("supplemental",sup["stores"][0]),("extra-launches",sup["stores"][1]),
                ("readers",readers),("edge256",fixed),("http",checks["costs"]),("cold",http),
                ("stores",stores["rows"]),("margins",targets["rows"])]:
        prior.dump(dest/(name+".csv"),prior.csv_rows(rows))
    for name,body in reports(record,jobs,index,costs,builds,signals,sup,fixed).items():
        prior.dump(dest/(name+".md"),body)
    return dict(candidate=SHA,verdict=decision["verdict"],issues=decision["issues"],
                array_replay=arrays,studies=len(jobs),diagnostics=extra_checks,store_checks=stores["cleared"],
                former_losses=targets["cleared"],fresh=fresh["result"],losses=losses)


def verify(arrays=False,**options):
    with tempfile.TemporaryDirectory() as working:
        folder = Path(working)
        state = generate(folder,arrays,**options)
        files = list(folder.iterdir())
        for path in files:
            stored = HERE/path.name
            must(stored.is_file() and not stored.is_symlink() and path.read_bytes()==stored.read_bytes(),
                 "Stale file "+path.name)
        return dict(rebuilt=len(files),**state)


def main(**options):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--emit",type=Path,help="Generate outside the repository")
    parser.add_argument("--arrays",action="store_true",help="Reconstruct additional NumPy oracles")
    args = parser.parse_args()
    if args.emit:
        must(not args.emit.exists() and not args.emit.resolve().is_relative_to(ROOT.parents[1]),
             "Use a new folder outside the repository")
        result = generate(args.emit,args.arrays,**options)
    else:
        result = verify(args.arrays,**options)
    print(json.dumps(result,indent=2))


if __name__=="__main__":
    main()
