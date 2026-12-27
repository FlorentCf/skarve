"""Public-runner review tables. The downloadable artifacts retain full precision and counters."""
from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import json
from pathlib import Path
import shutil

from evidence import analyze, read_json, rows
from run import sha

def notice(title, msg):
    def escape(value):
        return str(value).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    title = escape(title).replace(",", "%2C").replace(":", "%3A")
    print(f"::notice title={title}::{escape(msg)}")


def value(x):
    return "—" if x is None else f"{x:.8g}"


def full_receipt(meta):
    """Keep enough identity information to check the original program without the archive."""
    import cogzilla
    from importlib.metadata import version
    root = Path(__file__).resolve().parent
    lib, = Path(cogzilla.__file__).parent.glob("_cogzilla*.so")
    keys = ("scripts","reference","engines","cases","cpus","pairs","stage","boundary","cache_mib",
            "registration","python")
    return dict(**{k:meta[k] for k in keys},cogzilla=version("cogzilla"),module=sha(lib),
                source=read_json(root/"env/sources.json")["cogzilla"]["sha256"],
                r_lock=sha(root/"env/r-linux-64.lock"),gdal_lock=sha(root/"env/gdal-linux-64.lock"))


def install_spatial(folder):
    """Keep normal signature verification and fail on an unexpected version."""
    import duckdb
    from discrete_sql import standard_install

    if duckdb.__version__ != "2.0.1":
        raise ValueError("Unexpected DuckDB version")
    with duckdb.connect() as db:
        receipt = standard_install(db, "spatial")
        path, = db.execute("SELECT install_path FROM duckdb_extensions() WHERE extension_name='spatial'").fetchone()
        dest = folder / "spatial.duckdb_extension"
        shutil.copyfile(path, dest)
        if sha(dest) != receipt["sha256"]:
            raise ValueError("Spatial module changed")
    (folder/"spatial.json").write_text(json.dumps(dict(duckdb=duckdb.__version__, **receipt))+"\n")


