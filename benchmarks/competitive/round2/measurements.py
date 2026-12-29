"""Reconcile selected decisions, setup-paid trajectories and the separate admin diagnostic."""
from collections import Counter
import csv
from itertools import product
from pathlib import Path

import records as rec
import admin_review
import admin_recount
import audit
import changes
import conversion
import design as d
from evidence import must
import ledger
import recount

# The original order, pairing, eligibility and inference routines are unchanged.
# Only their input directories and target revision are different in this process.
ledger.HERE=audit.HERE=recount.ROOT=rec.HERE
must(ledger.HEAD==audit.HEAD==rec.SHA and audit.authenticate is rec.archived,
     "Inconsistent round-two scoring context")
PANELS=("fixed","arrivals")
FIRST=("scope","panel","stage","case","cpus","target","rival","engine","clock","horizon",
       "kind","target_ms","rival_ms","ratio","loss_over_5","verdict","pointwise","simultaneous","n","run")
KEY=("panel","case","cpus","target","rival")


def key(r):
    return tuple(int(r[k]) if k=="cpus" else r[k] for k in KEY)


def previous():
    data={}
    for name in ("registered-decisions","specialist"):
        with (rec.ARCHIVED/"export"/(name+".csv")).open(newline="") as stream:
            for row in csv.DictReader(stream):
                ident=key(row)
                must(ident not in data,"Duplicate earlier contrast")
                data[ident]=row
    must(len(data)==360,"Incomplete previous decisions")
    return data


def decisions(result):
    return result["primary"]["decisions"]+result["specialist"]


def transitions(result):
    prior=previous()
    diff=[]
    for r in decisions(result):
        p=prior.pop(key(r))
        must(r["kind"]==p["kind"] and r["scope"]==p["scope"] and
             r["clock"]==p["clock"] and r["horizon"]==int(p["horizon"]),"Unmatched boundaries")
        row={k:r[k] for k in (*KEY,"scope","kind","verdict","loss_over_5","run")}
        row.update(ratio=r.get("ratio"),simultaneous=r.get("simultaneous"),
                   previous_verdict=p["verdict"],previous_over_5=p["loss_over_5"]=="True",
                   previous_ratio=float(p["ratio"]) if p["ratio"] else None,
                   previous_run=int(p["run"]),previous_stage=p.get("stage"),stage=r.get("stage"),
                   changed=p["verdict"]!=r["verdict"])
        diff.append(row)
    must(not prior,"Omitted previous comparisons")
    return diff


def summary(rows):
    v=Counter(r["verdict"] for r in rows)
    stats={k:v[k] for k in ("win","loss","equivalent","inconclusive","excluded","descriptive")}
    must(len(rows)==sum(stats.values()),"Unknown verdict")
    return dict(slots=len(rows),eligible=len(rows)-v["excluded"],**stats,
                over_5=sum(r["loss_over_5"] for r in rows))


def population(result):
    registered=result["primary"]["decisions"]
    external=[r for r in registered if r["kind"]=="external"]
    internal=[r for r in registered if r["kind"]=="internal"]
    by_path={k:summary([r for r in external if r["target"]==k]) for k in ("skarve","skarve-skv")}
    claims=result["primary"]["claims"]
    fixed=result["specialist"]
    must(len(external)==288 and len(internal)==18 and len(claims)==36 and
         all(r["eligible"]+len(r["excluded"])==8 for r in claims),"Registered denominator")
    must(len(fixed)==54 and {(r["panel"],r["case"],r["cpus"],r["rival"]) for r in fixed}=={
        (p,name,cpu,method) for p in PANELS for name,cpu,method in
        product(d.CASES_BY_GROUP[p],(1,4),d.FIXED_RIVALS)},"Specialist denominator")
    must(all(r["horizon"]==4 and r["target"]=="plan" and r["clock"]=="total"
             and r["n"] in (0,21) for r in fixed),"Incorrect endpoint")
    must(all(r["verdict"]!="loss" or r["loss_over_5"] for r in (*registered,*fixed)),
         "Decision misses a supported loss")
    by_panel={p:summary([r for r in fixed if r["panel"]==p]) for p in PANELS}
    return dict(registered=summary(external),paths=by_path,internal=summary(internal),
                sweeps={k:sum(r["all_eligible"] for r in claims if r["target"]==k) for k in by_path},
                confirmation=result["primary"]["blocks"],conflicts=sum(r["conflict"] for r in registered),
                specialist=summary(fixed),specialist_panels=by_panel)


