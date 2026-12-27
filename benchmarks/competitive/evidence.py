"""Rebuild one series at a time from the plan and all trial slots, including exclusions."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
import math
from pathlib import Path
import random
from statistics import median

from agreement import CASES, MANIFEST, REG, ROOT, fields, finite_number
from inference import PLAN, STAGES, bounds, crossover, paired, triggered
from run import ALL, CARVE, EXACT_DEV, EXACT_LOCAL, PRELOAD, sha
from zarr_store import ARRAYS
from sampling import METHODS as APPROX
from operators import CACHED
from gdal_burn import INDEX as BURN_INDEX, FRESH as BURN_FRESH
from retile import REPACKED


def read_json(path):
    return json.loads(Path(path).read_bytes())


def rows(path):
    path = Path(path)
    if path.exists():
        stream = path.open("rb")
    else:
        stream = gzip.open(str(path)+".gz", "rb")
    with stream:
        for i, line in enumerate(stream, 1):
            try:
                yield json.loads(line)
            except ValueError as exc:
                raise ValueError(f"{path.name} line {i} is not a JSON record") from exc


def must(condition, message):
    if not condition:
        raise ValueError(message)


def validate(metadata):
    if metadata.get("scripts",{}).get("worker.py") == "37d2b0a4fc0b65b82ef8befbb8866f528ddb22e587792e63fef8b7e53f005807":
        raise ValueError("Quarantined pilot cannot be used for inference")
    must(metadata["holdout"] == sha(ROOT/"holdout.json"), "Different holdout")
    must(metadata["registration"] == sha(ROOT/"registration.json"), "Different protocol")
    for key in ("engines","cpus","cases"):
        values = metadata[key]
        must(values and len(set(values)) == len(values), f"Invalid {key} plan")
    if metadata.get("category") == "higher":
        from higher import verify
        verify(metadata)
    elif metadata.get("category") == "percentiles":
        from percentiles import verify
        verify(metadata)
    elif metadata.get("category")=="grid":
        from changing import verify
        verify(metadata)
    elif metadata.get("category")=="decoded":
        from decoded import verify
        verify(metadata)
    elif metadata.get("category")=="response":
        from response import verify
        verify(metadata)
    elif metadata.get("category")=="nested":
        from nested import verify
        verify(metadata)
    else:
        must(set(metadata["cases"]) <= set(CASES), "Unknown cases")
    stage = metadata["stage"]
    if stage in STAGES:
        must(metadata["engines"] == ALL, "Different primary roster or randomization input")
        must(metadata["boundary"] == PLAN["boundary"] and metadata["cache_mib"] == 128
             and not metadata.get("reuse_index"), "Non-primary timing boundary")
        must(set(metadata["cases"]) <= set(PLAN["workloads"]), "Different primary workloads")
        must(set(metadata["cpus"]) <= set(PLAN["cpu_budgets"]), "Different CPU budget")
        count = PLAN["repetitions"] if stage == "primary" else PLAN["extra_pairs"]
        if stage == "confirmation":
            must(metadata["cpus"] == [4] and set(metadata["cases"]) <= {"three","thirty","retail"},
                 "Confirmation scope")
    else:
        must(stage == "secondary", "Diagnostic or pilot runs cannot be used for inference")
        count = REG["secondary"]["repetitions"]
    must(metadata["pairs"] == count, "Changed sample size")


def expected_order(meta, name, cpus, rep):
    seed = f"{REG['seed']}/{name}/{meta['boundary']}/{cpus}/{meta['stage']}"
    engines = list(meta["engines"])
    random.Random(f"{seed}/{rep}").shuffle(engines)
    return engines


def percentile(values, p):
    return sorted(values)[math.ceil(len(values)*p) - 1] if values else None


def access_issue(meta, row):
    boundary = meta["boundary"]
    if meta.get("category") in ("higher", "grid", "percentiles", "decoded", "sessions", "satellite",
                                "batch-readers", "response", "pip-readers"):
        expected = meta["cpu_ids"][:row["cpus"]]
        observed = row.get("observed_cpus")
        if (len(expected) != row["cpus"] or row.get("assigned_cpus") != expected
                or not isinstance(observed,list) or not observed
                or any(type(c) is not int or c not in expected for c in observed)):
            return "Missing or out-of-budget CPU affinity evidence"
    if meta.get("category")=="response":
        from response import inspect
        issue = inspect(row)
        if issue:
            return issue
    if meta.get("category")=="pip-readers":
        from pip_readers import inspect
        issue = inspect(row)
        if issue:
            return issue
    if meta.get("category")=="batch-readers":
        from batch_readers import inspect
        issue = inspect(row)
        if issue:
            return issue
    if row.get("engine")=="zonal-r":
        from changing import weight_receipt
        if not weight_receipt(row):
            return "Missing coverage table or invalid empty-sum observations"
    if row.get("engine")=="cogzilla-blocks":
        from satellite import CALLS
        if (meta.get("category")!="satellite" or row["workload"] not in CALLS
                or (row.get("source_windows"),row.get("zonal_calls"))!=CALLS[row["workload"]]):
            return "Unexpected satellite partition or band request count"
    if boundary=="decoded" and (row.get("open_inputs_after")!=0
                                or not finite_number(row.get("setup_rss_mib"))
                                or row["setup_rss_mib"]<=0):
        return "Missing memory observations or open decoded file"
    if boundary=="cli-geojson":
        from native_commands import TERRIO_DIGEST
        if (meta.get("terrio_sha256")!=TERRIO_DIGEST or type(row.get("geojson_bytes")) is not int
                or row["geojson_bytes"]<=0):
            return "Missing native binary or GeoJSON output"
    if set(meta.get("engines",())).intersection(PRELOAD):
        if row.get("engine","").startswith("skarve"):
            if row.get("pandas_loaded") is not (row["engine"] in PRELOAD):
                return "Unexpected pandas import state"
            if not finite_number(row.get("setup_rss_mib")) or row["setup_rss_mib"] <= 0:
                return "Missing RSS after imports"
    if row.get("engine")=="sabre":
        if (row.get("service_requests") != CASES[row["workload"]]["count"]
                or not all(finite_number(row.get(key)) and row[key]>0 for key in
                           ("service_request_bytes","service_response_bytes","server_rss_mib"))):
            return "Missing service observations"
    if boundary.startswith("http"):
        network = row.get("network") or {}
        heads, gets = network.get("head_requests"), network.get("get_requests")
        status = network.get("status_counts") or {}
        if (not all(type(v) is int and v >= 0 for v in (heads, gets, row.get("http_requests"),
                                                        row.get("http_bytes"), *status.values()))
                or not gets or row["http_bytes"] <= 0 or network.get("body_bytes") != row["http_bytes"]
                or network.get("emulated_rtt_ms") != meta["rtt_ms"]
                or network.get("total_requests") != row["http_requests"]
                or sum(status.values()) != heads + gets or row["http_requests"] != heads + gets):
            return "Missing or inconsistent transfer record"
    if boundary == "constrained":
        if not finite_number(row.get("rss_mib")) or not 0 < row["rss_mib"] <= meta["memory_mib"]:
            return "Missing or over-budget RSS"
    return None


COGZILLA_RANKS = "Ground-area rank with midpoint at exact crossings"


def definition(name, engine):
    """Source and adversarial checks take precedence over a coincidental numeric match."""
    if engine in APPROX:
        return APPROX[engine]
    spec = CASES[name]
    crs = MANIFEST["rasters"][spec["raster"]]["crs"]
    if engine == "terra" or (engine == "terra-latest" and crs == "EPSG:4326"):
        return "Ellipsoidal cell fraction"
    if spec["stats"] == "median" and engine == "cogzilla":
        return COGZILLA_RANKS
    if spec["stats"] == "median" and engine in ("exact-feature", "exact-raster", "exactextractr",
                                                "terrio", "exactextractr-dev", *EXACT_DEV, *EXACT_LOCAL):
        return "Interpolated weighted median"
    return "Planar fractional"


def summarize(series, meta, name, cpus, engine, trials, *, batch=None):
    """A missing warm-up, last round or whole worker must never disappear."""
    n = meta["pairs"]
    spec = batch if batch is not None else CASES[name]
    semantics = "Planar fractional" if batch is not None else definition(name,engine)
    if batch is not None and batch.get("profile") == "percentiles" and engine == "cogzilla":
        semantics = COGZILLA_RANKS
    width = spec.get("width",3) if batch is not None else len(fields(name))
    identity = dict(series=series, case=name, cpus=cpus, engine=engine,
                    semantics=semantics,
                    stage=meta["stage"], boundary=meta["boundary"], planned=n,
                    rtt_ms=meta.get("rtt_ms"), memory_mib=meta.get("memory_mib"),
                    index=engine in ("skarve-skv","skarve-carve-skv","skarve-preload-skv","skarve-rsi","numpy-integral","prefix-map",*CACHED)
                    or engine.startswith("postgis-") or engine in REPACKED,
                    raster=spec["raster"])
    valid, problems, counts = {}, [], Counter()
    seen = set()
    for r in trials:
        i = r["rep"]
        must(type(i) is int and 0 <= i <= n, "Unexpected repetition index")
        must(r["stage"] == meta["stage"] and r["boundary"] == meta["boundary"]
             and r["planned"] == n, "Mixed series")
        expected = expected_order(meta, name, cpus, i).index(engine)
        if i in seen or r["order"] != expected:
            problems.append(("invalid plan", f"Round {i} duplicate or wrong order"))
        seen.add(i)
        status = r["status"]
        if i:
            counts[status] += 1
        check = r.get("check", {})
        # An alternative definition may disagree numerically. Retain the cost
        # of a well-formed answer for descriptive use only, including its error.
        # No partial table, missing value, clock error or leak gets this treatment.
        descriptive = (identity["semantics"] != "Planar fractional"
                       and status == "invalid" and not r.get("error")
                       and check.get("valid") is False and check.get("mismatches", 0) > 0)
        if (status != "ok" and not descriptive) or r.get("ok") is not True:
            reason = r.get("error") or check.get("reason") or check.get("first") or "No result"
            problems.append((status if status != "ok" else "failed", f"Round {i} · {reason}"))
            continue
        within_limit = (check.get("valid") is True and check.get("mismatches") == 0
                        and finite_number(check.get("max_scaled")) and check["max_scaled"] <= 1e-5)
        if not ((within_limit or descriptive)
                and check.get("null_mismatches") == 0 and check.get("answer_sha256")
                and check["slots"] == spec["count"] * width
                and finite_number(check["max_scaled"]) and check["max_scaled"] >= 0):
            problems.append(("invalid", f"Round {i} invalid numerical evidence"))
            continue
        if meta["boundary"] in ("warm-files","bundle","arrivals") and r.get("open_inputs_after") != 0:
            problems.append(("invalid", f"Round {i} missing release proof or open inputs"))
            continue
        if meta["boundary"]=="arrivals":
            from changing import prefix_times
            prefix_times(r)
        if issue := access_issue(meta, r):
            problems.append(("invalid", f"Round {i} {issue}"))
            continue
        if (not all(finite_number(r.get(k)) and r[k] > 0 for k in ("ms","client_ms","time_ms"))
                or r["time_ms"] != r["client_ms" if meta["boundary"] == "cold" else "ms"]):
            problems.append(("invalid", f"Round {i} incorrect clock"))
            continue
        if i:
            valid[i] = r
    if missing := sorted(set(range(n+1)) - seen):
        problems.append(("missing", f"Missing rounds {missing}"))
    status, reason = problems[0] if problems else ("ok", None)
    if status == "failed" and ("unsupported" in str(reason).lower()
                               or "NotImplementedError" in str(reason)):
        status = "unsupported"
    summary = dict(**identity, status=status, reason=reason, recorded=len(trials), completed=len(valid),
                   failed=n-len(valid), counts=dict(counts), eligible=not problems)
    if identity["semantics"] != "Planar fractional":
        summary.update(eligible=False)
        if status in ("ok","invalid"):
            summary["status"] = "different definition"
            summary["reason"] = identity["semantics"] + (" · "+reason if reason else "")
    if not valid:
        return summary, {}
    times = {i:r["time_ms"] for i, r in valid.items()}

    def metric(key, reducer=median):
        values = [r.get(key) for r in valid.values()]
        return reducer(values) if all(finite_number(x) and x >= 0 for x in values) else None

    answers = [r["check"] for r in valid.values()]
    if all("setup_rss_mib" in r for r in valid.values()):
        summary.update(setup_rss_mib=metric("setup_rss_mib",max))
    if all("pandas_loaded" in r for r in valid.values()):
        summary.update(pandas_loaded=any(r["pandas_loaded"] for r in valid.values()),
                       numpy_loaded=any(r["numpy_loaded"] for r in valid.values()))
    summary["max_mismatches"] = max(c["mismatches"] for c in answers)
    if summary["max_mismatches"] and not problems:
        must(not summary["eligible"], "A mismatching estimate cannot be ranked")
        summary["reason"] += f" · up to {summary['max_mismatches']} values outside the reference gate"
    summary.update(ms=metric("time_ms"), compute_ms=metric("ms"), client_ms=metric("client_ms"),
                   median_interval=bounds(list(times.values())) if not problems else None,
                   p95_ms=metric("time_ms", lambda a:percentile(a, .95)),
                   cpu_ms=metric("cpu_ms"), rss_mib=metric("rss_mib",max), median_rss_mib=metric("rss_mib"),
                   server_rss_mib=metric("server_rss_mib",max), server_cpu_ms=metric("server_cpu_ms"),
                   server_logical_read=metric("server_logical_read"), server_physical_read=metric("server_physical_read"),
                   service_requests=metric("service_requests"),service_sent=metric("service_request_bytes"),
                   service_received=metric("service_response_bytes"),
                   command_ms=metric("command_ms"),command_rss_mib=metric("command_rss_mib",max),
                   command_cpu_ms=metric("command_cpu_ms"),
                   logical_read=metric("logical_read"), physical_read=metric("physical_read"),
                   output_bytes=metric("geojson_bytes" if meta["boundary"]=="cli-geojson" else "csv_bytes"),
                   open_inputs=metric("open_inputs_after",max), requests=metric("http_requests"),
                   transferred=metric("http_bytes"), max_scaled=max(c["max_scaled"] for c in answers),
                   max_abs=max(c["max_abs"] for c in answers),
                   tighter=max(c["tighter"] for c in answers), slots=answers[0]["slots"],
                   answer_count=len({c["answer_sha256"] for c in answers}),
                   throughput=spec["count"]*1000/median(times.values()))
    if meta.get("category")=="batch-readers" and engine.endswith(("-threads", "-processes")):
        summary.update(pool_start_ms=metric("pool_start_ms"))
        if engine.endswith("-processes"):
            # A coordinator peak is not a group measurement. Keep group
            # bounds separate from comparable single-process high water.
            summary.update(coordinator_rss_mib=summary["rss_mib"], pool_upper_mib=metric("pool_upper_mib",max),
                           child_cpu_ms=metric("child_cpu_ms"), rss_mib=None, median_rss_mib=None,
                           setup_rss_mib=None)
    if meta["boundary"] == "persistent":
        seq = [r.get("query_ms") for r in valid.values()]
        if any(not isinstance(a,list) or len(a) != CASES[name]["count"] or
               not all(finite_number(t) and t >= 0 for t in a) for a in seq):
            summary.update(status="invalid", eligible=False, reason="Missing individual query times")
        else:
            summary.update(first_ms=median(a[0] for a in seq),
                           next_ms=median(median(a[1:]) for a in seq),
                           query_p95_ms=median(percentile(a, .95) for a in seq))
            if meta.get("category")=="response":
                summary.update(opened_ms=metric("opened_ms"),
                               first_total_ms=median(r["delivery_ms"][0] for r in valid.values()))
    if meta["boundary"]=="arrivals":
        from changing import prefix_times
        prefixes = [prefix_times(r) for r in valid.values()]
        summary.update(first_total_ms=median(t[0] for t in prefixes),
                       cumulative_ms=[median(values) for values in zip(*prefixes)])
    return summary, times if summary["eligible"] else {}


def contrast(left, right, stage):
    a, ta = left
    b, tb = right
    result = dict(series=a["series"], case=a["case"], cpus=a["cpus"], stage=stage, boundary=a["boundary"],
                  target=a["engine"], rival=b["engine"])
    if not ta or not tb:
        reason = " · ".join(f"{r['engine']} {r['status']}" for r in (a,b) if not r["eligible"])
        return dict(**result, n=0, verdict="excluded", reason=reason)
    return dict(**result, **paired(ta, tb, stage, a["planned"]))


def verified_builds(folder, meta, kind="skv"):
    if folder is None:
        return {}
    info = read_json(folder/"host.json")
    must(kind in ("skv","rsi") and info.get("kind","skv") == kind, "Wrong type of index")
    must(meta.get("owned_cog",False)==info.get("owned_cog",False), "Different SKV starting file")
    if info.get("owned_cog"):
        must(info["program"]==meta["scripts"]["build_index.py"] and info["chunk_edge"]==256
             and info["summaries"] is True, "Different COG to SKV build")
    table = meta["rsi_indexes" if kind=="rsi" else "indexes"]
    if kind=="rsi":
        must(info["program"]==meta["scripts"]["build_index.py"] and info["tile_edge"]==16
             and info["boundary_source"]=="original","RSI build settings changed")
    for key in ("commit", "library_sha256","holdout","cpu_ids"):
        must(meta[key] == info[key], f"Build and timing series have different {key}")
    by_key = defaultdict(list)
    for record in rows(folder/"builds.jsonl"):
        by_key[record["cpus"],record["raster"]].append(record)
    builds = {}
    for key, group in by_key.items():
        cpus, raster = key
        path = f"{cpus}/{raster}.{kind}"
        if path not in table:
            continue
        if (any(r["status"] != "ok" for r in group) or
                sorted(r["rep"] for r in group) != list(range(1, REG["secondary"]["compile_reps"]+1))):
            continue
        retained = max(group,key=lambda r:r["rep"])
        must(retained["sha256"] == table[path], f"Index digest mismatch {path}")
        size = MANIFEST["rasters"][raster]["bytes"]
        if info.get("owned_cog"):
            size = retained["source_bytes"]
            must(size>0 and all(r["source"]==meta["cog_files"][f"{cpus}/{raster}"]
                                and r["source_bytes"]==size for r in group), "Unexpected SKV source COG")
        builds[key] = dict(costs=[r["ms"] for r in group], bytes=retained["bytes"], original=size)
    if info.get("owned_cog"):
        must({f"{n}/{raster}" for n,raster in builds}==set(meta["cog_files"]), "Missing COG to SKV build")
    return builds


def integral_builds(folder, meta):
    """Verify both the values and the affine transform used for the specialist index."""
    if folder is None:
        return {}
    info = read_json(folder/"host.json")
    for key in ("holdout", "cpu_ids"):
        must(meta[key] == info[key], f"Different {key} for the integral image")
    builder = meta["scripts"]["rectangles.py"]
    if meta.get("category")=="response":
        from response import PREFIX_BUILDER
        builder = PREFIX_BUILDER
    must(builder == info["program"], "Different integral image code")
    rowwise = "prefix-map" in meta.get("engines",[])
    must(info.get("mode","build")==("rows" if rowwise else "build"),"Wrong cumulative sum construction")
    if rowwise:
        must(meta["scripts"]["boundary_sum.py"]==info["prefix_program"], "Row-prefix code changed")
    grids = sorted({CASES[c]["raster"] for c in meta["cases"]}) if rowwise else ["night.tif"]
    records = list(rows(folder/"builds.jsonl"))
    result = {}
    for n in meta["cpus"]:
        for grid in grids:
            batch = sorted([r for r in records if r["cpus"]==n and r["raster"]==grid], key=lambda r:r["rep"])
            must([r["rep"] for r in batch] == list(range(1, REG["secondary"]["compile_reps"]+1))
                 and all(r["status"]=="ok" for r in batch), "Missing build")
            last = batch[-1]
            files = meta["prefixes"][f"{n}/{grid}"] if rowwise else meta["integrals"][str(n)]
            for key in ("sha256","meta_sha256"):
                must(last[key]==files[key], f"Integral image mismatch {key}")
            result[n,grid] = dict(costs=[r["ms"] for r in batch], bytes=last["bytes"],
                                  original=MANIFEST["rasters"][grid]["bytes"])
    return result


def database_builds(folder,meta):
    if folder is None:
        return {}
    info = read_json(folder/"host.json")
    for key in ("holdout","cpu_ids"):
        must(info[key] == meta[key], f"Database {key} mismatch")
    must(meta["scripts"]["postgis.py"] == info["program"], "Database loader changed")
    src = folder/"builds.jsonl"
    raw = src.read_bytes() if src.exists() else gzip.decompress(Path(str(src)+".gz").read_bytes())
    must(hashlib.sha256(raw).hexdigest()==meta["db_build"],"Different database measurements")
    records = [json.loads(line) for line in raw.splitlines()]
    result = {}
    for engine,tables in meta["tables"].items():
        tile = int(engine.split("-")[1])
        result[engine] = {}
        for raster,table in tables.items():
            builds = sorted([r for r in records if r["tile"] == tile and r["raster"] == raster],key=lambda r:r["rep"])
            must([r["rep"] for r in builds] == list(range(1,REG["secondary"]["compile_reps"]+1))
                 and all(r["status"]=="ok" and r["sha256"]==MANIFEST["rasters"][raster]["sha256"]
                         and r["cpus"]==1 and r["fingerprint"]==table["fingerprint"] for r in builds)
                 and builds[-1]["table"]==table["table"], "Cannot match database builds to timed table")
            result[engine][1,raster] = dict(costs=[r["ms"] for r in builds],bytes=builds[-1]["bytes"],
                                             original=MANIFEST["rasters"][raster]["bytes"])
    return result


def cog_builds(folder, meta, *, repacked=REPACKED, settings=None):
    """Require the retained TIFF to come from the full registered build ledger."""
    info = read_json(folder/"host.json")
    if settings is not None:
        must(info.get("settings")==settings, "Different repack settings")
    for key in ("holdout", "cpu_ids"):
        must(info[key] == meta[key], f"Different {key} for the COG")
    if meta.get("category")=="nested":
        from nested import COG_BUILDER
        must(meta["cog_builder"]==COG_BUILDER==info["program"],"Different nested repack")
    else:
        must(meta["scripts"]["retile.py"] == info["program"], "Different repacking script")
    records = list(rows(folder/"builds.jsonl"))
    result = {}
    for path, digest in meta["cog_files"].items():
        cpu, grid = path.split("/")
        data = MANIFEST["rasters"][grid]
        batch = sorted([r for r in records if r["raster"] == grid and r["cpus"] == int(cpu)],
                       key=lambda r:r["rep"])
        must([r["rep"] for r in batch] == list(range(1, REG["secondary"]["compile_reps"]+1))
             and all(r["status"]=="ok" and r["source"]==data["sha256"] for r in batch)
             and batch[-1]["sha256"]==digest, "Missing or inconsistent COG build")
        result[int(cpu),grid] = dict(costs=[r["ms"] for r in batch], bytes=batch[-1]["bytes"],
                                    original=data["bytes"])
    return {key:result for key in meta["engines"] if key in repacked}


def crossovers(group, competitors, builds, folder, name, cpu, meta, *, raster=None):
    if raster is None:
        raster = CASES[name]["raster"]
    eligible = [r for r in competitors if group[r][1] and not group[r][0]["index"]]
    fastest = min(eligible, key=lambda k:group[k][0]["ms"]) if eligible else None
    boundary = meta["boundary"]
    scope = ("local build only, excludes upload" if boundary.startswith("http") else
             "local build, excludes object setup" if boundary == "resident" else
             "local build, unconstrained" if boundary == "constrained" else "local build")
    # The archived fixed-zone builder returns the intersection of two sets.
    # Preserve the declared order of prepared operators across Python hash seeds.
    order = [k for k in builds if k not in CACHED] + [k for k in CACHED if k in builds]
    for key in order:
        records = builds[key]
        indexed = group.get(key)
        b = records.get((cpu,name if key in CACHED else raster))
        if not (b and indexed and indexed[1]):
            continue
        others = ["skarve", fastest]
        cost_scope = "database load and index, excludes server startup" if key.startswith("postgis-") else scope
        if "skarve-carve" in group:
            others.append("skarve-carve")
        if key == "skarve-preload-skv":
            others.append("skarve-preload")
        if key == "skarve-rsi":
            cost_scope = "source-bound summaries, original raster required, open and registration per call"
        if key == "numpy-integral":
            others.append("numpy-direct")
        if key == "prefix-map":
            others.append("prefix-direct")
        if key in REPACKED:
            others.append(key.removesuffix("-cog"))
            cost_scope = "lossless COG conversion from original TIFF, excludes post-build verification"
        if meta.get("owned_cog"):
            cost_scope = "SKV built from the existing COG, excludes post-build verification"
        if key in CACHED:
            others.append(BURN_FRESH if key == BURN_INDEX else key.split("-")[0])
            storage = ("RAM, no disk file" if key.endswith("-ram") else
                       "Parquet on disk" if key == BURN_INDEX else "NPZ on disk")
            cost_scope = f"fixed zones and grid in {storage}, original bytes refer to polygons"
        for other in dict.fromkeys(others):
            direct = group.get(other)
            if direct and direct[1]:
                yield dict(series=folder.name, case=name, cpus=cpu, stage=meta["stage"], target=key,
                           boundary=boundary, alternative=other, rtt_ms=meta.get("rtt_ms"), cost_scope=cost_scope,
                           bytes=b["bytes"], original=b["original"],
                           **crossover(b["costs"], indexed[1], direct[1]))


def analyze(folder, build=None, complete_only=False, integral=None, database=None, operators=None, rsi=None, cog=None):
    meta = read_json(folder / "host.json")
    if meta.get("category") == "discrete":
        from discrete import analyze_discrete
        return analyze_discrete(folder,meta)
    if meta.get("category") == "many-zones":
        from million import analyze_scale
        return analyze_scale(folder,meta)
    if meta.get("category") == "sessions":
        from session_review import analyze_sessions
        return analyze_sessions(folder,meta)
    validate(meta)
    extra = {}
    if meta.get("category")=="higher":
        from higher import DESIGN
        extra = DESIGN
    elif meta.get("category")=="percentiles":
        from rank_oracle import DESIGN
        extra = DESIGN
    elif meta.get("category")=="grid":
        from changing import DESIGN
        extra = DESIGN
    elif meta.get("category")=="nested":
        from nested import DESIGN
        extra = DESIGN
    integral_key = "prefix-map" if "prefix-map" in meta["engines"] else "numpy-integral"
    builds = {"skarve-skv":verified_builds(build, meta), integral_key:integral_builds(integral,meta)}
    if "skarve-carve-skv" in meta["engines"]:
        builds["skarve-carve-skv"] = builds["skarve-skv"]
    if "skarve-preload-skv" in meta["engines"]:
        builds["skarve-preload-skv"] = builds["skarve-skv"]
    if rsi:
        builds["skarve-rsi"] = verified_builds(rsi,meta,"rsi")
    builds.update(database_builds(database,meta))
    if cog:
        builds.update(cog_builds(cog,meta))
    if operators:
        from operator_builds import checked
        builds.update(checked(operators,meta))
    by_engine = defaultdict(list)
    trials = rows(folder/"trials.jsonl")
    if meta.get("category")=="nested":
        from nested import check_schedule
        trials = check_schedule(meta,trials)
    for r in trials:
        name, cpus, engine = r["workload"],r["cpus"],r["engine"]
        must(name in meta["cases"] and cpus in meta["cpus"] and engine in meta["engines"],
             "Result was not scheduled on this host")
        by_engine[name,cpus,engine].append(r)
    summaries, contrasts, costs, triggers = [], [], [], set()
    stage = meta["stage"]
    for name in meta["cases"]:
        for cpu in meta["cpus"]:
            if complete_only and any(len(by_engine[name,cpu,k]) < meta["pairs"]+1 for k in meta["engines"]):
                continue
            group = {k:summarize(folder.name, meta, name, cpu, k, by_engine[name,cpu,k],
                                 batch=extra.get(name)) for k in meta["engines"]}
            if name in extra:
                spec = extra[name]
                for cell,_ in group.values():
                    cell.update(label=spec["label"],profile=spec["profile"],mode=spec["mode"],
                                zones=spec["count"],bands=spec["bands"])
            summaries.extend(r for r,_ in group.values())
            array_targets = [k for k in ARRAYS if k.startswith("skarve-")]
            targets = [k for k in (*PLAN["targets"],*CARVE,*PRELOAD,*array_targets,"skarve-cog") if k in group]
            if meta.get("category")=="decoded":
                from decoded import SKARVE
                targets = [k for k in SKARVE if k in group]
            if meta.get("category")=="response":
                from response import TARGETS
                targets = list(TARGETS)
            competitors = [k for k in meta["engines"] if k not in targets]
            for target in targets:
                rivals = list(competitors)
                if meta.get("category")=="decoded":
                    rivals.extend(targets[:targets.index(target)])
                if target != "skarve" and "skarve" in group:
                    rivals.append("skarve")
                if target in ("skarve-rsi","skarve-carve-skv") and "skarve-carve" in group:
                    rivals.append("skarve-carve")
                if target=="skarve-preload-skv":
                    rivals.extend(r for r in ("skarve-skv","skarve-preload") if r in group)
                if target=="skarve-skv" and "skarve-cog" in group:
                    rivals.append("skarve-cog")
                if target=="skarve-memory":
                    rivals.append("skarve-skv")
                for rival in rivals:
                    item = contrast(group[target], group[rival], stage)
                    contrasts.append(item)
                    if triggered(item):
                        triggers.add(name)
            costs.extend(crossovers(group, competitors, builds, folder, name, cpu, meta,
                                    raster=extra[name]["raster"] if name in extra else None))
    return dict(name=folder.name, commit=meta["commit"], cells=summaries, pairs=contrasts, costs=costs,
                confirmation=sorted(triggers))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--build", type=Path)
    parser.add_argument("--integral-build", type=Path)
    parser.add_argument("--db-build", type=Path)
    parser.add_argument("--operator-build", type=Path)
    parser.add_argument("--rsi-build", type=Path)
    parser.add_argument("--cog-build", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--complete-only", action="store_true", help="Monitor complete blocks during a run")
    args = parser.parse_args()
    report = analyze(args.folder, args.build, args.complete_only, args.integral_build, args.db_build,
                     args.operator_build, args.rsi_build, args.cog_build)
    if args.out:
        must(not args.complete_only, "Do not publish partial results")
        args.out.write_text(json.dumps(report,indent=2,allow_nan=False)+"\n")
    print("cells", dict(Counter(x["status"] for x in report["cells"])))
    print("pairs", dict(Counter(x["verdict"] for x in report["pairs"])))
    print("confirmation", report["confirmation"])


if __name__ == "__main__":
    main()
