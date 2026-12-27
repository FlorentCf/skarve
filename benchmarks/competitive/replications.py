"""Replay the eight-significant-figure paired readings emitted in GitHub review tables."""
from __future__ import annotations

from collections import defaultdict
import json
import re
from statistics import median
import fixed_review
import rust_review
import strip_trials
import transfer

from agreement import CASES, MANIFEST, REG, ROOT, finite_number
from evidence import contrast, must, percentile, read_json
from inference import bounds, crossover
from native_commands import CASES_SUM, GEOMETRY_ROSTER, ROSTER, TERRIO_DIGEST
from population import CASES as POPULATION, checked_manifest, digest, encode
from terrain import CASES as TERRAIN, HEADER as TERRAIN_INPUTS, checked_manifest as terrain_manifest
from run import sha
from reproduce import CANDIDATE, PRELIMINARY


ENGINES = ("skarve", "skarve-skv", "exact-feature", "exact-raster", "gdal-feature", "gdal-raster", "terrio")
WORKLOADS = ("three", "thirty", "drive", "retail", "admin")
REMAINING = ("hex", "boxes", "coast", "landsat")
RECIPES = WORKLOADS + ("hex", "boxes")
RECIPES_ENGINES = ENGINES + ("controlledburn-rs", "burnscars", "exactcover", "geos-grid",
                             "duck-spatial", "prefix-direct", "prefix-map")
BUDGETS = (4,1)
NATIVE = tuple(CASES_SUM)
FULL = ("three","thirty","drive","admin","coast","boxes","retail","hex","landsat")
FULL_ENGINES = tuple(REG["primary"]["targets"]+REG["primary"]["comparators"])
FULL_HEADER = "Full-roster program and package receipts"
TILES = ("three","thirty","drive","retail","hex","admin","boxes")
UNPACKED = ENGINES + ("cogzilla",)
REPACKED = tuple(k+"-cog" for k in UNPACKED if k!="skarve-skv")
TILE_ENGINES = UNPACKED + REPACKED
TILE_HEADER = "COG sources and readers"
TILE_COST = "COG conversion costs"
TERRAIN_HEADER = "Terrain program receipts and verified CPU assignments"
TERRAIN_ENGINES = UNPACKED + ("cogzilla-parts",)
TRANSFER = transfer.CASES
TRANSFER_ENGINES = UNPACKED + ("prefix-direct","prefix-map")
STRIP_DRIVER = "24ddf2c4cf358c7e00b7ac60e55d66928a4ecd9e"
SUPPLEMENT = rust_review.DRIVER
RUST = rust_review.CASES
RUST_ENGINES = ENGINES + rust_review.EXTRA
OLD_TERRAIN = "60cf4afec05579c2dedfa08b7816a4db5afb8881"
FIXED = fixed_review.CASES
FIXED_ENGINES = ENGINES + fixed_review.FRESH + fixed_review.CACHED


def verify_supplement(inputs,receipt,cases,engines,revision,extras,budgets=BUDGETS):
    refs = inputs["references"]
    drivers=read_json(ROOT/"data/definitions/public_drivers.json")
    scripts={name:drivers[revision][name] for name in (*drivers[OLD_TERRAIN],*extras)}
    must(set(refs)==set(cases) and all(re.fullmatch("[0-9a-f]{64}",v) for v in refs.values()),
         "Invalid supplemental answer keys")
    must(receipt["reference"]==refs and receipt["engines"]==list(engines)
         and receipt["cases"]==list(cases) and receipt["cpus"]==list(budgets)
         and receipt["boundary"]=="warm-files" and receipt["cache_mib"]==128
         and receipt["stage"]=="secondary" and receipt["pairs"]==REG["secondary"]["repetitions"]
         and receipt["registration"]==sha(ROOT/"registration.json")
         and receipt["cogzilla"]=="0.18.0" and receipt["python"].startswith("3.12.")
         and re.fullmatch("[0-9a-f]{64}",receipt["module"])
         and receipt["source"]==read_json(ROOT/"env/sources.json")["cogzilla"]["sha256"]
         and receipt["gdal_lock"]==sha(ROOT/"env/gdal-linux-64.lock")
         and receipt["scripts"]==scripts,
         "Different supplemental program, inputs or lock")


def verify_terrain(inputs,receipt,*,split=False):
    verify_supplement(inputs,receipt,TERRAIN,TERRAIN_ENGINES if split else UNPACKED,
                      SUPPLEMENT if split else OLD_TERRAIN,("cogzilla_parts.py",) if split else ())
    return terrain_manifest(inputs)


