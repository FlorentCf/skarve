"""Compact review notes for the manual public-runner benchmark. See the artifact for raw calls."""
from __future__ import annotations

import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
import statistics

from analyze_and_report import accuracy_issue
from correctness import finite_number


def notice(title, msg):
    # Workload names and error samples are data, never runner commands.
    def escape(x):
        return str(x).replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
    title = escape(title).replace(",", "%2C").replace(":", "%3A")
    print(f"::notice title={title}::{escape(msg)}")


def gate_summary(checks):
    for case, results in [("synthetic", checks["synthetic_oracle"]["engines"]),
                          *checks["real_checks"].items()]:
        lines = []
        for engine, row in results.items():
            label = "pass" if row.get("passed") else ("discrete" if row.get("ok") and
                                                      row.get("passed") is None else "excluded")
            detail = ""
            if label == "excluded":
                detail = str((row.get("sample_mismatches") or [row.get("error", "")])[0])[:180]
            elif row.get("max_abs_err"):
                detail = f"largest absolute error {max(row['max_abs_err'].values()):.5g}"
            if "quartiles" in row:
                detail += f" · rank discrepancies {row['quartiles'].get('mismatch_count', '?')}"
            lines.append(f"{engine} {label} {detail}".rstrip())
        notice("Agreement · " + case, "\n".join(lines))


def interval(values):
    ratios = sorted(values)
    n = len(ratios)
    k = 0
    for i in range(1, n//2 + 1):
        if 2 * sum(math.comb(n, j) for j in range(i)) <= 0.05 * 2**n:
            k = i
    if k:
        return f"{statistics.median(ratios):.5g} [{ratios[k-1]:.5g}, {ratios[-k]:.5g}]"
    return "too few pairs"


def complete(rows, checks):
    if not rows:
        return "absent"
    first = rows[0]
    n = first["planned_reps"]
    if sorted(r["rep"] for r in rows) != list(range(n)):
        return "incomplete"
    for r in rows:
        if not r.get("ok"):
            return str(r.get("error") or "failed")[:130]
        if r.get("warmup_failed"):
            return "warm-up failed"
        gate = r.get("gate") or {}
        if gate.get("accepted") is not True:
            sample = (gate.get("sample") or [""])[0]
            return f"{gate.get('reason', 'unverified')} {sample}"[:190]
        if not all(finite_number(r.get(key)) and r[key] > 0 for key in ("compute_wall_ms", "process_wall_ms")):
            return "invalid time"
    return accuracy_issue(checks, first["dataset_id"], first["engine"], first["stat_profile"])


def workload_note(group, checks):
    anchor = next((name for name in ("skarve-native", "skarve-native-http-default") if name in group), None)
    reference = group.get(anchor, [])
    valid = not complete(reference, checks)
    lines = ["Each row gives paired calls, median compute and process ms, peak MiB, CPU ms, "
             "then compute ratio to direct Skarve [pointwise 95% sign interval]. "
             "Ratios below one favor the row. No ratio across CPU or inclusion classes."]
    for name in sorted(group):
        rows = group[name]
        issue = complete(rows, checks)
        good = [r for r in rows if r.get("ok") and r.get("compute_wall_ms")]

        def med(key):
            values = [r[key] for r in good if finite_number(r.get(key))]
            return f"{statistics.median(values):.6g}" if values else "—"
        label = " ".join(med(k) for k in ("compute_wall_ms", "process_wall_ms", "peak_rss_mib", "cpu_ms"))
        detail = ""
        if issue:
            detail = "excluded " + issue
        elif (name != anchor and valid and
              reference[0]["accuracy_class"] == rows[0]["accuracy_class"]):
            denominator = {r["rep"]: r["compute_wall_ms"] for r in reference}
            detail = interval([r["compute_wall_ms"]/denominator[r["rep"]] for r in rows])
        http = [r["http_metrics"] for r in good if r.get("http_metrics")]
        if http:
            detail += (f" · {statistics.median(h['total_requests'] for h in http):g} requests "
                       f"{statistics.median(h['body_bytes'] for h in http):g} bytes")
        lines.append(f"{name} {len(good)}/{rows[0]['planned_reps']} {label} {detail}".rstrip())
    return "\n".join(lines)


def report(folder):
    if not (folder/"correctness.json").exists():
        notice("Missing gate", "The correctness stage did not produce its report.")
        return
    checks = json.loads((folder/"correctness.json").read_text())
    gate_summary(checks)
    if not (folder/"host_info.json").exists():
        return
    h = json.loads((folder/"host_info.json").read_text())
    notice("Runner and dependencies", f"{h['skarve_git_sha']} · {h['host']['cpu_model']} · "
           f"{h['host']['affinity']} · {h['rustc']} · linked GDAL {h['skarve_linked_gdal']} · "
           f"competitors {h['competitor_versions']}")
    prep = json.loads((folder/"skv_preparation.json").read_text())["artifacts"]
    notice("Index preparation", "\n".join(f"{key} " + " ".join(f"{k}={v}" for k, v in data.items()
           if finite_number(v)) for key, data in prep.items()))
    if not (folder/"raw_results.jsonl").exists():
        return
    grouped = defaultdict(lambda: defaultdict(list))
    with (folder/"raw_results.jsonl").open() as stream:
        for line in stream:
            r = json.loads(line)
            grouped[r["bench_id"]][r["engine"]].append(r)
    for job in json.loads((folder/"plan.json").read_text()):
        key = job["bench_id"]
        rows = grouped[key]
        missing = [eng for eng, _ in job["engines"] if eng not in rows]
        detail = workload_note(rows, checks)
        if missing:
            detail += "\nMissing engines " + ", ".join(missing)
        notice("Paired workload · " + key, detail)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    report(parser.parse_args().out)
