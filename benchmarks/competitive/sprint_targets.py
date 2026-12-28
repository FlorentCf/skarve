"""Derive sprint targets from complete, eligible pairs on the frozen replacement."""
from __future__ import annotations

from collections import Counter, defaultdict
import json
from pathlib import Path

import export_study
from agreement import ROOT
from evidence import must
from inference import LOW
from method_index import lookup
import tradeoffs

METHODS = lookup()
STRIPS = {"pop.tif", "rwanda_pop.tif"}
STRIPS.update(Path(k).stem for k in json.loads(
    (ROOT / "data/definitions/transfer_inputs.json").read_bytes())["rasters"])
RESERVED = {"geohalo-ram", "geohalo-npz", "extractrs-ram", "burn-parquet-index", "terrio-reducer"}
# Post-hoc profiling hypotheses. End-to-end timing cannot identify a causal component.
REUSE = "fixed-polygon reuse"
SKV = "multi-band SKV layout"
START = "cold startup"
SCALE = "multi-core scaling"
STRIP = "LZW/strip decode"
GEOM = "per-feature geometry/check"


def profile(row, cells):
    name, cpu, target = row["case"], row["cpus"], row["target"]
    ref = cells[name, cpu, target]
    one = cells.get((name, 1, target))
    clock = row["clock"]
    boundary = row["boundary"]
    if row["rival"] in RESERVED:
        return REUSE, "Reusable weights or pixel membership for the same grid and zones"
    if boundary in ("bundle", "arrivals"):
        return REUSE, "Four aligned layers share zone geometry"
    if boundary == "reuse" and row.get("target_build_ms"):
        return REUSE, "Separate the paid build from recurring calls and test coverage reuse"
    if row["bands"] > 1 and ("skv" in target or name.startswith("brussels_20_")):
        return SKV, "Compare direct band scheduling with tile size, predictor and grouping at fixed selection"
    if boundary in ("http", "http-tuned", "live-s3"):
        if clock in ("open_2_ms", "open_3_ms", "queries_ms"):
            return REUSE, "Repeated URL and polygon. Check retained ranges and request counts"
        return START, "Separate first open from object requests, transfer and scheduling"
    if clock == "process" or (boundary == "cold" and clock != "query"):
        return START, "Check interpreter, imports and extension initialization before file work"
    if (clock == "main" and cpu > 1 and one and one["eligible"] and
            ref["ms"] >= one["ms"] / 1.05 and row["zones"] > 1 and boundary != "reuse"):
        return SCALE, "Same target improved by at most 5% over one CPU on this worker"
    if (row["raster"] in STRIPS and target in ("skarve", "skarve-carve", "skarve-preload")
            and boundary not in ("decoded", "resident") and
            (row["zones"] <= 1 or name.startswith("stores_") or name in ("visit", "return", "retail")
             or row["raster"] not in ("pop.tif", "rwanda_pop.tif"))):
        return STRIP, "Wide LZW strips for small selections. Compare the matched tiled control"
    if boundary in ("cli", "cli-geojson") and row["zones"] == 1:
        return START, "Command includes process startup and output"
    if boundary == "persistent" and name == "return":
        return REUSE, "Repeated visit. Profile retaining coverage on an immutable source"
    if row["raster"].endswith(".zarr"):
        return GEOM, "Separate geometry dispatch from Zarr chunk access and array materialization"
    if row["profile"] in ("percentiles", "weighted", "shares", "classes", "moments"):
        return GEOM, "Time clipping and the requested per-zone statistic separately"
    if boundary == "decoded":
        return GEOM, "Pixels already decoded. Separate geometry, array conversion and reduction"
    if row["zones"] > 1:
        return GEOM, "Profile per-zone validation, clipping, reduction and output"
    return GEOM, "Single feature. Separate geometry checks, reduction and raster access"