def verify_transfer(inputs,receipt,*,strips=False):
    scripts = ("boundary_sum.py","sparse_trials.py","rectangles.py")
    if strips:
        verify_supplement(inputs,receipt,TRANSFER,strip_trials.ENGINES,STRIP_DRIVER,
                          (*scripts,"strip_trials.py","retile.py"),(strip_trials.CPU,))
    else:
        verify_supplement(inputs,receipt,TRANSFER,TRANSFER_ENGINES,SUPPLEMENT,scripts)
    must(all(re.fullmatch("[0-9a-f]{64}",receipt[k]) for k in ("skv_builds","prefix_builds")),
         "Invalid WorldPop build digests")
    return transfer.checked_manifest(inputs)


def verify_strip_prices(receipt, manifest):
    from retile import SETTINGS
    drivers = read_json(ROOT/"data/definitions/public_drivers.json")
    info = receipt["conversion"]
    cpu = strip_trials.CPU
    must(info["program"]==drivers[STRIP_DRIVER]["retile.py"] and info["settings"]==SETTINGS
         and info["cpus"]==[cpu] and info["holdout"]==digest(encode(manifest))
         and len(set(info["cpu_ids"]))>=cpu and re.fullmatch("[a-f0-9]{64}",receipt["builds"])
         and set(receipt["files"])=={f"{cpu}/{k}" for k in transfer.SOURCES}
         and all(re.fullmatch("[a-f0-9]{64}",v) for v in receipt["files"].values()),
         "Different grid, reader or conversion")
    lines = []
    for rep,n,k,ms,size,status,used,rss,logical,disk in receipt["prices"]:
        must(type(rep) is int and n==cpu and k in transfer.SOURCES and type(size) is int and status=="ok"
             and all(finite_number(v) and v>=0 for v in (ms,used,rss,logical,disk)) and rss>0,
             "Incomplete conversion measurement")
        lines.append(f"{rep} {n} {k} {ms} {size} {status}")
    return parse_builds(lines,TRANSFER,manifest["workloads"],budgets=(cpu,))


def verify_tiles(receipt, costs):
    """Validate locked direct inputs and verified per-budget COGs before using timings."""
    from retile import SETTINGS, GRIDS
    expected = read_json(ROOT/"data/definitions/planar.json")
    obj = json.loads(receipt)
    info = obj["conversion"]
    must(obj["engines"]==list(TILE_ENGINES) and obj["cases"]==list(TILES)
         and obj["cpus"]==list(BUDGETS) and obj["boundary"]=="warm-files" and obj["cache_mib"]==128
         and obj["stage"]=="secondary" and obj["pairs"]==REG["secondary"]["repetitions"]
         and obj["registration"]==sha(ROOT/"registration.json")
         and obj["reference"]=={k:expected[k]["sha256"] for k in TILES}
         and obj["cogzilla"]=="0.18.0" and obj["python"].startswith("3.12.")
         and obj["source"]==read_json(ROOT/"env/sources.json")["cogzilla"]["sha256"]
         and obj["gdal_lock"]==sha(ROOT/"env/gdal-linux-64.lock"),"Unexpected tiled comparison")
    # Scripts recorded by the paired driver at 63fdf0a.
    must(digest(json.dumps(obj["scripts"],sort_keys=True).encode())==
         "7f09dce03e8afe5040a036a599ed72fc353da42f546368de9aeb3ffc9b86b84c"
         and info["program"]==obj["scripts"]["retile.py"] and info["settings"]==SETTINGS
         and info["holdout"]==sha(ROOT/"holdout.json") and info["cpus"]==[1,4]
         and len(info["cpu_ids"])>=4 and info["rasterio"]=="1.5.2" and info["gdal"]=="3.12.2",
         "Changed program or conversion")
    must(set(obj["files"])=={f"{n}/{grid}" for n in BUDGETS for grid in GRIDS}
         and all(re.fullmatch("[0-9a-f]{64}",v) for v in (obj["module"],obj["builds"],*obj["files"].values())),
         "Incomplete conversion receipts")
    header,*builds = costs.splitlines()
    must(header.startswith("COG builds"),"Missing conversion table")
    return parse_builds(builds,TILES)


