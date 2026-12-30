"""Descriptive check of first-pass failures. No changes to the registered decision."""
from collections import defaultdict
import csv
from fractions import Fraction
import io
import json
from pathlib import Path
from statistics import median
import sys


HERE = Path(__file__).resolve().parent
LIMIT = Fraction(20, 21)


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def rows(root, stem):
    with (root / f"{stem}.csv").open(newline="", encoding="utf-8") as file:
        return list(csv.DictReader(file))


def read(root, name):
    return json.loads((root / (name + ".json")).read_text(encoding="utf-8"))


def key(r):
    return r["case"], r["shape"], int(r["cpus"]), r["reference"]


def percent(n):
    return f"{float(n):+.2f}%".replace("-", "−")


def process_pairs(source, sha, stage, info, worker):
    """Keep 61 rounds within one process pair distinct from 21 pairs of processes."""
    fresh = worker == "fresh"
    receipt = read(source, "receipt")
    raw = read(source, "probes")
    case, shape, cpus, reference = key(info)
    run = int(info["run"])
    require(int(receipt["run"]) == run and receipt["candidate"] == raw["sha"] == sha
            and receipt["study"] == stage and info["panel"] == raw["panel"], "Wrong study")
    require(info["method"] == "default" and reference != "auto", "Unexpected release rule")
    methods = ["default", reference]
    file = raw["sources"][case]["source"]
    builds = {r["key"]: r for r in raw["builds"] if r["source"] == file and r["cpus"] == cpus
              and r["rep"] == 3 and r["key"] in methods}
    a, b = [builds[k] for k in methods]
    require(a["sha256"] != b["sha256"] and
            all(a[t] == b[t] for t in ("actual", "fields", "bytes")), "Different layout")
    require(a["actual"]["payload_layout"] == "band", "Unexpected storage order")
    label = case + "-" + shape
    idx = None
    if fresh:
        idx, = [i for i, t in enumerate(raw["entries"]) if key(t) == key(info)]
    trials = defaultdict(dict)
    for r in raw["trials"]:
        if r["cpus"] != cpus or r["workload"] != label or r["engine"] not in methods:
            continue
        if fresh and r["idx"] != idx:
            continue
        pair = r.get("launch", 0), r["rep"]
        version = raw["base"] if r["engine"] == "rc-skv" else sha
        require(r["engine"] not in trials[pair] and r["mapped"] == version and r["ok"] and
                r["check"]["valid"] and r["ms"] > 0 and r["cpu_ms"] > 0, "Invalid trial")
        trials[pair][r["engine"]] = r
    count, rounds = (21, 9) if fresh else (1, 61)
    require(set(trials) == {(i, j) for i in range(count) for j in range(rounds + 1)}
            and all(set(t) == set(methods) for t in trials.values()), "Missing or extra trial")
    require(len({t[m]["check"]["answer_sha256"] for t in trials.values() for m in methods}) == 1,
            "Answers differ")
    points = []
    observed = []
    for i in range(count):
        for j in ([1] if fresh else range(1, rounds + 1)):
            pairs = [trials[i, n] for n in (range(1, rounds + 1) if fresh else [j])]
            order = trials[i, 0 if fresh else j]
            first = min(methods, key=lambda m: order[m]["order"])
            ratios = [Fraction(str(t[reference]["ms"])) / Fraction(str(t["default"]["ms"])) for t in pairs]
            mid = median(ratios)
            observed.append(mid)
            row = dict(candidate=sha, panel=info["panel"], case=case, shape=shape, cpus=cpus, reference=reference,
                       worker=worker, run=run, sample=len(points) + 1, pairs=len(pairs), first=first,
                       ratio=float(mid), change_pct=float((1 / mid - 1) * 100), over_5=mid < LIMIT)
            for name, m in zip(("current", "reference"), methods, strict=True):
                for field in ("ms", "cpu_ms", "logical_read", "physical_read"):
                    row[name + "_" + field] = median(t[m][field] for t in pairs)
            points.append(row)
    require(len(points) == (21 if fresh else 61), "Wrong sample size")
    require(float(median(observed)) == float(info["ratio"]), "Cannot reproduce paired median")
    require(all(median(p[k] for p in points) == float(info[k]) for k in ("current_ms", "reference_ms")),
            "Cannot reproduce time medians")
    if fresh:
        require(sum(p["over_5"] for p in points) == int(info["launches_over_5"]), "Wrong launch count")
    return points


