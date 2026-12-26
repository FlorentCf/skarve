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


def replication(folder):
    build = folder/"indexes"
    run = folder/"paired"
    meta = read_json(run/"host.json")
    prefixes = folder/"rows" if "prefix-map" in meta["engines"] else None
    report = analyze(run, build, integral=prefixes)
    lines = [f"Engine {meta['commit']} • {meta['cpu_model']} • CPUs {meta['cpu_ids']}",
             f"Library SHA-256 {meta['library_sha256']}", f"Holdout SHA-256 {meta['holdout']}",
             f"Trials SHA-256 {sha(run/'trials.jsonl')}",
             "Index build • CPUs • raster • ms • bytes"]
    for row in rows(build/"builds.jsonl"):
        lines.append(f"{row['rep']} {row['cpus']} {row['raster']} {value(row.get('ms'))} "
                     f"{row.get('bytes')} {row['status']}")
    notice("Replication host and build costs", "\n".join(lines))
    if prefixes:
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
            if c["case"] != name:
                continue
            start = f"{c['cpus']} | {c['engine']} | "
            if not c["eligible"]:
                lines.append(start+f"excluded | {c['completed']}/{c['planned']} | {str(c['reason'])[:130]}")
                continue
            batch = times[name,c["cpus"],c["engine"]]
            series = " ".join(value(batch[i]) for i in range(1,c["planned"]+1))
            lines.append(start+" | ".join(value(c[k]) for k in ("ms","rss_mib","cpu_ms","max_scaled"))+" | "+series)
        notice("Holdout replication · "+name, "\n".join(lines))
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
    args = parser.parse_args()
    if args.install_spatial:
        install_spatial(args.folder)
    elif args.expected_engine:
        files = sorted(args.folder.rglob("correctness.json"))
        if not files:
            raise FileNotFoundError("No accuracy record in the selected artifact")
        for path in files:
            history(path.parent, args.expected_engine)
    else:
        replication(args.folder)
