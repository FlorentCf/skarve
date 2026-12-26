#!/usr/bin/env python3
"""Statistical analysis, scientific report (REPORT.md), and standalone interactive
HTML dashboard (dashboard.html) generator from raw SOTA benchmark recordings.

Uses only Python 3.12 stdlib so it runs identically in CI and locally.
Every number displayed originates strictly from recorded measurement files.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import csv
import datetime
import json
import math
from pathlib import Path
import random
import statistics

from correctness import finite_number
from dispatch import ENGINE_META

BOOTSTRAP_SAMPLES = 10_000
BOOT_SEED = 20261221
MIN_CI_PAIRS = 6

REAL_CHECKS = {
    "worldcover_10m_cog": ("worldcover_10m_scale10km",),
    "copernicus_dem_30m_utm": ("copernicus_dem_medium12km", "copernicus_dem_admin_batch"),
    "worldpop_bel_100m": ("worldpop_100m_medium15km",),
    "worldpop_bel_20band": ("worldpop_20band_medium15km",),
}
LOCAL_READER = {
    "skarve-native-http-default": "skarve-native",
    "skarve-native-http-tuned": "skarve-native",
    "skarve-skv-http": "skarve-skv",
    "skarve-skv-rowgroup-http": "skarve-skv-rowgroup",
}


def accuracy_issue(checks: dict, dataset: str, engine: str, profile: str = "standard5") -> str | None:
    """Reconstruct eligibility from the checks, including in archived summaries."""
    meta = ENGINE_META.get(engine)
    if not meta:
        return "Unknown engine"
    reader = LOCAL_READER.get(engine, engine)
    ids = REAL_CHECKS.get(dataset, ())
    if reader == "skarve-skv-rowgroup" and dataset == "worldpop_bel_20band":
        ids = ("worldpop_20band_rowgroup",)
    if not ids:
        return "No real check for this dataset"
    # HTTP changes transport, MT changes scheduling and row groups
    # change layout. Each still needs its reader's synthetic pass.
    oracle = {"skarve-native-mt": "skarve-native", "skarve-skv-mt": "skarve-skv",
              "skarve-skv-rowgroup": "skarve-skv"}.get(reader, reader)
    result = checks.get("synthetic_oracle", {}).get("engines", {}).get(oracle, {})
    if profile == "quantile" and meta["accuracy_class"].startswith("class1_"):
        ranks = result.get("quartiles")
        if not isinstance(ranks, dict) or ranks.get("passed") is not True:
            return f"Missing or failed inverted-CDF quartile check for {oracle}"
    if meta["family"] == "skarve":
        if result.get("passed") is not True or result.get("ok") is False:
            return f"Missing or failed synthetic check for {oracle}"
        failed = checks.get("class1_disqualified", {})
        # A historical run may have continued after a failure. Keep the
        # failure tied to the affected dataset, except for the shared oracle.
        if any(cid in failed.get(name, ()) for name in (engine, reader, oracle)
               for cid in ("synthetic_oracle", *ids)):
            return "Skarve failed an applicable correctness check"
    for cid in ids:
        if reader == "terra-exact" and cid == "copernicus_dem_admin_batch":
            continue  # terra has only a single-zone check
        info = checks.get("real_checks", {}).get(cid, {}).get(reader, {})
        if meta["accuracy_class"].startswith("class1_"):
            if info.get("passed") is not True or info.get("ok") is False:
                return f"Missing or failed {cid} check for {reader}"
        elif info.get("passed") is False or info.get("ok") is False:
            return f"Invalid {cid} result for {reader}"
    return None


def percentile(vals: list[float], p: float) -> float:
    if not vals:
        return float("nan")
    s = sorted(vals)
    if len(s) == 1:
        return s[0]
    k = (len(s) - 1) * p
    f = math.floor(k)
    c = math.ceil(k)
    if f == c:
        return s[int(k)]
    return s[f] * (c - k) + s[c] * (k - f)


def geom_mean(vals: list[float]) -> float | None:
    pos = [v for v in vals if v is not None and v > 0 and math.isfinite(v)]
    if not pos:
        return None
    return math.exp(sum(math.log(v) for v in pos) / len(pos))


def paired_bootstrap_ratio_ci(
    comp_by_rep: dict[int, float],
    ref_by_rep: dict[int, float],
    *,
    n_boot: int = BOOTSTRAP_SAMPLES,
) -> dict | None:
    """Paired within-runner speedup = comp / ref across matched repetition indices."""
    reps = sorted(set(comp_by_rep.keys()) & set(ref_by_rep.keys()))
    if len(reps) < 2 or not all(finite_number(t) and t > 0
                                for r in reps for t in (comp_by_rep[r], ref_by_rep[r])):
        return None
    ratios = [comp_by_rep[r] / ref_by_rep[r] for r in reps]
    if not all(math.isfinite(x) and x > 0 for x in ratios):
        return None
    med = statistics.median(ratios)
    if not math.isfinite(med):
        return None
    # Even the entire sample range covers a continuous population median
    # with probability just 1 - 2**(1-n). For n <= 5 that is below 95%.
    if len(ratios) < MIN_CI_PAIRS:
        return {"n_pairs": len(ratios), "median_ratio": med, "ci95_low": None,
                "ci95_high": None, "verdict": "inconclusive"}
    rng = random.Random(BOOT_SEED)
    n = len(ratios)
    boots = []
    for _ in range(n_boot):
        sample = [ratios[rng.randrange(n)] for _ in range(n)]
        boots.append(statistics.median(sample))
    boots.sort()
    lo = boots[int(0.025 * n_boot)]
    hi = boots[int(0.975 * n_boot)]
    if lo > 1.0:
        verdict = "win"
    elif hi < 1.0:
        verdict = "loss"
    else:
        verdict = "inconclusive"
    return {
        "n_pairs": n,
        "median_ratio": med,
        "ci95_low": lo,
        "ci95_high": hi,
        "verdict": verdict,
    }


def log_log_slope(xs: list[float], ys: list[float]) -> dict | None:
    pts = [(math.log(x), math.log(y)) for x, y in zip(xs, ys) if x > 0 and y > 0]
    if len(pts) < 3:
        return None
    lx = [p[0] for p in pts]
    ly = [p[1] for p in pts]
    mx = sum(lx) / len(lx)
    my = sum(ly) / len(ly)
    sxx = sum((x - mx) ** 2 for x in lx)
    if sxx == 0:
        return None
    sxy = sum((x - mx) * (y - my) for x, y in pts)
    slope = sxy / sxx
    intercept = my - slope * mx
    ss_res = sum((y - (slope * x + intercept)) ** 2 for x, y in pts)
    ss_tot = sum((y - my) ** 2 for y in ly)
    r2 = 1.0 - (ss_res / ss_tot) if ss_tot > 0 else 1.0
    return {"slope": round(slope, 3), "r2": round(r2, 4), "n": len(pts)}


def load_all(out_dir: Path) -> tuple[dict, dict, dict, dict, list[dict]]:
    host_info = json.loads((out_dir / "host_info.json").read_text())
    manifest = json.loads((out_dir / "dataset_manifest.json").read_text())
    skv_prep = json.loads((out_dir / "skv_preparation.json").read_text())
    correctness = json.loads((out_dir / "correctness.json").read_text())
    raw = []
    for line in (out_dir / "raw_results.jsonl").read_text().splitlines():
        if line.strip():
            raw.append(json.loads(line))
    return host_info, manifest, skv_prep, correctness, raw


def analyze(out_dir: Path) -> dict:
    host_info, manifest, skv_prep, correctness, raw = load_all(out_dir)

    # Group raw records by bench_id -> engine -> list[rec]
    by_bench: dict[str, dict[str, list[dict]]] = defaultdict(lambda: defaultdict(list))
    bench_meta: dict[str, dict] = {}
    for rec in raw:
        bid = rec["bench_id"]
        by_bench[bid][rec["engine"]].append(rec)
        if bid not in bench_meta:
            bench_meta[bid] = {
                k: rec[k]
                for k in (
                    "bench_id", "category", "title", "dataset_id", "workload_id",
                    "mode", "stat_profile", "bands", "band_count", "zone_count",
                    "estimated_cells_total", "os_cache", "transport",
                    "emulated_rtt_ms", "notes",
                )
            }

    workloads_summary = {}
    csv_rows = []

    for bid, eng_map in by_bench.items():
        bmeta = bench_meta[bid]
        # The runner schedules every participant once per repetition.
        # Older raw recordings have no planned count, so use the union.
        expected = {r["rep"] for group in eng_map.values() for r in group}
        engines_agg = {}
        for eng, recs in eng_map.items():
            ok_recs, fail_recs = [], []
            for r in recs:
                ms = r.get("compute_wall_ms")
                if r.get("ok") is True and finite_number(ms) and ms > 0:
                    ok_recs.append(r)
                else:
                    fail_recs.append(r)
            issue = accuracy_issue(correctness, bmeta["dataset_id"], eng, bmeta["stat_profile"])
            for record in recs:
                if record.get("warmup_failed"):
                    issue = issue or "Warm-up failed or disagreed"
                if record.get("ok") and "gate" in record and record["gate"].get("accepted") is not True:
                    issue = issue or record["gate"].get("reason") or "Missing exact-workload verification"
                if record.get("os_cache_requested") == "cold" and record["os_cache"] != "cold":
                    issue = issue or "OS cache eviction unverified"
            reps = {r["rep"]: r["compute_wall_ms"] for r in ok_recs}
            error = None
            if fail_recs:
                reason = str(fail_recs[0].get("error") or "").strip()
                error = reason.splitlines()[-1][:200] if reason else "Failed run or invalid compute time"
            elif len(reps) != len(recs) or reps.keys() != expected or any(
                type(r["rep"]) is not int or r["rep"] < 0 or (
                    "planned_reps" in r and (
                        r["planned_reps"] != len(expected) or r["rep"] >= len(expected)
                    )
                ) for r in recs
            ):
                error = "Missing or duplicate repetitions"
            elif len(reps) < 2:
                error = "Fewer than two repetitions"
            entry = {
                "engine": eng,
                "label": ENGINE_META.get(eng, {}).get("label", eng),
                "accuracy_class": ENGINE_META.get(eng, {}).get("accuracy_class", "unknown"),
                "preprocessed": ENGINE_META.get(eng, {}).get("preprocessed", False),
                "disqualified": issue is not None,
                "accuracy_issue": issue,
                "ok_count": len(ok_recs),
                "fail_count": len(fail_recs),
                "error": error,
                "eligible": not issue and not error,
                "_by_rep_compute": reps,
            }
            engines_agg[eng] = entry
            if not ok_recs:
                continue

            def values(source, key):
                return [r[key] for r in source if finite_number(r.get(key)) and r[key] >= 0]

            comp_ms = [r["compute_wall_ms"] for r in ok_recs]
            proc_ms = values(ok_recs, "process_wall_ms")
            cpu_ms = values(ok_recs, "cpu_ms")
            rss_mib = values(ok_recs, "peak_rss_mib")
            all_pq = [x for r in ok_recs for x in (r.get("per_query_ms") or []) if finite_number(x) and x >= 0]
            http = [r["http_metrics"] for r in ok_recs if r.get("http_metrics")]
            http_reqs = values(http, "total_requests")
            http_gets = values(http, "get_requests")
            http_heads = values(http, "head_requests")
            http_bytes = values(http, "body_bytes")

            med_comp = statistics.median(comp_ms)
            entry.update({
                "compute_median_ms": med_comp,
                "compute_mean_ms": round(statistics.mean(comp_ms), 3),
                "compute_iqr_ms": round(percentile(comp_ms, 0.75) - percentile(comp_ms, 0.25), 3),
                "compute_min_ms": round(min(comp_ms), 3),
                "compute_max_ms": round(max(comp_ms), 3),
                "process_median_ms": round(statistics.median(proc_ms), 3) if proc_ms else None,
                "cpu_median_ms": round(statistics.median(cpu_ms), 3) if cpu_ms else None,
                "peak_rss_median_mib": round(statistics.median(rss_mib), 2) if rss_mib else None,
                "zones_per_sec": round((bmeta["zone_count"] * 1000.0) / med_comp, 2) if med_comp > 0 else None,
                "cells_per_sec": round((bmeta["estimated_cells_total"] * 1000.0) / med_comp, 1) if med_comp > 0 else None,
                "per_query_median_ms": round(statistics.median(all_pq), 3) if all_pq else None,
                "per_query_p95_ms": round(percentile(all_pq, 0.95), 3) if all_pq else None,
                "http_total_requests_median": int(round(statistics.median(http_reqs))) if http_reqs else None,
                "http_get_requests_median": int(round(statistics.median(http_gets))) if http_gets else None,
                "http_head_requests_median": int(round(statistics.median(http_heads))) if http_heads else None,
                "http_body_bytes_median": int(round(statistics.median(http_bytes))) if http_bytes else None,
            })

        for eng, entry in engines_agg.items():
            csv_rows.append({
                **{k: bmeta[k] for k in ("bench_id", "category", "dataset_id", "mode", "stat_profile",
                                        "bands", "zone_count", "transport", "emulated_rtt_ms", "os_cache")},
                **{k: entry.get(k) for k in (
                    "engine", "accuracy_class", "preprocessed", "disqualified", "accuracy_issue",
                    "eligible", "ok_count", "fail_count", "error", "compute_median_ms", "compute_iqr_ms",
                    "process_median_ms", "cpu_median_ms", "peak_rss_median_mib", "per_query_median_ms",
                    "per_query_p95_ms", "http_total_requests_median", "http_body_bytes_median",
                )},
            })

        # Compute paired ratios vs skarve-native (or skarve-native-http-tuned/default) and skarve-skv (or rowgroup/http)
        valid_c1_comps = [
            e for e, d in engines_agg.items()
            if d["eligible"]
            and d["accuracy_class"] == "class1_exact_fractional"
            and ENGINE_META.get(e, {}).get("family") != "skarve"
        ]
        best_c1_comp = (
            min(valid_c1_comps, key=lambda e: engines_agg[e]["compute_median_ms"])
            if valid_c1_comps
            else None
        )

        # Apply the same gate to Skarve as to every competitor.
        eligible = {eng for eng, data in engines_agg.items() if data["eligible"]}
        skarve_native_id = next(
            (x for x in ("skarve-native", "skarve-native-http-tuned", "skarve-native-http-default") if x in eligible),
            None,
        )
        skarve_skv_candidates = [
            x for x in ("skarve-skv-rowgroup", "skarve-skv", "skarve-skv-rowgroup-http", "skarve-skv-http")
            if x in eligible
        ]
        # Exclude single-band rowgroup adversarial from auto-best SKV selection
        if bid == "catH_adv_single_band_rowgroup":
            skarve_skv_id = "skarve-skv" if "skarve-skv" in skarve_skv_candidates else None
        else:
            skarve_skv_id = (
                min(skarve_skv_candidates, key=lambda x: engines_agg[x]["compute_median_ms"])
                if skarve_skv_candidates
                else None
            )

        paired = {}
        for ref_label, ref_id in [("vs_skarve_native", skarve_native_id), ("vs_skarve_skv", skarve_skv_id)]:
            if not ref_id:
                continue
            ref_reps = engines_agg[ref_id]["_by_rep_compute"]
            paired[ref_label] = {"skarve_engine": ref_id, "comparisons": {}}
            for eng, d in engines_agg.items():
                if eng == ref_id or eng not in eligible or d["accuracy_class"] != engines_agg[ref_id]["accuracy_class"]:
                    continue
                ci = paired_bootstrap_ratio_ci(d["_by_rep_compute"], ref_reps)
                if ci:
                    paired[ref_label]["comparisons"][eng] = ci

        # Strip private _by_rep_compute before serializing
        for d in engines_agg.values():
            d.pop("_by_rep_compute", None)

        workloads_summary[bid] = {
            **bmeta,
            "best_class1_competitor": best_c1_comp,
            "skarve_native_ref": skarve_native_id,
            "skarve_skv_ref": skarve_skv_id,
            "engines": engines_agg,
            "paired": paired,
        }

    # --- Category C (1-shot E2E including SKV compile) & Category D (Break-even N*) ---
    skv_artifacts = skv_prep["artifacts"]
    dataset_to_skv_key = {
        "copernicus_dem_30m_utm": "copernicus_dem_30m_utm",
        "worldcover_10m_cog": "worldcover_10m_cog",
        "worldpop_bel_100m": "worldpop_bel_100m",
        "worldpop_bel_20band": "worldpop_bel_20band_rowgroup",
    }

    breakeven = []
    for bid in ("catD_dem_repeated_25", "catD_wc_repeated_25", "catD_wp20_repeated_25"):
        ws = workloads_summary.get(bid)
        if not ws:
            continue
        dsid = ws["dataset_id"]
        skv_key = dataset_to_skv_key[dsid]
        compile_ms = skv_artifacts[skv_key]["compile_wall_ms"]
        skv_eng = ws["skarve_skv_ref"]
        comp_eng = ws["best_class1_competitor"]
        nat_eng = ws["skarve_native_ref"]
        if not (skv_eng and comp_eng):
            continue
        q_skv = ws["engines"][skv_eng]["compute_median_ms"] / ws["zone_count"]
        q_comp = ws["engines"][comp_eng]["compute_median_ms"] / ws["zone_count"]
        q_nat = ws["engines"][nat_eng]["compute_median_ms"] / ws["zone_count"] if nat_eng else None

        n_star_comp = math.ceil(compile_ms / (q_comp - q_skv)) if q_comp > q_skv else None
        n_star_nat = math.ceil(compile_ms / (q_nat - q_skv)) if (q_nat and q_nat > q_skv) else None

        horizons = {}
        for n in (1, 10, 100, 1000, 10000):
            skv_total_s = (compile_ms + n * q_skv) / 1000.0
            comp_total_s = (n * q_comp) / 1000.0
            nat_total_s = (n * q_nat) / 1000.0 if q_nat else None
            horizons[str(n)] = {
                "skv_e2e_s": round(skv_total_s, 3),
                "best_comp_s": round(comp_total_s, 3),
                "skarve_native_s": round(nat_total_s, 3) if nat_total_s is not None else None,
                "skv_speedup_incl_compile": round(comp_total_s / skv_total_s, 3) if skv_total_s > 0 else None,
            }

        breakeven.append({
            "bench_id": bid,
            "dataset_id": dsid,
            "skv_artifact": skv_key,
            "skv_engine": skv_eng,
            "best_competitor": comp_eng,
            "compile_wall_ms": compile_ms,
            "skv_ms_per_query": round(q_skv, 3),
            "best_comp_ms_per_query": round(q_comp, 3),
            "skarve_native_ms_per_query": round(q_nat, 3) if q_nat is not None else None,
            "breakeven_queries_vs_best_comp": n_star_comp,
            "breakeven_queries_vs_skarve_native": n_star_nat,
            "horizons": horizons,
        })

    # --- Category F: Scaling Law Regression (WorldCover 10m: 1 -> 48 km) ---
    scale_ids = [f"catF_wc_scale_{r:02d}km" for r in (1, 3, 10, 25, 48)]
    scaling_series: dict[str, list[dict]] = defaultdict(list)
    for sid in scale_ids:
        ws = workloads_summary.get(sid)
        if not ws:
            continue
        r_km = int(sid.split("_")[-1].replace("km", ""))
        cells = ws["estimated_cells_total"]
        for eng, d in ws["engines"].items():
            if d.get("eligible"):
                scaling_series[eng].append({
                    "radius_km": r_km,
                    "estimated_cells": round(cells, 1),
                    "perimeter_km": round(2.0 * math.pi * r_km, 2),
                    "compute_median_ms": d["compute_median_ms"],
                    "peak_rss_mib": d["peak_rss_median_mib"],
                })
    scaling_fits = {}
    for eng, pts in scaling_series.items():
        pts.sort(key=lambda p: p["radius_km"])
        fit = log_log_slope([p["estimated_cells"] for p in pts], [p["compute_median_ms"] for p in pts])
        if fit:
            scaling_fits[eng] = fit

    # --- Aggregate Family Leaderboards (Strictly separated Native vs SKV, Class 1 1-core only) ---
    family_stats = {}
    categories = sorted(
        set(w["category"] for w in workloads_summary.values() if w["category"] != "I_multicore_scaling")
    )
    for cat in categories:
        cat_ws = [w for w in workloads_summary.values() if w["category"] == cat]
        nat_ratios, skv_ratios = [], []
        nat_wlt = {"win": 0, "loss": 0, "inconclusive": 0}
        skv_wlt = {"win": 0, "loss": 0, "inconclusive": 0}
        for w in cat_ws:
            bc = w["best_class1_competitor"]
            if not bc:
                continue
            p_nat = (w["paired"].get("vs_skarve_native") or {}).get("comparisons", {}).get(bc)
            if p_nat:
                nat_ratios.append(p_nat["median_ratio"])
                nat_wlt[p_nat["verdict"] if p_nat["verdict"] in nat_wlt else "inconclusive"] += 1
            p_skv = (w["paired"].get("vs_skarve_skv") or {}).get("comparisons", {}).get(bc)
            if p_skv:
                skv_ratios.append(p_skv["median_ratio"])
                skv_wlt[p_skv["verdict"] if p_skv["verdict"] in skv_wlt else "inconclusive"] += 1
        family_stats[cat] = {
            "workload_count": len(cat_ws),
            "native_vs_best_c1_gmean": geom_mean(nat_ratios) if nat_ratios else None,
            "native_vs_best_c1_min": min(nat_ratios) if nat_ratios else None,
            "native_vs_best_c1_max": max(nat_ratios) if nat_ratios else None,
            "native_wlt": nat_wlt,
            "skv_vs_best_c1_gmean": geom_mean(skv_ratios) if skv_ratios else None,
            "skv_vs_best_c1_min": min(skv_ratios) if skv_ratios else None,
            "skv_vs_best_c1_max": max(skv_ratios) if skv_ratios else None,
            "skv_wlt": skv_wlt,
        }

    # --- Worst observed Skarve ratios (mandatory adversarial transparency, 1-core Class 1) ---
    all_losses = []
    for bid, w in workloads_summary.items():
        if w["category"] == "I_multicore_scaling":
            continue
        bc = w["best_class1_competitor"]
        if not bc:
            continue
        for ref_key, label in [("vs_skarve_native", "Skarve Native"), ("vs_skarve_skv", "Skarve SKV")]:
            p = (w["paired"].get(ref_key) or {}).get("comparisons", {}).get(bc)
            if p and p["median_ratio"] < 1.0:
                all_losses.append({
                    "bench_id": bid,
                    "title": w["title"],
                    "category": w["category"],
                    "skarve_variant": label,
                    "skarve_engine": w["paired"][ref_key]["skarve_engine"],
                    "competitor": bc,
                    "ratio": p["median_ratio"],
                    "ci95": [p["ci95_low"], p["ci95_high"]],
                    "verdict": p["verdict"],
                    "skarve_ms": w["engines"][w["paired"][ref_key]["skarve_engine"]]["compute_median_ms"],
                    "comp_ms": w["engines"][bc]["compute_median_ms"],
                })
    all_losses.sort(key=lambda x: x["ratio"])

    # --- Modelled Cloud Economics (explicitly separated from measured metrics) ---
    # Based on published list pricing (AWS Lambda x86-64 $0.0000166667/GB-s, AWS S3 GET $0.0004/1k req,
    # Cloudflare R2 Class B GET $0.36/1M req + $0 egress, storage $0.015/GB-mo).
    economics = {}
    g_wp20 = workloads_summary.get("catG_http35ms_wp20_medium")
    if g_wp20:
        bc = g_wp20["best_class1_competitor"]
        skv_e = g_wp20["skarve_skv_ref"]
        nat_e = g_wp20["skarve_native_ref"]
        cands = []
        if skv_e:
            cands.append((f"Skarve SKV (`{skv_e}`)", skv_e))
        if nat_e:
            cands.append((f"Skarve COG (`{nat_e}`)", nat_e))
        if bc:
            cands.append((f"Best C1 Competitor (`{bc}`)", bc))
        # A missing bandwidth, memory or request measurement is not a
        # zero-cost service. Do not model a profile without its inputs.
        cands = [(label, eid) for label, eid in cands if all(
            g_wp20["engines"][eid].get(key) is not None
            for key in ("peak_rss_median_mib", "http_total_requests_median", "http_body_bytes_median")
        )]
        if len(cands) >= 2:
            rows_econ = []
            for label, eid in cands:
                d = g_wp20["engines"][eid]
                dur_s = d["compute_median_ms"] / 1000.0
                mem_gb = max(0.256, d["peak_rss_median_mib"] / 1024.0 * 1.5)
                reqs = d["http_total_requests_median"] or 0
                mb = (d["http_body_bytes_median"] or 0) / (1024.0 * 1024.0)
                monthly = {}
                for qpm in (10_000, 100_000, 1_000_000, 10_000_000):
                    compute_usd = qpm * dur_s * mem_gb * 0.0000166667
                    r2_get_usd = (qpm * reqs / 1_000_000.0) * 0.36
                    s3_get_usd = (qpm * reqs / 1_000.0) * 0.0004
                    monthly[str(qpm)] = {
                        "compute_usd_mo": round(compute_usd, 2),
                        "r2_requests_usd_mo": round(r2_get_usd, 2),
                        "s3_requests_usd_mo": round(s3_get_usd, 2),
                        "total_r2_annual_usd": round((compute_usd + r2_get_usd) * 12.0, 2),
                        "total_s3_annual_usd": round((compute_usd + s3_get_usd) * 12.0, 2),
                    }
                rows_econ.append({
                    "label": label,
                    "engine": eid,
                    "measured_ms": d["compute_median_ms"],
                    "measured_rss_mib": d["peak_rss_median_mib"],
                    "measured_http_reqs": reqs,
                    "measured_mb": round(mb, 3),
                    "monthly_models": monthly,
                })
            economics = {
                "basis_workload": "catG_http35ms_wp20_medium",
                "disclaimer": "Modelled estimates from published list prices (AWS Lambda $1.67e-5/GB-s, R2 Class B $0.36/1M GETs, S3 $0.40/1M GETs); excludes storage (~$0.015/GB-mo) and data egress.",
                "profiles": rows_econ,
            }

    compact_skv_prep = {
        k: {
            fk: fv
            for fk, fv in v.items()
            if fk != "compilation"
        }
        for k, v in skv_prep["artifacts"].items()
    }

    runtime_rejections = []
    for bid, w in workloads_summary.items():
        for eng, d in w["engines"].items():
            if d.get("error"):
                runtime_rejections.append({
                    "bench_id": bid,
                    "engine": eng,
                    "error": d["error"],
                    "fail_count": d["fail_count"],
                    "ok_count": d["ok_count"],
                })

    summary = {
        "schema": "skarve_sota_summary_v1",
        "generated_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "host_info": host_info,
        "datasets": manifest["rasters"],
        "skv_preparation": compact_skv_prep,
        "correctness": correctness,
        "family_stats": family_stats,
        "workloads": workloads_summary,
        "breakeven": breakeven,
        "scaling": {"series": dict(scaling_series), "log_log_area_fits": scaling_fits},
        "losses": all_losses,
        "runtime_rejections": runtime_rejections,
        "economics": economics,
    }

    (out_dir / "summary.json").write_text(json.dumps(summary, indent=2, allow_nan=False) + "\n")
    if csv_rows:
        with (out_dir / "summary.csv").open("w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(csv_rows[0].keys()))
            writer.writeheader()
            writer.writerows(csv_rows)
    return summary


def fmt_ms(v) -> str:
    if v is None:
        return "—"
    if v >= 1000.0:
        return f"{v/1000.0:.2f} s"
    return f"{v:.1f} ms"


def factor(value: float) -> str:
    return f"{value:.2g}" if value < 0.01 else f"{value:.2f}"


def memory(mib) -> str:
    return "—" if mib is None else f"{mib:.1f} MiB"


def fmt_ratio(p: dict | None) -> str:
    if not p:
        return "—"
    ratio = f"**{factor(p['median_ratio'])}×**"
    if p["n_pairs"] < MIN_CI_PAIRS:
        return f"{ratio} (inconclusive, {p['n_pairs']} pairs)"
    tag = " (inconclusive)" if p["verdict"] == "inconclusive" else ""
    return f"{ratio} [{factor(p['ci95_low'])}–{factor(p['ci95_high'])}]{tag}"


CONFIG_FIELDS = (
    "category", "dataset_id", "workload_id", "mode", "stat_profile", "bands",
    "band_count", "zone_count", "estimated_cells_total", "os_cache", "transport", "emulated_rtt_ms",
)


def load_baseline(path: Path) -> dict:
    """Check all inputs used by the comparison before replacing a previous summary."""
    run = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(run, dict) or run.get("schema") != "skarve_sota_summary_v1":
        raise ValueError("Expected a skarve_sota_summary_v1 file")
    json.dumps(run, allow_nan=False)
    host = run["host_info"]
    if not (isinstance(host["skarve_git_sha"], str) and isinstance(host["host"]["cpu_model"], str)
            and isinstance(host["competitor_versions"], dict)):
        raise ValueError("Invalid host information")
    checks = run["correctness"]
    if not isinstance(checks["class1_disqualified"], dict) or not all(
        isinstance(ids, list) and all(isinstance(cid, str) for cid in ids)
        for ids in checks["class1_disqualified"].values()
    ):
        raise ValueError("Invalid disqualifications")
    for group in [checks["synthetic_oracle"]["engines"], *checks["real_checks"].values()]:
        if not isinstance(group, dict) or not all(isinstance(d, dict) for d in group.values()):
            raise ValueError("Invalid correctness check")
    for wid, workload in run["workloads"].items():
        if (workload["bench_id"] != wid or not isinstance(workload["dataset_id"], str)
                or not all(k in workload for k in CONFIG_FIELDS)):
            raise ValueError(f"Missing configuration for {wid}")
        engines = workload["engines"]
        best = workload["best_class1_competitor"]
        if best is not None and (best not in engines or best.startswith("skarve-")):
            raise ValueError(f"Missing competitor for {wid}")
        for engine, data in engines.items():
            if not all(type(data[k]) is int and data[k] >= 0 for k in ("ok_count", "fail_count")):
                raise ValueError(f"Invalid counts for {wid} / {engine}")
            for k in ("http_total_requests_median", "http_body_bytes_median"):
                if data.get(k) is not None and not finite_number(data[k]):
                    raise ValueError(f"Invalid HTTP metric for {wid} / {engine}")
        for ref in workload["paired"].values():
            if ref["skarve_engine"] not in engines:
                raise ValueError(f"Missing reference for {wid}")
            for eng, pair in ref["comparisons"].items():
                n = pair["n_pairs"]
                if (eng not in engines or type(n) is not int or n < 1
                        or not finite_number(pair["median_ratio"]) or pair["median_ratio"] <= 0
                        or pair["verdict"] not in ("win", "loss", "inconclusive")):
                    raise ValueError(f"Invalid pair for {wid} / {eng}")
                if n >= MIN_CI_PAIRS:
                    lo, hi = pair["ci95_low"], pair["ci95_high"]
                    if not finite_number(lo) or not finite_number(hi) or not 0 < lo <= hi:
                        raise ValueError(f"Invalid interval for {wid} / {eng}")
    return run


def recorded_comparison(workload: dict, engine: str, checks: dict) -> str:
    """Recheck both sides of a recorded comparison without recomputing its ratio."""
    engines = workload.get("engines", {})
    data = engines.get(engine)
    if not data:
        return "—"
    competitor = workload.get("best_class1_competitor")
    other = engines.get(competitor, {})
    dataset = workload.get("dataset_id")
    profile = workload.get("stat_profile", "standard5")
    ref = next((p for p in workload.get("paired", {}).values() if p["skarve_engine"] == engine), None)
    if not data.get("ok_count"):
        status = "No successful runs"
    elif data.get("disqualified") or accuracy_issue(checks, dataset, engine, profile):
        status = "Excluded by accuracy checks"
    elif data.get("fail_count") or data["ok_count"] < 2 or data.get("eligible") is False:
        status = "Incomplete repetitions"
    elif not ref:
        status = "Not a paired reference"
    elif not other:
        status = "No recorded competitor"
    elif other.get("disqualified") or accuracy_issue(checks, dataset, competitor, profile):
        status = "Competitor excluded by accuracy checks"
    else:
        pair = ref["comparisons"].get(competitor)
        status = "No eligible recorded pair"
        if (pair and pair["n_pairs"] == data["ok_count"] == other.get("ok_count")
                and not other.get("fail_count") and other.get("eligible") is not False
                and other.get("accuracy_class") == data.get("accuracy_class") == "class1_exact_fractional"):
            status = f"{fmt_ratio(pair)} vs `{competitor}`"
    if data.get("fail_count"):
        status += f" ({data['fail_count']} failed)"
    if data.get("http_total_requests_median") is not None:
        status += f" · {data['http_total_requests_median']} requests"
    if data.get("http_body_bytes_median") is not None:
        status += f" · {data['http_body_bytes_median']:,} bytes"
    return status


def baseline_table(baseline: dict, current: dict) -> list[str]:
    """Compare within-run ratios. Historical summaries can have older eligibility rules."""
    lines = ["### 1.1 Recorded results by build", ""]
    runs = [baseline, current]
    for label, run in zip(("Baseline", "Current"), runs):
        info = run["host_info"]
        host = info["host"]
        lines.append(
            f"- {label} build `{info['skarve_git_sha'][:7]}` on `{host['cpu_model']}` "
            f"({host.get('github_run_url') or 'local'})"
        )
    if baseline["host_info"]["competitor_versions"] != current["host_info"]["competitor_versions"]:
        lines += ["", "**Competitor versions differ between runs.** Each column describes its own environment."]
    lines += [
        "",
        "Each ratio uses matched measurements within one run. Both readers must have passed "
        "the applicable checks, even if an older report marked them eligible. Competitors "
        "can differ. A dash means no record. Request and byte counts are medians.",
        "",
        "| Workload | Skarve engine | Baseline | Current |",
        "|---|---|---|---|",
    ]
    for wid in sorted(set(baseline["workloads"]) | set(current["workloads"])):
        workloads = [run["workloads"].get(wid, {}) for run in runs]
        before, after = workloads
        changes = [k for k in CONFIG_FIELDS if before and after and before.get(k) != after.get(k)]
        if changes:
            lines.append(f"| `{wid}` | **Configuration changed** | {', '.join(changes)} | Ratios are separate |")
        engines = {eng for w in workloads for eng in w.get("engines", {}) if eng.startswith("skarve-")}
        for eng in sorted(engines):
            old, new = [recorded_comparison(w, eng, run["correctness"]) for w, run in zip(workloads, runs)]
            lines.append(f"| `{wid}` | `{eng}` | {old} | {new} |")
    return [*lines, ""]


def generate_report_md(
    summary: dict,
    out_dir: Path,
    baseline_summary: dict | None = None,
) -> None:
    hi = summary["host_info"]
    h = hi["host"]
    corr = summary["correctness"]
    ws_all = summary["workloads"]
    fstats = summary["family_stats"]

    lines: list[str] = []
    a = lines.append

    a("# Skarve State-of-the-Art (SOTA) Raster Zonal Statistics Benchmark Report\n")
    a(f"- **Generated (UTC)**: `{summary['generated_utc']}`")
    a(f"- **Frozen Skarve Git Commit**: `{hi['skarve_git_sha']}` (dirty: `{hi['skarve_git_dirty']}`)")
    a(f"- **Rust Compiler**: `{hi['rustc']}` · **Skarve Linked GDAL**: `{hi['skarve_linked_gdal']}`")
    a(f"- **Execution Runner**: `{h['cpu_model']}` ({h['logical_cpus']} vCPU, {h['mem_total_gib']} GiB RAM, `{h['system']} {h['release']}`, Image `{h.get('image_os')}/{h.get('image_version')}`)")
    if h.get("github_run_url"):
        a(f"- **Original GitHub Actions Execution**: {h['github_run_url']}")
    a(f"- **OS Page Cache Verification**: `drop_caches_supported = {h['drop_caches_supported']}`")
    a(f"- **Competitor Runtime Versions**: `{json.dumps(hi['competitor_versions'])}`")
    a(f"- **Class 1 Correctness Gate**: `all_class1_passed = {corr['all_class1_passed']}` (disqualified: `{corr['class1_disqualified']}`)\n")

    a("> **Neutrality & Scope Statement**: Every timing, memory, HTTP transfer, and correctness figure below comes directly from sequential within-runner paired repetitions on the host above. Accuracy Class 1 (exact planar fractional pixel coverage) and Accuracy Class 2 (discrete center-pixel inclusion) are never mixed in a single ranking. Unprepared GeoTIFF/COG performance (`skarve-native`) is reported separately from optional preprocessed SKV (`skarve-skv`), whose compilation time and storage overhead are explicitly charged in one-shot and break-even tables.\n")

    # 1. Executive Summary Table by Category
    a("## 1. Executive Summary — Balanced Workload Families (Class 1 Exact Fractional Only)\n")
    a("Each speedup is the median paired ratio of the fastest eligible non-Skarve Class 1 competitor's "
      "time to Skarve's time. A ratio above 1 means Skarve was faster. W/L/I counts wins, losses and "
      "inconclusive results. With fewer than six pairs or a 95% paired bootstrap interval containing 1, "
      "the verdict is inconclusive. Failed or incomplete series are excluded.\n")
    a("| Workload Family | # Workloads | Skarve Native vs Best Competitor (GeoMean, Range) | Native W/L/I | Skarve SKV vs Best Competitor (GeoMean, Range) | SKV W/L/I |")
    a("|---|---:|---|---:|---|---:|")
    for cat, st in fstats.items():
        def display(prefix):
            mean = st[prefix + "_gmean"]
            if mean is None:
                return "—"
            return f"**{factor(mean)}×** ({factor(st[prefix + '_min'])}–{factor(st[prefix + '_max'])}×)"
        nat_s = display("native_vs_best_c1")
        skv_s = display("skv_vs_best_c1")
        nw = f"{st['native_wlt']['win']}/{st['native_wlt']['loss']}/{st['native_wlt']['inconclusive']}"
        sw = f"{st['skv_wlt']['win']}/{st['skv_wlt']['loss']}/{st['skv_wlt']['inconclusive']}"
        a(f"| `{cat}` | {st['workload_count']} | {nat_s} | {nw} | {skv_s} | {sw} |")
    a("")

    if baseline_summary:
        lines.extend(baseline_table(baseline_summary, summary))

    # 2. Datasets & SKV Preparation Costs
    a("## 2. Real Public Datasets & SKV Preparation Costs\n")
    a("| Dataset ID | Dimensions | Pixels | Bands | Dtype | CRS | COG Size | License |")
    a("|---|---|---:|---:|---|---|---:|---|")
    for dsid, d in summary["datasets"].items():
        a(f"| `{dsid}` | {d['width']}×{d['height']} | {d['pixels']:,} | {d['bands']} | `{d['dtype']}` | `{d['crs']}` | {d['bytes']/1e6:.2f} MB | {d['license']} |")
    a("")
    a("### SKV Compilation & Storage Amplification\n")
    a("| SKV Artifact | Source Dataset | Layout / Chunk | Compile Wall | Verify Wall | Compile Peak RSS | Original COG | SKV Size | Size Ratio |")
    a("|---|---|---|---:|---:|---:|---:|---:|---:|")
    for key, s in summary["skv_preparation"].items():
        opts = s["options"]
        a(
            f"| `{key}` | `{s['dataset_id']}` | `{opts['payload_layout']}` / {opts['chunk_edge']}px | "
            f"{s['compile_wall_ms']/1000:.2f} s | {s['verify_wall_ms']/1000:.2f} s | {memory(s.get('peak_rss_mib'))} | "
            f"{s['original_bytes']/1e6:.2f} MB | {s['skv_bytes']/1e6:.2f} MB | {s['storage_ratio']:.2f}× |"
        )
    a("")

    # 3. Numerical Correctness
    a("## 3. Numerical Correctness Audit\n")
    a("### 3.1 Independent Shapely Float64 Oracle (9 Pathological Geometries)\n")
    a("| Engine | Accuracy Class | Gate | Max Abs Err (`sum`) | Max Rel Err (`sum`) | Max Rel Err (`mean`) | Null Mismatches |")
    a("|---|---|---|---:|---:|---:|---:|")
    for eng, info in corr["synthetic_oracle"]["engines"].items():
        if not info.get("ok"):
            a(f"| `{eng}` | {ENGINE_META.get(eng,{}).get('accuracy_class','')} | ERROR | — | — | — | `{str(info.get('error',''))[:60]}` |")
            continue
        gate = "PASS" if info["passed"] is True else ("Class 2 (discrete)" if info["passed"] is None else "**FAIL**")
        a(
            f"| `{eng}` | `{info['accuracy_class']}` | {gate} | "
            f"{info['max_abs_err']['sum']:.2e} | {info['max_rel_err']['sum']:.2e} | "
            f"{info['max_rel_err']['mean']:.2e} | {info['null_mismatches']} |"
        )
    a("")
    for eng, info in corr["synthetic_oracle"]["engines"].items():
        if check := info.get("quartiles"):
            result = "passed" if check["passed"] else "**failed**"
            a(f"- `{eng}` {result} the inverted-CDF check with {check['compared_slots']} "
              f"values compared and {check['mismatch_count']} mismatches.")
    a("\n### 3.2 Real-Dataset Cross-Engine Agreement\n")
    a("Each Class 1 reader needs a recorded pass on the applicable real checks. HTTP readers "
      "use the checks of their local equivalent. Skarve must also pass its synthetic oracle.\n")
    a("| Real Check | Engine | Class | Gate | Max Rel Err (`sum`) | Max Rel Err (`support`) | Max Rel Err (`mean`) |")
    a("|---|---|---|---|---:|---:|---:|")
    for cid, emap in corr["real_checks"].items():
        if not isinstance(emap, dict):
            continue
        for eng, info in emap.items():
            if not isinstance(info, dict) or info.get("role") == "reference":
                continue
            if not info.get("ok"):
                a(f"| `{cid}` | `{eng}` | — | ERROR | — | — | `{str(info.get('error',''))[:50]}` |")
                continue
            gate = "PASS" if info["passed"] is True else ("Class 2 error" if info["passed"] is None else "**FAIL**")
            acls = info.get("accuracy_class", ENGINE_META.get(eng, {}).get("accuracy_class", "—"))
            a(
                f"| `{cid}` | `{eng}` | `{acls}` | {gate} | "
                f"{info['max_rel_err']['sum']:.2e} | {info['max_rel_err']['support']:.2e} | {info['max_rel_err']['mean']:.2e} |"
            )
    a("")

    # 4. Detailed Results by Category
    a("## 4. Detailed Benchmark Results (Within-Runner Paired Medians & 95% Bootstrap CIs)\n")
    for cat in sorted(fstats.keys()):
        a(f"### Category `{cat}`\n")
        cat_ws = [w for w in ws_all.values() if w["category"] == cat]
        a("| Workload | Zones | Skarve Native (ms / MiB) | Skarve SKV (ms / MiB) | Fastest C1 Competitor | Comp (ms / MiB) | Native vs Comp | SKV vs Comp | Best C2 Discrete (ms) |")
        a("|---|---:|---:|---:|---|---:|---|---|---:|")
        for w in cat_ws:
            nat_id = w["skarve_native_ref"]
            skv_id = w["skarve_skv_ref"]
            bc = w["best_class1_competitor"]
            nat_d = w["engines"].get(nat_id) if nat_id else None
            skv_d = w["engines"].get(skv_id) if skv_id else None
            bc_d = w["engines"].get(bc) if bc else None

            c2_engs = [e for e, d in w["engines"].items() if d.get("eligible") and d["accuracy_class"] == "class2_discrete_center"]
            best_c2 = min(c2_engs, key=lambda e: w["engines"][e]["compute_median_ms"]) if c2_engs else None

            nat_txt = f"{fmt_ms(nat_d['compute_median_ms'])} / {memory(nat_d['peak_rss_median_mib'])}" if nat_d else "—"
            skv_txt = f"{fmt_ms(skv_d['compute_median_ms'])} / {memory(skv_d['peak_rss_median_mib'])} (`{skv_id}`)" if skv_d else "—"
            bc_txt = f"{fmt_ms(bc_d['compute_median_ms'])} / {memory(bc_d['peak_rss_median_mib'])}" if bc_d else "—"
            c2_txt = f"{fmt_ms(w['engines'][best_c2]['compute_median_ms'])} (`{best_c2}`)" if best_c2 else "—"

            p_nat = (w["paired"].get("vs_skarve_native") or {}).get("comparisons", {}).get(bc) if bc else None
            p_skv = (w["paired"].get("vs_skarve_skv") or {}).get("comparisons", {}).get(bc) if bc else None
            a(f"| `{w['bench_id']}` | {w['zone_count']} | {nat_txt} | {skv_txt} | `{bc or '—'}` | {bc_txt} | {fmt_ratio(p_nat)} | {fmt_ratio(p_skv)} | {c2_txt} |")
        a("")

    # 5. Category C & D: SKV Amortization & Break-Even
    a("## 5. One-Shot End-to-End (Category C) & Repeated-Query Break-Even (Category D)\n")
    a("Includes **full SKV compilation wall time** (`compile_wall_ms + N × per_query_ms`) vs. the fastest native Class 1 competitor.\n")
    a("| Dataset | Compile Time | SKV ms/q | Best Comp (`engine`) | Comp ms/q | Break-Even $N^*$ vs Comp | Break-Even $N^*$ vs Skarve Native | 1-Shot E2E Ratio | 100-Query Ratio | 1,000-Query Ratio |")
    a("|---|---:|---:|---|---:|---:|---:|---:|---:|---:|")
    for b in summary["breakeven"]:
        h1 = b["horizons"]["1"]["skv_speedup_incl_compile"]
        h100 = b["horizons"]["100"]["skv_speedup_incl_compile"]
        h1k = b["horizons"]["1000"]["skv_speedup_incl_compile"]
        a(
            f"| `{b['dataset_id']}` | {b['compile_wall_ms']/1000:.2f} s | {b['skv_ms_per_query']:.2f} | "
            f"`{b['best_competitor']}` | {b['best_comp_ms_per_query']:.2f} | "
            f"**{b['breakeven_queries_vs_best_comp'] or 'never'}** | {b['breakeven_queries_vs_skarve_native'] or 'never'} | "
            f"{h1:.3f}× | {h100:.2f}× | {h1k:.2f}× |"
        )
    a("")

    # 6. Category F: Scaling Hypothesis (Boundary vs Area)
    a("## 6. Architectural Scaling Hypothesis — Boundary Perimeter vs. Interior Area (Category F)\n")
    a("Empirical power-law fit $T \\propto (\\text{cells})^{\\alpha}$ across concentric circles of radius 1, 3, 10, 25, 48 km on ESA WorldCover 10m (~31k to ~72M pixels). Area-proportional engines exhibit $\\alpha \\approx 1.0$; perimeter-proportional summary engines approach $\\alpha \\approx 0.5$ once interior summary skips dominate.\n")
    a("| Engine | Empirical Area Exponent $\\alpha$ | $R^2$ | r=1 km (ms) | r=3 km (ms) | r=10 km (ms) | r=25 km (ms) | r=48 km (ms) |")
    a("|---|---:|---:|---:|---:|---:|---:|---:|")
    for eng, pts in summary["scaling"]["series"].items():
        fit = summary["scaling"]["log_log_area_fits"].get(eng, {})
        by_r = {p["radius_km"]: p["compute_median_ms"] for p in pts}
        a(
            f"| `{eng}` | **{fit.get('slope', '—')}** | {fit.get('r2', '—')} | "
            f"{fmt_ms(by_r.get(1))} | {fmt_ms(by_r.get(3))} | {fmt_ms(by_r.get(10))} | "
            f"{fmt_ms(by_r.get(25))} | {fmt_ms(by_r.get(48))} |"
        )
    a("")

    # 7. Category G: Remote Object Storage (Metered HTTP & Live AWS S3)
    a("## 7. Remote Object Storage — Metered HTTP Range & Live AWS S3 HTTPS (Category G)\n")
    a("Metered local loopback (`0 ms`), WAN-emulated (`35 ms` RTT), and genuine live AWS S3 HTTPS results are kept strictly separate.\n")
    for bid in ("catG_http0ms_wp20_medium", "catG_http35ms_wp20_medium", "catG_http35ms_dem_large", "catG2_live_s3_worldcover", "catG2_live_s3_dem"):
        w = ws_all.get(bid)
        if not w:
            continue
        a(f"### `{bid}` — {w['title']}\n")
        a("| Engine | Class | Compute Median | Process Wall | Peak RSS | HTTP Requests (HEAD+GET) | Body Transferred |")
        a("|---|---|---:|---:|---:|---:|---:|")
        for eng, d in sorted(w["engines"].items(), key=lambda kv: kv[1].get("compute_median_ms") or 1e18):
            if d.get("disqualified"):
                a(f"| `{eng}` | {d['accuracy_class']} | Excluded by correctness check | — | — | — | — |")
                continue
            if not d.get("eligible"):
                a(f"| `{eng}` | `{d['accuracy_class']}` | ERROR | — | — | — | `{str(d.get('error',''))[:50]}` |")
                continue
            reqs = f"{d['http_total_requests_median']} ({d['http_head_requests_median']}H+{d['http_get_requests_median']}G)" if d["http_total_requests_median"] is not None else "live S3"
            btxt = f"{d['http_body_bytes_median']/1024:.1f} KiB" if d["http_body_bytes_median"] is not None else "live S3"
            a(
                f"| `{eng}` | `{d['accuracy_class']}` | **{fmt_ms(d['compute_median_ms'])}** | "
                f"{fmt_ms(d['process_median_ms'])} | {memory(d['peak_rss_median_mib'])} | {reqs} | {btxt} |"
            )
        a("")

    mt_workloads = [
        (bid, w)
        for bid, w in sorted(ws_all.items())
        if w.get("category") == "I_multicore_scaling"
    ]
    if mt_workloads:
        ncpus = h.get("logical_cpus") or "all"
        a(f"### 7.1 Multi-Core Hardware Scaling ({ncpus} vCPUs — Category I, Strictly Separate from 1-Core Leaderboards)\n")
        a("Compares multi-core `skarve-native-mt`, `skarve-skv-mt`, and `gdal-zonal-frac-mt` (`GDAL_NUM_THREADS=ALL_CPUS`) against 1-core `skarve-native` and `exactextract` (which has no multi-threaded mode) on the same runner.\n")
        a("| Workload | Skarve Native (1c) | Skarve Native (MT) | Skarve SKV (MT) | GDAL Frac (MT) | exactextract (1c) | MT Native vs exactextract | MT Native vs GDAL MT |")
        a("|---|---:|---:|---:|---:|---:|---:|---:|")
        for bid, w in mt_workloads:
            engs = w["engines"]
            def _ms(name: str):
                d = engs.get(name, {})
                return d.get("compute_median_ms") if d.get("eligible") else None
            n1 = _ms("skarve-native")
            nmt = _ms("skarve-native-mt")
            smt = _ms("skarve-skv-mt")
            gmt = _ms("gdal-zonal-frac-mt")
            ee = _ms("exactextract-feature") or _ms("exactextract-raster")
            vs_ee = f"**{ee / nmt:.2f}×**" if (ee and nmt) else "—"
            vs_gmt = f"**{gmt / nmt:.2f}×**" if (gmt and nmt) else "—"
            a(f"| `{bid}` | {fmt_ms(n1)} | **{fmt_ms(nmt)}** | **{fmt_ms(smt)}** | {fmt_ms(gmt)} | {fmt_ms(ee)} | {vs_ee} | {vs_gmt} |")
        a("")

    # 8. Mandatory Adversarial Losses
    a("## 8. Mandatory Adversarial Audit — Where Skarve Loses or Underperforms\n")
    if summary["losses"]:
        a("| Workload | Skarve Variant | Fastest C1 Competitor | Median ratio below 1 | 95% CI or verdict | Skarve ms | Competitor ms |")
        a("|---|---|---|---:|---|---:|---:|")
        for ls in summary["losses"]:
            lo, hi = ls["ci95"]
            interval = "Inconclusive" if lo is None else f"[{factor(lo)}–{factor(hi)}]"
            a(
                f"| `{ls['bench_id']}` | `{ls['skarve_engine']}` | `{ls['competitor']}` | "
                f"**{factor(ls['ratio'])}×** | {interval} | "
                f"{fmt_ms(ls['skarve_ms'])} | {fmt_ms(ls['comp_ms'])} |"
            )
    else:
        pairs = sum(sum(st[k].values()) for st in fstats.values() for k in ("native_wlt", "skv_wlt"))
        a("No median Class 1 losses in the paired comparisons." if pairs else "No eligible paired comparisons.")
    a("")
    if "catH_adv_median_quantile" in ws_all:
        a("The adversarial quartile test sets quantile_max_samples to 1,000,000 to force raw reads. "
          "This is an explicit test setting. Skarve uses the inverted CDF and exactextract "
          "interpolates. Timings remain visible, and a paired ranking requires matching "
          "quartiles on the independent test cases.\n")
    if "catH_adv_single_band_rowgroup" in ws_all:
        a("A single band in a row-grouped SKV can require decoding other bands in its group.\n")

    if summary.get("runtime_rejections"):
        a("### 8.1 Runtime rejections and unsupported operations in this run\n")
        a("| Workload | Engine | Completed | Failed | Reason |")
        a("|---|---|---:|---:|---|")
        for rej in summary["runtime_rejections"]:
            reason = rej["error"].replace("|", "\\|").replace("`", "'")
            a(f"| `{rej['bench_id']}` | `{rej['engine']}` | {rej.get('ok_count', '—')} "
              f"| {rej.get('fail_count', '—')} | `{reason}` |")
        a("")

    # 9. Modelled Cloud Infrastructure Economics
    if summary["economics"]:
        ec = summary["economics"]
        a("## 9. Modelled Cloud Infrastructure Economics (Clearly Separated from Measured Timings)\n")
        a(f"> {ec['disclaimer']}\n")
        a("| Configuration | Measured Latency | Measured RSS | Measured HTTP Reqs | Annual Cost @ 100k q/mo (R2) | Annual Cost @ 1M q/mo (R2) | Annual Cost @ 10M q/mo (R2) | Annual Cost @ 10M q/mo (S3) |")
        a("|---|---:|---:|---:|---:|---:|---:|---:|")
        for p in ec["profiles"]:
            m = p["monthly_models"]
            a(
                f"| {p['label']} | {fmt_ms(p['measured_ms'])} | {memory(p['measured_rss_mib'])} | {p['measured_http_reqs']} | "
                f"\\${m['100000']['total_r2_annual_usd']:,.2f} | \\${m['1000000']['total_r2_annual_usd']:,.2f} | "
                f"\\${m['10000000']['total_r2_annual_usd']:,.2f} | \\${m['10000000']['total_s3_annual_usd']:,.2f} |"
            )
        a("")

    a("## 10. How to interpret this run\n")
    for label, key in [("Native", "native_wlt"), ("SKV", "skv_wlt")]:
        counts = {k: sum(stats[key][k] for stats in fstats.values()) for k in ("win", "loss", "inconclusive")}
        a(f"- **{label}** had {counts['win']} wins, {counts['loss']} losses and "
          f"{counts['inconclusive']} inconclusive results in {sum(counts.values())} paired comparisons.")
    a("\nA comparison requires at least two matched repetitions. Section 4 identifies "
      "the fastest eligible exact fractional competitor for each workload. Counts apply "
      "only to these workloads, versions and cache conditions. See section 5 for the "
      "upfront cost of SKV and section 8 for individual losses and rejected runs.\n")

    (out_dir / "REPORT.md").write_text("\n".join(lines) + "\n")


def generate_dashboard_html(summary: dict, out_dir: Path) -> None:
    data_json = json.dumps(summary, allow_nan=False, separators=(",", ":")).replace("<", "\\u003c")
    html = f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Skarve SOTA Zonal Statistics Benchmark Dashboard</title>
<style>
  :root {{
    --bg: #f8fafc; --card: #ffffff; --ink: #0f172a; --muted: #475569;
    --border: #e2e8f0; --accent: #0f766e; --accent2: #2563eb;
    --warn: #b45309; --loss: #b91c1c; --win: #047857;
  }}
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif; background: var(--bg); color: var(--ink); line-height: 1.5; }}
  header {{ background: #0f172a; color: #f8fafc; padding: 24px 32px; border-bottom: 3px solid var(--accent); }}
  header h1 {{ margin: 0 0 6px; font-size: 1.45rem; font-weight: 700; letter-spacing: -0.01em; }}
  header .sub {{ color: #94a3b8; font-size: 0.88rem; display: flex; flex-wrap: wrap; gap: 16px; }}
  header a {{ color: #5eead4; text-decoration: none; }}
  main {{ max-width: 1320px; margin: 0 auto; padding: 24px; display: flex; flex-direction: column; gap: 20px; }}
  .kpi-grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 14px; }}
  .kpi {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; padding: 16px; }}
  .kpi .lbl {{ font-size: 0.78rem; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; }}
  .kpi .val {{ font-size: 1.55rem; font-weight: 700; margin-top: 4px; color: var(--ink); }}
  .kpi .note {{ font-size: 0.78rem; color: var(--muted); margin-top: 4px; }}
  .card {{ background: var(--card); border: 1px solid var(--border); border-radius: 10px; padding: 20px; }}
  .card h2 {{ margin: 0 0 12px; font-size: 1.08rem; font-weight: 700; }}
  .controls {{ display: flex; flex-wrap: wrap; gap: 12px; align-items: center; margin-bottom: 14px; }}
  select, button {{ font: inherit; font-size: 0.86rem; padding: 6px 10px; border-radius: 6px; border: 1px solid var(--border); background: #fff; color: var(--ink); cursor: pointer; }}
  button.primary {{ background: var(--accent); color: #fff; border-color: var(--accent); }}
  .two-col {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(460px, 1fr)); gap: 18px; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 0.83rem; }}
  th, td {{ padding: 8px 10px; border-bottom: 1px solid var(--border); text-align: left; }}
  th {{ background: #f1f5f9; font-weight: 600; color: #334155; position: sticky; top: 0; }}
  td.num, th.num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  .pill {{ display: inline-block; padding: 2px 7px; border-radius: 999px; font-size: 0.72rem; font-weight: 600; }}
  .pill.win {{ background: #d1fae5; color: var(--win); }}
  .pill.loss {{ background: #fee2e2; color: var(--loss); }}
  .pill.inc {{ background: #fef3c7; color: var(--warn); }}
  .pill.c1 {{ background: #e0f2fe; color: #0369a1; }}
  .pill.c2 {{ background: #f1f5f9; color: #475569; }}
  .bar-row {{ display: grid; grid-template-columns: 230px 1fr 90px; gap: 10px; align-items: center; margin: 6px 0; font-size: 0.82rem; }}
  .bar-track {{ background: #f1f5f9; height: 18px; border-radius: 4px; overflow: hidden; position: relative; }}
  .bar-fill {{ height: 100%; border-radius: 4px; }}
  .scroll-x {{ overflow-x: auto; }}
  svg.chart {{ width: 100%; height: auto; display: block; }}
  .muted {{ color: var(--muted); font-size: 0.82rem; }}
  .banner {{ background: #fffbeb; border: 1px solid #fde68a; color: #92400e; padding: 10px 14px; border-radius: 8px; font-size: 0.84rem; }}
</style>
</head>
<body>
<header>
  <h1>Skarve SOTA Zonal Statistics Benchmark Explorer</h1>
  <div class="sub" id="hdr-meta"></div>
</header>
<main>
  <div class="banner">
    Compare measurements within this run. Speedups compare Class 1 engines with complete pairs and passing checks.
    Fewer than six pairs are descriptive and always inconclusive. Class 2 engines use discrete pixel inclusion.
  </div>

  <div class="kpi-grid" id="kpis"></div>

  <div class="card">
    <h2>Interactive Workload Explorer</h2>
    <div class="controls">
      <label>Category: <select id="flt-cat"></select></label>
      <label>Dataset: <select id="flt-ds"></select></label>
      <label>Accuracy Class:
        <select id="flt-cls">
          <option value="class1_exact_fractional">Class 1 — Exact Fractional Only</option>
          <option value="class1_multicore">Class 1 — Multi-Core Scaling Only</option>
          <option value="all">All Classes (Class 1 + Class 2)</option>
          <option value="class2_discrete_center">Class 2 — Discrete Center-Pixel Only</option>
        </select>
      </label>
      <label>Metric:
        <select id="flt-metric">
          <option value="compute_median_ms">Compute Latency (ms)</option>
          <option value="process_median_ms">Cold Process Wall (ms)</option>
          <option value="peak_rss_median_mib">Peak RSS Memory (MiB)</option>
        </select>
      </label>
      <button class="primary" id="btn-dl-json">Download summary.json</button>
      <button id="btn-dl-csv">Download CSV</button>
    </div>
    <div class="controls">
      <label>Inspect Workload Detail: <select id="sel-workload"></select></label>
    </div>
    <div id="detail-bars"></div>
    <div class="scroll-x" style="margin-top:16px">
      <table id="tbl-workloads"></table>
    </div>
  </div>

  <div class="two-col">
    <div class="card">
      <h2>Scaling Law: Boundary Perimeter vs. Interior Area (WorldCover 10m)</h2>
      <p class="muted">Log-log plot of compute latency vs. covered pixels (r = 1 to 48 km, ~31k to ~72M cells). Slope α ≈ 1.0 = area-linear; α ≈ 0.5 = perimeter-linear.</p>
      <div id="svg-scaling"></div>
      <div id="scaling-legend" class="muted" style="margin-top:8px"></div>
    </div>
    <div class="card">
      <h2>SKV Preparation Break-Even (Amortized Queries N*)</h2>
      <p class="muted">Total elapsed time including full SKV compilation wall time vs. fastest native Class 1 competitor across 1 to 10,000 queries.</p>
      <div class="scroll-x"><table id="tbl-breakeven"></table></div>
    </div>
  </div>

  <div class="two-col">
    <div class="card">
      <h2>Remote Object Storage — Metered HTTP Range &amp; Live AWS S3</h2>
      <p class="muted">Exact physical HTTP requests, transferred KiB, and cold-start latency across 0 ms loopback, 35 ms WAN RTT, and live AWS S3 HTTPS.</p>
      <div class="scroll-x"><table id="tbl-remote"></table></div>
    </div>
    <div class="card">
      <h2>Adversarial Spotlight — Recorded Skarve Losses (Class 1)</h2>
      <p class="muted">Every tested Class 1 workload where Skarve Native or Skarve SKV had a median speedup ratio &lt; 1.0× against the fastest competitor.</p>
      <div class="scroll-x"><table id="tbl-losses"></table></div>
    </div>
  </div>

  <div class="card">
    <h2>Numerical Correctness Audit (Independent Shapely Float64 Oracle + Real Datasets)</h2>
    <div class="scroll-x"><table id="tbl-correctness"></table></div>
    <h3>Excluded measurements</h3>
    <pre id="excluded"></pre>
  </div>
</main>
<script>
const DATA = {data_json};
const factor = value => value < 0.01 ? value.toPrecision(2) : value.toFixed(2);
const ratio = value => value == null ? "—" : factor(value) + "×";

const fmtMs = v => v == null ? "—" : (v >= 1000 ? (v/1000).toFixed(2) + " s" : v.toFixed(1) + " ms");
const ENGINE_COLORS = {{
  "skarve-skv": "#0d9488", "skarve-skv-mt": "#059669", "skarve-skv-rowgroup": "#065f46", "skarve-skv-http": "#0d9488", "skarve-skv-rowgroup-http": "#065f46",
  "skarve-native": "#0f766e", "skarve-native-mt": "#0891b2", "skarve-native-http-default": "#0f766e", "skarve-native-http-tuned": "#0284c7",
  "skarve-skv-nosum": "#14b8a6", "exactextract-feature": "#2563eb", "exactextract-raster": "#1d4ed8",
  "gdal-zonal-frac-feature": "#7c3aed", "gdal-zonal-frac-raster": "#6d28d9", "gdal-zonal-frac-mt": "#5b21b6", "terra-exact": "#d97706",
  "gdal-zonal-default": "#64748b", "rasterstats-center": "#94a3b8", "rasterio-mask": "#475569"
}};

function init() {{
  const h = DATA.host_info.host;
  const runLink = h.github_run_url ? `<a href="${{h.github_run_url}}" target="_blank" rel="noopener">GitHub Actions Run #${{h.github_run_id}}</a>` : "Local execution";
  document.getElementById("hdr-meta").innerHTML = `
    <span>Commit: <code>${{DATA.host_info.skarve_git_sha.slice(0,10)}}</code></span>
    <span>Host: ${{h.cpu_model}} (${{h.logical_cpus}} vCPU, ${{h.mem_total_gib}} GiB)</span>
    <span>GDAL (Skarve / Comp): ${{DATA.host_info.skarve_linked_gdal}} / ${{DATA.host_info.competitor_versions.gdal || "?"}}</span>
    <span>${{runLink}}</span>
  `;

  // KPIs
  const fs = DATA.family_stats;
  const kpiList = [
    {{ lbl: "Class 1 Correctness Gate", val: DATA.correctness.all_class1_passed ? "100% PASS" : "CHECK AUDIT", note: "Independent Shapely float64 oracle + real cross-checks" }},
    {{ lbl: "SKV Interactive 20-Band", val: ratio(fs.A_B_interactive_multiband?.skv_vs_best_c1_gmean), note: "GeoMean vs fastest C1 competitor" }},
    {{ lbl: "SKV Repeated (25q Session)", val: ratio(fs.D_repeated_persistent?.skv_vs_best_c1_gmean), note: "Persistent open handle GeoMean" }},
    {{ lbl: "SKV Batch (Admin + 1k Hex)", val: ratio(fs.E_batch_throughput?.skv_vs_best_c1_gmean), note: "GeoMean vs fastest C1 competitor" }},
    {{ lbl: "SKV Scaling Slope α (10m)", val: (DATA.scaling.log_log_area_fits["skarve-skv"]?.slope ?? "—"), note: "vs exactextract α=" + (DATA.scaling.log_log_area_fits["exactextract-feature"]?.slope ?? "—") }},
    {{ lbl: "Class 1 ratios below 1", val: String(DATA.losses.length), note: "Includes inconclusive results" }},
  ];
  document.getElementById("kpis").innerHTML = kpiList.map(k => `
    <div class="kpi"><div class="lbl">${{k.lbl}}</div><div class="val">${{k.val}}</div><div class="note">${{k.note}}</div></div>
  `).join("");

  // Populate filters
  const cats = ["all", ...Array.from(new Set(Object.values(DATA.workloads).map(w => w.category))).sort()];
  const dss = ["all", ...Object.keys(DATA.datasets).sort()];
  document.getElementById("flt-cat").innerHTML = cats.map(c => `<option value="${{c}}">${{c}}</option>`).join("");
  document.getElementById("flt-ds").innerHTML = dss.map(d => `<option value="${{d}}">${{d}}</option>`).join("");

  ["flt-cat", "flt-ds", "flt-cls", "flt-metric"].forEach(id => document.getElementById(id).addEventListener("change", renderExplorer));
  document.getElementById("sel-workload").addEventListener("change", renderDetailBars);

  document.getElementById("btn-dl-json").onclick = () => downloadBlob(JSON.stringify(DATA, null, 2), "skarve_sota_summary.json", "application/json");
  document.getElementById("btn-dl-csv").onclick = () => {{
    const rows = [["bench_id","category","dataset_id","engine","accuracy_class","eligible","ok_count","fail_count","compute_median_ms","process_median_ms","peak_rss_median_mib","http_requests","http_bytes"]];
    for (const [bid, w] of Object.entries(DATA.workloads)) {{
      for (const [eng, d] of Object.entries(w.engines)) {{
        rows.push([bid, w.category, w.dataset_id, eng, d.accuracy_class, d.eligible, d.ok_count, d.fail_count, d.compute_median_ms, d.process_median_ms ?? "", d.peak_rss_median_mib ?? "", d.http_total_requests_median ?? "", d.http_body_bytes_median ?? ""]);
      }}
    }}
    downloadBlob(rows.map(r => r.join(",")).join("\\n"), "skarve_sota_summary.csv", "text/csv");
  }};

  renderExplorer();
  renderScalingChart();
  renderBreakeven();
  renderRemote();
  renderLosses();
  renderCorrectness();
}}

function downloadBlob(text, name, mime) {{
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([text], {{ type: mime }}));
  a.download = name;
  a.click();
}}

function filteredWorkloads() {{
  const cat = document.getElementById("flt-cat").value;
  const ds = document.getElementById("flt-ds").value;
  return Object.values(DATA.workloads).filter(w =>
    (cat === "all" || w.category === cat) && (ds === "all" || w.dataset_id === ds)
  );
}}

function renderExplorer() {{
  const list = filteredWorkloads();
  const sel = document.getElementById("sel-workload");
  const prev = sel.value;
  sel.innerHTML = list.map(w => `<option value="${{w.bench_id}}">${{w.bench_id}} — ${{w.title}}</option>`).join("");
  if (list.some(w => w.bench_id === prev)) sel.value = prev;

  const tbl = document.getElementById("tbl-workloads");
  tbl.innerHTML = `<thead><tr>
    <th>Workload</th><th>Category</th><th class="num">Zones</th>
    <th class="num">Skarve Native</th><th class="num">Skarve SKV</th>
    <th>Fastest C1 Comp</th><th class="num">Comp</th><th class="num">Native Speedup</th><th class="num">SKV Speedup</th>
  </tr></thead><tbody>` + list.map(w => {{
    const nat = w.skarve_native_ref ? w.engines[w.skarve_native_ref] : null;
    const skv = w.skarve_skv_ref ? w.engines[w.skarve_skv_ref] : null;
    const bc = w.best_class1_competitor;
    const bcd = bc ? w.engines[bc] : null;
    const pn = bc ? w.paired?.vs_skarve_native?.comparisons?.[bc] : null;
    const ps = bc ? w.paired?.vs_skarve_skv?.comparisons?.[bc] : null;
    const badge = p => {{
      if (!p) return "—";
      const interval = p.ci95_low == null ? `inconclusive (${{p.n_pairs}} pairs)`
        : `[${{factor(p.ci95_low)}}–${{factor(p.ci95_high)}}]`;
      const color = p.verdict === "win" ? "win" : p.verdict === "loss" ? "loss" : "inc";
      return `<span class="pill ${{color}}">${{ratio(p.median_ratio)}} ${{interval}}</span>`;
    }};
    return `<tr>
      <td><code>${{w.bench_id}}</code></td>
      <td>${{w.category}}</td>
      <td class="num">${{w.zone_count}}</td>
      <td class="num">${{nat ? fmtMs(nat.compute_median_ms) : "—"}}</td>
      <td class="num">${{skv ? fmtMs(skv.compute_median_ms) : "—"}}</td>
      <td><code>${{bc || "—"}}</code></td>
      <td class="num">${{bcd ? fmtMs(bcd.compute_median_ms) : "—"}}</td>
      <td class="num">${{badge(pn)}}</td>
      <td class="num">${{badge(ps)}}</td>
    </tr>`;
  }}).join("") + "</tbody>";

  renderDetailBars();
}}

function renderDetailBars() {{
  const bid = document.getElementById("sel-workload").value;
  const cls = document.getElementById("flt-cls").value;
  const metric = document.getElementById("flt-metric").value;
  const w = DATA.workloads[bid];
  const box = document.getElementById("detail-bars");
  if (!w) {{ box.innerHTML = ""; return; }}
  const items = Object.values(w.engines)
    .filter(d => d.eligible && d[metric] != null && (
      cls === "all" ||
      d.accuracy_class === cls ||
      (w.category === "I_multicore_scaling" && cls === "class1_exact_fractional" && d.accuracy_class === "class1_multicore")
    ))
    .sort((a, b) => a[metric] - b[metric]);
  const maxV = Math.max(...items.map(d => d[metric]), 1e-6);
  const unit = metric === "peak_rss_median_mib" ? " MiB" : " ms";
  box.innerHTML = items.map(d => {{
    const pct = Math.max(2, (d[metric] / maxV) * 100);
    const col = ENGINE_COLORS[d.engine] || "#334155";
    const valTxt = metric === "peak_rss_median_mib" ? d[metric].toFixed(1) + unit : fmtMs(d[metric]);
    const ctag = d.accuracy_class === "class1_exact_fractional"
      ? '<span class="pill c1">C1</span>'
      : d.accuracy_class === "class1_multicore"
      ? '<span class="pill c1">C1-MT</span>'
      : '<span class="pill c2">C2</span>';
    return `<div class="bar-row">
      <div>${{ctag}} <code>${{d.engine}}</code></div>
      <div class="bar-track"><div class="bar-fill" style="width:${{pct}}%;background:${{col}}"></div></div>
      <div style="text-align:right;font-variant-numeric:tabular-nums"><strong>${{valTxt}}</strong></div>
    </div>`;
  }}).join("");
}}

function renderScalingChart() {{
  const series = DATA.scaling.series;
  const keys = ["skarve-skv", "skarve-native", "exactextract-feature", "gdal-zonal-frac-feature", "skarve-skv-nosum"].filter(k => series[k]?.length >= 2);
  const allPts = keys.flatMap(k => series[k]);
  if (!allPts.length) return;
  const minX = Math.log10(Math.min(...allPts.map(p => p.estimated_cells)));
  const maxX = Math.log10(Math.max(...allPts.map(p => p.estimated_cells)));
  const minY = Math.log10(Math.min(...allPts.map(p => p.compute_median_ms)));
  const maxY = Math.log10(Math.max(...allPts.map(p => p.compute_median_ms)));
  const W = 540, H = 260, pad = {{ l: 58, r: 20, t: 16, b: 36 }};
  const sx = x => pad.l + ((Math.log10(x) - minX) / Math.max(maxX - minX, 0.1)) * (W - pad.l - pad.r);
  const sy = y => H - pad.b - ((Math.log10(y) - minY) / Math.max(maxY - minY, 0.1)) * (H - pad.t - pad.b);

  let svg = `<svg class="chart" viewBox="0 0 ${{W}} ${{H}}">`;
  svg += `<line x1="${{pad.l}}" y1="${{H-pad.b}}" x2="${{W-pad.r}}" y2="${{H-pad.b}}" stroke="#cbd5e1"/>`;
  svg += `<line x1="${{pad.l}}" y1="${{pad.t}}" x2="${{pad.l}}" y2="${{H-pad.b}}" stroke="#cbd5e1"/>`;
  for (let p = Math.ceil(minX); p <= Math.floor(maxX); p++) {{
    const x = sx(10 ** p);
    svg += `<line x1="${{x}}" y1="${{pad.t}}" x2="${{x}}" y2="${{H-pad.b}}" stroke="#f1f5f9"/>`;
    svg += `<text x="${{x}}" y="${{H-16}}" font-size="10" text-anchor="middle" fill="#64748b">10^${{p}} px</text>`;
  }}
  for (let p = Math.ceil(minY); p <= Math.floor(maxY); p++) {{
    const y = sy(10 ** p);
    svg += `<line x1="${{pad.l}}" y1="${{y}}" x2="${{W-pad.r}}" y2="${{y}}" stroke="#f1f5f9"/>`;
    svg += `<text x="${{pad.l-6}}" y="${{y+3}}" font-size="10" text-anchor="end" fill="#64748b">${{10**p}}ms</text>`;
  }}
  for (const k of keys) {{
    const col = ENGINE_COLORS[k] || "#334155";
    const pts = series[k].map(p => `${{sx(p.estimated_cells).toFixed(1)}},${{sy(p.compute_median_ms).toFixed(1)}}`).join(" ");
    svg += `<polyline fill="none" stroke="${{col}}" stroke-width="2.4" points="${{pts}}"/>`;
    for (const p of series[k]) {{
      svg += `<circle cx="${{sx(p.estimated_cells).toFixed(1)}}" cy="${{sy(p.compute_median_ms).toFixed(1)}}" r="3.5" fill="${{col}}"><title>${{k}} r=${{p.radius_km}}km: ${{fmtMs(p.compute_median_ms)}}</title></circle>`;
    }}
  }}
  svg += `</svg>`;
  document.getElementById("svg-scaling").innerHTML = svg;
  document.getElementById("scaling-legend").innerHTML = keys.map(k => {{
    const fit = DATA.scaling.log_log_area_fits[k];
    return `<span style="margin-right:12px"><span style="display:inline-block;width:10px;height:10px;background:${{ENGINE_COLORS[k]}};border-radius:2px"></span> <code>${{k}}</code> (α=${{fit?.slope ?? "?"}}, R²=${{fit?.r2 ?? "?"}})</span>`;
  }}).join("");
}}

function renderBreakeven() {{
  const tbl = document.getElementById("tbl-breakeven");
  tbl.innerHTML = `<thead><tr>
    <th>Dataset</th><th class="num">Compile</th><th class="num">SKV ms/q</th><th>Best Comp</th><th class="num">Comp ms/q</th><th class="num">N* Break-Even</th><th class="num">1-Shot</th><th class="num">1k Queries</th>
  </tr></thead><tbody>` + DATA.breakeven.map(b => `<tr>
    <td><code>${{b.dataset_id}}</code></td>
    <td class="num">${{(b.compile_wall_ms/1000).toFixed(2)}} s</td>
    <td class="num">${{b.skv_ms_per_query.toFixed(1)}}</td>
    <td><code>${{b.best_competitor}}</code></td>
    <td class="num">${{b.best_comp_ms_per_query.toFixed(1)}}</td>
    <td class="num"><strong>${{b.breakeven_queries_vs_best_comp ?? "never"}}</strong></td>
    <td class="num">${{b.horizons["1"].skv_speedup_incl_compile}}×</td>
    <td class="num"><strong>${{b.horizons["1000"].skv_speedup_incl_compile}}×</strong></td>
  </tr>`).join("") + "</tbody>";
}}

function renderRemote() {{
  const remoteIds = ["catG_http0ms_wp20_medium","catG_http35ms_wp20_medium","catG_http35ms_dem_large","catG2_live_s3_worldcover","catG2_live_s3_dem"];
  const rows = [];
  for (const bid of remoteIds) {{
    const w = DATA.workloads[bid];
    if (!w) continue;
    for (const d of Object.values(w.engines).filter(x => x.eligible).sort((a,b) => a.compute_median_ms - b.compute_median_ms)) {{
      rows.push(`<tr>
        <td><code>${{bid}}</code></td><td><code>${{d.engine}}</code></td>
        <td class="num"><strong>${{fmtMs(d.compute_median_ms)}}</strong></td>
        <td class="num">${{d.http_total_requests_median ?? "S3"}}</td>
        <td class="num">${{d.http_body_bytes_median != null ? (d.http_body_bytes_median/1024).toFixed(1) + " KiB" : "S3"}}</td>
      </tr>`);
    }}
  }}
  document.getElementById("tbl-remote").innerHTML = `<thead><tr><th>Scenario</th><th>Engine</th><th class="num">Compute</th><th class="num">HTTP Reqs</th><th class="num">Bytes</th></tr></thead><tbody>${{rows.join("")}}</tbody>`;
}}

function renderLosses() {{
  const tbl = document.getElementById("tbl-losses");
  if (!DATA.losses.length) {{
    const any = Object.values(DATA.workloads).some(w => w.best_class1_competitor && (w.skarve_native_ref || w.skarve_skv_ref));
    tbl.innerHTML = any ? "<tbody><tr><td>No median below 1.</td></tr></tbody>" : "<tbody><tr><td>No eligible comparisons.</td></tr></tbody>";
    return;
  }}
  tbl.innerHTML = `<thead><tr><th>Workload</th><th>Skarve</th><th>Competitor</th><th class="num">Ratio</th><th class="num">Skarve</th><th class="num">Comp</th></tr></thead><tbody>` +
    DATA.losses.map(l => `<tr>
      <td><code>${{l.bench_id}}</code></td><td><code>${{l.skarve_engine}}</code></td><td><code>${{l.competitor}}</code></td>
      <td class="num"><span class="pill ${{l.verdict === 'loss' ? 'loss' : 'inc'}}">${{ratio(l.ratio)}} ${{l.verdict}}</span></td>
      <td class="num">${{fmtMs(l.skarve_ms)}}</td><td class="num">${{fmtMs(l.comp_ms)}}</td>
    </tr>`).join("") + "</tbody>";
}}

function renderCorrectness() {{
  const excluded = [];
  for (const w of Object.values(DATA.workloads)) {{
    for (const d of Object.values(w.engines)) {{
      if (!d.eligible) {{
        const reason = [d.accuracy_issue, d.error].filter(Boolean).join(" · ");
        excluded.push(`${{w.bench_id}} / ${{d.engine}} (${{d.ok_count}} completed, ${{d.fail_count}} failed) ${{reason}}`);
      }}
    }}
  }}
  document.getElementById("excluded").textContent = excluded.join("\\n") || "None";
  const rows = [];
  for (const [eng, info] of Object.entries(DATA.correctness.synthetic_oracle.engines)) {{
    const gate = info.passed === true ? '<span class="pill win">PASS</span>' : info.passed === null ? '<span class="pill c2">Class 2</span>' : '<span class="pill loss">FAIL</span>';
    rows.push(`<tr><td>Synthetic Oracle (9 cases)</td><td><code>${{eng}}</code></td><td>${{gate}}</td><td class="num">${{info.max_rel_err ? info.max_rel_err.sum.toExponential(2) : "—"}}</td><td class="num">${{info.max_rel_err ? info.max_rel_err.mean.toExponential(2) : "—"}}</td></tr>`);
  }}
  for (const [cid, emap] of Object.entries(DATA.correctness.real_checks)) {{
    for (const [eng, info] of Object.entries(emap)) {{
      if (!info || info.role === "reference") continue;
      if (!info.ok || !info.max_rel_err) {{
        rows.push(`<tr><td><code>${{cid}}</code></td><td><code>${{eng}}</code></td><td class="loss">ERROR</td><td>—</td><td>—</td></tr>`);
        continue;
      }}
      const gate = info.passed === true ? '<span class="pill win">PASS</span>' : info.passed === null ? '<span class="pill c2">Class 2 err</span>' : '<span class="pill loss">FAIL</span>';
      rows.push(`<tr><td><code>${{cid}}</code></td><td><code>${{eng}}</code></td><td>${{gate}}</td><td class="num">${{info.max_rel_err.sum.toExponential(2)}}</td><td class="num">${{info.max_rel_err.mean.toExponential(2)}}</td></tr>`);
    }}
  }}
  document.getElementById("tbl-correctness").innerHTML = `<thead><tr><th>Check</th><th>Engine</th><th>Gate</th><th class="num">Max Rel Err (sum)</th><th class="num">Max Rel Err (mean)</th></tr></thead><tbody>${{rows.join("")}}</tbody>`;
}}

init();
</script>
</body>
</html>
"""
    (out_dir / "dashboard.html").write_text(html)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--baseline-summary", type=Path, help="Compare with a previous summary.json")
    args = parser.parse_args()
    out = args.out.resolve()
    # Read the baseline before writing any output. It may be the previous
    # summary in the same directory.
    baseline_summary = None
    if args.baseline_summary:
        if not args.baseline_summary.is_file():
            parser.error(f"Cannot find baseline summary {args.baseline_summary}")
        try:
            baseline_summary = load_baseline(args.baseline_summary)
        except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
            parser.error(f"Invalid baseline summary {args.baseline_summary} ({error})")
    summary = analyze(out)
    generate_report_md(summary, out, baseline_summary=baseline_summary)
    generate_dashboard_html(summary, out)
    print(f"[analyze] Wrote summary.json, summary.csv, REPORT.md, dashboard.html to {out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
