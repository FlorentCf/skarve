"""Validate and combine evidence without combining clocks, machines or definitions."""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import shlex
import subprocess

from agreement import ROOT
import belgium
from candidate import PRODUCTS, verify
from costs import envelopes
from discrete import analyze_discrete
import discrete_results
from evidence import analyze, must, read_json
from inference import PLAN, triggered
import replications
from reproduce import CANDIDATE, SERIES, raw_path

DATA = ROOT/"data"
ACTIONS = DATA/"actions"
HOST = "INTEL(R) XEON(R) PLATINUM 8573C"
LOCAL_LIBRARY = "d8de18e98fac61f46fed297b24bec0865d6f688f94395eda986e1518d5e11acd"
INPUTS = read_json(DATA/"definitions/planar.json")
DISCRETE = read_json(DATA/"definitions/discrete.json")
EXTRA_COSTS = {
    "rectangles":("integral","build-sat"), "planar":("integral","build-prefix"),
    "carve":("rsi","build-rsi"), "carve-interactive":("rsi","build-rsi"),
    "sql":("database","build-sql-"+CANDIDATE[:7]), "operators":("operators","build-operators"),
    "cog":("cog","build-cog"),
    "tiles":("cog","build-tiles"),
}


def key(row):
    return row["case"], row["cpus"], row["target"], row["rival"]


def resolve(primary, repeat):
    """The only function that decides which stage may support a claim."""
    p = {key(r):r for r in primary["pairs"]}
    must(primary["commit"]==CANDIDATE and len(p)==len(primary["pairs"])==PLAN["family_size"]
         and all(r["stage"]=="primary" for r in p.values()), "Missing or duplicate primary slots")
    expected = {k for k in p if triggered(p[k])}
    selected = {k[0] for k in expected}
    must(set(primary["confirmation"])==selected, "Trigger mismatch")
    r = {}
    if selected:
        must(repeat and repeat["commit"]==primary["commit"],"Missing matched confirmation")
        r = {key(row):row for row in repeat["pairs"]}
        must(len(r)==len(repeat["pairs"]) and set(r)=={k for k in p if k[0] in selected and k[1]==4}
             and all(row["stage"]=="confirmation" for row in r.values()),"Incomplete confirmation roster")
    else:
        must(not repeat,"Unexpected second stage")

    decisions = []
    established = {"win","loss","equivalent"}
    for k, first in p.items():
        second = r.get(k)
        active = k in expected and second["verdict"]!="excluded"
        conflict = bool(second and first["verdict"] in established and second["verdict"] in established
                        and first["verdict"]!=second["verdict"])
        item = dict(second if active else first)
        item.update(triggered=k in expected, first_verdict=first["verdict"], conflict=conflict,
                    repeat_verdict=second["verdict"] if second else None)
        if second:
            second.update(triggered=k in expected,conflict=conflict)
        first.update(triggered=k in expected,conflict=conflict)
        decisions.append(item)
    return decisions


def claims(decisions):
    """A win over all eligible external settings requires every one to have a supported win."""
    for name in PLAN["workloads"]:
        for cpu in PLAN["cpu_budgets"]:
            for target in PLAN["targets"]:
                tests = [d for d in decisions if d["case"]==name and d["cpus"]==cpu and
                         d["target"]==target and d["rival"] in PLAN["comparators"]]
                must(len(tests)==len(PLAN["comparators"])==len({d["rival"] for d in tests}),
                     "Wrong count of external configurations")
                active = [d for d in tests if d["verdict"]!="excluded"]
                yield dict(case=name,cpus=cpu,target=target,all_eligible=bool(active) and
                           all(d["verdict"]=="win" and not d["conflict"] for d in active),
                           eligible=len(active),excluded=[d["rival"] for d in tests if d not in active],
                           losses=[d["rival"] for d in tests if d["verdict"]=="loss"],
                           counts=dict(Counter(d["verdict"] for d in tests)))


def flag(step, name):
    args = shlex.split(step)
    key = "--"+name
    if key not in args:
        return None
    pos = args.index(key)+1
    end = next((i for i in range(pos,len(args)) if args[i].startswith("--")),len(args))
    return args[pos:end]


