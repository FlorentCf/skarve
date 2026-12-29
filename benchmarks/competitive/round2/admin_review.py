"""Reconstruct the Rwanda diagnostic. No observations from other workers enter these pairs."""
from collections import Counter, defaultdict
from fractions import Fraction
import json
import random
from statistics import median

import records as rec
import admin_spec as spec
import audit
from contract import resolved
import design as d
from evidence import must, read_json
import ledger
import recount
from round2.handoff import BASE as PREVIOUS
import session_inputs

CASE="admin"
LABELS={v:"prior-"+k for k,v in spec.PREVIOUS.items()}
ROOTS=("direct","auto","plan","plan-skv")
PREPARED=("auto","rc-skv","plan-skv","rc-plan-skv")
PLANS=("plan","plan-skv","rc-plan","rc-plan-skv","native-disk")
GROUPS=("primary","fixed")


def label(name):
    return LABELS.get(name,name)


def verify_inputs(meta,raw):
    archived=read_json(rec.ARCHIVED/"public/next-fixed/probes.json")
    must(raw["panel"]=="primary" and raw["sources"].keys()=={CASE} and not raw["operators"]
         and raw["base"]==PREVIOUS and raw["sha"]==rec.SHA and raw["seed"]==rec.contract.SEED
         and raw["files"]==archived["files"] and raw["auxiliary"]==session_inputs.PAM,
         "Wrong Rwanda schedule or driver")
    must(raw["binaries"]=={rec.SHA:meta["binaries"]["libraster_engine.so"],
                           PREVIOUS:meta["binaries"]["previous.so"]},
         "Expected both experimental objects")
    origin=raw["sources"][CASE]
    old=archived["sources"][CASE]
    must(origin==dict(old,zones=origin["zones"]) and audit.HEX.fullmatch(origin["zones"]) and
         origin["count"]==416 and origin["fields"]==["sum"] and origin["bands"]==1,
         "Wrong admin fixture")
    must({"geohalo","extractrs","original","current"}<=raw["extensions"].keys() and
         all(audit.HEX.fullmatch(x) for x in raw["extensions"].values()) and
         raw["extensions"]["original"]==meta["binaries"]["coverage_trials.so"],"Unidentified rivals")
    return origin


def conversions(rows,origin):
    """Both of these experimental objects resolve Float32 to byte delta by default."""
    scheduled=[]
    for cpu in (4,1):
        for i in range(1,4):
            for j,name in enumerate(d.order("primary",origin["source"],1,cpu,i)):
                scheduled.append((cpu,i,j,name))
    bills=defaultdict(list)
    digests=set()
    for expected,r in zip(scheduled,rows,strict=True):
        cpu,i,j,name=expected
        opts=d.recipes("primary",1)[name]
        layout=dict(resolved(origin["dtype"],opts),summaries_available=True)
        must(expected==tuple(r[k] for k in ("cpus","rep","order","key")) and r["options"]==opts
             and r["source"]==origin["source"] and r["status"]=="ok","Missing or reordered conversion")
        h=r["fields"]
        must(r["actual"]==layout and audit.HEX.fullmatch(h["logical_digest"]) and
             r["bytes"]==h["byte_length"]>0 and h["bands"]==1 and h["leaf_chunks"]>0
             and audit.HEX.fullmatch(r["sha256"]) and all(audit.finite_number(r[k]) and r[k]>0
             for k in ("ms","cpu_ms","rss_mib")),"Unverified conversion or auto selector")
        digests.add(h["logical_digest"])
        bills[cpu,name].append(r)
    must(len(digests)==1,"Changed logical values between experimental versions")
    out={}
    for (cpu,name),batch in bills.items():
        end=batch[-1]
        times=[r["ms"] for r in batch]
        out[cpu,name]=dict(cpus=cpu,engine=label(name),ms=median(times),samples_ms=times,
                           retained_sha256=end["sha256"],bytes=end["bytes"],**end["actual"],
                           logical_digest=end["fields"]["logical_digest"])
    return out