def failures(result,admin):
    excluded=list(changes.exclusions(result))
    for cell in admin["cells"]:
        if cell["eligible"]:
            continue
        first=cell["first_failure"]
        excluded.append(dict(panel="admin-"+cell["panel"],case="admin",cpus=cell["cpus"],
                             selection="all",stage="diagnostic",engine=cell["engine"],
                             reason=first["reason"],round=first["rep"],counts=cell["statuses"],
                             planned=admin_review.spec.COUNTS[cell["panel"]],run=cell["run"]))
    return excluded


def write(dest,result,admin):
    # The layout matrix belonged to the earlier evaluation. There is no
    # layout timing panel on this pass. Discard its empty export only.
    must(not dest.exists(),"Require a new scratch output directory")
    ledger.write_csv(dest,result)
    empty=dest/"layouts.csv"
    must(not empty.read_bytes().strip(),"Unexpected layout experiment")
    empty.unlink()
    checked=recount.check(dest/"comparisons.csv",PANELS)
    state=population(result)
    state["admin_recount"]=admin_recount.check(admin["comparisons"])
    diff=transitions(result)
    excluded=failures(result,admin)
    must(checked["specialist"]==54 and checked.get("losses",0)==sum(
         r["loss_over_5"] for r in result["comparisons"]),"Auxiliary score mismatch")
    for group,n in (("fixed",4312),("arrivals",2160)):
        must(result["panels"][group]["slots"]==n,"Wrong slot count for "+group)
    paid=result["conversion"]
    all_rows=result["primary"]["decisions"]+result["comparisons"]+admin["comparisons"]+paid
    losses=[r for r in all_rows if r["loss_over_5"]]
    must(len(losses)==len(result["losses"])+sum(r["loss_over_5"] for r in admin["comparisons"]+paid),
         "Loss count mismatch")
    identifiers={(r["scope"],*key(r),r["clock"],r.get("horizon")) for r in all_rows}
    must(len(identifiers)==len(all_rows),"Duplicate comparison")
    # Include every price, including reuse only, paid builds, prefixes,
    # bundles and within-library comparisons. Each scope is disjoint.
    for title,items in [("changes",diff),("exclusions",excluded),("losses",losses),("conversion",paid),
                        ("admin-cells",admin["cells"]),("admin-builds",admin["builds"]),
                        ("admin-pairs",admin["comparisons"])]:
        (dest/(title+".csv")).write_text(ledger.csv_text(items,FIRST))
    state.update(conversion=summary([r for r in paid if r["kind"]=="external"]),
                 independent=checked,changed=sum(r["changed"] for r in diff),excluded_cells=len(excluded),
                 auxiliary=summary([r for r in result["comparisons"] if r["scope"]=="pointwise"]),
                 admin=dict(slots=admin["slots"],conversions=admin["build_slots"],hashes=admin["files"],
                            contrasts=summary(admin["comparisons"])),
                 losses={scope:dict(Counter(r["kind"] for r in losses if r["scope"]==scope))
                         for scope in ("registered","specialist","pointwise","admin","conversion")})
    return state,diff,losses,excluded


def collect(*,partial=False):
    available={p.name for p in rec.PUBLIC.iterdir() if p.is_dir()}
    if not partial:
        must(set(rec.TIMED)<=available,"Timings not ready")
    groups=tuple(p for p in PANELS if "next-"+p in available)
    result=ledger.analyze(groups,include_registered="family" in available)
    result["conversion"]=conversion.calculate(result["primary"]) if result["primary"] else []
    admin=admin_review.score() if "round-admin" in available else None
    return result,admin


if __name__=="__main__":
    result,admin=collect(partial=True)
    if result["primary"]:
        print("Registered",summary(result["primary"]["decisions"]))
    print("Specialist",summary(result["specialist"]))
    if admin:
        print("Admin",len(admin["cells"]),summary(admin["comparisons"]))