def verify_full(obj):
    original = read_json(ROOT/"data/measured/closed-0d5a4f5/host.json")
    keys = ("scripts","reference","engines","cases","cpus","boundary","cache_mib","registration")
    must(all(obj.get(k)==original[k] for k in keys)
         and obj.get("stage")=="secondary" and obj.get("pairs")==REG["secondary"]["repetitions"]
         and obj.get("cogzilla")=="0.18.0" and re.fullmatch(r"[a-f0-9]{64}",obj.get("module",""))
         and obj.get("source")==read_json(ROOT/"env/sources.json")["cogzilla"]["sha256"]
         and obj.get("r_lock")==sha(ROOT/"env/r-linux-64.lock")
         and obj.get("gdal_lock")==sha(ROOT/"env/gdal-linux-64.lock")
         and obj.get("python","").startswith("3.12."),"Unexpected full-roster driver, inputs or package locks")


def parse_host(text, commit, workloads=WORKLOADS, manifest=MANIFEST, budgets=BUDGETS):
    first, library, locked, trials, header, *builds = text.splitlines()
    must(first.startswith(f"Engine {commit} • "), "Engine mismatch")
    expected = digest(encode(manifest)) if workloads in (POPULATION,TERRAIN,TRANSFER) else sha(ROOT/"holdout.json")
    must(locked == "Holdout SHA-256 "+expected, "Input mismatch")
    must(re.fullmatch("Library SHA-256 [0-9a-f]{64}",library) and
         re.fullmatch("Trials SHA-256 [0-9a-f]{64}",trials), "Missing binary or raw data digest")
    must(header.startswith("Index build"),"Expected index builds")
    return first, parse_builds(builds, workloads,manifest["workloads"],budgets)


def parse_builds(builds, workloads,cases=CASES,budgets=BUDGETS):
    stats = defaultdict(dict)
    for row in builds:
        rep, cpus, name, ms, size, state = row.split()
        record = stats[int(cpus),name]
        must(state=="ok" and rep not in record and int(size)>0 and finite_number(float(ms))
             and float(ms)>0, "Invalid build record")
        record[rep] = (float(ms),int(size))
    expected = {(n,cases[k]["raster"]) for n in budgets for k in workloads}
    must(set(stats)==expected,"Unexpected or missing builds")
    must(all(set(schedule)=={"1","2","3"} for schedule in stats.values()), "Missing build")
    return stats


def parse_recipes(text):
    head, label, *rows = text.splitlines()
    must(label.startswith("Row prefix builds"), "Expected row prefixes")
    receipt = json.loads(head)
    must(receipt["spatial"]["duckdb"] == "2.0.1" and receipt["spatial"]["version"]
         and receipt["spatial"]["method"] == "INSTALL spatial", "Unexpected DuckDB installation")
    for digest in (receipt["spatial"]["sha256"], receipt["grid"], receipt["coverage"], receipt["prefixes"]):
        must(re.fullmatch(r"[a-f0-9]{64}", digest), "Missing recipe binary or build digest")
    return parse_builds(rows, RECIPES)


def cell(series, name, entry, engines=ENGINES, manifest=MANIFEST):
    n = REG["secondary"]["repetitions"]
    cpu, engine, ms, *rest = entry.split(" | ")
    cpu = int(cpu)
    must(cpu in BUDGETS and engine in engines,"Unknown configuration")
    spec=manifest["workloads"][name]
    info = dict(series=series,case=name,cpus=cpu,engine=engine,stage="replication",
                boundary="cli" if engines == ROSTER else "warm-files",
                planned=n,index=engine in ("skarve-skv","prefix-map",*strip_trials.TILED,*fixed_review.CACHED),raster=spec["raster"],
                semantics="Planar fractional")
    if name in POPULATION or name in TERRAIN or name in TRANSFER:
        info.update(raster=spec["raster"].removesuffix(".tif"),label=spec["label"],zones=spec["count"],
                    bands=manifest["rasters"][spec["raster"]]["bands"],profile=spec["stats"],mode=spec["mode"])
    if engines==GEOMETRY_ROSTER:
        info["boundary"]="cli-geojson"
    if engine=="terra":
        must(ms=="excluded","Different area convention cannot be eligible")
        info["semantics"]="Ellipsoidal cell fraction"
    if ms=="excluded":
        done, planned = map(int,rest[0].split("/"))
        must(planned==n and 0<=done<=n,"Invalid replication count")
        reason = " ".join(rest[1:])
        status = "different definition" if engine=="terra" and reason.startswith(info["semantics"]) else "excluded"
        return dict(**info,eligible=False,status=status,reason=reason,completed=done,
                    failed=planned-done), {}
    if engines==GEOMETRY_ROSTER:
        size = float(rest.pop(3))
        must(finite_number(size) and size > 0 and size.is_integer(), "Missing GeoJSON output")
        info["output_bytes"]=int(size)
    rss, cpu_ms, error, raw = rest
    ms, rss, cpu_ms, error = map(float,(ms,rss,cpu_ms,error))
    times = list(map(float,raw.split()))
    must(len(times)==n and median(times)==ms and all(finite_number(x) and x>0 for x in [rss,ms,*times])
         and finite_number(cpu_ms) and cpu_ms >= 0 and 0 <= error <= 1e-5, "Invalid timing or accuracy record")
    return dict(**info, eligible=True, status="ok", reason=None, completed=n, failed=0,
                ms=ms,compute_ms=ms,median_interval=bounds(times),cpu_ms=cpu_ms,rss_mib=rss,
                max_scaled=error, p95_ms=percentile(times,.95),throughput=1000*spec["count"]/ms), \
        dict(enumerate(times,1))


