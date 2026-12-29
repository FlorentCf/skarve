"""Descriptive first-request sensitivity. Charge one build to every existing-SKV comparison."""
from fractions import Fraction
from itertools import product
from statistics import median

import records as rec
import audit_decisions as standalone
import design as d
from evidence import must
import inference
import ledger
import recount
from session_review import crossings


def assess(bill,queries,rivals):
    """Fees and paired clocks are exact decimals. Short runs constrain the observed crossover."""
    must(len(bill)==3 and len(queries)==len(rivals)==21 and min(*bill,*queries,*rivals)>0,"Incomplete paid clocks")
    low,b,high=sorted(bill)
    times=[x+b for x in queries]
    paired=ledger.pair(list(map(float,times)),list(map(float,rivals)))
    ratios=sorted(r/q for q,r in zip(times,rivals,strict=True))
    limits=recount.interval(ratios,1)
    must(recount.equivalent(paired["ratio"],median(ratios)) and
         paired["loss_over_5"]==(median(ratios)<recount.LIMIT) and
         all(recount.equivalent(x,y) for x,y in zip(limits,paired["pointwise"],strict=True)) and
         paired["pointwise_direction"]==recount.decision(*limits),"Paid ratio mismatch")
    balance=-b
    cheaper=[]
    for q,r in zip(queries,rivals,strict=True):
        balance+=r-q
        cheaper.append(balance>0)
    first,stable=crossings(cheaper)
    saving=median(rivals)-median(queries)
    model=b//saving+1 if saving>0 else None
    def ratio_at(fee):
        return float(median(r/(q+fee) for q,r in zip(queries,rivals,strict=True)))
    return dict(**paired,query_ms=float(median(queries)),target_preparation_ms=float(b),
                min_build_ms=float(low),max_build_ms=float(high),ratio_low_fee=ratio_at(low),
                ratio_high_fee=ratio_at(high),model_first=model,observed_first=first,
                observed_sustained=stable,balance_ms_at_21=float(balance))


def calculate(primary,sha=rec.SHA):
    samples=standalone.clocks("closed","primary",set(d.PRIMARY),{1,4},21,sha)
    charges=[r for r in primary["costs"] if r["stage"]=="primary"]
    rows=[]
    for case,cpu in product(d.PRIMARY,(1,4)):
        items=[r for r in charges if r["case"]==case and r["cpus"]==cpu]
        own,=[r for r in items if r["alternative"]=="skarve"]
        bills=[Fraction(str(x)) for x in own["build_samples_ms"]]
        must(own["build_ms"]==float(median(bills)) and own["observed_n"]==21,"Wrong conversion charge")
        def line(method):
            return [samples[case,cpu,method,k] for k in range(1,22)]
        queries=line("skarve-skv")
        must(median(queries)>0 and float(median(queries))==own["indexed_ms"],"Wrong query median")
        for rival in (*d.REG["primary"]["comparators"],"skarve"):
            r=line(rival)
            result=dict(scope="conversion",panel="converted",case=case,cpus=cpu,target="skarve-skv",
                        rival=rival,kind="internal" if rival=="skarve" else "external",clock="all-in",
                        stage="primary",horizon=1,run=primary["run"])
            if None in r:
                must(r.count(None)==len(r),"Partial eligibility")
                result.update(n=0,verdict="excluded",loss_over_5=False)
            else:
                result.update(assess(bills,queries,r))
                for item in items:
                    if item["alternative"]==rival:
                        must(result["observed_first"]==item["first_observed"] and
                             result["model_first"]==item["first"] and result["rival_ms"]==item["direct_ms"],
                             "Repayment disagrees with primary billing")
            rows.append(result)
    must(len(rows)==162,"Incomplete billing")
    return rows
