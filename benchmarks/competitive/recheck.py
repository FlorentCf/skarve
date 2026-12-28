"""Assemble the replacement study in isolation from the original RC and preliminary clocks."""
from __future__ import annotations

import argparse
from collections import Counter
import csv
import hashlib
import json
from pathlib import Path
import subprocess

from agreement import ROOT
from costs import envelopes
from evidence import must, read_json
from freeze import RECHECK, frozen
from public_ledger import validate
from public_review import DIAGNOSTICS
from reproduce import SERIES, raw_path, CANDIDATE
import public_calls
import replications
import study

WORKERS={
    "family":"compile primary confirm",
    "temporal":"compile temporal",
    "http":"compile "+study.PUBLIC_STUDIES["http"],
    "zarr":"zarr-v2 zarr-v3 zarr-shard zarr-http-v2 zarr-http-v3 zarr-http-shard zarr-default-shard",
    "tiles":"compile "+study.PUBLIC_STUDIES["tiles"],
    "commands":"compile "+study.PUBLIC_STUDIES["commands"],
    "sessions":"sessions",
    "formats":study.PUBLIC_STUDIES["formats"],
    **{k:"compile "+study.PUBLIC_STUDIES[k] for k in (
        "metrics","geometry","defaults","methods",
        # Additional specialist comparisons, outside the registered family.
        "changing","coverage","decoded","operators")},
}
PANELS={
    "layouts":("Fixed twenty-band SKV recipes",None),
    "full":("Full public replication",replications.FULL),
    "live":("Live S3 with extra readers",None),
    "population":("Brussels population replications",replications.POPULATION),
    "native":("Native command replicas",replications.NATIVE),
    "transfer":("Three additional national WorldPop grids",replications.TRANSFER),
    "strips":("WorldPop strips and paid tile conversion",replications.TRANSFER),
    "scale":("Large native batches on public runners",None),
    "fixed":("Fixed zones and grids on other hosts",replications.FIXED),
    "rust":("Rust coverage versions and R binding",replications.RUST),
}


def driver_files(tag,step,host):
    entries=dict(host.get("scripts",{}))
    if host.get("program"):
        entries[step.split()[0]]=host["program"]
    for name,digest in entries.items():
        ref=SERIES[tag]["driver"]+":"+study.driver_path(name)
        raw=subprocess.check_output(["git","show",ref],cwd=ROOT)
        must(hashlib.sha256(raw).hexdigest()==digest,f"Unexpected code for {tag}: {name}")


def inputs(folder,group,candidate,*,compare_git=False):
    meta=validate(folder,candidate)
    tags=WORKERS[group].split()
    must(meta["study"]==group and meta["series"]==tags,"Wrong public study roster")
    results=[]
    for tag in tags:
        paths=[]
        for step in SERIES[tag]["steps"]:
            area,name=raw_path(step,candidate[:7])
            trail=folder/area/name
            if tag=="confirm" and not trail.exists():
                must(results and results[0]["study"]=="primary" and not results[0]["confirmation"],
                     "Missing confirmation")
                continue
            host=read_json(trail/"host.json")
            if compare_git:
                driver_files(tag,step,host)
            if area=="measured":
                paths.append(trail)
        if tag=="page-cache":
            from page_cache import paired_trials
            list(paired_trials(*paths))
        for path in paths:
            results.append(study.local(tag,path,folder/"build",candidate=candidate,public=meta))
    return results


def panel(tag,source,review,candidate):
    def path(number):
        must(type(number) is int and number>0,"Unexpected run number")
        return study.ACTIONS/f"{number}.json"

    def run(number):
        obj=read_json(path(number))
        must(obj["id"]==number and obj["conclusion"]=="success"
             and obj["head_branch"]=="codex/competitive-evaluation"
             and obj["path"]==".github/workflows/benchmark-sota.yml"
             and all(j["conclusion"]=="success" for j in obj["jobs"]),"Wrong public workflow")
        return obj

    record=run(source)
    title,cases=PANELS[tag]
    if tag=="layouts":
        from layout_review import load
        reports=load(path(source),candidate)
    elif tag=="live":
        from live_review import load
        reports=load(path(source),candidate)
    elif tag=="scale":
        from public_scale import load
        reports=load(path(source),candidate)
    elif tag in ("transfer","strips"):
        import transfer
        lock_id=read_json(study.RELEASE/"runs.json")["transfer_lock"]
        lock=path(lock_id)
        prior=read_json(lock)
        must(prior["id"]==lock_id and prior["updated_at"]<record["created_at"] and
             transfer.LOCK.read_bytes()==transfer.encode(transfer.freeze(lock)),
             "Original national population inputs required")
        reports=replications.load(path(source),candidate,cases,strips=tag=="strips")
    else:
        reports=replications.load(path(source),candidate,cases)
    must(len(reports)==2 and len({r["name"] for r in reports})==2 and
         all(r["commit"]==candidate for r in reports),"Expected both independent jobs")
    if tag not in ("live","scale"):
        audit=run(review)
        must(audit["created_at"]>=record["updated_at"],"Misordered readback")
        public_calls.enrich(record,audit,reports)
        must(all("environment" in r and ("r" in r["environment"]["packages"])==(tag in ("full","rust"))
                 for r in reports),"Missing public environment")
    else:
        must(review is None,"Live and scale records use the original jobs")
    for report in reports:
        report.update(study=tag,title=title,location="GitHub",driver=record["head_sha"],run=source)
    return reports


