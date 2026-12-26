"""Cross-check real outputs for the exact call, configuration, workload and transport.

A disagreement between independent readers is a dispute, not proof either is wrong.
The separate synthetic oracle remains necessary to interpret this evidence.
"""
from __future__ import annotations

import hashlib
import json

from correctness import compare_rows, finite_number

PROFILE = {
    "standard5": ("sum", "support", "mean", "min", "max"),
    "sum_only": ("sum",),
    "quantile": ("median", "q25", "q50", "q75"),
}


def shape_ok(rows, item):
    if not isinstance(rows, list) or len(rows) != item["zone_count"]:
        return False
    ids = set()
    for row in rows:
        if not isinstance(row, dict):
            return False
        key = row.get("zone_id")
        if not isinstance(key, str) or not key or key in ids:
            return False
        ids.add(key)
        bands = row.get("bands")
        if not isinstance(bands, list) or len(bands) != item["band_count"]:
            return False
        if item["stat_profile"] == "sum_only" and not all(
                isinstance(b, dict) and finite_number(b.get("sum")) for b in bands):
            return False
    return ids == set(item["zone_ids"])


def check_round(item, records):
    """Retain timings and digests, including disagreements. Drop large result tables."""
    fields = PROFILE[item["stat_profile"]]
    available = {}
    anchors = []
    for rec in records:
        rows = rec.pop("rows", None)
        engine = rec["engine"]
        if not rec.get("ok"):
            rec["gate"] = dict(accepted=False, reason="No completed call")
            continue
        if not shape_ok(rows, item):
            rec["gate"] = dict(accepted=False, reason="Unexpected IDs, row count or band count")
            continue
        own = compare_rows(rows, rows, fields=fields, abs_tol=0, rel_tol=0)
        if not own["passed"]:
            rec["gate"] = dict(accepted=False, reason="Invalid result schema", sample=own["sample_mismatches"][:1])
            continue
        rec["answer_sha256"] = hashlib.sha256(
            json.dumps(rows, separators=(",", ":"), allow_nan=False).encode()
        ).hexdigest()
        available[engine] = rows
        if engine.startswith("exactextract-"):
            anchors.append(engine)

    def agreement(a, b):
        eps = 0 if item["stat_profile"] == "quantile" else 1e-4
        return compare_rows(available[a], available[b], fields=fields, abs_tol=eps, rel_tol=eps)

    direct = next((e for e in ("skarve-native", "skarve-native-http-default") if e in available), None)
    if item["stat_profile"] == "quantile":
        # A separate synthetic oracle checks the rank definition. This test
        # only checks that the two Skarve readers agree for this workload.
        anchor = direct
        common = bool(direct)
    else:
        anchor = next((e for e in ("exactextract-feature", "exactextract-raster") if e in anchors), None)
        common = bool(direct and anchor and agreement(direct, anchor)["passed"])
    for rec in records:
        engine = rec["engine"]
        if "gate" in rec:
            continue
        if rec["accuracy_class"].startswith("class2"):
            rec["gate"] = dict(accepted=True, scope="shape only, different pixel inclusion")
        elif not common:
            rec["gate"] = dict(accepted=False, reason="Missing or disputed independent cross-check")
            if anchor and direct:
                rec["gate"]["sample"] = agreement(direct, anchor)["sample_mismatches"][:1]
        else:
            check = agreement(engine, anchor)
            rec["gate"] = dict(accepted=check["passed"], anchor=anchor, compared=check["compared_slots"],
                               mismatches=check["mismatch_count"], max_abs=check["max_abs_err"],
                               max_rel=check["max_rel_err"], sample=check["sample_mismatches"][:1])
            if not check["passed"]:
                rec["gate"]["reason"] = "Output differs from matched workload cross-check"