def study(root):
    summary = read(root, "summary")
    sha = summary["candidate"]
    first = {key(t) for t in rows(root, "ledger") if t["first_blocks"] == "True"}
    require(len(first) == summary["stability"]["original"], "Different number of first-pass holds")
    if not first:
        return [], []
    series = defaultdict(dict)
    for t in rows(root, "stability"):
        if t["original_gate"] == "True":
            series[key(t)][t["worker"]] = t
    for t in rows(root, "signals"):
        if key(t) in first:
            series[key(t)]["fresh"] = t
    require(first == set(series), "Incorrect diagnostic selection")
    output, lines = [], []
    for k in sorted(first):
        case, shape, cpus, ref = k
        entries = series[k]
        panel = entries["first"]["panel"]
        require(set(entries) == {"first", "a", "b", "fresh"}, "Missing repeated checks")
        lines.extend([f"## {sha[:7]} · {case} · {shape} · {cpus} CPU · {ref}", "",
                      "The opponent is " + ("the previous version." if ref == "rc-skv" else
                      "an explicit recipe on the same binary."), "",
                      "| Study | Query ms | Reference ms | Paired change | Over +5% | CPU ms | Logical bytes | Result |",
                      "|---|---:|---:|---:|---:|---:|---:|---|"])
        for worker, title in (("first", "First"), ("a", "Repeat A"), ("b", "Repeat B"), ("fresh", "Fresh starts")):
            t = entries[worker]
            folder = root / "stability" / worker if worker in ("a", "b") else root / "public"
            stage = ("fresh-" if worker == "fresh" else "layout-") + panel
            points = process_pairs(folder / stage, sha, stage, t, worker)
            output.extend(points)
            cpu = " / ".join(f'{median(r[side+"_cpu_ms"] for r in points):.4f}' for side in ("current","reference"))
            logical = " / ".join(f'{median(r[side+"_logical_read"] for r in points):,}' for side in ("current","reference"))
            url = "https://github.com/FlorentCf/skarve/actions/runs/" + t["run"]
            lines.append(f'| [{title}]({url}) | {float(t["current_ms"]):.6f} | {float(t["reference_ms"]):.6f} | '
                         f'{percent(t["change_pct"])} | {sum(r["over_5"] for r in points)} / {len(points)} | '
                         f'{cpu} | {logical} | {t["result"]} |')
        lines.append("")
    return output, lines


def generate():
    lines = ["# What happened after restarting the readers?", "",
             "[Release decision](README.md) · [Raw paired changes](reader-pairs.csv) · "
             "[Registered rule](STABILITY.md) · [Full diagnostic intervals](STABILITY_RESULTS.md)", "",
             "These are all first-pass holds on the current and preceding builds. Each of the first three "
             "workers kept a single pair of readers alive for 61 measured queries. A fourth worker started "
             "21 independent process pairs. Each of those contributes the median of nine paired ratios. "
             "The counts use these two different units. They do not form one larger statistical sample.", "",
             "The file layout, logical digest, byte length and answer hashes match within each comparison. "
             "The files have distinct build identities. Times are medians. CPU time and logical reads list "
             "the default first. The paired change uses within-round ratios. In the CSV, `first` identifies "
             "the first timed query in a round or the first warm-up for a new process pair.", "",
             "This is a descriptive replay of the archived observations. The first-pass result still counts. "
             "The repeats help distinguish a repeatable gap from a result confined to one pair of readers. "
             "They do not isolate the effect of worker hardware, process state or file identity.", ""]
    records = []
    for root in (HERE, HERE.parent):
        samples, body = study(root)
        records.extend(samples)
        lines.extend(body)
    csv_text = io.StringIO()
    writer = csv.DictWriter(csv_text, fieldnames=list(records[0]), lineterminator="\n")
    writer.writeheader()
    writer.writerows(records)
    return {"reader-pairs.csv": csv_text.getvalue(), "READERS.md": "\n".join(lines).rstrip() + "\n"}


if __name__ == "__main__":
    require(sys.argv[1:] in ([], ["--emit"]), "Run reader_pairs.py [--emit]")
    for name, text in generate().items():
        path = HERE / name
        if sys.argv[1:]:
            require(not path.exists(), "Use a clean destination")
            path.write_bytes(text.encode())
        else:
            require(path.read_bytes() == text.encode(), "Replay differs for " + name)
        print(name, "verified", len(text.encode()), "bytes")
