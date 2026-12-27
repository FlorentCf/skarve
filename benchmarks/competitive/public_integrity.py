"""Keep paired output fingerprints and package identities after artifact expiration.

Read only the fixed receipt paths. Never execute archive code, import its modules,
or emit package URLs, paths, input values, identifiers or stderr.
"""
from __future__ import annotations

import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path
import re

from agreement import ROOT
from evidence import must, rows

PREFIX = "Paired evidence"
HEAD = "Case CPUs Method | Successful answer SHA-256 (warm-up then 13 rounds, single value repeats)"
HASH = re.compile("[0-9a-f]{64}")
OBJECT = re.compile("[0-9a-f]{40}")
LIMIT = 3900
ATTEMPTS = 14


def signature(entries):
    data = ("\n".join(sorted(entries)) + "\n").encode()
    return dict(count=len(entries), sha256=hashlib.sha256(data).hexdigest())


def canonical(name):
    return re.sub(r"[-_.]+", "-", name).lower()


def pins(text):
    result = {}
    for line in text.splitlines():
        # Direct references or unrelated packages in a system Python are
        # deliberately outside this comparison of the pinned distributions.
        match = re.fullmatch(r"([a-zA-Z0-9._-]+)==([a-zA-Z0-9.!+_-]+)", line.strip())
        if match:
            name, version = match.groups()
            key = canonical(name)
            must(key not in result, "Duplicate pip entry")
            result[key] = version
    return result


def python_packages(text):
    expected = pins((ROOT / "requirements.lock").read_text())
    actual = pins(text)
    versions = {k:actual[k] for k in expected if k in actual}
    return signature([f"{k}=={v}" for k, v in versions.items()])


def packages(text):
    # Compare exact conda package filenames including version, build and suffix.
    # Micromamba can include a different hash format or comments in an export.
    entries = []
    for line in text.splitlines():
        item = line.strip().split("#", 1)[0].rsplit("/", 1)[-1]
        if item.endswith((".conda", ".tar.bz2")):
            must(re.fullmatch(r"[a-zA-Z0-9_.+-]+", item), "Invalid package name")
            entries.append(item)
    must(entries and len(set(entries)) == len(entries), "Missing or duplicate conda packages")
    return signature(entries)


def expected(with_r):
    checks = dict(pip=python_packages((ROOT / "requirements.lock").read_text()),
                  gdal=packages((ROOT / "env/gdal-linux-64.lock").read_text()))
    if with_r:
        checks["r"] = packages((ROOT / "env/r-linux-64.lock").read_text())
    return checks


def environment(folder, meta, engine):
    driver = (folder / "driver.txt").read_text().strip()
    library = (folder / "library.sha256").read_text().split()[0]
    version, = re.findall(r"^release: (\d+\.\d+\.\d+)$", (folder / "compiler.txt").read_text(), re.M)
    must(OBJECT.fullmatch(driver) and OBJECT.fullmatch(engine) and HASH.fullmatch(library)
         and meta["commit"] == engine == (folder / "engine.txt").read_text().strip()
         and meta["library_sha256"] == library, "Unexpected driver, engine or library")
    py = meta.get("python")
    must(py is None or re.fullmatch(r"\d+\.\d+\.\d+", py), "Unexpected Python version")
    deps = dict(pip=python_packages((folder / "requirements.txt").read_text()),
                gdal=packages((folder / "gdal.txt").read_text()))
    if (folder / "r.txt").exists():
        deps["r"] = packages((folder / "r.txt").read_text())
    return dict(engine=engine, driver=driver, library=library, rustc=version, python=py, packages=deps)