def check_transfer_commit(commit):
    if commit!=CANDIDATE:
        from freeze import frozen, RECHECK
        must((RECHECK/"freeze.json").is_file() and commit==frozen(),
             "WorldPop transfer requires a frozen release candidate")


def review(job, run_id, commit, workloads=WORKLOADS, *, geojson=False, strips=False):
    must(not strips or workloads==TRANSFER,"Unexpected strip comparison")
    budgets = (strip_trials.CPU,) if strips else BUDGETS
    must(workloads in (WORKLOADS, REMAINING, RECIPES, NATIVE, POPULATION,FULL,TILES,TERRAIN,FIXED,TRANSFER,RUST),"Unknown replication set")
    engines = ROSTER if workloads == NATIVE else RECIPES_ENGINES if workloads == RECIPES else ENGINES
    if geojson:
        must(workloads==NATIVE,"Unexpected native workloads")
        engines = GEOMETRY_ROSTER
    series = f"gha-{run_id}-{job['id']}"
    must(job["conclusion"]=="success","Incomplete replication")
    notes = job["notices"]
    tables = {a["title"]:a["message"] for a in notes}
    host = "Replication host and build costs"
    expected = {"Holdout replication · "+name for name in workloads}
    manifest=MANIFEST
    if workloads==RUST:
        must(commit==CANDIDATE,"Rust version study requires the release candidate")
        engines=RUST_ENGINES
        expected.add(rust_review.HEADER)
        rust_review.verify(json.loads(tables[rust_review.HEADER]),engines,BUDGETS)
    if workloads==FIXED:
        engines = FIXED_ENGINES
        expected.add(fixed_review.HEADER)
        expected.update(f"{fixed_review.COSTS} · {n} CPU" for n in BUDGETS)
    if workloads==TERRAIN:
        must(commit in (CANDIDATE,PRELIMINARY),"Unknown terrain candidate")
        engines = TERRAIN_ENGINES if commit==CANDIDATE else UNPACKED
        expected.update((TERRAIN_INPUTS,TERRAIN_HEADER))
        manifest=verify_terrain(json.loads(tables[TERRAIN_INPUTS]),json.loads(tables[TERRAIN_HEADER]),
                                split=commit==CANDIDATE)
    if workloads==TRANSFER:
        check_transfer_commit(commit)
        engines=tuple(strip_trials.ENGINES) if strips else TRANSFER_ENGINES
        expected.update((transfer.HEADER,transfer.PROGRAM))
        if strips:
            expected.add(strip_trials.CONVERSION)
        manifest=verify_transfer(json.loads(tables[transfer.HEADER]),json.loads(tables[transfer.PROGRAM]),strips=strips)
        tables[host],prefixes=tables[host].split("\n"+transfer.PREFIX_COSTS+"\n")
    if workloads==TILES:
        engines = TILE_ENGINES
        expected.update((TILE_HEADER,TILE_COST))
    if workloads==FULL:
        engines = FULL_ENGINES
        expected.add(FULL_HEADER)
        verify_full(json.loads(tables.get(FULL_HEADER,"{}")))
    if workloads==POPULATION:
        title="Belgian source files and answer keys"
        expected.add(title)
        obj=json.loads(tables.get(title,"{}"))
        refs=obj.get("references",{})
        must(set(refs)==set(POPULATION) and all(re.fullmatch("[0-9a-f]{64}",v) for v in refs.values()),
             "Missing Belgian answer keys")
        manifest=checked_manifest(obj)
    extra = "Additional libraries and prefix costs"
    if workloads == RECIPES:
        expected.add(extra)
    if workloads == NATIVE:
        expected.add("Native command receipts")
        receipt = json.loads(tables.get("Native command receipts", "{}"))
        if geojson:
            must(receipt.get("terrio_sha256")==TERRIO_DIGEST,"Unexpected Terrio command")
        must(receipt.get("boundary")==("cli-geojson" if geojson else "cli") and receipt.get("cache_mib")==128
             and all(re.fullmatch(r"[a-f0-9]{64}",receipt.get(k,"")) for k in
                     ("program","binary_sha256","exact_sha256","gdal_sha256","meter_sha256")),
             "Missing command, library or meter identity")
    must(len(tables)==len(notes) and set(tables)=={*expected,host},"Missing, duplicate or unplanned table")
    machine, builds = parse_host(tables[host],commit,workloads,manifest,budgets)
    ledgers = {"skarve-skv": builds}
    if workloads==TRANSFER:
        ledgers["prefix-map"]=parse_builds(prefixes.splitlines(),TRANSFER,manifest["workloads"],budgets)
        if strips:
            prices=verify_strip_prices(json.loads(tables[strip_trials.CONVERSION]),manifest)
            ledgers.update({k:prices for k in strip_trials.TILED})
    if workloads==FIXED:
        cached, polygon_sizes = fixed_review.verify(tables,engines,BUDGETS)
        ledgers.update(cached)
    if workloads==TILES:
        repacked = verify_tiles(tables[TILE_HEADER],tables[TILE_COST])
        ledgers.update({k:repacked for k in REPACKED})
    if workloads == RECIPES:
        ledgers["prefix-map"] = parse_recipes(tables[extra])
    cells,pairs,costs = [],[],[]
    for name in workloads:
        header,*entries = tables["Holdout replication · "+name].splitlines()
        must(header.startswith("CPUs | configuration"),"Expected trial table")
        results = [cell(series,name,r,engines,manifest) for r in entries]
        group = {(r["cpus"],r["engine"]):(r,t) for r,t in results}
        must(len(results)==len(group) and set(group)=={(n,k) for n in budgets for k in engines},
             "Incomplete replication roster")
        cells.extend(r for r,_ in results)
        for n in budgets:
            targets = ("skarve","skarve-skv","skarve-cog") if workloads==TILES or strips else engines[:2]
            for target in targets:
                others = [k for k in engines if k not in targets]
                if target!="skarve":
                    others.append("skarve")
                if target=="skarve-skv" and "skarve-cog" in targets:
                    others.append("skarve-cog")
                for other in others:
                    pairs.append(contrast(group[n,target],group[n,other],"replication"))
            raster = manifest["workloads"][name]["raster"]
            eligible = [k for k in engines[2:] if group[n,k][1] and not group[n,k][0]["index"]]
            best = min(eligible,key=lambda k:group[n,k][0]["ms"]) if eligible else None
            for target, ledger in ledgers.items():
                fixed = target in fixed_review.CACHED
                b = ledger[n,name if fixed else raster]
                indexed = group[n,target][1]
                if not indexed:
                    continue
                alternatives = ["skarve",best] + (["prefix-direct"] if target=="prefix-map" else [])
                if target in strip_trials.TILED:
                    alternatives.append(target.removesuffix("-cog"))
                scope = ("lossless COG conversion from original TIFF, excludes post-build verification"
                         if target in strip_trials.TILED else "local build, replicated")
                original = manifest["rasters"][raster]["bytes"]
                if fixed:
                    alternatives.append(target.split("-")[0])
                    storage = "RAM, no disk file" if target.endswith("-ram") else "NPZ on disk"
                    scope = f"fixed zones and grid in {storage}, original bytes refer to polygons"
                    original = polygon_sizes[name]
                for other in dict.fromkeys(alternatives):
                    if other and group[n,other][1]:
                        costs.append(dict(series=series,case=name,cpus=n,target=target,stage="replication",
                                          boundary=group[n,target][0]["boundary"],
                                          alternative=other,bytes=b["3"][1],original=original,
                                          cost_scope=scope,
                                          **crossover([b[k][0] for k in ("1","2","3")],indexed,group[n,other][1])))
    return dict(name=series,commit=commit,machine=machine,cells=cells,pairs=pairs,costs=costs,
                confirmation=[],source=f"https://github.com/FlorentCf/skarve/actions/runs/{run_id}/job/{job['id']}")


