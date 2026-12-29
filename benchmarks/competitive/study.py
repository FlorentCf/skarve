"""Validate and combine evidence without combining clocks, machines or definitions."""
from __future__ import annotations

import argparse
from collections import Counter
import hashlib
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
import public_calls
import replications
from reproduce import CANDIDATE, PRELIMINARY, SERIES, raw_path

DATA = ROOT/"data"
ACTIONS = DATA/"actions"
RELEASE = DATA/"rc"
# Same archived reader scripts and trial schedules. Later stages have their own
# fresh public machines. Each price must use only that worker's builds.
PUBLIC_STUDIES = {
    "http":"http-0 http-tuned-0 http-20 http-tuned-20",
    "formats":"repeat-tiles repeat-owned",
    "commands":"native-cli features-cli page-cache",
    "defaults":"defaults default-geo default-satellite prepared cold scale-cpu imports-warm imports-cold pip-readers more-r more-r-five",
    "methods":"resident interactive service environment stress rss sampling rectangles",
    "tiles":"tiles owned nested",
    "metrics":"higher percentiles",
    "decoded":"decoded decoded-five decoded-r",
    "changing":"bundle arrivals zonal-bundle zonal-arrivals",
    "geometry":"planar response carve carve-interactive",
    "coverage":"sparse",
    "operators":"operators",
    "dev":"dev",
    "sql":"sql",
    "saga":"saga-radius saga-batches",
    "geotrellis":"geotrellis",
    "cog":"cog",
    "temporal":"temporal",
}
RUNNERS = {tag:k for k,v in PUBLIC_STUDIES.items() for tag in v.split()}
# These cases compare implementations of discrete rules. No Skarve code ran.
INDEPENDENT = {"center","touch","hybrid","spark-center","spark-touch","labels"}
HOST = "INTEL(R) XEON(R) PLATINUM 8573C"
LOCAL_LIBRARY = PRODUCTS[CANDIDATE]["local_artifacts"]["libraster_engine.so"]
INPUTS = read_json(DATA/"definitions/planar.json")
DISCRETE = read_json(DATA/"definitions/discrete.json")
EXTRA_COSTS = {
    "rectangles":("integral","build-sat"), "planar":("integral","build-prefix"),
    "response":("integral","build-prefix"),
    "carve":("rsi","build-rsi"), "carve-interactive":("rsi","build-rsi"),
    "sql":("database","build-sql-{rev}"), "operators":("operators","build-operators"),
    "cog":("cog","build-cog"),
    "tiles":("cog","build-tiles"),
    "nested":("cog","build-tiles"),
}


def key(row):
    return row["case"], row["cpus"], row["target"], row["rival"]


