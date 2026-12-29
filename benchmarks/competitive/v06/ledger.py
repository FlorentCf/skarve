"""Recompute every eligible contrast and all exclusions, including slower paths."""
from collections import Counter
from fractions import Fraction
from math import isclose
from statistics import median
import csv
import io
import sys

from contract import BASE, HEAD, HERE, encode
import design as d
import audit
from evidence import must
import audit_decisions
import inference
import recheck
from session_review import crossings
import study

THRESHOLD=20/21
ALPHA=Fraction(1,20*54)


def csv_text(records, first=()):
    keys=set().union(*(row.keys() for row in records))
    priority=[k for k in first if k in keys]
    fields=priority+sorted(keys-set(priority))
    output=io.StringIO()
    write=csv.DictWriter(output,fieldnames=fields,lineterminator="\n",extrasaction="raise")
    write.writeheader()
    for r in records:
        write.writerow({k:encode(v) if isinstance(v,(dict,list,tuple)) else v for k,v in r.items()})
    return output.getvalue()


def check_stages(sha,blocks,stages,indexed,clocks,run):
    """Audit the non-selected replication rows too. Keep them out of the selected ledger."""
    for phase,budget,method,cases,n in [("primary",{1,4},"closed",set(d.PRIMARY),21),
                                        ("confirmation",{4},"confirm",set(blocks),31)]:
        rows=[r for r in stages if r["stage"]==phase]
        must(len(rows)==len(budget)*len(cases)*17,"Missing stage rows")
        if not cases:
            continue
        samples=audit_decisions.clocks(method,phase,cases,budget,n,sha)
        for r in rows:
            k=study.key(r)
            exact=audit_decisions.decide(samples,*k,n)
            must(exact["n"]==r["n"] and exact["verdict"]==r["verdict"],"Wrong stage conclusion")
            r.update(selected=indexed[k]["stage"]==phase,run=run,
                     kind="internal" if r["rival"]=="skarve" else "external",
                     loss_over_5=bool(r["n"] and exact["ratio"]<Fraction(20,21)))
            if not r["n"]:
                continue
            for side in ("target","rival"):
                r[side+"_ms"]=clocks[r["series"],r["case"],r["cpus"],r[side]]["ms"]
            must(isclose(float(exact["ratio"]),r["ratio"],rel_tol=1e-12) and
                 all(isclose(float(a),b,rel_tol=1e-12) for field in ("simultaneous","pointwise")
                     for a,b in zip(exact[field],r[field],strict=True)) and
                 (not r["selected"] or r["loss_over_5"]==indexed[k]["loss_over_5"]),
                 "Different paired median or interval")
    must(len(stages)==306+17*len(blocks) and sum(r["selected"] for r in stages)==306,"Wrong selected stages")


def registered(sha=HEAD, *, compare_git=True):
    path=HERE/"public/family" if sha==HEAD else HERE.parent/"data/recheck/public/family"
    original,*confirm=recheck.inputs(path,"family",sha,compare_git=compare_git)
    must(len(confirm)<=1, "Extra confirmation stage")
    decisions=study.resolve(original,confirm[0] if confirm else None,candidate=sha)
    cells=[c for r in [original,*confirm] for c in r["cells"]]
    clocks={(r["series"],r["case"],r["cpus"],r["engine"]):r for r in cells}
    indexed={study.key(c):c for c in decisions}
    independent=dict(audit_decisions.recalculate(sha))
    must(len(indexed)==len(independent)==306 and indexed.keys()==independent.keys(),"Missing claim")
    for key,r in indexed.items():
        check=independent[key]
        for field in ("series","stage","verdict","triggered","conflict","first_verdict","n"):
            must(r[field]==check[field],"Different independent decision")
        if r["n"]:
            must(abs(float(check["ratio"])-r["ratio"])<=1e-14*max(1,r["ratio"]),"Changed ratio")
            for side in ("target","rival"):
                r[side+"_ms"]=clocks[r["series"],r["case"],r["cpus"],r[side]]["ms"]
        r.update(panel="registered",selection="all",clock="query",horizon=1,
                 run=original["run"],kind="internal" if r["rival"]=="skarve" else "external",
                 loss_over_5=bool(r["n"] and r["ratio"]<THRESHOLD),scope="registered")
    stages=[r for stage in [original,*confirm] for r in stage["pairs"]]
    check_stages(sha,original["confirmation"],stages,indexed,clocks,original["run"])
    return dict(decisions=decisions,claims=list(study.claims(decisions)),cells=cells,stages=stages,
                costs=[c for r in [original,*confirm] for c in r["costs"]],
                blocks=original["confirmation"],run=original["run"])


def mark(method):
    if method.startswith("rc-"):
        return "previous"
    if method in {"direct","auto","default","direct-cog","plan-cog",*d.PLANS,"plan-disk","skarve","skarve-skv",
                  "skarve-preload","skarve-preload-skv",*d.recipes("known",20)}:
        return "internal"
    return "external"


