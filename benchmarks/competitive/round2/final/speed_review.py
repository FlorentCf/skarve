"""Audit every paired clock, binary mapping, answer table and timed operation."""
from collections import Counter, defaultdict
from fractions import Fraction
from hashlib import sha256
import json
import math
import re
from statistics import median
import tempfile
from pathlib import Path

from controls import rec, must, read_json
from target import HERE, SHA, PREVIOUS, ROUND
from schedule import SEED, ROUNDS, OBJECTS, PATHS, schedule
from agreement import Check, finite_number
import inference
import recount
import session_inputs

ADMIN="final-admin"
ALPHA=Fraction(1,20*len(PATHS))
LIMIT=Fraction(20,21)
UPPER=1/LIMIT


def signature(path):
    return sha256(path.read_bytes()).hexdigest()


def verify_input(raw,meta):
    parent=read_json(ROUND/"public/round-admin/probes.json")["results"]
    must(raw["panel"]=="primary" and raw["sources"].keys()=={"admin"} and raw["protocol"]==SEED and
         raw["rounds"]==ROUNDS and raw["seed"]==parent["seed"] and raw["files"]==parent["files"] and
         raw["sha"]==SHA and raw["base"]==PREVIOUS and raw["auxiliary"]==session_inputs.PAM,
         "Wrong Rwanda schedule")
    must(raw["binaries"]=={SHA:meta["binaries"]["libraster_engine.so"],
                           PREVIOUS:meta["binaries"]["previous.so"]},"Wrong paired binaries")
    must(set(raw["extra_files"])=={"speed.py","target.py","schedule.py"},"Missing local driver")
    for base,key in ((rec.ARCHIVED,"files"),(HERE,"extra_files")):
        for name,value in raw[key].items():
            f=(base/name).resolve()
            must(f.is_relative_to(rec.ROOT) and signature(f)==value,"Changed timing driver")
    src=raw["sources"]["admin"]
    older=parent["sources"]["admin"]
    must(src==dict(older,zones=src["zones"]) and re.fullmatch("[a-f0-9]{64}",src["zones"]) and
         src["count"]==416 and src["fields"]==["sum"] and src["bands"]==1 and
         sha256(raw["reference"].encode()).hexdigest()==src["reference"],"Different admin inputs")
    with tempfile.TemporaryDirectory() as work:
        ref=Path(work)/"admin.json"
        ref.write_text(raw["reference"])
        single=Check(ref,["sum"])
        ref.write_text(json.dumps({k:v*4 for k,v in read_json(ref).items()}))
        four=Check(ref,["sum"]*4)
    return single,four


def conversions(rows):
    seen=defaultdict(list)
    parent=read_json(ROUND/"public/round-admin/probes.json")["results"]
    ref=next(r for r in parent["builds"] if r["key"]=="auto" and r["cpus"]==1)
    # The SKV build_id includes clock, PID and sequence (src/skv.rs, 4490–4501).
    # Audit each file separately. Compare the archived logical digest, encoded
    # bytes, shape, layout and recipe across all builds of both revisions.
    hashes=defaultdict(list)
    for i,r in enumerate(rows):
        rep=i//2+1
        rev=(OBJECTS if rep%2 else OBJECTS[::-1])[i%2]
        must(r["revision"]==rev and r["rep"]==rep and r["order"]==i%2 and
             r["options"]=={"predictor":"auto"} and r["status"]=="ok" and
             r["actual"]==ref["actual"] and r["fields"]==ref["fields"] and r["bytes"]==ref["bytes"]
             and r["actual"]["predictor"]=="byte_delta_v1" and r["ms"]>0,
             "Unexpected SKV conversion")
        must(re.fullmatch("[a-f0-9]{64}",r["sha256"]),"Bad SKV fingerprint")
        hashes[rev].append(r["sha256"])
        seen[rev].append(r["ms"])
    must(len(rows)==6 and len({r["sha256"] for r in rows})==6,"Missing SKV generations")
    return dict(sha256=dict(hashes),samples=dict(seen),bytes=ref["bytes"],
                actual=ref["actual"],fields=ref["fields"],
                ms={k:median(v) for k,v in seen.items()})


def endpoint(values):
    ratios=sorted(Fraction(str(a))/Fraction(str(b)) for a,b in values)
    must(len(ratios)==ROUNDS and all(x>0 for x in ratios),"Missing time pair")
    low,high=recount.interval(ratios,len(PATHS))
    mid=recount.mid(ratios)
    check=inference.bounds([float(v) for v in ratios],ALPHA)
    must(check==[float(low),float(high)] and mid==median(ratios),"Inconsistent sign interval")
    return dict(ratio=float(mid),lower=float(low),upper=float(high),
                verdict=recount.decision(low,high),excludes_over_5=low>LIMIT,
                change_percent=float(100*(1/mid-1)),over_5=mid<LIMIT,
                change_lower=float(100*(1/high-1)),change_upper=float(100*(1/low-1)))


