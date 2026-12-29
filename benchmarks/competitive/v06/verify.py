"""Offline replay of the independent d4207ab decision. No engine execution or network."""
import argparse
from collections import Counter
import json
from pathlib import Path
import tempfile

from contract import BASE, HEAD, HERE
import design as d
import depth_review
import extent_review
import gate_review
import horizon_review
import ledger
import metadata_review
import provenance
import recount
import retention_review
import tables
import targets
from evidence import must


def output(path,data):
    if not isinstance(data,str):
        data=json.dumps(data,indent=2,sort_keys=True,allow_nan=False)+"\n"
    path.write_text(data,encoding="utf-8")


def correctness():
    data=dict(locked=gate_review.legacy(),original=gate_review.score(),depth=depth_review.score(),
              extent=extent_review.score(),metadata=metadata_review.score())
    first=data["original"]
    for key in ("ties","layers","contacts","stacks"):
        must(not first[key]["issues"],"Initial numeric control changed")
    must(not first["stacks"]["layout_errors"] and not first["stacks"]["refusal"] and
         not first["layers"]["fresh_differences"],"Unexpected selector or validation result")
    lost_ids=sum(t["wrong"] for t in first["identity"]["issues"].values())
    padded=sum(t["wrong"] for k in ("north","west") for t in data["depth"][k]["issues"].values())
    extended=sum(t["wrong"] for k in ("east","south") for t in data["extent"][k]["issues"].values())
    must(lost_ids==24 and first["identity"]["file_matches_renamed"] and
         not first["identity"]["file_matches_reordered"] and padded==336 and extended==288,
         "Release findings changed")
    must(not data["metadata"]["issues"] and
         all(not data["extent"][k]["issues"] for k in extent_review.KINDS) and
         all(not data["depth"][k]["issues"] for k in ("area","projection","multi")),"Supplement changed")
    return data,dict(verdict="HOLD",missing_identity=lost_ids,padding=padded,opposite_side=extended,
                     budget_parameter=first["identity"]["has_budget_parameter"])


def report(dest):
    """Regenerate from a complete collection only. All primary-side raw files stay immutable."""
    dest.mkdir(exist_ok=True,parents=True)
    records=provenance.audit()
    failed=provenance.incomplete_memory()
    data,gates=correctness()
    export=dest/"export"
    export.mkdir()
    output(export/"runs.csv",ledger.csv_text(records,("study","run","review","driver","cpu")))
    output(export/"gates.json",data)
    result=ledger.analyze(d.CASES_BY_GROUP)
    ledger.write_csv(export,result)
    additional=targets.write(export,result)
    audit=recount.check(export/"comparisons.csv")
    must(audit["specialist"]==54 and sum(x["slots"] for x in result["panels"].values())==39120,
         "Wrong timing denominator")
    must(audit["losses"]==sum(r["loss_over_5"] for r in result["comparisons"]) and
         len(result["losses"])==sum(r["loss_over_5"] for r in targets.combined(result)),
         "Dropped qualifying pairs")
    memory=retention_review.score()
    output(export/"retention.csv",ledger.csv_text(memory,("panel","case","cpus","engine","eligible","kind")))
    horizon,trajectory=horizon_review.score()
    fields=("panel","case","cpus","rival","horizon","target_ms","rival_ms","ratio","pointwise",
            "pointwise_direction","loss_over_5","run")
    output(export/"long-crossings.csv",ledger.csv_text(horizon,fields))
    output(export/"horizon.csv",ledger.csv_text(trajectory,fields))
    output(export/"horizon-losses.csv",ledger.csv_text([r for r in trajectory if r["loss_over_5"]],fields))
    state=targets.summary(result)
    state.update(engine=HEAD,previous=BASE,gate=gates,independent_recount=audit,
                 original_memory=failed,retention=dict(total=len(memory),eligible=sum(r["eligible"] for r in memory)),
                 extra_horizon=dict(prefixes=len(trajectory),losses=sum(r["loss_over_5"] for r in trajectory)),
                 confirmation=result["primary"]["blocks"],sweeps=dict(Counter(
                     r["target"] for r in result["primary"]["claims"] if r["all_eligible"])))
    output(export/"summary.json",state)
    output(dest/"REGISTERED.md",tables.registered(result))
    output(dest/"PRIMARY.md",tables.primary(result))
    output(dest/"SPECIALISTS.md",tables.specialist(result))
    output(dest/"TRAJECTORIES.md",tables.trajectories(result))
    output(dest/"LONG.md",tables.horizon(horizon))
    output(dest/"LAYOUTS.md",tables.layouts(result,additional))
    output(dest/"TARGETS.md",tables.loss_index(result,additional))
    return state


def verify():
    with tempfile.TemporaryDirectory() as working:
        base=Path(working)
        state=report(base)
        generated={p.relative_to(base) for p in base.rglob("*") if p.is_file()}
        actual={p.relative_to(HERE) for p in (HERE/"export").rglob("*") if p.is_file()}
        must(actual=={p for p in generated if p.parts[0]=="export"},"Unexpected export")
        for p in generated:
            must((HERE/p).is_file() and (base/p).read_bytes()==(HERE/p).read_bytes(),f"Stale {p}")
    return dict(rebuilt=len(generated),**state)


if __name__=="__main__":
    args=argparse.ArgumentParser(description=__doc__)
    args.add_argument("--emit",type=Path,help="Generate only in a new directory outside the repository")
    dest=args.parse_args().emit
    if dest:
        must(not dest.exists() and not dest.resolve().is_relative_to(provenance.ROOT),
             "Use an empty new output path outside the repository")
        summary=report(dest)
    else:
        summary=verify()
    print(json.dumps(summary,indent=2,sort_keys=True))