def validate_launch(tag, meta, candidate=CANDIDATE):
    step = SERIES[tag]["steps"][-1]
    if tag not in ("center","touch","hybrid","spark-center","spark-touch"):
        must(meta["commit"]==candidate, f"Candidate changed for {tag}")
        must(meta["library_sha256"]==LOCAL_LIBRARY, f"Different candidate build for {tag}")
    must(meta["cpu_ids"]==[0,1,2,3,4], f"Host CPU allocation changed for {tag}")
    if meta.get("cpu_model"):
        must(meta["cpu_model"]==HOST,f"Host CPU changed for {tag}")
    binaries = {"binary":"skarve","library":"libraster_engine.so","exact":"exactextract","gdal":"gdal",
                "meter":"cli_meter600" if tag=="million" else "cli_meter","grid":"geos_grid.so",
                "coverage":"coverage_trials.so","sabre":"sabre-server","saga":"saga_cmd",
                "rank_grid":"geos_percentiles.so",
                "terra_current":"r-current/terra/libs/terra.so","controlledburn":"r-extra/controlledburn/libs/controlledburn.so",
                "gridburn":"r-grid/gridburn/libs/gridburn.so","libgeos":"r-grid/libgeos/libs/libgeos.so",
                "exactextractr_dev":"r-exact-dev/exactextractr/libs/exactextractr.so"}
    for k, product in binaries.items():
        if k+"_sha256" in meta:
            must(meta[k+"_sha256"]==PRODUCTS["local_artifacts"][product],f"Different {product} for {tag}")
    if tag in ("native-cli","features-cli","million"):
        must(all(k+"_sha256" in meta for k in ("binary","library","exact","gdal","meter")),
             f"Missing command binary or meter receipt for {tag}")
    for field in ("cases","engines","cpus","stage","boundary","memory_mib","rtt_ms","cache_mib","reuse_index","rule","layout"):
        requested = flag(step,field.replace("_","-"))
        if requested is None:
            continue
        if field in ("cpus","memory_mib","rtt_ms","cache_mib","reuse_index"):
            requested = list(map(int,requested))
        value = requested if field in ("cases","engines","cpus") else requested[0]
        must(meta[field]==value,f"Recorded {field} do not match {tag} command")
    if meta.get("category")=="many-zones":
        return
    if meta.get("category")=="sessions":
        must(meta["design"]==tag and "grid_sha256" in meta,"Mismatched session study")
    if tag in ("decoded","decoded-r","decoded-five"):
        from decoded import verify as verify_arrays
        verify_arrays(meta)
        must(meta["roster"]==tag and all(k+"_sha256" in meta for k in ("coverage","terra_current")),
             "Wrong array roster or missing binary")
        return
    if tag=="higher":
        from higher import verify as verify_stats
        verify_stats(meta)
        return
    if tag=="percentiles":
        from percentiles import verify as verify_percentiles
        verify_percentiles(meta)
        must(all(k+"_sha256" in meta for k in ("rank_grid","terra_current")),
             "Missing GEOS or terra binary")
        return
    if tag in ("bundle","arrivals"):
        from changing import verify as verify_grid
        verify_grid(meta)
        original = read_json(DATA/"measured/operators/host.json")["operators"]
        must(all(meta["operators"][k]==original[k] for k in ("geohalo","extractrs")),
             "Grid trial changed installed operators")
        return
    if tag=="native-cli":
        from native_commands import CASES_SUM, ROSTER
        must(meta["engines"]==ROSTER and meta["cases"]==CASES_SUM and meta["cpus"]==[1,4]
             and meta["boundary"]=="cli", "Unexpected native CLI design")
    if tag=="features-cli":
        from native_commands import CASES_SUM, GEOMETRY_ROSTER, TERRIO_DIGEST
        must(meta["engines"]==GEOMETRY_ROSTER and meta["cases"]==CASES_SUM and meta["cpus"]==[1,4]
             and meta["terrio_sha256"]==TERRIO_DIGEST and meta["boundary"]=="cli-geojson",
             "Unexpected GeoJSON design")
    for case in meta["cases"]:
        expected = (DISCRETE[meta["rule"]][case] if "rule" in meta else INPUTS[case]["sha256"])
        must(meta["reference"][case]==expected, f"Different answer key on {tag} / {case}")


