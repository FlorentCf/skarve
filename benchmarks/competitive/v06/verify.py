"""Offline replay of the independent d4207ab decision. No engine execution or network."""
import argparse
from collections import Counter
import json
from pathlib import Path
import tempfile

from contract import BASE, HEAD, HERE
import design as d
import changes
import depth_review
import extent_review
import explorer
import factors_review
import frontier
import gate_review
import horizon_review
import ledger
import metadata_review
import provenance
import readers
import recount
import retention_review
import smoke_review
import tables
import targets
from evidence import must


def output(path,data):
    if not isinstance(data,str):
        data=json.dumps(data,indent=2,sort_keys=True,allow_nan=False)+"\n"
    path.write_text(data,encoding="utf-8")


def legacy_counts(locked):
    """Check pass denominators separately from invariance under repetition."""
    affine=locked["affine"]
    must(affine["rows"]==18144 and affine["observed"]==affine["valid"]==168 and
         not any(affine[k] for k in ("failed","wrong","orientation","changed")),"Affine gate changed")
    merges=locked["partitions"]["summary"]
    must(len(merges)==2 and all(r["merged"]==r["compared"]==2880 and
         r["omitted_incomplete"]==r["duplicate_rejected"]==120 and
         not any(r[k] for k in ("wrong","differs","failed","order_changes","incomplete")) for r in merges),
         "Partition gate changed")
    images=locked["challenge"]["passes"]
    must(len(images)==2 and all(not row["exceptions"] and row["codec"]["images"]==32 and
         row["codec"]["samples"]==34987546 and row["codec"]["rows"]==6336 and row["codec"]["windows"]==320
         and row["codec"]["table_differences"]==row["codec"]["window_differences"]==0 for row in images),
         "Codec gate changed")
    strips=locked["prefixes"]
    must(strips["identical_image_bytes"] and not strips["changed"] and
         len(strips["passes"])==2 and all(r["windows"]==216 and r["tables"]==72 for r in strips["passes"]),
         "Strip prefix gate changed")
    diagnostics=locked["probes"]
    must(diagnostics["identical"] and len(diagnostics["passes"])==1,"Changed repeat")
    first,=diagnostics["passes"]
    ranks=first["ranks"]
    must(diagnostics["findings"][0][1:]==[0,0] and ranks["table_rows"]==2352 and ranks["observed_rows"]==392
         and not any(v for k,v in ranks.items() if k.endswith("_wrong"))
         and not any(r["misses_over_4_ulp"] or r["losses"] for r in first["edges"].values())
         and not any(r["missing_above_4_ulp"] or r["loses"] for grid in first["contacts"].values()
                     for r in grid["first"].values()), "Legacy support, CLI or rank control changed")
    http=first["pairs"]
    shards=first["shards"]
    measured=[r for r in shards["trials"] if r["reader"] in ("carve","zonal_stats")]
    must(len(http)==25 and all(r["same_bytes"] and r["same_answer"] for r in http) and
         sum(r["carve"]["gets"]!=r["table"]["gets"] for r in http)==13 and first["duplicates"]==9 and
         shards["verified_operations"]==48 and len(measured)==4 and
         all(r["gets"]==[8,0] and r["requests"]==[10,2] and r["completed"]==2 for r in measured),
         "Remote-control findings changed")


def correctness():
    data=dict(locked=gate_review.legacy(),original=gate_review.score(),depth=depth_review.score(),
              extent=extent_review.score(),metadata=metadata_review.score(),standalone=smoke_review.review())
    first=data["original"]
    legacy_counts(data["locked"])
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
    must(not first["identity"]["has_budget_parameter"],"The per-call budget API changed")
    return data,dict(verdict="HOLD",missing_identity=lost_ids,padding=padded,opposite_side=extended,
                     budget_parameter=first["identity"]["has_budget_parameter"])


