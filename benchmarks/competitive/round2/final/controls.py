"""Rescore unchanged correctness ledgers. Every identity check uses the final candidate."""
import csv
import json
import sys

from target import SHA, PREVIOUS, ROOT, ROUND, HERE, RC
import locked_final
import records as rec
from evidence import must, read_json
import gate_audit
import gate_scores as gs
import geometry_review
import identity_review
import support_oracle
import check_keys
import plan_cases

# The review process has its own output root. rec.HERE still points at the
# unchanged round-two scripts for validating each original driver digest.
rec.PUBLIC=HERE/"public"
must(rec.SHA==SHA==rec.contract.HEAD and rec.RC==RC and rec.HERE==ROUND,"Wrong review inputs")
# The imported drivers have bound their target. Keep the parent handoff available.
locked_final.handoff.SHA=PREVIOUS
GATES=rec.GATES


def differences(old,new):
    """Match repaired rows to the parent's published failures, including the measured values."""
    def rows(data):
        result={}
        for case,spec in data["results"]["cases"].items():
            for path,table in spec["trials"].items():
                for r in table:
                    key=(*case.split("-"),path,r["key"])
                    must(key not in result,"Duplicate step row")
                    result[key]=r
        return result

    a,b=rows(old),rows(new)
    must(a.keys()==b.keys() and len(a)==9504,"Step identifiers differ")
    with (ROUND/"export/step-failures.csv").open(newline="",encoding="utf-8") as f:
        archive=list(csv.DictReader(f))
    failures={(r["axis"],r["role"],r["path"],"far-"+r["ulp"]):r for r in archive}
    must(len(archive)==len(failures)==528 and all(a[k]==json.loads(r["actual"])
         for k,r in failures.items()),"Different earlier failures")
    repaired=sum(b[k]==json.loads(r["expected"]) for k,r in failures.items())
    changed=sum(a[k]!=b[k] for k in a if k not in failures)
    return dict(previous_errors=len(failures),repaired=repaired,other_changes=changed,
                unchanged_correct=len(a)-len(failures)-changed)


def step():
    meta,raw=rec.extra("round-step")
    old=read_json(ROUND/"public/round-step/probes.json")
    must(raw["files"]==old["files"],"Different step matrix")
    result=geometry_review.steps()
    must(result["checked"]==9504,"Step denominator changed")
    result["exact_clips"]=support_oracle.evaluate()
    result["stdout"]=raw["results"]["stdout"]
    result["wrong"]=len(result["issues"])
    if not result["wrong"]:
        result["delta"]=differences(old,raw)
        must(result["delta"]["repaired"]==528 and result["delta"]["other_changes"]==0,
             "Unexpected changes in the step matrix")
    return result


def keys():
    meta,raw=rec.extra("round-identity")
    old=read_json(ROUND/"public/round-identity/probes.json")
    must(raw["files"]==old["files"],"Different original identity protocol")
    out=identity_review.score()
    data=raw["results"]
    wide=data["node"]["fromPython"]["int64"]
    must(out["disk_keys"]==list(map(str,plan_cases.WIDE)),"Changed on-disk fixture")
    expected=[dict(type="bigint",safe=False,text=str(n)) for n in plan_cases.WIDE]
    if wide["records"]!=expected or wide["columns"]!=expected or wide["values"]!=plan_cases.expected("decimal"):
        out["issues"].append("Node signed/unsigned key, type, sum or count")
    must(sum(out["cap_python"].values())==40 and sum(out["cap_node"].values())==14,
         "Incomplete admission matrix")
    witness=raw["original_keys"]
    pairs=[f"{n} | {n} | {16+i*2}" for i,n in enumerate(plan_cases.WIDE)]
    if not (witness["exit"]==0 and witness["stdout"]==[
            f"Node {out['version']} with 6 unique keys in 6 rows","File key | Node key | Sum",*pairs]):
        out["issues"].append("Previously written Python keys failed real Node readback")
    out.update(original_keys=witness,damage=sorted(data["damage"]),
               ceiling=sorted({e["ceiling"] for e in data["limits"] if e["limit"]!=65536}),
               same_payload=[k for k,v in data["cases"].items()
                             if v["sha256"]==old["results"]["cases"][k]["sha256"]])
    return out


def locked(arrays=False):
    data=gs.replay(arrays)
    errors=gs.problems(data)
    counts=gate_audit.counts(data)
    prior=read_json(ROUND/"export/gates.json")
    for tag in rec.REPLAY:
        _,now=rec.archived(tag)
        was=read_json(ROUND/"public"/tag/"probes.json")
        must(now["files"]==was["files"] and now["seed"]==was["seed"] and now["base"]==RC,
             "Changed driver, seed or RC")
    cli=read_json(rec.PUBLIC/"probes/probes.json")
    check=cli["first"]["check_candidate"]
    must(cli["complete"] and cli["attempts"]==2 and not cli["changed_repeats"] and
         check["exit"]==0 and check["data"]["failures"]==[] and
         check["data"]["binary"]==rec.validated("probes")["binaries"]["skarve"],
         "Original CLI check failed")
    first=data["locked"]["probes"]["passes"][0]
    before=prior["locked"]["probes"]["passes"][0]
    # Require the old totals and policy-by-policy parity on this unrelated patch.
    for a,b in zip(first["pairs"],before["pairs"],strict=True):
        must((a["case"],a["policy"])==(b["case"],b["policy"]) and all(
            a[op][key]==b[op][key] for op in ("carve","table")
            for key in ("gets","heads","duplicate","body")),"Changed HTTP overlap or cost")
    return dict(errors=errors,counts=counts,data=data)


def score(arrays=False):
    baseline=locked(arrays)
    steps=step()
    identity=keys()
    ortho=gate_audit.blocks()
    _,raw=rec.extra("round-orthogonal")
    must(raw["files"]==read_json(ROUND/"public/round-orthogonal/probes.json")["files"],
         "Changed orthogonal matrix")
    issues=baseline["errors"]+identity["issues"]
    if steps["wrong"] or steps["exit"]:
        issues.append("Stepped support")
    return dict(candidate=SHA,issues=issues,baseline=baseline,steps=steps,keys=identity,orthogonal=ortho)


if __name__=="__main__":
    if "--partial" in sys.argv:
        for tag in rec.LEGACY:
            if (rec.PUBLIC/tag).exists():
                result=rec.legacy_checks.summarize(tag,rec.PUBLIC/tag,SHA,"--arrays" in sys.argv)
                print(tag, str(result.get("passes", [result])[0])[:300])
        for tag,fn in [("round-identity",keys),("round-step",step),("round-orthogonal",gate_audit.blocks),
                       ("next-smoke",gs.standalone)]:
            if (rec.PUBLIC/tag).exists():
                print(tag,str(fn())[:760])
    else:
        results=score("--arrays" in sys.argv)
        print(json.dumps({k:v for k,v in results.items() if k!="baseline"},indent=2)[:2500])
        print(results["baseline"]["counts"])
        sys.exit(int(bool(results["issues"])))