def register(tag,source,review=None):
    candidate=frozen()
    panel(tag,source,review,candidate)
    record=dict(candidate=candidate,study=tag,source=source,review=review)
    path=RECHECK/"panels"/(tag+".json")
    path.parent.mkdir(exist_ok=True)
    with path.open("x") as stream:
        print(json.dumps(record,sort_keys=True,indent=2),file=stream)


def diagnostics(group,folder,candidate):
    if group=="probes":
        import probe_review as reader
    elif group=="challenge":
        import challenge_review as reader
    elif group=="effects":
        import effects_review as reader
    elif group=="reopens":
        import reopens_review as reader
    elif group=="footprint":
        import batch_review as reader
    elif group=="imports":
        import import_review as reader
    elif group=="affine":
        import affine_review as reader
    elif group=="bands":
        import band_review as reader
    elif group=="partitions":
        import partition_review as reader
    elif group=="prefixes":
        import strip_review as reader
    elif group=="versions":
        import version_pairs as reader
    else:
        raise ValueError(group)
    return reader.analyze(folder,candidate)


def earliest_start(record):
    """A later edit can name an object that was absent from the original message."""
    handoff=record["handoff"]
    stamps=[handoff["created_at"],handoff["updated_at"]]
    for run in record["workflows"]:
        stamps.append(run["updated_at"])
        stamps.extend(j["completed_at"] for j in run["jobs"] if j["conclusion"]=="success")
    from datetime import datetime
    for stamp in stamps:
        must(datetime.strptime(stamp,"%Y-%m-%dT%H:%M:%SZ").strftime("%Y-%m-%dT%H:%M:%SZ")==stamp,
             "Unexpected CI timestamp")
    return max(stamps)


def gather(*,partial=False,compare_git=False):
    candidate=frozen(compare_git=compare_git)
    series=[]
    pending=[]
    results={}
    runs=set()
    public=RECHECK/"public"
    start=earliest_start(read_json(RECHECK/"freeze.json"))
    known=set(WORKERS)|set(DIAGNOSTICS)
    must({p.name for p in public.glob("*")}<=known and
         {p.stem for p in (RECHECK/"panels").glob("*.json")}<=PANELS.keys(),"Unclaimed study")
    for group in (*WORKERS,*DIAGNOSTICS):
        folder=public/group
        if not folder.exists():
            pending.append(group)
            continue
        source=read_json(folder/"source.json")
        must(source["created_at"]>=start and source["id"] not in runs,"Reused or premature measurement")
        runs.add(source["id"])
        if group in DIAGNOSTICS:
            results[group]=diagnostics(group,folder,candidate)
        else:
            series.extend(inputs(folder,group,candidate,compare_git=compare_git))
    for tag in PANELS:
        path=RECHECK/"panels"/(tag+".json")
        if not path.exists():
            pending.append(tag)
            continue
        meta=read_json(path)
        run=meta["source"]
        must(meta["candidate"]==candidate and meta["study"]==tag and run not in runs,"Mixed panel")
        series.extend(panel(tag,run,meta["review"],candidate))
        must(read_json(study.ACTIONS/f"{run}.json")["created_at"]>=start,"Premature replication")
        runs.add(run)
    must(partial or not pending,f"Incomplete replacement evaluation: {pending}")
    study.check_consistency(series,candidate=candidate)
    for s in series:
        s["all_in"]=list(envelopes(s))
    lookup={s["study"]:s for s in series}
    decisions=[]
    if "primary" in lookup:
        decisions=study.resolve(lookup["primary"],lookup.get("confirm"),candidate=candidate)
    return dict(candidate=candidate,series=series,pending=pending,decisions=decisions,
                claims=list(study.claims(decisions)) if decisions else [],recheck=True,diagnostics=results)


def original():
    def read(tag):
        step=SERIES[tag]["steps"][-1]
        area,name=raw_path(step,CANDIDATE[:7])
        return study.local(tag,study.RELEASE/area/name,study.RELEASE/"build")
    base=read("primary")
    return study.resolve(base,read("confirm") if base["confirmation"] else None)


def contrast(data):
    import revisions
    must(data["recheck"] and data["candidate"]==frozen(),"Wrong revision or dataset")
    return list(revisions.contrast(original(),data["decisions"],CANDIDATE,data["candidate"],
                                   "original","replacement"))