def replication(folder, budget=None, expected=None, source=None):
    build = folder/"indexes"
    run = folder/"paired"
    meta = read_json(run/"host.json")
    if expected is not None:
        if not (meta["commit"] == expected == (folder/"engine.txt").read_text().strip()
                and budget in (1,4) and source and source.isdigit()):
            raise ValueError("Unexpected archived engine or source")
        if budget == 4:
            notice("Reviewed holdout source", json.dumps(dict(source=int(source), engine=expected,
                   driver=(folder/"driver.txt").read_text().strip(), sha256=sha(run/"trials.jsonl"))))
    prefixes = folder/"rows" if "prefix-map" in meta["engines"] else None
    transfer_inputs = (folder/"transfer.json").is_file()
    if transfer_inputs:
        import transfer
        if not prefixes or meta["cases"]!=list(transfer.CASES):
            raise ValueError("Unexpected WorldPop transfer driver")
    tiles = folder/"tiles" if "skarve-cog" in meta["engines"] else None
    operators = folder/"operators" if "extractrs-ram" in meta["engines"] else None
    versions = "controlledburn-033" in meta["engines"]
    report = analyze(run, build, integral=prefixes,cog=tiles,operators=operators)
    lines = [f"Engine {meta['commit']} • {meta['cpu_model']} • CPUs {meta['cpu_ids']}",
             f"Library SHA-256 {meta['library_sha256']}", f"Holdout SHA-256 {meta['holdout']}",
             f"Trials SHA-256 {sha(run/'trials.jsonl')}",
             "Index build • CPUs • raster • ms • bytes"]
    for row in rows(build/"builds.jsonl"):
        lines.append(f"{row['rep']} {row['cpus']} {row['raster']} {value(row.get('ms'))} "
                     f"{row.get('bytes')} {row['status']}")
    if transfer_inputs and budget!=1:
        # Nine case tables plus one host and preparation table per step.
        lines.append(transfer.PREFIX_COSTS)
        for row in rows(prefixes/"builds.jsonl"):
            lines.append(f"{row['rep']} {row['cpus']} {row['raster']} {value(row['ms'])} "
                         f"{row['bytes']} {row['status']}")
        if len("\n".join(lines).encode())>3900:
            raise ValueError("Source or index receipts too large")
    if budget != 1:
        notice("Replication host and build costs", "\n".join(lines))
    if tiles and budget==1:
        info = full_receipt(meta)
        info.pop("r_lock")
        info.update(files=meta["cog_files"], builds=sha(tiles/"builds.jsonl"), conversion=read_json(tiles/"host.json"))
        raw = json.dumps(info,separators=(",",":"))
        if len(raw.encode())>4060:
            raise ValueError("COG metadata too large")
        notice("COG sources and readers",raw)
    if tiles and budget==4:
        lines = ["COG builds • CPUs • raster • ms • bytes"]
        for row in rows(tiles/"builds.jsonl"):
            lines.append(f"{row['rep']} {row['cpus']} {row['raster']} {value(row['ms'])} "
                         f"{row['bytes']} {row['status']}")
        notice("COG conversion costs","\n".join(lines))
    if operators:
        import fixed_review
        fixed_review.emit(meta,operators,budget,notice)
    if ((folder/"terrain.json").is_file() or transfer_inputs or operators or versions) and budget==1:
        for r in rows(run/"trials.jsonl"):
            if not r.get("ok"):
                continue
            expected_mask = meta["cpu_ids"][:r["cpus"]]
            if (r.get("assigned_cpus") != expected_mask or not r.get("observed_cpus")
                    or not set(r["observed_cpus"]) <= set(expected_mask)):
                raise ValueError("Missing or unexpected CPU assignment")
    if versions and budget==1:
        import rust_review
        notice(rust_review.HEADER,rust_review.receipt(meta))
    if ((folder/"terrain.json").is_file() or transfer_inputs) and budget==1:
        info = full_receipt(meta)
        info.pop("r_lock")
        title="Terrain program receipts and verified CPU assignments"
        if transfer_inputs:
            title=transfer.PROGRAM
            info.update(prefix_builds=sha(prefixes/"builds.jsonl"),skv_builds=sha(build/"builds.jsonl"))
        raw = json.dumps(info,separators=(",",":"))
        if len(raw.encode())>4060:
            raise ValueError("Supplemental metadata too large")
        notice(title,raw)
    elif "cogzilla" in meta["engines"] and not tiles and budget==1:
        # Nine case tables plus one header per job step.
        info = json.dumps(full_receipt(meta),separators=(",",":"))
        if len(info.encode())>4060:
            raise ValueError("Replication identity too large")
        notice("Full-roster program and package receipts",info)
    if meta["boundary"] in ("cli","cli-geojson") and budget != 1:
        receipt = {key:meta[key] for key in ("boundary","binary_sha256","exact_sha256","gdal_sha256",
                                              "meter_sha256","program","cache_mib")}
        if meta["boundary"] == "cli-geojson":
            receipt["terrio_sha256"] = meta["terrio_sha256"]
        notice("Native command receipts", json.dumps(receipt, separators=(",",":")))
    if prefixes and not transfer_inputs and budget != 1:
        receipt = read_json(folder/"spatial.json")
        if receipt["sha256"] != meta["duck_sha256"]["spatial.duckdb_extension"]:
            raise ValueError("Installed module and study differ")
        details = dict(spatial=receipt, grid=meta["grid_sha256"], coverage=meta["coverage_sha256"],
                       prefixes=sha(prefixes/"builds.jsonl"))
        lines = [json.dumps(details, separators=(",",":")), "Row prefix builds • CPUs • raster • ms • bytes"]
        for row in rows(prefixes/"builds.jsonl"):
            lines.append(f"{row['rep']} {row['cpus']} {row['raster']} {value(row.get('ms'))} "
                         f"{row.get('bytes')} {row['status']}")
        notice("Additional libraries and prefix costs", "\n".join(lines))
    times = defaultdict(dict)
    for r in rows(run/"trials.jsonl"):
        if r["rep"] and r.get("status") == "ok":
            times[r["workload"],r["cpus"],r["engine"]][r["rep"]] = r["time_ms"]
    for name in meta["cases"]:
        lines = ["CPUs | configuration | median ms | max RSS MiB | median CPU ms | "
                 "max scaled error | individual paired ms in round order"]
        for c in report["cells"]:
            if c["case"] != name or (budget is not None and c["cpus"] != budget):
                continue
            start = f"{c['cpus']} | {c['engine']} | "
            if not c["eligible"]:
                lines.append(start+f"excluded | {c['completed']}/{c['planned']} | {str(c['reason'])[:130]}")
                continue
            batch = times[name,c["cpus"],c["engine"]]
            series = " ".join(value(batch[i]) for i in range(1,c["planned"]+1))
            cols = ("ms","rss_mib","cpu_ms","max_scaled")
            if meta["boundary"]=="cli-geojson":
                cols += ("output_bytes",)
            lines.append(start+" | ".join(value(c[k]) for k in cols)+" | "+series)
        if meta["boundary"]=="cli-geojson":
            lines[0]=lines[0].replace("individual paired","median output bytes | individual paired")
        title = "Holdout replication · "+name
        message = "\n".join(lines)
        if len(message.encode()) > 4060:
            raise ValueError("Use separate steps for each CPU budget to keep the full record")
        notice(title if budget is None else f"{title} · {budget} CPU", message)
    if expected is None:
        (folder/"analysis.json").write_text(json.dumps(report,indent=2,allow_nan=False)+"\n")


