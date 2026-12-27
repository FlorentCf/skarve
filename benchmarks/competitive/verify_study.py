"""Verify the offline research package without writing to tracked results."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit

import audit_decisions
import catalog
import verify_quotes
from agreement import ROOT
from evidence import must
from export_study import html, write_exports
from reporting import render
from reproduce import CANDIDATE
from study import check_drivers, gather

MANIFEST = Path("data/manifest.json")


def tracked():
    names = subprocess.check_output(["git", "ls-files", "-z", "--", "."], cwd=ROOT)
    files = {Path(p.decode()) for p in names.rstrip(b"\0").split(b"\0") if p}
    must(files and not any(p.is_absolute() or ".." in p.parts for p in files), "Invalid inventory")
    return files - {MANIFEST}


def fingerprint(root, files):
    result = {}
    for rel in sorted(files):
        path = root / rel
        must(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root.resolve()),
             f"Missing or redirected file {rel}")
        raw = path.read_bytes()
        result[rel.as_posix()] = dict(bytes=len(raw), sha256=hashlib.sha256(raw).hexdigest())
    return result


def compare(expected, actual):
    changed = [key for key in sorted(expected.keys() | actual.keys())
               if key not in actual or key not in expected or actual[key] != expected[key]]
    must(not changed, f"Inventory mismatch in {len(changed)} files: {', '.join(changed[:10])}")


def prose(path):
    return re.sub(r"^```.*?^```", "", path.read_text(encoding="utf-8"), flags=re.M | re.S)


def headings(path):
    """GitHub anchors for the simple ATX headings used in this report."""
    seen = set()
    for title in re.findall(r"^#{1,6}[ \t]+(.+)$", prose(path), flags=re.M):
        base = re.sub(r"[^\w -]", "", title.strip().lower()).replace(" ", "-")
        name, suffix = base, 0
        while name in seen:
            suffix += 1
            name = f"{base}-{suffix}"
        seen.add(name)
    return seen


def check_links(root, files):
    """Check report links including section names and source line ranges."""
    total = 0
    root = root.resolve()
    anchors = {}
    known = {(root / rel).resolve() for rel in files | {MANIFEST}}
    known.update(parent for rel in list(known) for parent in rel.parents)
    for rel in sorted(files):
        if rel.suffix != ".md":
            continue
        path = root / rel
        for link in re.findall(r"\]\(([^ )\n]+)\)", prose(path)):
            parsed = urlsplit(link)
            if parsed.scheme or parsed.netloc:
                continue
            target = (path.parent / unquote(parsed.path)).resolve() if parsed.path else path
            if target.is_relative_to(root):
                ok = target in known
            else:
                ok = target.is_relative_to(root.parent.parent) and target.exists()
            must(ok, f"Untracked or broken link in {rel}: {link}")
            fragment = unquote(parsed.fragment)
            if fragment and target.suffix == ".md" and target.is_relative_to(root):
                if target not in anchors:
                    anchors[target] = headings(target)
                must(fragment in anchors[target], f"Missing heading in {rel}: {link}")
            elif match := re.fullmatch(r"L(\d+)(?:-L(\d+))?", fragment):
                start = int(match[1])
                stop = int(match[2]) if match[2] else start
                must(target.is_file() and 1 <= start <= stop <= len(target.read_bytes().splitlines()),
                     f"Invalid line range in {rel}: {link}")
            total += 1
    return total


def replacement_stage(files):
    """Only a standalone CI handoff may be sealed before all replacement results exist."""
    freeze=Path("data/recheck/freeze.json")
    docs={Path(a) for a in ("RECHECK.md","recheck.html","RECHECK_LOSSES.md","RECHECK_METHODS.md")}
    published={p for p in files if p.is_relative_to("data/recheck") or p in docs or
               p.as_posix().startswith("tables/RECHECK_")}
    if not published:
        return None
    must(freeze in published,"Replacement evidence without a handoff")
    if published=={freeze}:
        return "handoff"
    required=docs|{Path("data/recheck/intervals.csv"),Path("data/recheck/export/decisions.csv")}
    must(required<=published,"Incomplete replacement publication")
    return "evaluation"


def check_exports(data, root, files):
    expected = render(data)
    expected.update({"dashboard.html": html(data), "COMPETITIVE_LANDSCAPE.md": catalog.render()})
    extra=0
    stage=replacement_stage(files)
    state={}
    if stage=="handoff":
        from freeze import frozen
        state=dict(stage=stage,candidate=frozen(compare_git=True))
    elif stage=="evaluation":
        import recheck
        updated=recheck.gather(compare_git=True)
        state=dict(stage=stage,candidate=updated["candidate"],series=len(updated["series"]),
                   configurations=sum(len(s["cells"]) for s in updated["series"]),
                   registered=len(updated["decisions"]))
        expected.update(recheck.render(updated))
        directory=Path("data/recheck/export")
        extra=verify_exports(updated,root,files,directory)
        audit_decisions.verify(audit_decisions.recalculate(updated["candidate"]),root/directory/"decisions.csv")
    for name, body in expected.items():
        must(Path(name) in files and (root / name).read_bytes() == body.encode(), f"Stale {name}")
    table_set = {p.as_posix() for p in files if p.parts[0] == "tables"}
    must(table_set == {p for p in expected if p.startswith("tables/")}, "Unexpected table")
    exports = Path("data/export")
    count=verify_exports(data,root,files,exports)
    audit_decisions.verify(audit_decisions.recalculate(), root / exports / "decisions.csv")
    audit_decisions.verify(audit_decisions.recalculate(audit_decisions.EARLY), root / exports / "preliminary.csv")
    return len(expected) + count + extra,state


def verify_exports(data,root,files,exports):
    with TemporaryDirectory() as scratch:
        work = Path(scratch)
        write_exports(data, work)
        names = {path.name for path in work.iterdir()}
        must(names == {p.name for p in files if p.parent == exports}, "Missing or unexpected export")
        for name in sorted(names):
            old = (root / exports / name).read_bytes()
            new = (work / name).read_bytes()
            if name.endswith(".gz"):
                old, new = gzip.decompress(old), gzip.decompress(new)
            must(old == new, f"Stale export {name}")
    return len(names)


def verify(record=False):
    path = ROOT / MANIFEST
    files = tracked()
    identity = fingerprint(ROOT, files)
    if not record:
        previous = json.loads(path.read_bytes())
        must(previous["candidate"] == CANDIDATE and previous["schema"] == 1, "Wrong release or schema")
        compare(previous["files"], identity)
    check_drivers()
    data = gather()
    n,replacement = check_exports(data, ROOT, files)
    citations=verify_quotes.verify()
    if replacement.get("stage")=="evaluation":
        citations+=verify_quotes.verify(replacement=True)
    links = check_links(ROOT, files)
    summary = dict(series=len(data["series"]), configurations=sum(len(s["cells"]) for s in data["series"]),
                   registered=len(data["decisions"]), regenerated=n, relative_links=links,
                   printed_intervals=citations)
    if replacement:
        summary["replacement"]=replacement
    if record:
        manifest = dict(schema=1, candidate=CANDIDATE, counts=summary, files=identity)
        with path.open("x", encoding="utf-8") as handle:
            json.dump(manifest, handle, indent=2)
            handle.write("\n")
    else:
        must(previous["counts"] == summary, "Counts disagree with manifest")
    return dict(candidate=CANDIDATE, files=len(identity), **summary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true", help="Author only. Create the initial manifest once.")
    print(json.dumps(verify(parser.parse_args().record), indent=2))