def identify(report, row, cells, clock="main", source="tradeoffs.csv", record=None, calls=None):
    target, rival = row["target"], row["rival"]
    name, cpu = row["case"], row["cpus"]
    a, b = [cells[name, cpu, k] for k in (target, rival)]
    must(a["eligible"] and b["eligible"] and a["semantics"] == b["semantics"] == "Planar fractional",
         "Ineligible sprint target")
    must(row["target_ms"] > 0 and row["rival_ms"] > 0 and row["n"] > 0 and
         0 < row["ratio"] < LOW, "Not a complete pair over the margin")
    info = export_study.label(a)
    registered = row["role"] == "registered"
    project = "Terrio.ZonalReducer" if rival == "terrio-reducer" else METHODS[rival]["project"]
    # Preserve the numeric ratio from the paired reader, irrespective of individual medians.
    ratio = row["ratio"]
    point = row["pointwise"]
    sim = row.get("simultaneous") or (None, None)
    if registered:
        must((sim[1] < LOW) == (row["decision"] == "loss"), "Inconsistent registered loss")
    host = report["machine"]
    if " • " in host:
        host = host.split(" • ")[1]
    result = dict(study=report["study"], series=report["name"], run=report.get("run"),
                  host=host, case=name, cpus=cpu, boundary=a["boundary"], clock=clock,
                  calls=calls if calls is not None else a.get("calls"),
                  delay_ms=row.get("delay", a.get("rtt_ms")), raster=a["raster"], profile=info["profile"],
                  bands=info["bands"], zones=info["zones"], semantics=a["semantics"],
                  target=target, project=project, rival=rival, skarve_ms=row["target_ms"],
                  rival_ms=row["rival_ms"], ratio=ratio, speedup=1 / ratio,
                  over_5pct_less_time=ratio < .95, n=row["n"], role=row["role"],
                  stage=row.get("stage"), decision=row.get("decision"), pointwise_lo=point[0],
                  pointwise_hi=point[1], simultaneous_lo=sim[0], simultaneous_hi=sim[1],
                  target_build_ms=row.get("target_build_ms"), rival_build_ms=row.get("rival_build_ms"),
                  target_index=a.get("index"), rival_index=b.get("index"),
                  evidence=source, record=record)
    one = cells.get((name, 1, target))
    result["one_cpu_skarve_ms"] = one["ms"] if clock == "main" and cpu > 1 and one and one["eligible"] else None
    result["hypothesis"], result["check"] = profile(result, cells)
    return result


def independent(data):
    reports = {s["name"]: s for s in data["series"]}
    cells = {key: {(c["case"], c["cpus"], c["engine"]): c for c in s["cells"]}
             for key, s in reports.items()}
    must(len(reports) == len(data["series"]), "Duplicate study")
    selected = {tradeoffs.signature(d): d for d in data["decisions"] if not tradeoffs.skarve(d["rival"])}
    seen = set()
    rows = []
    eligible = Counter()
    for i, pair in enumerate(tradeoffs.external(data), 1):
        key = tradeoffs.signature(pair)
        if pair["role"] == "additional stage":
            must(key not in selected, "Dropped a selected stage")
            continue
        if key in selected:
            must(pair["role"] == "registered" and pair["decision"] == selected[key]["verdict"]
                 and pair.get("ratio") == selected[key].get("ratio"), "Unresolved registration")
            seen.add(key)
        if pair["n"]:
            eligible[pair["role"]] += 1
            if pair["ratio"] < LOW:
                series = pair["series"]
                rows.append(identify(reports[series], pair, cells[series], record=i))
    must(seen == selected.keys(), "Incomplete registered coverage")
    return rows, eligible, reports, cells


def other_clocks(data, reports, cells):
    """Only existing secondary timing comparisons, with no synthetic best-per-round rivals."""
    import paired_clocks
    import session_review
    import changing
    import response
    clocks = paired_clocks.compare(data)[1]
    for i, r in enumerate(clocks, 1):
        if not (r["eligible"] and tradeoffs.skarve(r["target"]) and not tradeoffs.skarve(r["rival"])):
            continue
        alt = "query" if r["main_clock"] == "process" else "process"
        if r[alt + "_ratio"] < LOW:
            row = dict(r, role="alternate clock")
            for k in ("ratio", "pointwise", "target_ms", "rival_ms"):
                row[k] = r[alt + "_" + k]
            series = r["series"]
            yield identify(reports[series], row, cells[series], alt, "clocks.csv", i)

    def series_rows(tag, reader):
        for report in data["series"]:
            if report["study"] in tag:
                yield from reader(ROOT / report["source"])

    streams = [
        ("sessions.csv", "cumulative through call", session_review.recorded_prefixes(data)),
        ("arrivals.csv", "cumulative through layer", series_rows({"arrivals", "zonal-arrivals"}, changing.prefix_results)),
        ("responses.csv", "delivery through call", series_rows({"response"}, response.results)),
    ]
    for source, clock, stream in streams:
        for i, row in enumerate(stream, 1):
            if (not tradeoffs.skarve(row["target"]) or tradeoffs.skarve(row["rival"]) or
                    row["rival"].startswith("best-") or row["ratio"] >= LOW):
                continue
            if row["calls"] == row.get("horizon", 4 if source == "arrivals.csv" else None):
                continue  # The main matrix already includes this entire clock.
            series = row["series"]
            yield identify(reports[series], dict(row, role="prefix"), cells[series], clock, source, i, row["calls"])

    diag = data["diagnostics"].get("reopens")
    if diag:
        from reopens import BUDGET
        workers = {(c["delay"], c["boundary"], c["engine"]): c for c in diag["cells"]}
        report = dict(study="reopens", name="reopens", machine=diag["host"], run=diag["run"])
        for i, r in enumerate(diag["pairs"], 1):
            if tradeoffs.skarve(r["other"]) or not r["n"] or r["ratio"] >= LOW:
                continue
            group = {}
            row = dict(r, case="http", cpus=BUDGET, role="reopen control", rival=r["other"])
            for side, field in (("target", "target_ms"), ("rival", "rival_ms")):
                engine = row[side]
                cell = workers[r["delay"], r["boundary"], engine]
                group["http", BUDGET, engine] = dict(cell, case="http", raster="pop-cog.tif",
                    index=engine=="skarve-skv", semantics="Planar fractional")
                row[field] = cell[r["clock"]]
            yield identify(report, row, group, r["clock"], "reopen_pairs.csv", i,
                           3 if r["clock"] in ("process_ms", "queries_ms") else None)