def write_reuse(dest,result):
    """Report the independent specialist family even while other panels are outstanding."""
    export=dest/"export"
    groups=("fixed","arrivals","bundle")
    cells=[r for p in ("fixed","arrivals") for r in result["panels"][p]["cells"]]
    breaks=[r for r in result["crossovers"] if r["panel"] in groups]
    must(len(cells)==316 and len(result["specialist"])==54,"Incomplete reuse evidence")
    lead=("panel","case","selection","cpus","target","rival","engine","clock","horizon")
    for title,items in (("reuse-cells",cells),("reuse-crossovers",breaks)):
        output(export/(title+".csv"),ledger.csv_text(items,lead))
    memory=retention_review.score()
    output(export/"retention.csv",ledger.csv_text(memory,("panel","case","cpus","engine","eligible","kind")))
    horizon,trajectory=horizon_review.score()
    fields=("panel","case","cpus","rival","horizon","target_ms","rival_ms","ratio","pointwise",
            "pointwise_direction","loss_over_5","run")
    output(export/"long-crossings.csv",ledger.csv_text(horizon,fields))
    output(export/"horizon.csv",ledger.csv_text(trajectory,fields))
    output(export/"horizon-losses.csv",ledger.csv_text([r for r in trajectory if r["loss_over_5"]],fields))
    must(len(trajectory)==10240 and all(r["eligible"] for r in memory) and
         all(r["live_retained_bytes"]==0 for r in memory if r["engine"]=="terrio-reducer") and
         all(r["retained_bytes"]==r["live_retained_bytes"] for r in memory if r["engine"]=="plan"),
         "Missing memory controls or different retained-size findings")
    output(dest/"RETENTION.md",tables.retention(memory))
    output(dest/"SPECIALISTS.md",tables.specialist(result))
    output(dest/"TRAJECTORIES.md",tables.trajectories(result))
    output(dest/"LONG.md",tables.horizon(horizon))
    return memory,trajectory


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
    result=ledger.analyze((*d.CASES_BY_GROUP,"positions","indexes","blocks"))
    ledger.write_csv(export,result)
    additional=targets.write(export,result)
    audit=recount.check(export/"comparisons.csv")
    must(audit["specialist"]==54 and sum(result["panels"][k]["slots"] for k in d.CASES_BY_GROUP)==39120
         and result["panels"]["positions"]["slots"]==2016 and result["panels"]["indexes"]["slots"]==6720
         and result["panels"]["blocks"]["slots"]==1568 and result["panels"]["blocks"]["build_slots"]==24,
         "Wrong timing denominator")
    must(audit["losses"]==sum(r["loss_over_5"] for r in result["comparisons"]) and
         len(result["losses"])==sum(r["loss_over_5"] for r in targets.combined(result)),
         "Dropped qualifying pairs")
    memory,trajectory=write_reuse(dest,result)
    factors=factors_review.score()
    output(export/"factors.csv",ledger.csv_text(factors,("case","cpus","op","source","eligible","ms","cpu_ms")))
    output(dest/"COSTS.md",factors_review.report(factors))
    state=targets.summary(result)
    state.update(changes.write(dest,result))
    state.update(readers.write(dest,result))
    state.update(engine=HEAD,previous=BASE,gate=gates,independent_recount=audit,
                 original_memory=failed,retention=dict(total=len(memory),eligible=sum(r["eligible"] for r in memory)),
                 cost_diagnostic=dict(cells=len(factors),eligible=sum(x["eligible"] for x in factors)),
                 extra_horizon=dict(prefixes=len(trajectory),losses=sum(r["loss_over_5"] for r in trajectory)),
                 confirmation=result["primary"]["blocks"],sweeps=dict(Counter(
                     r["target"] for r in result["primary"]["claims"] if r["all_eligible"])))
    output(export/"summary.json",state)
    output(dest/"REGISTERED.md",tables.registered(result))
    output(dest/"PRIMARY.md",tables.primary(result))
    windows=frontier.volumes(result)
    must(len([r for r in windows if r["panel"] in d.BANDS])==72*8,"Missing layout option")
    output(export/"windows.csv",ledger.csv_text(windows,(*frontier.KEY,"engine","build_ms","query_ms",
                                                           "first","last","first_vs_auto","first_vs_direct")))
    output(dest/"WINDOWS.md",frontier.layout_report(result,windows))
    output(dest/"CONVERSIONS.md",frontier.conversion_report(result,windows))
    output(dest/"COLUMNS.md",tables.columns(result))
    output(dest/"LAYOUTS.md",tables.layouts(result,additional))
    output(dest/"TARGETS.md",tables.loss_index(result,additional))
    output(dest/"explore.html",explorer.render(result,trajectory,windows))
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