def targets(group):
    if group=="indexes":
        return ("direct","auto","plan","plan-skv","direct-cog","plan-cog")
    if group in ("bundle","arrivals"):
        return ("direct","plan","plan-disk")
    if group=="fixed":
        return ("direct","auto","plan","plan-skv","plan-disk")
    return ("direct","auto","plan","plan-skv")


def strict_crossing(first_left, first_right, next_left, next_right):
    """First and sustained strict crossings of two affine cost estimates, starting at call 1."""
    a,b,p,q=map(lambda x:Fraction(str(x)),(first_left,first_right,next_left,next_right))
    if a<b:
        return 1, (1 if p<=q else None)
    if p>=q:
        return None,None
    k=(a-b)//(q-p)+2
    return k,k


def pair(target, rival, *, family=False):
    must(len(target)==len(rival) and len(target) in (13,21), "Missing or mismatched rounds")
    result=inference.paired(dict(enumerate(target,1)),dict(enumerate(rival,1)),"secondary",len(target))
    must(result["n"]==len(target), "Non-positive or unmatched clocks")
    result.update(target_ms=median(target),rival_ms=median(rival),loss_over_5=result["ratio"]<THRESHOLD,
                  pointwise_direction=inference.decision(result["pointwise"]))
    if family:
        result["simultaneous"]=inference.bounds([b/a for a,b in zip(target,rival,strict=True)],ALPHA)
        result["verdict"]=inference.decision(result["simultaneous"])
    return result


def later(rows):
    return [median(row[i]-row[i-1] for i in range(1,len(row))) for row in rows]


def layout_costs(report):
    """Keep cost and crossover for every codec control, even those slower than auto."""
    clocks=report["clocks"]
    bills={(b["source"],b["cpus"],b["method"]):b for b in report["builds"]}
    rows=[]
    for cell in report["cells"]:
        panel,name,shape,cpu,method=[cell[k] for k in ("panel","case","selection","cpus","engine")]
        source=report["sources"][name]
        if panel not in d.BANDS or method not in d.recipes(panel,source["bands"]):
            continue
        prefix=panel,name,shape,cpu
        build=bills[source["source"],cpu,method]
        data={k:cell[k] for k in ("panel","case","selection","cpus","run","engine","eligible",
                                   "first_failure","bands","features")}
        rows.append(data)
        if not build["valid"]:
            continue
        data.update({k:build[k] for k in ("source","codec","predictor","chunk_edge","payload_layout",
                                          "band_group","bytes","logical_digest")})
        data.update({"build_"+k:build[k] for k in ("ms","samples_ms",*audit.METER[:-1],"logical_write")})
        if not cell["eligible"]:
            continue
        data.update({"query_"+k:cell[k] for k in ("ms",*audit.METER)})
        def times(reader):
            return {i:r[0] for i,r in enumerate(clocks[*prefix,reader][0],1)}
        measured=times(method)
        for control in ("auto","default","band256","direct","rc-direct","rc-skv"):
            if (*prefix,control) not in clocks:
                continue
            other=times(control)
            paired=inference.paired(measured,other,"secondary",len(other))
            root=control.replace("-","_")
            data.update({root+"_over_query":paired["ratio"],root+"_pointwise":paired["pointwise"]})
            data[root+"_over_paid"]=median((t+clocks[*prefix,control][1])/(measured[i]+build["ms"])
                                          for i,t in other.items())
        if (*prefix,"direct") not in clocks:
            continue
        direct=times("direct")
        # A conversion paid once, followed by one query per repetition. Keep
        # descriptive observed crossings distinct from infinite linear models.
        data.update(inference.crossover(build["samples_ms"],measured,direct))
        total=-build["ms"]
        crossed=[]
        for i,t in direct.items():
            total+=t-measured[i]
            crossed.append(total>0)
        first,sustained=crossings(crossed)
        must(first==data["first_observed"], "Inconsistent cost envelope")
        data["sustained_observed"]=sustained
    return rows