def pages(records, info, source, digest):
    must(type(source) is int and source > 0 and HASH.fullmatch(digest), "Invalid evidence identity")
    header = f"Run {source} | Trials SHA-256 {digest}\n"
    tables = [header + json.dumps(info, separators=(",", ":"), sort_keys=True)]
    groups = defaultdict(dict)
    for row in records:
        key = row["workload"], row["cpus"], row["engine"]
        i = row["rep"]
        must(i in range(ATTEMPTS) and i not in groups[key], "Duplicate or unexpected result")
        fingerprint = "-"
        if row["status"] == "ok":
            fingerprint = row["check"]["answer_sha256"]
            must(row["check"]["valid"] and HASH.fullmatch(fingerprint), "Missing output digest")
        groups[key][i] = fingerprint
    current = header + HEAD
    for (name, budget, engine), group in sorted(groups.items()):
        must(budget in (1, 4) and all(re.fullmatch("[a-zA-Z0-9._-]{1,60}", k) for k in (name, engine))
             and len(group) == ATTEMPTS, "Unexpected group or missing trials")
        codes = [group[i] for i in range(ATTEMPTS)]
        content = codes[0] if len(set(codes)) == 1 else ",".join(codes)
        line = f"\n{name} {budget} {engine} | {content}"
        if len((current + line).encode()) > LIMIT:
            tables.append(current)
            current = header + HEAD
        current += line
    tables.append(current)
    must(groups and len(tables) <= 10 and all(len(p.encode()) <= LIMIT for p in tables),
         "Too many answer pages for one step")
    return [dict(title=f"{PREFIX} {i}/{len(tables)}", message=page)
            for i, page in enumerate(tables, 1)]


def library(job):
    for note in job["notices"]:
        if note["title"] == "Replication host and build costs":
            value, = re.findall(r"^Library SHA-256 ([0-9a-f]{64})$", note["message"], re.M)
            return value
        if note["title"] == "Matched SKV layout trials":
            return json.loads(note["message"])["library_sha256"]
    raise ValueError("Missing compiled library identity")


def read(notes, source, digest, calls):
    raw = {n["title"]: n["message"] for n in notes}
    size = len(raw)
    must(2 <= size == len(notes) <= 10, "Missing or duplicated result pages")
    seen = set()
    for i in range(1, size + 1):
        block = raw.get(f"{PREFIX} {i}/{size}", "").splitlines()
        must(len(block) >= 2 and block[0] == f"Run {source['id']} | Trials SHA-256 {digest}",
             "Different archive or missing result page")
        if i == 1:
            info = json.loads(block[1])
            must(len(block) == 2 and info["driver"] == source["head_sha"] and OBJECT.fullmatch(info["engine"])
                 and HASH.fullmatch(info["library"]) and re.fullmatch(r"\d+\.\d+\.\d+", info["rustc"])
                 and info["packages"] == expected("r" in info["packages"]), "Public build or package mismatch")
            continue
        must(block[1] == HEAD and len(block) > 2, "Invalid fingerprint table")
        for line in block[2:]:
            label, hashes = line.split(" | ")
            case, cpu, engine = label.split()
            fingerprints = hashes.split(",")
            if len(fingerprints) == 1:
                fingerprints *= ATTEMPTS
            must(len(fingerprints) == ATTEMPTS, "Missing digest")
            for rep, code in enumerate(fingerprints):
                key = case, int(cpu), engine, rep
                must(key in calls and key not in seen, "Extra or duplicate result digest")
                value = None if code == "-" else code
                must((code == "-" or HASH.fullmatch(code)) and (calls[key]["status"] == "ok") == bool(value),
                     "Missing or unexpected successful output digest")
                calls[key]["answer_sha256"] = value
                seen.add(key)
    must(seen == set(calls), "Missing result digest")
    return info


if __name__ == "__main__":
    from runner_review import notice

    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("folder", type=Path)
    p.add_argument("--source", type=int, required=True)
    p.add_argument("--expected-engine", required=True)
    args = p.parse_args()
    base = args.folder / "paired"
    env = environment(args.folder, json.loads((base / "host.json").read_bytes()), args.expected_engine)
    trials = base / "trials.jsonl"
    digest = hashlib.sha256(trials.read_bytes()).hexdigest()
    for table in pages(rows(trials), env, args.source, digest):
        notice(table["title"], table["message"])
