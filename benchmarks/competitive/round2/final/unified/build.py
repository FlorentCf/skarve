"""Assemble the offline Skarve dashboard from the archived, selected results."""
from __future__ import annotations

import argparse
from collections import Counter
import csv
from fractions import Fraction
import json
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
HTML = HERE / "skarve.html"
SOURCE = "9e827bed69287ce60ce560f5f36480d768c9e776"
FOLDERS = ("data/export", "data/recheck/export", "v06/export", "round2/export")
IDS = ("63efb72", "3071aa4", "d4207ab", "23155a0", "c49fa75")
CATEGORIES = ("scope", "panel", "case", "target", "rival", "kind", "clock", "selection",
              "stage", "verdict", "pointwise_direction", "reason")
MEASURES = ("cpus", "horizon", "n", "target_ms", "rival_ms", "ratio", "low", "high",
            "run", "lower_time_pairs")
KEY = ("scope", "panel", "case", "selection", "cpus", "target", "rival", "kind",
       "clock", "horizon", "run", "ratio", "verdict", "target_ms", "rival_ms")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def table(folder, name):
    with (ROOT / folder / (name + ".csv")).open(encoding="utf-8", newline="") as src:
        yield from csv.DictReader(src)


def key(row):
    return tuple(row.get(field) or "" for field in KEY)


def legacy(folder):
    """Match the selected stage to its own two medians, including confirmations."""
    def setting(row, engine):
        return (*(row[f] for f in ("series", "stage", "boundary", "case", "cpus")), engine)

    times = {}
    for row in table(folder, "cells"):
        if row["stage"] in ("primary", "confirmation") and row["boundary"] == "warm-files":
            cell = setting(row, row["engine"])
            check(cell not in times, f"Ambiguous measurement {cell}")
            times[cell] = row["ms"]
    for row in table(folder, "decisions"):
        row.update(scope="registered", panel="registered", clock="query", horizon="1",
                   kind="internal" if row["rival"] == "skarve" else "external", selection="all")
        if row["verdict"] != "excluded":
            for side in ("target", "rival"):
                row[side + "_ms"] = times[setting(row, row[side])]
        yield row


def results(folder):
    if folder.startswith("data/"):
        yield from legacy(folder)
        return
    losses = Counter(key(row) for row in table(folder, "losses"))
    specialists = Counter(key(row) for row in table(folder, "specialist"))
    names = ["registered-decisions", "comparisons"]
    if folder == "round2/export":
        names.extend(["conversion", "admin-pairs"])
    for name in names:
        for row in table(folder, name):
            slower = bool(row["ratio"]) and float(row["ratio"]) < 20 / 21
            check(slower == (row["loss_over_5"] == "True"), f"Loss threshold drift {key(row)}")
            if slower:
                losses[key(row)] -= 1
            if row["scope"] == "specialist":
                specialists[key(row)] -= 1
            yield row
    check(not any(losses.values()), f"Unmatched loss in {folder}")
    check(not any(specialists.values()), f"Unmatched specialist in {folder}")


def number(value):
    if not value:
        return None
    return int(value) if value.isdigit() else float(value)


def pack(row, codes):
    formal = row["scope"] in ("registered", "specialist")
    if row["verdict"] != "excluded":
        bounds = row["simultaneous" if formal else "pointwise"]
        lo, hi = json.loads(bounds)
        check(0 < lo <= float(row["ratio"]) <= hi, f"Invalid bounds {key(row)}")
        check(row["target_ms"] and row["rival_ms"], f"Missing time {key(row)}")
        row.update(low=str(lo), high=str(hi))
    else:
        check(not row["ratio"], "Excluded ratio")
    return [codes.setdefault(row.get(k, ""), len(codes)) for k in CATEGORIES] + [
        number(row.get(k)) for k in MEASURES]


