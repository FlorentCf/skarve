"""Replay each partition order against exact areas and an unpartitioned answer."""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import re

from affine_oracle import area
from agreement import ROOT,finite_number
from evidence import must,read_json
import partition_probe as p
from public_ledger import validate
from reproduce import CANDIDATE
from run import sha


BASE=ROOT/"data/rc/public/partitions"
RANKS=[f"p{q}" for q in p.PERCENT]+["median"]
DISCRETE=[*RANKS,"majority"]
ADDITIVE=["sum","count",*(f"mass_{v}" for v in p.LEVELS)]


def exact(spec):
    poly,mass=p.fixture(spec)
    ring=[tuple(map(p.F,v)) for v in poly["coordinates"][0][:-1]]
    must(area(ring,0,0,p.SIDE,p.SIDE)==sum(mass),"Different total area")
    for cut in p.CUTS:
        portions=[area(ring,x,p.SIDE-y-h,w,h) for x,y,w,h in p.windows(cut)]
        must(min(portions)>0 and sum(portions)==sum(mass),"Partition changed area")
        if cut==p.MID:
            must([portions[k] for k in (2,3,1,0)]==mass,"Different quadrants")
    known=p.truth(spec)
    return dict(zip(DISCRETE+ADDITIVE,[*known["ranks"],known["median"],known["majority"],
                known["sum"],known["count"],*known["masses"]],strict=True))


def response(obj,only):
    band=obj["band"]
    q=band["quantiles"]
    if q["probabilities"]!=p.Q or q["method"]!="inverted_cdf" or q["exact_rank"] is not True:
        raise ValueError("Wrong quantile definition")
    values=[*q["values"],band["median"]]
    result=dict(zip(RANKS,values,strict=True))
    if not only:
        groups=band["categories"]
        if groups["values"]!=list(p.LEVELS) or groups["tie_rule"]!="smallest_numeric_value":
            raise ValueError("Wrong class order or tie rule")
        result["majority"]=band["majority"]
        result.update(zip(ADDITIVE,[band["fractional_sum"],band["covered_cell_equivalents"],
                                    *groups["covered_cell_equivalents"]],strict=True))
    if not all(map(finite_number,result.values())):
        raise ValueError("Expected finite fields")
    return result


def compare(values,truth):
    wrong=[k for k in DISCRETE if k in values and values[k]!=truth[k]]
    scaled={k:abs(values[k]-truth[k])/max(1,abs(truth[k])) for k in ADDITIVE if k in values}
    wrong.extend(k for k,r in scaled.items() if r>1e-5)
    return wrong,max(scaled.values(),default=None)


def changes(left,right):
    return [k for k,v in left.items() if k in right and v!=right[k]]


def review(data):
    must(data["plan"]==p.plan() and set(data["inputs"])==set(p.FORMATS)
         and len(data["passes"])==p.REPEATS,"Different partition plan")
    for key,info in data["inputs"].items():
        if "error" in info:
            must(key.startswith("skv"),"Missing source")
            continue
        must(re.fullmatch("[a-f0-9]{64}",info["sha256"]) and
             (info["edge"]==int(key[3:]) if key.startswith("skv") else
              info["block"]==[128,p.SIDE if key=="strips" else 128]),"Different input")
    answers=data["answers"]
    must(all(p.digest(v)==k for k,v in answers.items()),"Mismatched measurement digest")
    used=set()
    truth={key:exact(spec) for key,spec in p.cases()}
    records=[]

    def lookup(slot):
        if "error" in slot:
            must(not slot.get("answer"),"Answer marked as failure")
            return None
        key=slot["answer"]
        must(key in answers,"Unrecorded partial result")
        used.add(key)
        return answers[key]

    def score(slot,ref,only=False):
        obj=lookup(slot)
        if obj is None:
            return dict(error=slot["error"])
        try:
            values=response(obj,only)
        except (TypeError,KeyError,ValueError):
            return dict(error="Malformed",answer=slot["answer"])
        wrong,worst=compare(values,ref)
        return dict(answer=slot["answer"],values=values,wrong=wrong,max_scaled=worst,
                    complete=obj.get("complete"))

    for i,batch in enumerate(data["passes"],1):
        must(set(batch)==set(p.FORMATS),"Missing representation")
        for fmt in p.FORMATS:
            tests=batch[fmt]
            if "error" not in tests:
                must(set(tests)==set(truth),"Different cases")
            for key,ref in truth.items():
                entry=dict(rep=i,case=key,layout=fmt,whole={},ranks={},splits=[])
                records.append(entry)
                if "error" in tests:
                    entry.update(error=tests["error"])
                    continue
                run=tests[key]
                whole=entry["whole"]=score(run["whole"],ref)
                ranks=entry["ranks"]=score(run["ranks"],ref,True)
                if "values" in whole and "values" in ranks:
                    entry["bundle_changes"]=changes(ranks["values"],whole["values"])
                for cut,split in zip(p.CUTS,run["splits"],strict=True):
                    must(cut==split["cut"] and len(split["parts"])==4,"Different windows")
                    missing=[x["error"] for x in split["parts"] if x!="ok"]
                    obs=dict(cut=cut,errors=missing)
                    entry["splits"].append(obs)
                    if missing:
                        must(not {"ordered","omitted","duplicate"}.intersection(split),"Merge after failure")
                        continue
                    omitted=lookup(split["omitted"])
                    duplicate=lookup(split["duplicate"])
                    obs.update(omitted_incomplete=omitted is not None and omitted.get("complete") is False,
                               duplicate_rejected=duplicate is None and split["duplicate"]["error"]=="EngineError")
                    variants={}
                    for index,letter in zip(range(24),split["ordered"],strict=True):
                        answer=score(letter,ref)
                        if "error" in answer:
                            obs["errors"].append(answer["error"])
                            continue
                        delta=changes(whole["values"],answer["values"]) if "values" in whole else None
                        v=variants.setdefault(answer["answer"],dict(wrong=answer["wrong"],
                            max_scaled=answer["max_scaled"],complete=answer["complete"] is True,
                            different=delta,orders=[]))
                        v["orders"].append(index)
                    obs["variants"]=variants
                    obs["distinct_vectors"]=len({tuple(response(answers[h],False).values()) for h in variants})
    must(set(answers)==used,"Orphan answers")
    return dict(known=truth,records=records,summary=[counts([x for x in records if x["rep"]==i])
                for i in range(1,p.REPEATS+1)],identical=data["passes"][0]==data["passes"][1])