def schedule():
    for cpu in (4,1):
        for panel in GROUPS:
            stage=d.series(panel)
            n=spec.COUNTS[panel]
            for i in range(n+1):
                order=list(spec.ORDER[panel])
                random.Random(f"{audit.REG['seed']}/admin/warm-files/{cpu}/{stage}/{i}").shuffle(order)
                for pos,method in enumerate(order):
                    yield (panel,cpu,method),("admin",cpu,i,pos,method,stage,n,"warm-files")


def validate(meta,panel,cpu,method,r):
    if r["status"]!="ok" or r.get("ok") is not True:
        check=r.get("check",{})
        return r.get("error") or check.get("reason") or check.get("first") or r["status"]
    times=audit.clock(r,panel)
    slots=416*(4 if panel=="fixed" else 1)
    c=r["check"]
    must(c["valid"] and c["mismatches"]==c["null_mismatches"]==0 and c["slots"]==slots
         and 0<=c["max_scaled"]<=1e-5 and audit.HEX.fullmatch(c["answer_sha256"]),
         "Unverified admin answers")
    must(r["time_ms"]==r["ms"] and all(audit.finite_number(r[k]) and r[k]>0
             for k in ("ms","client_ms","rss_mib")) and
         all(audit.finite_number(r[k]) and r[k]>=0 for k in ("cpu_ms","physical_read","logical_read"))
         and r["open_inputs_after"]==0 and r["assigned_cpus"]==meta["cpu_ids"][:cpu] and
         r["observed_cpus"] and set(r["observed_cpus"])<=set(r["assigned_cpus"]),
         "Invalid timing, input closure or CPU allocation")
    if method in (*spec.VERSIONED,"native-disk"):
        sha=PREVIOUS if method.startswith("rc-") else rec.SHA
        must(r["mapped"]==sha,"Wrong experimental library in active process")
    if panel=="fixed" or method in PLANS:
        seq=r["through_ms"]
        must(len(seq)==len(times) and seq[:-1]==r["query_ms"] and 0<seq[-1]<=r["ms"] and
             all(b>a for a,b in zip([0]+seq,seq)),"Missing cumulative application clock")
    if method in (*PLANS,*spec.RAM):
        must(0<r["build_ms"]<=sum(r.get(k,0) for k in audit.COSTS)<times[0],"Missing setup fee")
    if method in PLANS:
        must(r["retained_bytes"]>0 and r["native_build_ms"]>=0,"Missing plan memory")
    if method=="native-disk":
        must(all(r[k]>0 for k in ("file_bytes","load_ms","serialize_ms"))
             and audit.HEX.fullmatch(r["file_sha256"]) and "side_bytes" not in r,
             "Incomplete native disk costs")


def check_pair(left,right):
    """Require the decimal order statistics to agree with the shared floating-point implementation."""
    row=ledger.pair(left,right)
    ratios=sorted(Fraction(str(r))/Fraction(str(l)) for l,r in zip(left,right,strict=True))
    limits=recount.interval(ratios,1)
    mid=recount.mid(ratios)
    must(recount.equivalent(mid,row["ratio"]) and row["loss_over_5"]==(mid<recount.LIMIT)
         and all(recount.equivalent(x,y) for x,y in zip(limits,row["pointwise"],strict=True))
         and row["pointwise_direction"]==recount.decision(*limits),"Admin statistics disagree")
    return row