def resolve(primary, repeat, *, candidate=CANDIDATE):
    """The only function that decides which stage may support a claim."""
    if candidate == "23155a0104652c80d4603c5bdca6d126e077a106":
        from round2 import handoff
        must(handoff.verify(read_json(handoff.PATH))==candidate, "Wrong second experiment")
    elif candidate == "d4207abdd091f4b67aad7f8b9edd692af6289c0a":
        from v06 import handoff
        must(handoff.verify(read_json(handoff.PATH))==candidate, "Wrong experiment")
    elif candidate not in PRODUCTS:
        from freeze import RECHECK, frozen
        must((RECHECK/"freeze.json").is_file() and candidate==frozen(),"Unverified replacement")
    p = {key(r):r for r in primary["pairs"]}
    must(primary["commit"]==candidate and len(p)==len(primary["pairs"])==PLAN["family_size"]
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


def validate_launch(tag, meta, candidate=CANDIDATE, *, public=None):
    step = SERIES[tag]["steps"][-1]
    artifacts = public["binaries"] if public else PRODUCTS[candidate]["local_artifacts"]
    if public:
        must(public["candidate"]==candidate and tag in public["series"] and
             public["programs"][tag]==SERIES[tag]["driver"],"Wrong public measurement or driver")
    if tag not in INDEPENDENT:
        must(meta["commit"]==candidate, f"Candidate changed for {tag}")
        must(meta["library_sha256"]==artifacts["libraster_engine.so"], f"Different candidate build for {tag}")
    else:
        must(meta.get("commit") is None and meta.get("library_sha256") is None,
             "Unexpected engine in the independent pixel rules")
    must(meta["cpu_ids"]==(public["cpu_ids"] if public else [0,1,2,3,4]), f"Host CPU allocation changed for {tag}")
    if meta.get("cpu_model"):
        must(meta["cpu_model"]==(public["cpu_model"] if public else HOST),f"Host CPU changed for {tag}")
    binaries = {"binary":"skarve","library":"libraster_engine.so","exact":"exactextract","gdal":"gdal",
                "meter":"cli_meter600" if tag=="million" else "cli_meter","grid":"geos_grid.so",
                "coverage":"coverage_trials.so","sabre":"sabre-server","saga":"saga_cmd",
                "rank_grid":"geos_percentiles.so",
                "terra_current":"r-current/terra/libs/terra.so","controlledburn":"r-extra/controlledburn/libs/controlledburn.so",
                "gridburn":"r-grid/gridburn/libs/gridburn.so","libgeos":"r-grid/libgeos/libs/libgeos.so",
                "exactextractr_dev":"r-exact-dev/exactextractr/libs/exactextractr.so"}
    if tag=="page-cache":
        binaries["meter"] = "page_meter"
    for k, product in binaries.items():
        if k+"_sha256" in meta:
            must(meta[k+"_sha256"]==artifacts[product],f"Different {product} for {tag}")
    if tag in ("native-cli","features-cli","million","page-cache"):
        must(all(k+"_sha256" in meta for k in ("binary","library","exact","gdal","meter")),
             f"Missing command binary or meter receipt for {tag}")
    for field in ("cases","engines","cpus","stage","boundary","memory_mib","rtt_ms","cache_mib","reuse_index","rule","layout"):
        requested = flag(step,field.replace("_","-"))
        if requested is None:
            continue
        if field in ("cpus","memory_mib","rtt_ms","cache_mib","reuse_index"):
            requested = list(map(int,requested))
        value = requested if field in ("cases","engines","cpus") else requested[0]
        if tag=="confirm" and field=="cases":
            # reproduce.restrict_confirmation retains an ordered subset.
            # resolve() independently requires the complete triggered roster.
            must(meta[field],"Empty confirmation")
            value=[name for name in value if name in meta[field]]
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
    if tag in ("bundle","arrivals","zonal-bundle","zonal-arrivals"):
        from changing import verify as verify_grid
        verify_grid(meta)
        must(("zonal" in meta)==tag.startswith("zonal-"),"Mismatched geometry plan comparison")
        original = read_json(DATA/"measured/operators/host.json")["operators"]
        must(all(meta["operators"][k]==original[k] for k in ("geohalo","extractrs")),
             "Grid trial changed installed operators")
        return
    if tag=="response":
        from response import verify as verify_response
        verify_response(meta)
    if tag=="batch-readers":
        from batch_readers import verify as verify_pool
        verify_pool(meta)
    if tag=="pip-readers":
        from pip_readers import verify as verify_pip
        verify_pip(meta)
    if tag=="page-cache":
        from page_cache import verify as verify_cache
        verify_cache(meta)
    if tag=="nested":
        from nested import verify as verify_nested
        verify_nested(meta)
        must(meta["reference"]=={"retail":INPUTS["retail"]["sha256"]},"Different retail reference")
        return
    if tag=="satellite":
        from satellite import verify as verify_satellite
        verify_satellite(meta)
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


def local(tag, folder, builds, *, candidate=CANDIDATE, public=None):
    meta = read_json(folder/"host.json")
    validate_launch(tag,meta,candidate,public=public)
    if meta.get("category")=="discrete":
        cost_input = {"center":"build-labels", "spark-center":"build-flat"}.get(tag)
        report = analyze_discrete(folder,meta,builds/cost_input if cost_input else None)
    else:
        costs = {}
        if tag in EXTRA_COSTS:
            key, name = EXTRA_COSTS[tag]
            costs[key] = builds/name.format(rev=candidate[:7])
        if "skarve-skv" in meta["engines"] and tag not in ("scale-cpu","million"):
            costs["build"] = builds/("build-"+("owned-" if tag=="owned" else "")+candidate[:7])
        if tag in ("tiles","owned","nested"):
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
    root = builds.parent if public else data_root(tag,candidate)
    report.update(study=tag, title=SERIES[tag]["label"], driver=SERIES[tag]["driver"], machine=HOST,
                  source=str(root.relative_to(ROOT)/"measured"/folder.name), location="Local")
    if public:
        must(folder==root/"measured"/folder.name and
             public["files"]["measured/"+folder.name]["tag"]==tag,
             "Publication not tied to the same worker as its builds")
        report.update(location="GitHub",machine=public["cpu_model"],run=public["run"],
                      workflow=public["driver"],worker_receipt=str((root/"receipt.json").relative_to(ROOT)))
        if tag=="temporal":
            report["title"]="Later replication on a fresh public runner"
    if tag=="page-cache":
        state = meta["input_cache"]
        report["title"] += f" · {state} file cache"
        for cell in report["cells"]:
            cell["cache"] = state
        for price in report["costs"]:
            price["cost_scope"] = f"separate local build, {state} input pages before each read"
    return report


def data_root(tag,candidate):
    must(candidate in PRODUCTS and tag in SERIES, "Unknown evaluation object or series")
    if candidate==CANDIDATE and tag in RUNNERS:
        return RELEASE/"public"/RUNNERS[tag]
    return DATA if candidate==PRELIMINARY or tag in INDEPENDENT else RELEASE


def local_series(partial,candidate):
    from public_ledger import validate as validate_public
    workers = {}
    expected = {(data_root(tag,candidate),*raw_path(step,candidate[:7]))
                for tag,spec in SERIES.items() for step in spec["steps"]}
    present = {(root,area,p.name) for root in {src for src,_,_ in expected}
               for area in ("build","measured") for p in (root/area).glob("*")
               if p.is_dir() and (root!=DATA or candidate==PRELIMINARY or (root,area,p.name) in expected)}
    if candidate==CANDIDATE:
        for key in set(RUNNERS.values()):
            folder=RELEASE/"public"/key
            if not folder.exists():
                continue
            receipt=validate_public(folder,candidate)
            members={tag for tag in RUNNERS if RUNNERS[tag]==key}
            must(receipt["study"]==key and set(receipt["series"])-{"compile"}==members,
                 "Changed public roster")
            workers[folder]=receipt
            if "compile" in receipt["series"]:
                expected.add((folder,"build","build-"+candidate[:7]))
    must(present <= expected, f"Unclaimed raw series {present-expected}")
    available,missing = [],[]
    for tag,spec in SERIES.items():
        root = data_root(tag,candidate)
        area,name = raw_path(spec["steps"][-1],candidate[:7])
        if (root,area,name) not in present:
            missing.append(tag)
        elif tag=="page-cache":
            from page_cache import paired_trials
            start = raw_path(spec["steps"][0],candidate[:7])[1]
            cold,warm = root/area/start,root/area/name
            list(paired_trials(cold,warm))
            for path in (cold,warm):
                available.append(local(tag,path,root/"build",candidate=candidate,public=workers.get(root)))
        elif area=="measured":
            available.append(local(tag,root/area/name,root/"build",candidate=candidate,public=workers.get(root)))
    if "confirm" in missing and any(q["study"]=="primary" and not q["confirmation"] for q in available):
        expected.remove((data_root("confirm",candidate),*raw_path(SERIES["confirm"]["steps"][-1],candidate[:7])))
        missing.remove("confirm")
    if not partial:
        must(present==expected, f"Missing publications {expected-present}")
    return available,missing


def driver_path(key):
    if key in ("range_proxy.py","../sota/range_proxy.py"):
        return "benchmarks/sota/range_proxy.py"
    must(not Path(key).is_absolute() and ".." not in Path(key).parts,"Invalid recorded script path")
    return "benchmarks/competitive/"+key


def check_drivers():
    """Optional Git-only check for the original driver referenced by each receipt."""
    from freeze import validate as validate_handoff
    from challenge_review import analyze as validate_challenge
    from effects_review import analyze as validate_effects
    from reopens_review import analyze as validate_reopens, BASE as reopen_dir
    from batch_review import analyze as validate_batch, BASE as footprint_dir
    from import_review import analyze as validate_imports, BASE as import_dir
    from affine_review import analyze as validate_affine, BASE as affine_dir
    from band_review import analyze as validate_bands
    from public_ledger import baseline
    validate_handoff(read_json(RELEASE/"freeze.json"),CANDIDATE,compare_git=True)
    baseline()
    validate_challenge()
    validate_effects()
    if reopen_dir.exists():
        validate_reopens()
    if footprint_dir.exists():
        validate_batch()
    if import_dir.exists():
        validate_imports()
    if affine_dir.exists():
        validate_affine()
    if (RELEASE/"public/bands").exists():
        validate_bands()
    if (RELEASE/"public/partitions").exists():
        from partition_review import analyze as validate_partitions
        validate_partitions()
    if (RELEASE/"public/prefixes").exists():
        from strip_review import analyze as validate_prefixes
        validate_prefixes()
    for rev,files in read_json(DATA/"definitions/public_drivers.json").items():
        for key,digest in files.items():
            raw=subprocess.check_output(["git","show",rev+":"+driver_path(key)],cwd=ROOT)
            must(hashlib.sha256(raw).hexdigest()==digest,f"Public program changed at {rev} · {key}")
    for candidate,filename in [(PRELIMINARY,"candidate.json"),(CANDIDATE,"release.json")]:
        identity = read_json(DATA/"definitions"/filename)
        for key,value in verify(revision=candidate).items():
            if key!="archive_compared":
                must(identity[key]==value,f"Unexpected candidate identity in {key}")
        must(identity["archive_compared"] is True and
             all(identity[key]==PRODUCTS[candidate]["local_artifacts"][key] for key in ("libraster_engine.so","skarve")),
             "Original build receipt disagrees with product manifest")
        check_local_drivers(candidate)


def check_local_drivers(candidate):
    for tag, spec in SERIES.items():
        for step in spec["steps"]:
            area,name = raw_path(step,candidate[:7])
            path = data_root(tag,candidate)/area/name/"host.json"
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

def remote_series(partial,candidate):
    def path(run):
        return ACTIONS/f"{run}.json"

    # Preserve the first run IDs and independently select the release jobs.
    # Do not backfill a missing experiment with the earlier build.
    early = candidate==PRELIMINARY
    independent = {"sql-first","sql-touch","julia"}
    jobs = read_json(RELEASE/"runs.json")
    counters = read_json(RELEASE/"counters.json")
    must(set(counters)==public_calls.STUDIES,"Different public per-call studies")
    must(jobs["candidate"]==CANDIDATE,"Unexpected public release ledger")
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
        ("terrain", "WorldCover and elevation with extra readers", 52046260027, replications.TERRAIN),
        ("transfer", "Three additional national WorldPop grids", None, replications.TRANSFER),
        ("strips", "WorldPop strips and paid tile conversion", None, replications.TRANSFER),
        ("fixed", "Fixed zones and grids on other hosts", None, replications.FIXED),
        ("rust", "Rust coverage versions and R binding", None, replications.RUST),
        ("live", "Live S3 with extra readers", None, None),
        ("sql-first", "DuckDB Raster first attempt", 51999710132, None),
        ("sql-touch", "DuckDB Raster and SedonaDB", 52001941664, None),
        ("julia", "Julia and SedonaDB", 52003425224, None),
        ("belgium", "Established suite", 51988753607, None),
    ]
    if "scale" in jobs:
        batches.append(("scale", "Large native batches on public runners", None, None))
    available,missing = [], []
    for tag,title,run,cases in batches:
        if early and run is None:
            continue
        if not early and tag not in independent:
            if tag in ("replica","remaining"):
                continue  # Both subsets are covered by the complete ten-setting replications.
            run = jobs[tag]
        if partial and (not run or not path(run).exists() or
                        (tag=="belgium" and not early and
                         (not jobs["review"] or not path(jobs["review"]).exists()))):
            missing.append(tag)
            continue
        must(type(run) is int and run>0, f"Missing public release measurement for {tag}")
        receipt = read_json(path(run))
        must(receipt["id"]==run and receipt["conclusion"]=="success",f"Incomplete run {run}")
        if tag=="recipes" and early:
            reports = replications.replay(path(run),path(52014716099),candidate)
        elif tag=="belgium":
            review = 51997843431 if early else jobs["review"]
            reports = belgium.load(path(review),run,candidate)
            if not early:
                from belgian_calls import replay as belgian_replay
                audit = read_json(path(review))
                must(audit["id"]==review and audit["created_at"]>=receipt["created_at"],
                     "Unexpected review identity or date")
                planned = sum(c["warmups"]+13 for s in reports if s["name"].endswith("-compute")
                              for c in s["cells"])
                must(sum(1 for _ in belgian_replay(reports,run,audit))==planned,
                     "Incomplete Belgian per-call counters")
        elif tag=="layouts":
            from layout_review import load as read_layouts
            reports = read_layouts(path(run),candidate)
        elif tag=="live":
            from live_review import load as read_live
            reports = read_live(path(run),candidate)
        elif tag=="scale":
            from public_scale import load as read_scale
            reports = read_scale(path(run),candidate)
        elif tag in ("transfer","strips"):
            import transfer
            lock=path(jobs["transfer_lock"])
            source=read_json(lock)
            must(source["id"]==jobs["transfer_lock"] and source["updated_at"]<receipt["created_at"]
                 and transfer.LOCK.read_bytes()==transfer.encode(transfer.freeze(lock)),
                 "Unverified population inputs or clocks preceding their acquisition")
            reports = replications.load(path(run),candidate,cases,strips=tag=="strips")
        elif tag=="features":
            reports = replications.load(path(run),candidate,cases,geojson=True)
        elif cases:
            reports = replications.load(path(run),candidate,cases)
        else:
            reports = discrete_results.load(path(run))
        if not early and tag in counters:
            rid=counters[tag]
            if partial and (not rid or not path(rid).exists()):
                missing.append(tag+"-counters")
            else:
                must(type(rid) is int and rid>0,f"Missing source replay for {tag}")
                replay=read_json(path(rid))
                must(replay["id"]==rid,"Different replay or run ID")
                public_calls.enrich(receipt,replay,reports)
                if not partial:
                    must(all("environment" in r for r in reports), "Missing answer or public package audit")
                    must(all(("r" in r["environment"]["packages"]) == (tag in ("full","rust"))
                             for r in reports), "Unexpected R dependency lock")
        for report in reports:
            if tag=="belgium":
                report["review"]=read_json(path(review))["html_url"]
            report.update(study=tag,title=title,location="GitHub",driver=receipt["head_sha"],run=run)
            available.append(report)
    return available,missing