def counts(records):
    out={}
    for path in ("whole","ranks"):
        rows=[r[path] for r in records if "values" in r[path]]
        out[path]=dict(returned=len(rows),wrong=sum(bool(v["wrong"]) for v in rows),
                       fields=dict(Counter(k for v in rows for k in v["wrong"])))
    splits=[s for r in records for s in r["splits"]]
    complete=[s for s in splits if "variants" in s]
    runs=[v for s in complete for v in s["variants"].values() for _ in v["orders"]]
    all_errors=[x for r in records for x in (r,r["whole"],r["ranks"]) if "error" in x]
    out.update(planned=len(records),failed=len(all_errors)+sum(len(s["errors"]) for s in splits),
               compared_bundles=sum("bundle_changes" in r for r in records),
               bundle_changes=sum(bool(r.get("bundle_changes")) for r in records),
               splits=len(complete),merged=len(runs),incomplete=sum(not v["complete"] for v in runs),
               order_changes=sum(v["distinct_vectors"]>1 for v in complete),
               wrong=sum(bool(v["wrong"]) for v in runs),
               fields=dict(Counter(k for v in runs for k in v["wrong"])),
               worst_merged=max((v["max_scaled"] for v in runs),default=None),
               compared=sum(v["different"] is not None for v in runs),
               differs=sum(bool(v["different"]) for v in runs),
               disagree=dict(Counter(k for v in runs for k in (v["different"] or []))),
               omitted_incomplete=sum(s["omitted_incomplete"] for s in complete),
               duplicate_rejected=sum(s["duplicate_rejected"] for s in complete))
    return out


def analyze(folder=BASE,candidate=CANDIDATE):
    meta=validate(folder,candidate)
    report=read_json(folder/"probes.json")
    must(meta["study"]=="partitions" and not meta["series"] and report["candidate"]==candidate
         and report["driver"]==sha(ROOT/"partition_probe.py")
         and report["library"]==meta["binaries"]["libraster_engine.so"]
         and report["cpu"]==min(meta["cpu_ids"]),"Different driver, library or CPU")
    if candidate!=CANDIDATE:
        original=read_json(BASE/"probes.json")
        must(original["candidate"]==CANDIDATE and original["driver"]==report["driver"] and
             all(original["inputs"][k]==report["inputs"][k] for k in ("strips","tiles")),
             "Replacement must use the identical TIFF fixtures")
    result=review(report)
    return dict(candidate=candidate,run=meta["run"],**result)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--folder",type=Path,default=BASE)
    parser.add_argument("--candidate",default=CANDIDATE)
    parser.add_argument("--out",type=Path)
    args=parser.parse_args()
    result=analyze(args.folder,args.candidate)
    if args.out:
        with args.out.open("x") as stream:
            print(json.dumps(result,sort_keys=True,allow_nan=False),file=stream)
    print(result["run"],result["identical"],result["summary"])