def load(path,commit,workloads=WORKLOADS, *, geojson=False, strips=False):
    data = read_json(path)
    must(data["conclusion"]=="success" and len(data["jobs"])==2 and
         len({j["id"] for j in data["jobs"]})==2,"Expected two runners")
    reports = []
    if workloads==TERRAIN:
        inputs = [n["message"] for j in data["jobs"] for n in j["notices"] if n["title"]==TERRAIN_INPUTS]
        must(len(inputs)==2 and inputs[0]==inputs[1],"Different terrain sources, conversion or answer keys")
    if workloads==POPULATION:
        inputs = [n["message"] for j in data["jobs"] for n in j["notices"]
                  if n["title"]=="Belgian source files and answer keys"]
        must(len(inputs)==2 and inputs[0]==inputs[1],"Source files or Belgian references differ across jobs")
    for job in data["jobs"]:
        if (workloads in (FULL,RECIPES,TILES,TERRAIN,FIXED,TRANSFER,RUST) or geojson) and any(r["title"].endswith(" CPU") for r in job["notices"]):
            joined = pages(job["notices"],workloads)
            job = {**job,"notices":[dict(title=k,message=v) for k,v in joined.items()]}
        reports.append(review(job,data["id"],commit,workloads,geojson=geojson,strips=strips))
    return reports