def verify_trials(raw,meta,single,four):
    slots=defaultdict(dict)
    answers=Counter()
    for trial,expected in zip(raw["trials"],schedule(),strict=True):
        rep,pos,method,rev=expected
        must(expected==tuple(trial[k] for k in ("rep","order","method","revision")),
             "Reordered timing slots")
        must(trial["status"]=="ok" and trial["ok"] is True and trial["mapped"]==rev and
             trial["observed_cpus"]==meta["cpu_ids"][:1] and trial["open_inputs_after"]==0 and
             trial["time_ms"]==trial["ms"] and all(finite_number(trial[k]) and trial[k]>0 for k in
               ("ms","client_ms","rss_mib")) and all(finite_number(trial[k]) and trial[k]>=0 for k in
               ("cpu_ms","physical_read","logical_read")),"Unusable timed call")
        gate=four if method=="plan" else single
        stamp=trial["check"]["answer_sha256"]
        table=raw["tables"][stamp]
        must(table["ids"]==gate.keys and gate.check(table)==trial["check"] and
             trial["check"]["valid"],"Wrong ID, order or sum")
        if method=="plan":
            through=trial["through_ms"]
            must(len(through)==4 and through[:-1]==trial["query_ms"] and
                 all(a<b for a,b in zip([trial["build_ms"]]+through,through)) and
                 through[-1]<=trial["ms"] and trial["build_ms"]>0 and
                 trial["retained_bytes"]>0 and trial["native_build_ms"]>=0,"Incorrect plan clock")
        answers[stamp]+=1
        slots[rep,method][rev]=trial
    must(set(answers)==set(raw["tables"]) and len(slots)==(ROUNDS+1)*len(PATHS),"Unaccounted answers")
    return slots,answers


def split_costs(slots):
    """Descriptive subclocks on the original 61 pairs, outside the decision family."""
    parts={
        "construction":lambda t:t["build_ms"],
        "native":lambda t:t["native_build_ms"],
        "rest":lambda t:t["ms"]-t["build_ms"],
        "last_three":lambda t:t["ms"]-t["through_ms"][0],
    }
    out={}
    for name,get in parts.items():
        a,b=[[get(slots[i,"plan"][rev]) for i in range(1,ROUNDS+1)] for rev in OBJECTS]
        must(all(v>0 for v in a+b),"Unusable plan subclock")
        pairs=list(zip(a,b,strict=True))
        out[name]=dict(previous_ms=median(a),candidate_ms=median(b),
                       delta_ms=median(y-x for x,y in pairs),
                       change_percent=100*(median(y/x for x,y in pairs)-1))
    return out


def calculate(meta,raw):
    single,four=verify_input(raw,meta)
    fees=conversions(raw["builds"])
    slots,answers=verify_trials(raw,meta,single,four)
    pairs=[]
    results={}
    for method in PATHS:
        matched=[]
        for i in range(ROUNDS+1):
            a,b=[slots[i,method][k] for k in OBJECTS]
            same=a["check"]["answer_sha256"]==b["check"]["answer_sha256"]
            value=dict(method=method,rep=i,first=min((a,b),key=lambda x:x["order"])["revision"],
                       previous_ms=a["ms"],candidate_ms=b["ms"],ratio=a["ms"]/b["ms"],identical=same)
            if method=="plan":
                value.update(previous_build_ms=a["build_ms"],candidate_build_ms=b["build_ms"])
            pairs.append(value)
            if i:
                matched.append(value)
        prior=[v["previous_ms"] for v in matched]
        new=[v["candidate_ms"] for v in matched]
        by_first={rev:median(v["ratio"] for v in matched if v["first"]==rev) for rev in OBJECTS}
        results[method]=dict(previous_ms=median(prior),candidate_ms=median(new),order_medians=by_first,
            paired_delta_ms=median(b-a for a,b in zip(prior,new,strict=True)),
            paired_cpu_percent=100*(median(slots[i,method][SHA]["cpu_ms"]/slots[i,method][PREVIOUS]["cpu_ms"]
                                           for i in range(1,ROUNDS+1))-1),
            identical=sum(v["identical"] for v in pairs if v["method"]==method),
            faster_pairs=sum(x<y for x,y in zip(new,prior,strict=True)),**endpoint(zip(prior,new,strict=True)))
    prior=read_json(ROUND/"public/round-admin/probes.json")["results"]
    match={}
    for method in PATHS:
        stage="fixed" if method=="plan" else "primary"
        expected={t["check"]["answer_sha256"] for t in prior["trials"] if t["cpus"]==1
                  and t["stage"]==prior["seed"]+"/"+stage and t["engine"]==method}
        observed={t["check"]["answer_sha256"] for t in raw["trials"] if t["method"]==method}
        must(len(expected)==1,"Inconsistent historical answers")
        match[method]=expected==observed
    plan={rev:{} for rev in OBJECTS}
    for rev in OBJECTS:
        rows=[slots[i,"plan"][rev] for i in range(1,ROUNDS+1)]
        plan[rev]=dict(build_ms=median(t["build_ms"] for t in rows),
                       through_ms=[median(t["through_ms"][k] for t in rows) for k in range(4)],
                       cleanup_ms=median(t["ms"]-t["through_ms"][-1] for t in rows),
                       bytes=median(t["retained_bytes"] for t in rows))
    k=inference.index(ROUNDS,ALPHA)
    return dict(source=meta["run"],slots=len(raw["trials"]),answer_counts=dict(answers),matches_archive=match,
                fields=sum(r["check"]["slots"] for r in raw["trials"]),
                max_scaled=max(r["check"]["max_scaled"] for r in raw["trials"]),
                conversions=fees,plan=plan,plan_components=split_costs(slots),results=results,
                physical_reads=sum(t["physical_read"] for t in raw["trials"] if t["rep"]),
                ranks=[k,ROUNDS+1-k]),pairs


def score():
    return calculate(rec.validated(ADMIN),read_json(rec.PUBLIC/ADMIN/"probes.json"))


if __name__=="__main__":
    print(json.dumps(score()[0],indent=2))