def csv_text(rows):
    return export_study.csv_bytes(export_study.pack(rows)).decode("utf-8")


def cell_key(row):
    return tuple(row[k] for k in ("series", "case", "cpus", "target"))


def text(data, rows, eligible, extras):
    sha = data["candidate"]
    reg = [r for r in rows if r["role"] == "registered"]
    other = [r for r in rows if r["role"] == "exploratory"]
    must(len(reg)+len(other) == len(rows), "Unknown decision role")
    yield f"# Which rivals were over 5% faster on `{sha[:7]}`?"
    yield ("[Every qualifying pair](sprint_targets.csv) · [Other clocks and session prefixes](sprint_clocks.csv)")
    yield ("The threshold is the [registered](registration.json) paired median of rival time divided by "
           "Skarve time below 1/1.05. The CSV retains the full recorded precision, the two individual "
           "median times in milliseconds and a separate flag for more than 5% less elapsed time (ratio below 0.95). "
           "Only complete, eligible planar fractional pairs enter this list. Each cell fixes the worker, study, "
           "workload, CPU budget and Skarve path. Each qualifying rival gets its own row.")
    yield (f"**Registered.** {len(reg)} of {eligible['registered']} eligible external pairs met the speed threshold "
           f"in {len(set(map(cell_key,reg)))} cells. {sum(r['decision']=='loss' for r in reg)} were supported "
           "losses under the simultaneous rule. Only the selected stage counts. A point estimate alone is a "
           "profiling target.")
    yield (f"**Descriptive.** {len(other)} of {eligible['exploratory']} eligible external pairs met the threshold "
           f"in {len(set(map(cell_key,other)))} cells. These include replication workers, access modes and specialists "
           "with different preparation costs. Keep each worker and timing boundary separate. Compare the build "
           "columns before extrapolating to one-off work. Session clocks include preparation where applicable.")
    yield ("**Interpretation.** The end-to-end clocks do not identify a dominant cause. Each bottleneck is a hypothesis to test. "
           "The CSV includes a specific check on each row. In particular, single-feature and remote calls may "
           "be limited by reduction, storage or request scheduling. No cross-host timing ratios are used. "
           f"The second CSV adds {len(extras)} qualifying secondary observations on overlapping calls. "
           "They are separate from the main counts. The evidence and record columns identify the CSV and one-based data row in the [export](data/recheck/export). See the [release verdict](RECHECK.md) for scope and exclusions.")
    if reg:
        yield "## Selected registered comparisons"
        yield "\n".join(["| Workload | CPUs | Pairs | Target | Rival | Skarve ms | Rival ms | Ratio | Decision | Profile first |",
                         "|---|---:|---:|---|---|---:|---:|---:|---|---|"] +
                        [f"| {r['case']} | {r['cpus']} | {r['n']} | {r['target']} | {r['rival']} | {r['skarve_ms']:.4f} | {r['rival_ms']:.4f} | {r['ratio']:.5f} | {r['decision']} | {r['hypothesis']} |" for r in reg])
    if other:
        yield "## Descriptive targets by rival"
        yield ("For orientation, each line shows the lowest observed paired ratio for that project. "
               "The counts include its other settings, hosts and workload matches. These extremes are "
               "selected after measurement. They do not rank projects.")
        buckets = defaultdict(list)
        for r in other:
            buckets[r["project"]].append(r)
        lines = ["| Project | Pairs | Series | Case | CPUs | Target | Rival | Skarve ms | Rival ms | Ratio | Profile first |",
                 "|---|---:|---|---|---:|---|---|---:|---:|---:|---|"]
        for p, group in sorted(buckets.items(), key=lambda item:item[0].lower()):
            r = min(group, key=lambda x:x["ratio"])
            lines.append(f"| {p} | {len(group)} | {r['series']} | {r['case']} | {r['cpus']} | {r['target']} | {r['rival']} | {r['skarve_ms']:.4f} | {r['rival_ms']:.4f} | {r['ratio']:.5f} | {r['hypothesis']} |")
        yield "\n".join(lines)


def render(data):
    must(data.get("recheck") and not data["pending"], "Incomplete sprint evidence")
    rows, eligible, reports, cells = independent(data)
    extras = list(other_clocks(data, reports, cells))
    must(len(rows) == len({(*cell_key(r), r["rival"]) for r in rows}), "Duplicate sprint target")
    return {
        "sprint_targets.csv": csv_text(rows),
        "sprint_clocks.csv": csv_text(extras),
        "SPRINT.md": "\n\n".join(text(data, rows, eligible, extras)) + "\n",
    }