def final_check():
    data = read("round2/final/summary.json")
    admin = data["admin"]
    check(data["verdict"] == "GO" and not data["issues"] and data["release"]["ready"],
          "Unexpected release status")
    check(data["ci_passed"] == sum(job["required"] for job in data["release"]["checks"]),
          "CI job count changed")
    pairs = list(table("round2/final", "pairs"))
    for name, result in admin["results"].items():
        subset = [p for p in pairs if p["method"] == name and p["warmup"] == "False"]
        check(len(subset) == 61 and all(p["identical"] == "True" for p in subset),
              "Missing paired answers")
        ratios = sorted(Fraction(r["previous_ms"]) / Fraction(r["candidate_ms"]) for r in subset)
        for field, rank in zip(("lower", "ratio", "upper"), (21, 31, 41)):
            check(float(ratios[rank - 1]) == result[field], "Final ratio drift")
        for field in ("previous_ms", "candidate_ms"):
            check(median(float(r[field]) for r in subset) == result[field], "Final timing drift")
        check(result["excludes_over_5"] and result["verdict"] == "equivalent", "Parity drift")
    return dict(sha=data["candidate"], parent=data["parent"], status=data["verdict"],
                jobs=data["ci_passed"], steps=data["steps"]["checked"],
                fixed=data["steps"]["delta"]["repaired"], ids=data["identity"]["unique"],
                budgets=sum(data["identity"]["budget"].values()), blocks=data["blocks"]["rows"],
                extra=data["extra"]["geometry"]["checked"], controls=data["controls"],
                pairs=len(pairs) // len(admin["results"]) - 1, fields=admin["fields"],
                admin=admin["results"], run=admin["source"])


def model():
    final = final_check()
    codes = {"": 0}
    versions = []
    builds = [read("data/rc/runs.json")["candidate"], read("data/recheck/freeze.json")["branch_commit"],
              *(read(path + "/summary.json")["engine"] for path in FOLDERS[2:])]
    check(tuple(sha[:7] for sha in [*builds, final["sha"]]) == IDS and builds[-1] == final["parent"],
          "Incorrect version chain")
    labels = {r["case"]: r["label"] for r in table(FOLDERS[0], "cells")
              if r["stage"] == "primary" and r["boundary"] == "warm-files"}
    check(len(labels) == 9, "Unexpected workload count")
    for folder, sha in zip(FOLDERS, builds):
        rows = []
        prices = {}
        for row in results(folder):
            if row["scope"] == "registered":
                series = "confirm-" if row["stage"] == "confirmation" else "closed-"
                check(row["series"] == series + sha[:7], "Mismatched study")
            if row["scope"] == "conversion" and row["ratio"]:
                prices[len(rows)] = {k: number(row[k]) for k in (
                    "query_ms", "target_preparation_ms", "model_first", "observed_first",
                    "observed_sustained", "min_build_ms", "max_build_ms")}
            rows.append(pack(row, codes))
        versions.append(dict(sha=sha, folder=folder, rows=rows, prices=prices))
    return dict(source=SOURCE, final=final, versions=versions, labels=labels, codes=list(codes),
                categories=CATEGORIES, measures=MEASURES)


def compact(data):
    return json.dumps(data, ensure_ascii=False, allow_nan=False, separators=(",", ":"))


def render():
    data = model()
    # Keep one comparison per line so any data changes can be reviewed in a diff.
    payload = compact(data).replace("],[", "],\n[").replace("<", "\\u003c")
    html = (HERE / "template.html").read_text(encoding="utf-8")
    scripts = [(HERE / name).read_text(encoding="utf-8").rstrip()
               for name in ("app.js", "results.js", "history.js")]
    for tag, body in (("DATA", payload), ("STYLE", (HERE / "style.css").read_text(encoding="utf-8")),
                      ("APP", "\n\n".join([*scripts, "render();"]))):
        marker = "@@" + tag + "@@"
        check(html.count(marker) == 1, f"Missing or duplicate {marker}")
        html = html.replace(marker, body.rstrip())
    return html.encode("utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Compare with the tracked file")
    args = parser.parse_args()
    output = render()
    if args.check:
        check(HTML.read_bytes() == output, "Stale dashboard. Rebuild with build.py")
    else:
        HTML.write_bytes(output)
    print(f"{HTML.name} · {len(output):,} bytes · {'verified' if args.check else 'built'}")
