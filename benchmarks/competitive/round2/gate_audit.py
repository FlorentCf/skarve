"""Recount all 13 panels and materialize the pass and failure denominators."""
from collections import Counter
import json

import records as rec
import gate_scores as gs
import geometry_review
import identity_review
import support_oracle
from evidence import must


def counts(data):
    locked=data["locked"]
    entries=locked["challenge"]["passes"]
    for entry in entries:
        groups=entry["rank"]
        must(groups.keys()=={"geometry","weights"} and all(
             group["plans"]==102 and group["rows"]==408 and group["wrong_fields"]==0 and
             not any(group["wrong_rows"].values()) for group in groups.values()),"Weighted rank/class disagreement")
    for run in locked["prefixes"]["passes"]:
        must(run["samples"]==100382 and run["rows"]==9288 and run["bands"]==15480,
             "Unexpected strip sample count")
    items={}
    for group,names in [
            ("original",("contacts","ties","layers","identity","stacks")),
            ("depth",("area","projection","multi","north","west")),
            ("extent",("south","east",*gs.extent_review.KINDS))]:
        for name in names:
            items[name]=data[group][name]["rows"]
    items["rectangles"]=sum(items[k] for k in ("north","west","east","south"))
    items["check_release"]=sum(v["rows"] for v in data["standalone"]["results"])
    must(items==dict(contacts=26100,ties=14112,layers=1352,identity=48,stacks=1792,
                     area=48,projection=24,multi=3240,north=2100,west=2100,east=1800,south=1800,
                     uint16=20,uint32=20,int8=20,int32=20,rectangles=7800,check_release=576),
         "Incomplete replay")
    return items


def step_failures(data):
    failures=[]
    signatures=Counter()
    for r in data["issues"]:
        left,right=r["expected"],r["actual"]
        fields=r["fields"]
        must(left["key"]==right["key"] and left["key"].startswith("far-") and "sum" in fields and
             left["max"]==8192 and right["max"]=={"mask":None,"rank":8192,"extreme":7}[r["role"]],
             "Different step error")
        k=int(left["key"].split("-")[1])
        if r["role"]=="rank" and not r["path"].endswith("/carve"):
            must("median" in fields and left["median"]==8192 and right["median"]==7,"Rank outcome changed")
        signatures[r["axis"],r["role"],k]+=1
        failures.append(dict(axis=r["axis"],role=r["role"],path=r["path"],ulp=k,fields=fields,
                             expected=left,actual=right))
    must(data["checked"]==9504 and data["exit"]==1 and signatures==Counter({
         (axis,role,k):22 for axis in ("north","south") for role in ("mask","rank","extreme")
         for k in (5,6,7,8)}),"Unexpected distribution of local support failures")
    return failures


def blocks():
    result=geometry_review.orthogonal()
    _,raw=rec.extra("round-orthogonal")
    plans=raw["results"]["plans"]
    hashes={}
    for key,tiles in zip(geometry_review.c.TILES,(63,30,6,1),strict=True):
        shape="x".join(map(str,key))
        a,b=[plans[f"{shape}/{n}"] for n in (1,4)]
        must(a["file"]==b["file"] and a["info"]==b["info"] and a["info"]["tiles"]==tiles,
             "Different plan on multi-threaded build")
        hashes[shape]=a["file"]
    must(len(set(hashes.values()))==4 and result["cases"]==368 and result["queries"]==360
         and result["checked"]==132480 and not result["issues"],"Orthogonal oracle disagrees")
    return dict(result,plan_hashes=hashes)


def http_rows(data):
    locked=data["locked"]
    current=locked["probes"]["passes"][0]["pairs"]
    before=json.loads((rec.ARCHIVED/"export/gates.json").read_bytes())["locked"]["probes"]["passes"][0]["pairs"]
    rows=[]
    for a,b in zip(before,current,strict=True):
        for op in ("carve","table"):
            rows.append(dict(case=b["case"],policy=b["policy"],op=op,prior_gets=a[op]["gets"],
                             same_answer=b["same_answer"],same_bytes=b["same_bytes"],**b[op]))
    must(len(rows)==50 and sum(r["prior_gets"]>r["gets"] for r in rows)==7,"GET counts changed")
    return rows


def replay(*,arrays=False):
    data=gs.replay(arrays)
    problems=gs.problems(data)
    must(not problems,"Unexpected legacy failures")
    controls=counts(data)
    controls['exact_clips']=support_oracle.evaluate()
    steps=geometry_review.steps()
    failures=step_failures(steps)
    ortho=blocks()
    identity=identity_review.score()
    budgets={k:sum(identity[k].values()) for k in ("cap_python","cap_node")}
    must(budgets==dict(cap_python=40,cap_node=14) and identity["node_unique"]==4 and
         identity["collisions"]==[[0,1],[2,3]] and identity["issues"],"Different SKZP result")
    blockers=[]
    if failures:
        blockers.append("positive support and ranks on a stepped ring")
    if identity["issues"]:
        blockers.extend(identity["issues"])
    state=dict(verdict="HOLD" if blockers else "GO",blockers=blockers,original_issues=problems,
               rows=controls,step_rows=steps["checked"],step_errors=len(failures),block_rows=ortho["checked"],
               **budgets,node_keys=identity["node_unique"],file_keys=len(identity["disk_keys"]))
    data.update(orthogonal=ortho,skzp=identity,steps={**steps,"issues":len(failures)})
    return dict(state=state,gates=data,step_failures=failures,http=http_rows(data))


if __name__=="__main__":
    print(json.dumps(replay()["state"],indent=2))