def compare(report):
    """Compare only within one run, case, CPU allocation, selection and round."""
    rows=[]
    breaks=[]
    by_key={(r["panel"],r["case"],r["selection"],r["cpus"],r["engine"]):r for r in report["cells"]}
    must(len(by_key)==len(report["cells"]), "Duplicate engine cells")
    clocks=report["clocks"]
    for key,cell in by_key.items():
        group,name,shape,cpu,target=key
        if target not in targets(group):
            continue
        for other in audit.roster(group,name,report["sources"][name]["bands"]):
            if target==other:
                continue
            peer=(*key[:-1],other)
            rival=by_key[peer]
            identity=dict(panel=group,case=name,selection=shape,cpus=cpu,target=target,
                          rival=other,kind=mark(other),run=cell["run"])
            if key not in clocks or peer not in clocks:
                why={r["engine"]:r["first_failure"] for r in (cell,rival) if not r["eligible"]}
                formal=d.family(group,target,other,4)
                rows.append(dict(**identity,clock="total" if formal else "unavailable",
                                 horizon=4 if formal else None,scope="specialist" if formal else "pointwise",
                                 n=0,verdict="excluded",reason=why,loss_over_5=False))
                continue
            a,fee=clocks[key]
            b,price=clocks[peer]
            multi=group in audit.HORIZONS
            must(len(a)==len(b) and all(len(r)==(4 if multi else 1) for r in a+b),"Unmatched horizons")
            prices=[("query",0,0),("all-in",fee,price)] if fee or price else [("total",0,0)]
            for basis,u,v in prices:
                prefixes=[]
                for i,(l,r) in enumerate(zip(zip(*a),zip(*b),strict=True),1):
                    h=4 if group=="bundle" else i
                    formal=d.family(group,target,other,h)
                    must(not formal or basis=="total","Setup family must have exactly one clock")
                    stat=pair([t+u for t in l],[t+v for t in r],family=formal)
                    row=dict(**identity,clock=basis,horizon=h,scope="specialist" if formal else "pointwise",
                             target_preparation_ms=u,rival_preparation_ms=v,**stat)
                    rows.append(row)
                    prefixes.append(row)
                if multi:
                    first,sustained=crossings([r["ratio"]>1 for r in prefixes])
                    estimate=dict(**identity,clock=basis,observed_first=first,observed_sustained=sustained,
                                  observed_ratios=[r["ratio"] for r in prefixes])
                    if group=="fixed":
                        p,q=median(later(a)),median(later(b))
                        aa,bb=prefixes[0]["target_ms"],prefixes[0]["rival_ms"]
                        m,n=strict_crossing(aa,bb,p,q)
                        estimate.update(model_first=m,model_sustained=n,first_target_ms=aa,first_rival_ms=bb,
                                        later_target_ms=p,later_rival_ms=q)
                    breaks.append(estimate)
                elif basis=="all-in" and group not in ("arrivals","bundle"):
                    p=median(t[0] for t in a)
                    q=median(t[0] for t in b)
                    m,n=strict_crossing(p+fee,q+price,p,q)
                    breaks.append(dict(**identity,clock=basis,model_first=m,model_sustained=n,
                                       first_target_ms=p+fee,first_rival_ms=q+price,
                                       later_target_ms=p,later_rival_ms=q))
            if group=="fixed":
                # Keep the second, third and fourth increments visible, including teardown in the last.
                rows.append(dict(**identity,clock="reuse",horizon=0,scope="pointwise",
                                 **pair(later(a),later(b))))
            if group=="arrivals":
                for i in (1,2,3):
                    rows.append(dict(**identity,clock="increment",horizon=i+1,scope="pointwise",
                                     **pair([t[i]-t[i-1] for t in a],[t[i]-t[i-1] for t in b])))
    return rows,breaks


def analyze(panels,*,include_registered=True,compare_git=True):
    registered_results=registered(compare_git=compare_git) if include_registered else None
    data={group:audit.check_study(group) for group in panels}
    pairs,crossovers,layouts=[],[],[]
    for name,r in data.items():
        extra,cost=compare(r)
        pairs.extend(extra)
        crossovers.extend(cost)
        if name in d.BANDS:
            layouts.extend(layout_costs(r))
    specialist=[r for r in pairs if r["scope"]=="specialist"]
    n=("fixed" in data)*42+("arrivals" in data)*12
    must(len(specialist)==n and len({(r["panel"],r["case"],r["cpus"],r["rival"]) for r in specialist})==n,
         "Wrong specialist family size")
    all_pairs=(registered_results["decisions"] if include_registered else [])+pairs
    losses=[r for r in all_pairs if r["loss_over_5"]]
    must(len(layouts)==sum(240 for k in data if k in d.BANDS),"Missing charged layout")
    return dict(primary=registered_results,panels=data,comparisons=pairs,crossovers=crossovers,layouts=layouts,
                specialist=specialist,losses=losses)


def write_csv(dest,report):
    first=("panel","case","selection","cpus","target","rival","engine","method","clock","horizon",
           "kind","target_ms","rival_ms","ratio","loss_over_5","scope","verdict","pointwise",
           "simultaneous","n","run")
    dest.mkdir(exist_ok=True,parents=True)
    titles=("comparisons","specialist","losses","crossovers","layouts")
    content={k:report[k] for k in titles}
    content.update({k:[r for p in report["panels"].values() for r in p[k]] for k in ("cells","builds")})
    if report["primary"]:
        content.update({"registered-"+k:report["primary"][k] for k in ("decisions","stages","claims","cells","costs")})
    for name,rows in content.items():
        (dest/(name+".csv")).write_text(csv_text(rows,first))
    if report["primary"]:
        audit_decisions.verify(audit_decisions.recalculate(HEAD),dest/"registered-decisions.csv")


if __name__=="__main__":
    panels=[k for k in (*d.CASES_BY_GROUP,"positions","indexes","blocks") if (HERE/"public"/("next-"+k)).is_dir()]
    report=analyze(panels,include_registered=(HERE/"public/family").is_dir())
    for name,study_data in report["panels"].items():
        print(name,study_data["slots"],len(study_data["cells"]),Counter(r["eligible"] for r in study_data["cells"]))
    print("Specialist",Counter(r["verdict"] for r in report["specialist"]))
    print("Over 5%",Counter(r["kind"] for r in report["losses"]))
    if len(sys.argv)>1:
        from pathlib import Path
        write_csv(Path(sys.argv[1]),report)