def local(tag, folder, builds):
    meta = read_json(folder/"host.json")
    validate_launch(tag,meta)
    if meta.get("category")=="discrete":
        cost_input = {"center":"build-labels", "spark-center":"build-flat"}.get(tag)
        report = analyze_discrete(folder,meta,builds/cost_input if cost_input else None)
    else:
        costs = {}
        if tag in EXTRA_COSTS:
            key, name = EXTRA_COSTS[tag]
            costs[key] = builds/name
        if "skarve-skv" in meta["engines"] and tag not in ("scale-cpu","million"):
            costs["build"] = builds/("build-"+("owned-" if tag=="owned" else "")+CANDIDATE[:7])
        if tag in ("tiles","owned"):
            from evidence import cog_builds
            from retile import SETTINGS
            must(meta.get("owned_cog",False)==(tag=="owned"),"Different treatment of conversion")
            cog_builds(builds/"build-tiles",meta,settings=SETTINGS)
        report = analyze(folder,**costs)
        if tag=="owned":
            report["owned_cog"] = True
            sizes = {(c["case"],c["cpus"]):c["original"] for c in report["costs"]}
            for c in report["cells"]:
                c.update(raster=c["raster"].replace(".tif","-cog.tif"),
                         source_bytes=sizes[c["case"],c["cpus"]],source_files=1)
    if tag=="higher":
        from higher import verify as verify_stats
        prep = dict(ms=verify_stats(meta),bytes=meta["weights"][0]["file"]["bytes"])
        report["weight_preparation"] = prep
        for c in report["cells"]:
            if c["profile"]=="weighted":
                c.update(conversion_ms=prep["ms"],weight_bytes=prep["bytes"])
    if "layout" in meta:
        from zarr_store import preparation
        setup = preparation(builds/"build-zarr",meta)
        report["common_conversion"] = setup
        for c in report["cells"]:
            c.update(raster="pop-"+meta["layout"]+".zarr",conversion_ms=setup["ms"],
                     source_bytes=setup["bytes"],source_files=setup["files"])
    report.update(study=tag, title=SERIES[tag]["label"], driver=SERIES[tag]["driver"], machine=HOST,
                  source="data/measured/"+folder.name, location="Local")
    return report


def local_series(partial):
    expected = {raw_path(step) for spec in SERIES.values() for step in spec["steps"]}
    present = {(area,p.name) for area in ("build","measured") for p in (DATA/area).glob("*") if p.is_dir()}
    must(present <= expected, f"Unclaimed raw series {present-expected}")
    if not partial:
        must(present==expected, f"Missing publications {expected-present}")
    available,missing = [],[]
    for tag,spec in SERIES.items():
        area,name = raw_path(spec["steps"][-1])
        if (area,name) not in present:
            missing.append(tag)
        elif area=="measured":
            available.append(local(tag,DATA/area/name,DATA/"build"))
    return available,missing


def driver_path(key):
    if key in ("range_proxy.py","../sota/range_proxy.py"):
        return "benchmarks/sota/range_proxy.py"
    must(not Path(key).is_absolute() and ".." not in Path(key).parts,"Invalid recorded script path")
    return "benchmarks/competitive/"+key


def check_drivers():
    """Optional Git-only check for the original driver referenced by each receipt."""
    import hashlib
    for rev,files in read_json(DATA/"definitions/public_drivers.json").items():
        for key,digest in files.items():
            raw=subprocess.check_output(["git","show",rev+":"+driver_path(key)],cwd=ROOT)
            must(hashlib.sha256(raw).hexdigest()==digest,f"Public program changed at {rev} · {key}")
    identity = read_json(DATA/"definitions/candidate.json")
    for key,value in verify().items():
        if key!="archive_compared":
            must(identity[key]==value,f"Unexpected candidate identity in {key}")
    must(identity["archive_compared"] is True and
         all(identity[key]==PRODUCTS["local_artifacts"][key] for key in ("libraster_engine.so","skarve")),
         "Original build receipt disagrees with product manifest")
    for tag, spec in SERIES.items():
        for step in spec["steps"]:
            area,name = raw_path(step)
            path = DATA/area/name/"host.json"
            if not path.exists():
                continue
            meta = read_json(path)
            identities = dict(meta.get("scripts",{}))
            if meta.get("program"):
                identities[step.split()[0]] = meta["program"]
            for key, digest in identities.items():
                target = driver_path(key)
                raw = subprocess.check_output(["git","show",spec["driver"]+":"+target],cwd=ROOT)
                must(hashlib.sha256(raw).hexdigest()==digest,f"Unexpected code for {tag}: {key}")

