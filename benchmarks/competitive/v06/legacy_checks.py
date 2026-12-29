"""Read-only, offline cross-check of Skarve's authenticated correctness records."""
from pathlib import Path
import math
import json
import sys
from itertools import accumulate
from collections import Counter

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
import recheck, public_ledger, verification, challenge_review
from contract import HEAD
from evidence import must

ADVERSARIAL=("probes","challenge","affine","partitions","prefixes")
FIELDS=("sum","count","mean","min","max","median")


def ranks(first):
    """Integer area units of 1/8192 cell. Independently score every rank/class response."""
    labels=(1,9,500,8192)
    def target(key):
        shape,w,h=key.split("_")
        w,h=int(w),int(h)
        lower=w*h*(8192 if shape=="box" else 4096)
        upper=lower+w*{"short":-1,"tall":1}.get(shape,0)
        masses=[lower,lower,upper,upper]
        def quantile(p):
            return next(v for v,x in zip(labels,accumulate(masses)) if 100*x>=p*sum(masses))
        return [quantile(p) for p in (25,50,75,95,50)]+[labels[masses.index(f(masses))] for f in (max,min)]
    counts=Counter()
    for path,rows in first["rank_classes"]["data"]["answers"].items():
        for key,row in rows.items():
            answer=target(key)
            four_and_majority=answer[:4]+[answer[5]]
            must(row["truth"]==four_and_majority,"Conflict with analytical answer")
            for column in ("observed","separate","readback","median"):
                want=[answer[4]]*2 if column=="median" else four_and_majority
                counts[column+"_rows"]+=1
                counts[column+"_wrong"]+=row[column]!=want
    bundle=first["rank_table"]["data"]
    for path,rows in bundle["tables"].items():
        for key,row in zip(bundle["keys"],rows,strict=True):
            want=target(key)
            if path.endswith("classes"):
                want=want[5:]
            counts["table_rows"]+=1
            counts["table_wrong"]+=want!=row[:len(want)]
    return dict(counts)


def edges(first):
    """Cross-check onset and every strict error against the documented per-edge bound."""
    r=first["edge_sweep"]["data"]
    step=math.ulp(4_000_005.)
    must(step==2**-31==r["delta"],"Unexpected coordinate step")
    out={}
    for origin,paths in r["offsets"].items():
        for path,answers in paths.items():
            for axis in ("east","north"):
                trace=[answers[f"{axis}_{n}"] for n in range(41)]
                misses=[i for i,row in enumerate(trace) if row[-1]!=(8192 if i else 7)]
                out[f"{origin}-{axis}-{path}"]=dict(
                    onset=next((i for i,row in enumerate(trace) if row[-1]==8192),None),
                    misses=misses, misses_over_4_ulp=[i for i in misses if i*step>4*math.ulp(int(origin)+5.)],
                    losses=sum(a[-1]>b[-1] for a,b in zip(trace,trace[1:])),
                    row22=trace[22], row23=trace[23])
    return out


def contacts(first):
    result={}
    contact=first["contact_probe"]["data"]
    must(list(FIELDS)==contact["fields"],"Changed contact fields")
    cli=first["check_candidate"]["data"]
    for grid,raw in contact["fixtures"].items():
        _,x,y,size,step,last=raw["grid"]
        roles=("extreme","masked","rank")
        must(all(len(raw["rows"][k])==last+1 for k in roles),"Missing steps")
        onset={}
        for i,k in enumerate(roles):
            idx=(4,2,5)[i]
            rows=raw["rows"][k]
            steps=[j for j,row in enumerate(rows) if row[idx]==8192]
            must(all(row[idx] in (8192,(7,None,7)[i]) for row in rows),"Unexpected statistic")
            onset[k]=dict(first=min(steps,default=None),positive_steps=len(steps),
                    loses=sum(j-1 in steps and j not in steps for j in range(1,len(rows))),
                    missing_above_4_ulp=sum(j*step>4*math.ulp(x+6*size) and j not in steps for j in range(1,len(rows))),
                    at22=rows[22],at23=rows[23])
        if grid=="shift":
            for fmt,table in cli["observed"]["contact"].items():
                for j,k in enumerate(roles):
                    for step_id in cli["steps"]:
                        row=table[f"r{j}_{step_id}"]
                        check=raw["checks"][fmt+"-6"]
                        measured=raw["rows"][k][step_id] if "rows" not in check else check["rows"][j*(last+1)+step_id]
                        must([row[f] for f in FIELDS]==measured,"CLI vs direct mismatch")
        result[grid]=dict(step_in_x_ulp=step/math.ulp(x+6*size),first=onset,
            differing_projections=[name for name,check in raw["checks"].items() if not check["same_as_direct_bundle"]])
    return result


def summarize(group,folder,sha,arrays):
    record=public_ledger.validate(folder,sha)
    detail=challenge_review.analyze(folder,sha,arrays=True) if group=="challenge" and arrays else recheck.diagnostics(group,folder,sha)
    must(record["study"]==group and sha==detail["candidate"],"Unrelated results")
    if group=="probes":
        report=verification.reopen(detail)
        rows=list(verification.findings(dict(passes=report)))
        raw=public_ledger.probes(folder,sha)
        extra=[]
        for first,summary in zip(raw,report,strict=True):
            transfers=summary["transfers"]
            extra.append(dict(edges=edges(first),contacts=contacts(first),ranks=ranks(first),
                pairs=[{side:{k:r[side][k] for k in ("gets","heads","body","duplicate")} for side in ("carve","table")}
                        |{k:r[k] for k in ("case","policy","same_bytes","same_answer")}
                        for r in verification.pairs(transfers)],
                total_profiles=len(transfers),duplicates=sum(r["duplicate"]>0 for r in transfers),
                max_scaled=max(r["max_scaled"] for r in transfers),shards=summary["shards"]))
        result=dict(identical=detail["identical_raw"],changed=sorted(detail["changed"]),findings=rows,
                    passes=extra[:1] if extra[0]==extra[1] else extra)
    elif group=="challenge":
        result=dict(changes=detail["changes"],arrays=arrays,
                    passes=[{k:v for k,v in c.items() if k!="images"} for c in detail["passes"]])
    elif group=="affine":
        result=verification.summarize(detail)
    elif group=="partitions":
        result=dict(identical=detail["identical"],summary=detail["summary"],
                    wrong_cases=sorted({r["case"] for r in detail["records"] if r["whole"].get("wrong")}))
    elif group=="prefixes":
        original=json.loads((ROOT/"data/rc/public/prefixes/probes.json").read_text())
        result=dict(identical_image_bytes=detail["inputs"]==original["inputs"],changed=detail["changed"],
                    passes=detail["passes"])
    return dict(candidate=sha,source=record["run"],review=json.loads((folder/"review.json").read_text())["id"],**result)


def legacy(arrays=False):
    return {k:summarize(k,ROOT/"v06"/"public"/k,HEAD,arrays) for k in ADVERSARIAL}


if __name__=="__main__":
    print(json.dumps(legacy("--arrays" in sys.argv),indent=2,allow_nan=False))