def scope(data):
    """Make every earlier study visible, including those outside the replacement scope."""
    from method_index import counted
    from reporting import table
    with (ROOT/"data/export/status.csv").open(newline="") as stream:
        before=Counter(r["study"] for r in csv.DictReader(stream))
    after=Counter(r["study"] for r in counted(data))
    must(before and after and data.get("recheck"),"Missing study roster")
    yield "## Which comparisons still describe the earlier build?"
    yield ("This inventory counts scheduled settings in each study, including exclusions and repeats "
           "on different hosts. A zero in the new column means no new observation in this study. "
           "The initial observations remain visible in the [original inventory](METHODS.md). "
           "The list covers timed series. See [separate checks](tables/RECHECK_VALIDATION.md) "
           "and [selected bands](tables/RECHECK_BANDS.md) for additional diagnostics. "
           "Equal counts do not guarantee the same host, eligibility, or performance. "
           "Confirmation counts depend on the trigger for each build. "
           "No time from one object is paired with a time from the other in the competitive results.")
    def key(tag):
        return (bool(after[tag]),tag)
    yield table(["Study","Initial settings","New settings","Scope"],
                ([tag,before[tag],after[tag],"Initial only" if not after[tag] else
                  "New only" if not before[tag] else "Both"]
                 for tag in sorted(before.keys()|after.keys(),key=key)))


def render(data):
    """Same tables and pairing logic. Keep links and file names specific to this revision."""
    from export_study import html
    import band_review
    import public_index
    import reporting
    import sprint_targets
    import verification
    import version_report
    from paired_clocks import compare
    from session_review import recorded_prefixes
    from tradeoffs import external
    must(data.get("recheck") and not data["pending"],"Incomplete replacement tables")
    tables={"PRIMARY":reporting.registered(data),
            "VERSIONS":version_report.comparison(data),
            "BANDS":band_review.section(data),
            "WORKERS":public_index.section(public_index.workers(data)),
            "SESSIONS":reporting.session_table([r for r in recorded_prefixes(data) if r["calls"]==r["horizon"]]),
            "CLOCKS":reporting.clock_table(compare(data)[1])}
    assigned={"primary","confirm"}
    for k,(title,tags) in reporting.SECTIONS.items():
        reports=[s for t in tags for s in data["series"] if s["study"]==t]
        if reports:
            tables[k]=reporting.section(title,reports)
            assigned.update(s["study"] for s in reports)
    must({s["study"] for s in data["series"]}<=assigned,"Missing replacement tables")
    result={"tables/RECHECK_"+key+".md":reporting.page(value) for key,value in tables.items()}
    result["RECHECK_LOSSES.md"]=reporting.page(reporting.losses(data,list(external(data))))
    result["RECHECK_METHODS.md"]=reporting.page([*reporting.methods(data),*scope(data)])
    for name,value in result.items():
        body=value.replace("COMPETITIVE_RESULTS.md","RECHECK.md").replace(
            "data/export/","data/recheck/export/").replace("(tables/CLOCKS.md)","(tables/RECHECK_CLOCKS.md)")
        body=body.replace("](SESSIONS.md)","](RECHECK_SESSIONS.md)").replace(
            "](ACCESS.md)","](RECHECK_ACCESS.md)").replace("](dashboard.html)","](recheck.html)")
        title,sep,rest=body.partition("\n")
        result[name]=title+" · `"+data["candidate"][:7]+"`"+sep+rest
    result["tables/RECHECK_VALIDATION.md"]=verification.output(
        verification.load(data),verification.load({"candidate":CANDIDATE}))
    result["recheck.html"]=html(data).replace("files are in data/export.","files are in data/recheck/export.")
    result.update(sprint_targets.render(data))
    return result


def publish(data):
    from export_study import write_exports
    from audit_decisions import recalculate, verify
    must(not data["pending"] and data["candidate"]==frozen(),"Unverified replacement publication")
    out=RECHECK/"export"
    write_exports(data,out)
    verify(recalculate(data["candidate"]),out/"decisions.csv")
    for name,body in render(data).items():
        path=ROOT/name
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(body,encoding="utf-8")


if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--partial",action="store_true")
    p.add_argument("--check-git",action="store_true")
    p.add_argument("--write",action="store_true")
    p.add_argument("--panel",choices=list(PANELS))
    p.add_argument("--source",type=int)
    p.add_argument("--review",type=int)
    args=p.parse_args()
    if args.panel:
        register(args.panel,args.source,args.review)
    else:
        data=gather(partial=args.partial,compare_git=args.check_git or args.write)
        if args.write:
            publish(data)
        print(data["candidate"],len(data["series"]),"series")
        print(Counter(d["verdict"] for d in data["decisions"]))
        print("Pending",data["pending"])