def check_consistency(reports, *, candidate=CANDIDATE):
    must(len(set(a["name"] for a in reports))==len(reports),"Duplicate series")
    for a in reports:
        must(a["commit"] in (candidate,None),"Unexpected candidate")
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


def gather(partial=False, *, candidate=CANDIDATE):
    must(candidate in PRODUCTS and (candidate==CANDIDATE or partial),
         "Only the immutable release can supply a complete evaluation")
    local_runs, missing = local_series(partial,candidate)
    remote, other = remote_series(partial,candidate)
    series = local_runs + remote
    check_consistency(series,candidate=candidate)
    for report in series:
        report["all_in"] = list(envelopes(report))
    lookup = {a["study"]:a for a in local_runs}
    primary = lookup.get("primary")
    decisions = []
    if primary and ("confirm" in lookup or not primary["confirmation"]):
        decisions = resolve(primary,lookup.get("confirm"),candidate=candidate)
    elif not partial:
        raise ValueError("No complete primary decision")
    return dict(candidate=candidate, series=series, decisions=decisions,
                claims=list(claims(decisions)) if decisions else [],pending=missing+other)


if __name__=="__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--check-git",action="store_true",help="Check archived local source hashes")
    p.add_argument("--partial",action="store_true",help="Development check of available data")
    p.add_argument("--preliminary",action="store_true",help="Reconstruct only the preserved earlier experiment")
    p.add_argument("--out",type=Path)
    args = p.parse_args()
    if args.check_git:
        check_drivers()
    data = gather(args.partial or args.preliminary,candidate=PRELIMINARY if args.preliminary else CANDIDATE)
    print("cells",sum(len(s["cells"]) for s in data["series"]))
    print("decision counts",dict(Counter(r["verdict"] for r in data["decisions"])))
    print("pending",data["pending"])
    if args.out:
        must(not args.partial,"Partial data cannot be a final report")
        args.out.write_text(json.dumps(data,ensure_ascii=False,allow_nan=False,indent=2)+"\n")