def pages(notices, workloads=RECIPES, source=None):
    """Reassemble the two CPU budgets without dropping labels or changing order."""
    tables = {n["title"]:n["message"] for n in notices}
    must(len(tables)==len(notices),"Duplicate review table")
    if source is not None:
        receipt = json.loads(tables.pop("Reviewed holdout source","{}"))
        must(receipt==source, "Different archive source or raw digest")
    for case in workloads:
        title = f"Holdout replication · {case}"
        header, lines = None, []
        for n in BUDGETS:
            block = tables.pop(f"{title} · {n} CPU","").splitlines()
            must(len(block)>1 and (header is None or block[0]==header)
                 and all(line.startswith(f"{n} | ") for line in block[1:]),"Truncated or mismatched CPU table")
            header = block[0]
            lines.extend(block[1:])
        must(title not in tables, "Repeated budget")
        tables[title] = "\n".join([header,*lines])
    return tables


def replay(source_path, review_path, commit):
    """Connect a digest-checked read of the original trial files to their truncated public tables."""
    original, archive = map(read_json,(source_path,review_path))
    for capture in (original,archive):
        must(capture["conclusion"]=="success" and len(capture["jobs"])==2 and
             len({j["id"] for j in capture["jobs"]})==2,"Expected two successful jobs")
    artifacts = {a["name"]:a["digest"] for a in original["artifacts"]}
    must(set(artifacts)=={"holdout-replica-1","holdout-replica-2"} and len(original["artifacts"])==2 and
         all(re.fullmatch("sha256:[0-9a-f]{64}",v) for v in artifacts.values()),"Missing raw archives")
    reports = []
    for i in (1,2):
        job, = (j for j in original["jobs"] if j["name"]==f"holdout-replication ({i})")
        audited, = (j for j in archive["jobs"] if j["name"]==f"paired-review ({i})")
        must(audited["conclusion"]=="success","Unsuccessful artifact review")
        before = {n["title"]:n["message"] for n in job["notices"]}
        sha_line = before["Replication host and build costs"].splitlines()[3]
        identity = dict(source=original["id"],driver=original["head_sha"],engine=commit,
                        sha256=sha_line.removeprefix("Trials SHA-256 "))
        joined = pages(audited["notices"], source=identity)
        must(len(before)==len(job["notices"]) and set(before)==set(joined),"Different original reports")
        for title, prior in before.items():
            must(prior==joined[title] or (len(prior)==4096 and joined[title].startswith(prior)),
                 f"Public measurements changed for {title}")
        notices = [dict(title=k,message=v) for k,v in joined.items()]
        result = review({**job,"notices":notices},original["id"],commit,RECIPES)
        result["review"] = archive["html_url"]+"/job/"+str(audited["id"])
        reports.append(result)
    return reports