def remote_series(partial):
    def path(run):
        return ACTIONS/f"{run}.json"

    batches = [
        ("replica", "Additional hardware", 51993118822, replications.WORKLOADS),
        ("remaining", "Additional hardware", 52008148022, replications.REMAINING),
        ("full", "Full public replication", 52031812548, replications.FULL),
        ("retiled", "Lossless COG conversion on other hosts", 52043839884, replications.TILES),
        ("recipes", "Additional sum algorithms", 52012449064, replications.RECIPES),
        ("native", "Native command replicas", 52014720814, replications.NATIVE),
        ("features", "Native GeoJSON replications", 52029033465, replications.NATIVE),
        ("population", "Brussels population replications", 52024124830, replications.POPULATION),
        ("layouts", "Matched Belgian SKV layouts", 52026462211, None),
        ("sql-first", "DuckDB Raster first attempt", 51999710132, None),
        ("sql-touch", "DuckDB Raster and SedonaDB", 52001941664, None),
        ("julia", "Julia and SedonaDB", 52003425224, None),
        ("belgium", "Established suite", 51988753607, None),
    ]
    available,missing = [], []
    for tag,title,run,cases in batches:
        if partial and not path(run).exists():
            missing.append(tag)
            continue
        receipt = read_json(path(run))
        must(receipt["id"]==run and receipt["conclusion"]=="success",f"Incomplete run {run}")
        if tag=="recipes":
            reports = replications.replay(path(run),path(52014716099),CANDIDATE)
        elif tag=="belgium":
            reports = belgium.load(path(51997843431),run,CANDIDATE)
        elif tag=="layouts":
            from layout_review import load as read_layouts
            reports = read_layouts(path(run),CANDIDATE)
        elif tag=="features":
            reports = replications.load(path(run),CANDIDATE,cases,geojson=True)
        elif cases:
            reports = replications.load(path(run),CANDIDATE,cases)
        else:
            reports = discrete_results.load(path(run))
        for report in reports:
            if tag=="belgium":
                report["review"]=read_json(path(51997843431))["html_url"]
            report.update(study=tag,title=title,location="GitHub",driver=receipt["head_sha"],run=run)
            available.append(report)
    return available,missing


def check_consistency(reports):
    must(len(set(a["name"] for a in reports))==len(reports),"Duplicate series")
    for a in reports:
        must(a["commit"] in (CANDIDATE,None),"Unexpected candidate")
        cells = {(c["case"],c["cpus"],c["engine"]):c for c in a["cells"]}
        must(len(cells)==len(a["cells"]),"Duplicate trial summary")
        for r in a["cells"]+a["pairs"]+a["costs"]:
            must(r["series"]==a["name"],"Cross-run result")
        for p in a["pairs"]:
            first, second = [cells[p["case"], p["cpus"], p[name]] for name in ("target","rival")]
            if p["n"]:
                must(first["eligible"] and second["eligible"] and first["semantics"]==second["semantics"]
                     and first["boundary"]==second["boundary"]==p["boundary"]
                     and first["planned"]==second["planned"]==p["n"],"Mixed or invalid pair")
            else:
                must(p["verdict"]=="excluded","Missing pair has a decision")
        for b in a["costs"]:
            for name in ("target","alternative"):
                c = cells[b["case"],b["cpus"],b[name]]
                must(c["eligible"] and c["index"]==(name=="target")
                     and c["ms"]==b["indexed_ms" if c["index"] else "direct_ms"],
                     "Ineligible index comparison")


def gather(partial=False):
    local_runs, missing = local_series(partial)
    remote, other = remote_series(partial)
    series = local_runs + remote
    check_consistency(series)
    for report in series:
        report["all_in"] = list(envelopes(report))
    lookup = {a["study"]:a for a in local_runs}
    primary = lookup.get("primary")
    decisions = []
    if primary and ("confirm" in lookup or not primary["confirmation"]):
        decisions = resolve(primary,lookup.get("confirm"))
    elif not partial:
        raise ValueError("No complete primary decision")
    return dict(candidate=CANDIDATE, series=series, decisions=decisions,
                claims=list(claims(decisions)) if decisions else [],pending=missing+other)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--check-git",action="store_true",help="Check archived local source hashes")
    p.add_argument("--partial",action="store_true",help="Development check of available data")
    p.add_argument("--out",type=Path)
    args = p.parse_args()
    if args.check_git:
        check_drivers()
    data = gather(args.partial)
    print("cells",sum(len(s["cells"]) for s in data["series"]))
    print("decision counts",dict(Counter(r["verdict"] for r in data["decisions"])))
    print("pending",data["pending"])
    if args.out:
        must(not args.partial,"Partial data cannot be a final report")
        args.out.write_text(json.dumps(data,ensure_ascii=False,allow_nan=False,indent=2)+"\n")
