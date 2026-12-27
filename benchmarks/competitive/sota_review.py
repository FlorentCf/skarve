"""Review a complete rigorous Belgian shard using data files only, never code from the artifact."""
from __future__ import annotations

import argparse
from collections import defaultdict
import json
from pathlib import Path
import random
import re
from statistics import median
import sys

from evidence import must, read_json, rows
from run import sha
from runner_review import notice

sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"sota"))
from run_sota import stable_seed
from run_summary import complete
from correctness import finite_number
from dispatch import ENGINE_META


def clean(text):
    text = re.sub(r"https?://\S+|(?:/[^ ]+){2,}", "[path]", str(text))
    return " ".join(text.replace("|"," ").split())[:154]


def audit_order(plan, records, warm=False):
    """Match every planned slot including recorded failures and initialization attempts."""
    by_key = {}
    groups = defaultdict(list)
    for row in records:
        key = (row["bench_id"],row["rep"],row["engine"])
        must(key not in by_key,"Duplicate trial in archive")
        by_key[key] = row
        groups[key[0],key[2]].append(row)
    for p in plan:
        names = [e for e,_ in p["engines"]]
        must(len(names)==len(set(names)) and all(e in ENGINE_META for e in names),"Unknown configuration")
        must(p["reps"]==13 and p["warmups"] in (0,1),"Different sample size")
        for i in range(p["warmups"] if warm else p["reps"]):
            order = list(names)
            random.Random(stable_seed(p["bench_id"], -1 if warm else i)).shuffle(order)
            for position,k in enumerate(order):
                key = (p["bench_id"],-1 if warm else i,k)
                row = by_key.pop(key,None)
                must(row is not None, f"Missing slot {key}")
                must(row["order"]==position and row["planned_reps"]==p["reps"],"Incorrect shuffle or sample size")
                must(row["accuracy_class"]==ENGINE_META[k]["accuracy_class"],"Different accuracy class")
                for col in ("dataset_id","stat_profile","transport","mode","band_count","zone_count"):
                    must(row[col]==p[col], "Mismatched "+col)
    must(not by_key,"Unplanned observations")
    return groups


def line_for(name, group, checks, warm, ncpu):
    group = sorted(group,key=lambda r:r["rep"])
    cpu = ncpu if name.endswith("-mt") else 1
    issue = complete(group,checks)
    if any((row.get("gate") or {}).get("accepted") is not True for row in warm):
        row = next(r for r in warm if (r.get("gate") or {}).get("accepted") is not True)
        gate = row.get("gate") or {}
        sample = (gate.get("sample") or [""])[0]
        detail = row.get("error") or gate.get("reason") or "invalid"
        issue = f"warm-up failed · {detail} {sample}"
    if issue is None and any(not r.get("answer_sha256") for r in group):
        issue = "missing answer digest"
    if issue is None and group[0]["transport"]=="metered_http" and any(
            (r.get("http_metrics") or {}).get("body_bytes",0)<=0 for r in group):
        issue = "no metered transfer"
    if name=="terra-exact" and issue is None:
        issue = "different definition, ellipsoidal cell area"
    if ENGINE_META[name]["accuracy_class"].startswith("class2") and issue is None:
        issue = "different definition, binary inclusion, shape check only"

    def stats(key, fn=median, remote=False):
        vals = [((r.get("http_metrics") or {}) if remote else r).get(key) for r in group]
        return str(fn(vals)) if all(finite_number(v) and v>=0 for v in vals) else "-"

    def series(key):
        return " ".join(str(r[key]) if finite_number(r.get(key)) else "-" for r in group)

    errors = [(r.get("gate") or {}).get("max_abs") for r in group]
    largest = str(max(max(v.values()) for v in errors)) if all(errors) else "-"
    passed = sum(r.get("ok") and r.get("gate",{}).get("accepted") is True for r in group)
    repeats = len({r.get("answer_sha256") for r in group if r.get("answer_sha256")})
    return " | ".join([name, str(cpu),str(passed),clean(issue or "ok"),stats("peak_rss_mib",max),
                       stats("cpu_ms"),stats("total_requests",remote=True),stats("body_bytes",remote=True),
                       largest,str(repeats),series("compute_wall_ms"),series("process_wall_ms")])


def table(p, measured, init, checks, ncpu):
    bid = p["bench_id"]
    keys = ("bench_id","dataset_id","zone_count","band_count","stat_profile","mode","os_cache","transport",
            "emulated_rtt_ms","warmups","title")
    lines = ["Workload | "+" | ".join(clean(p[k]) for k in keys),
             "Engine | CPUs | verified | issue | RSS max MiB | CPU ms | requests | bytes | max absolute deviation "
             "| distinct replies | compute ms by round | process ms by round"]
    for engine,_ in p["engines"]:
        lines.append(line_for(engine,measured[bid,engine],checks,init[bid,engine],ncpu))
    return "\n".join(lines)


def report(folder, expected, shard, page=0, source=None):
    info = read_json(folder/"host_info.json")
    must(info["skarve_git_sha"]==expected and info["intensity"]=="rigorous"
         and info["shard_index"]==shard and info["shard_count"]==4,"Wrong artifact or engine")
    ncpu = len(info["host"]["affinity"])
    plan = read_json(folder/"plan.json")
    checks = read_json(folder/"correctness.json")
    measured = audit_order(plan,rows(folder/"raw_results.jsonl"))
    init = audit_order(plan,rows(folder/"warmups.jsonl"),True)
    must(all(stable_seed(p["bench_id"],-5)%4==shard for p in plan),"Invalid shard")
    if page>=2:
        from belgian_calls import BLOCK, pages
        tables = pages(measured,init,source,sha(folder/"raw_results.jsonl"))
        start = (page-2)*BLOCK
        for title,body in tables[start:start+BLOCK]:
            notice(title,body)
        return
    lines = [f"Engine {expected} • shard {shard} • {info['host']['cpu_model']} • CPUs {info['host']['affinity']}",
             f"All scheduled trial and warm-up slots and randomization orders verified. Run {source}, {len(plan)} workloads.",
             f"Dependencies {info['competitor_versions']} • linked GDAL {info['skarve_linked_gdal']}"]
    for filename in ("raw_results.jsonl","warmups.jsonl","plan.json","correctness.json","skv_preparation.json"):
        lines.append(filename+" SHA-256 "+sha(folder/filename))
    lines.append("Index | build ms | verification ms | bytes | source bytes | RSS MiB | verified")
    for key,v in read_json(folder/"skv_preparation.json")["artifacts"].items():
        lines.append(key+" | "+" | ".join(str(v[k]) for k in (
            "compile_wall_ms","verify_wall_ms","skv_bytes","original_bytes","peak_rss_mib","verified_ok")))
    if page == 0:
        notice("Belgian inputs and build costs", "\n".join(lines))
    # One readable results table per workload. The public annotations endpoint
    # truncates a message at 4 KiB and a step can emit at most ten notices.
    must(len(plan) <= 18, "More review pages required")
    for p in plan[9*page:9*(page+1)]:
        details = table(p,measured,init,checks,ncpu)
        must(len(details.encode()) < 4_090, f"Results table too long for {p['bench_id']}")
        notice(f"Paired trials · {p['bench_id']} · {len(p['engines'])} configurations",details)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder",type=Path)
    parser.add_argument("--expected-engine",required=True)
    parser.add_argument("--shard",type=int,required=True)
    parser.add_argument("--page",type=int,choices=range(5),default=0)
    parser.add_argument("--source",type=int,required=True)
    args = parser.parse_args()
    report(args.folder,args.expected_engine,args.shard,args.page,args.source)