def paired(rows,fees,run):
    """Keep preparation outside existing-file queries. Also show both bills in a paid comparison."""
    out=[]
    for (panel,cpu,key),target in rows.items():
        if key not in (*ROOTS,"native-disk"):
            continue
        peers=(*spec.ORDER[panel],)
        for rival in peers:
            if key==rival:
                continue
            other=rows[panel,cpu,rival]
            kind="previous" if rival in LABELS else "internal" if rival in (*ROOTS,"native-disk") else "external"
            ident=dict(panel=panel,case=CASE,cpus=cpu,target=key,rival=label(rival),kind=kind,
                       scope="admin",run=run,same_method=spec.PREVIOUS.get(key)==rival)
            if not target or not other:
                out.append(dict(**ident,clock="unavailable",horizon=None,verdict="excluded",
                                loss_over_5=False,n=0))
                continue
            a,b=([audit.clock(r,panel) for r in batch] for batch in (target,other))
            u,v=(fees[panel,cpu,m] for m in (key,rival))
            charges=[("query",0,0),("all-in",u,v)] if u or v else [("total",0,0)]
            for basis,x,y in charges:
                for i,(l,r) in enumerate(zip(zip(*a),zip(*b),strict=True),1):
                    out.append(dict(**ident,clock=basis,horizon=i,target_preparation_ms=x,
                                    rival_preparation_ms=y,
                                    **check_pair([t+x for t in l],[t+y for t in r])))
            if panel=="fixed":
                out.append(dict(**ident,clock="reuse",horizon=0,**check_pair(ledger.later(a),ledger.later(b))))
            if key in PLANS and rival in (*PLANS,*spec.RAM):
                out.append(dict(**ident,clock="build",horizon=0,**check_pair(
                    [r["build_ms"] for r in target],[r["build_ms"] for r in other])))
    return out


def score():
    meta,outer=rec.extra("round-admin")
    raw=outer["results"]
    origin=verify_inputs(meta,raw)
    builds=conversions(raw["builds"],origin)
    groups=defaultdict(list)
    failures={}
    for (key,slot),r in zip(schedule(),raw["trials"],strict=True):
        fields=("workload","cpus","rep","order","engine","stage","planned","boundary")
        must(slot==tuple(r[k] for k in fields),"Admin schedule mismatch")
        reason=validate(meta,*key,r)
        if reason:
            failures.setdefault(key,dict(rep=r["rep"],reason=reason))
        groups[key].append(r)
    cells=[]
    clocks={}
    fees={}
    files=set()
    for key,batch in groups.items():
        panel,cpu,method=key
        rows=batch[1:]
        valid=key not in failures
        cell=dict(panel=panel,case=CASE,cpus=cpu,engine=label(method),eligible=valid,run=meta["run"],
                  n=len(rows) if valid else 0,statuses=dict(Counter(r["status"] for r in batch)),
                  first_failure=failures.get(key))
        clocks[key]=rows if valid else None
        if valid:
            saved="rc-skv" if method.startswith("rc-") else "auto"
            fee=builds[cpu,saved]["ms"] if method in PREPARED else 0
            fees[key]=fee
            times=[audit.clock(r,panel) for r in rows]
            medians=[median(t) for t in zip(*times,strict=True)]
            cell.update(ms=medians[-1],medians_ms=medians,conversion_ms=fee,paid_ms=medians[-1]+fee,
                        max_scaled=max(r["check"]["max_scaled"] for r in batch),
                        **{k:audit.median_or_peak(rows,k) for k in (*audit.COSTS,*audit.EXTRA,*audit.METER)})
            if panel=="fixed":
                cell["later_ms"]=median(ledger.later(times))
            if method=="native-disk":
                files.update(r["file_sha256"] for r in batch)
                cell["file_sha256"]=rows[0]["file_sha256"]
        cells.append(cell)
    must(len(raw["trials"])==1060 and len(cells)==62 and len(builds)==4,"Incomplete Rwanda panel")
    comparisons=paired(clocks,fees,meta["run"])
    return dict(cells=cells,comparisons=comparisons,builds=list(builds.values()),files=sorted(files),
                slots=len(raw["trials"]),build_slots=len(raw["builds"]),run=meta["run"])


if __name__=="__main__":
    data=score()
    print(data["slots"],"slots",len(data["files"]),"unique disk hashes")
    for r in data["cells"]:
        print(r["panel"],r["cpus"],r["engine"],r.get("ms",r["first_failure"]))