def gate_line(row):
    if not row:
        return "absent"
    status = "pass" if row.get("passed") is True else "failed"
    reason = (row.get("sample_mismatches") or [row.get("error") or ""])[0]
    return (f"{status} • {row.get('mismatch_count',0)} mismatches, {row.get('null_mismatches',0)} null, "
            f"{row.get('compared_slots','?')} slots • {str(reason)[:210]}")


def history(folder, expected):
    """Read data files only. Do not execute anything from the downloaded archive."""
    checks = read_json(folder/"correctness.json")
    host = read_json(folder/"host_info.json")
    if host["skarve_git_sha"] != expected:
        raise ValueError("Artifact engine does not match the recorded SHA")
    lines = [f"Engine {expected} • {host.get('competitor_versions')}",
             "Correctness SHA-256 "+sha(folder/"correctness.json")]
    synthetic = checks["synthetic_oracle"]["engines"]
    for name in ("skarve-native","skarve-skv","exactextract-feature","exactextract-raster",
                 "gdal-zonal-frac-feature","gdal-zonal-frac-raster","terra-exact"):
        row = synthetic.get(name,{})
        lines.append("Synthetic "+name+" "+gate_line(row))
        if row.get("quartiles"):
            lines.append("Rank "+name+" "+gate_line(row["quartiles"]))
    real = checks["real_checks"]
    for cid, engines in real.items():
        lines.append(cid+" terra-exact "+gate_line(engines.get("terra-exact")))
    for name, row in real.get("worldcover_10m_scale10km",{}).items():
        if row.get("passed") is False and name != "terra-exact":
            lines.append("WorldCover "+name+" "+gate_line(row))
    raw = folder/"raw_results.jsonl"
    if raw.exists():
        records = list(rows(raw))
        failures = Counter(r["engine"] for r in records if r.get("ok") is not True)
        rejected = Counter(r["engine"] for r in records if (r.get("gate") or {}).get("accepted") is False)
        slots = Counter((r["bench_id"],r["engine"],r["rep"]) for r in records)
        if (folder/"plan.json").exists():
            plan = read_json(folder/"plan.json")
            expected_slots = {(p["bench_id"],k,i) for p in plan for k,_ in p["engines"] for i in range(p["reps"])}
            missing = len(expected_slots-set(slots))
            unexpected = len(set(slots)-expected_slots)
        else:
            plan = {r["bench_id"] for r in records}
            missing = unexpected = "unknown"
        lines.extend(["Raw SHA-256 "+sha(raw),
                      f"{len(plan)} workloads, {len(records)} trials, {missing} missing, "
                      f"{unexpected} unexpected, {sum(slots.values())-len(slots)} duplicated",
                      f"Runtime failures {dict(failures)}, numerical rejections {dict(rejected)}, "
                      f"without per-call gate {sum('gate' not in r for r in records)}"])
    notice("Archived gates · "+folder.name, "\n".join(lines))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--expected-engine", help="When supplied review earlier SOTA artifacts")
    parser.add_argument("--install-spatial", action="store_true")
    parser.add_argument("--budget", type=int, choices=[1,4])
    parser.add_argument("--source")
    args = parser.parse_args()
    if args.install_spatial:
        install_spatial(args.folder)
    elif args.expected_engine and not args.source:
        files = sorted(args.folder.rglob("correctness.json"))
        if not files:
            raise FileNotFoundError("No accuracy record in the selected artifact")
        for path in files:
            history(path.parent, args.expected_engine)
    else:
        replication(args.folder, args.budget, args.expected_engine, args.source)
