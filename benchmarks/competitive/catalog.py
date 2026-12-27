"""Validate the public research inventory and refresh its Markdown directory."""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import re
from urllib.parse import urlparse


ROOT = Path(__file__).resolve().parent
SURVEY = ROOT / "data/research"
REPORT = ROOT / "COMPETITIVE_LANDSCAPE.md"
MARKER = "<!-- generated inventory -->"
CLASSES = {
    "A": "Analytical fractional coverage or a supporting exact primitive",
    "B": "Approximate fractional coverage",
    "C": "Center, all touched, binary labels or a stated hybrid",
    "D": "Precomputed, indexed or reusable representation",
    "E": "GPU or distributed execution",
    "F": "Proprietary or hosted processing",
}
STATUS = {"Primary", "Study", "Untested", "Related", "Distinct"}
FIELDS = ("group name version license maintenance language statistics inclusion preparation "
          "parallel acceleration formats remote install assessment").split()


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate(catalog, searches):
    require(catalog["as_of"] == searches["date_utc"], "Survey dates differ")
    pages = searches["pages"]
    require(searches["total_queries"] == len(set(p["query"] for p in pages)) == len(pages),
            "Check duplicated search pages")
    require(sum(p["n"] for p in pages) == searches["returned_rows"], "Query counts differ")
    require(sum(p["scope"] == "tools" for p in pages) == searches["tool_queries"], "Scope mismatch")
    for p in pages:
        require(0 <= p["n"] <= min(searches["per_page"], p["total"]), "Invalid page size")
        require(re.fullmatch(r"[a-f0-9]{64}", p["page_digest"]), "Missing search fingerprint")
    names = set()
    for entry in catalog["projects"]:
        name = entry["name"]
        require(name.casefold() not in names, f"Duplicate project {name}")
        names.add(name.casefold())
        require(entry["status"] in STATUS, f"Unclassified status for {name}")
        for key in FIELDS:
            value = entry[key]
            require(isinstance(value, str) and value.strip() and "\n" not in value, f"{name}, {key}")
        for url in [entry["url"], entry["source_url"], entry.get("release_url", entry["url"])]:
            link = urlparse(url)
            require(link.scheme == "https" and link.hostname and not link.username,
                    f"Use a public HTTPS link for {name}")
        classes = entry["classes"]
        require(classes and set(classes) <= CLASSES.keys() and len(set(classes)) == len(classes),
                f"Invalid class for {name}")
        if entry["development"] is not None:
            require(re.fullmatch(r"[a-f0-9]{40}", entry["development"]), f"Invalid revision for {name}")
            require(re.fullmatch(r"\d{4}-\d\d-\d\d", entry["date"])
                    and entry["date"] <= catalog["as_of"], f"Check date for {name}")
        if entry["status"] == "Primary":
            require("A" in classes, f"Check registered path for {name}")


def card(p):
    version = p["version"]
    if "release_url" in p:
        version = f"[{version}]({p['release_url']})"
    source = f"[Source]({p['source_url']})"
    if p["development"]:
        source += f" · [development {p['development'][:9]}]({p['url']}/tree/{p['development']})"
        source += f" · {p['date']} · {p['maintenance']}"
    else:
        source += f" · {p['maintenance']}"
    return "\n".join([
        f"### [{p['name']}]({p['url']}) · {' '.join(p['classes'])} · {p['status']}",
        "",
        source,
        "",
        f"**Release** {version} · **License** {p['license']} · **Implementation** {p['language']}",
        "",
        f"* **Statistics** {p['statistics']}",
        f"* **Pixels and fractions** {p['inclusion']}",
        f"* **Preparation** {p['preparation']}",
        f"* **Parallelism** {p['parallel']}",
        f"* **GPU or distributed** {p['acceleration']}",
        f"* **Inputs** {p['formats']} · **Remote** {p['remote']}",
        f"* **Install** {p['install']}",
        f"* **Comparison** {p['assessment']}",
    ])


def replace_part(text, start, end, value):
    a, _, b = text.partition(f"<!-- {start} -->")
    sep = f"<!-- end {end} -->"
    _, marker, c = b.partition(sep)
    require(marker and sep not in c, f"Check marker {start}")
    return f"{a}<!-- {start} -->\n{value}\n{sep}{c}"


def render():
    import refresh_sources
    catalog, searches = read(SURVEY/"catalog.json"), read(SURVEY/"searches.json")
    validate(catalog, searches)
    entries = catalog["projects"]
    refresh_sources.verify(entries,read(SURVEY/"upstream.json"))
    counts = Counter(c for p in entries for c in p["classes"])
    status = Counter(p["status"] for p in entries)
    n = searches
    footprint = (
        f"**{len(entries)} records** cover {status['Primary']} primary projects, "
        f"{status['Study']} supplemental studies or components and "
        f"{len(entries)-status['Primary']-status['Study']} related, distinct or untested options. "
        f"The log contains {n['total_queries']} distinct GitHub repository searches. "
        f"{n['tool_queries']} tool searches returned {n['tool_pages_distinct_names']:,} distinct names "
        f"on their first pages, including unrelated results. Discovery also included "
        f"{len(n['github_issue_searches'])} issue or review searches and {len(n['registry_leads'])} "
        f"PyPI project records. {n['inspected_repo_snapshots']} distinct repository snapshots "
        "include sources of data, dependencies and documentation."
    )
    header, marker, _ = REPORT.read_text(encoding="utf-8").partition(MARKER)
    require(marker, "Missing inventory marker")
    header = replace_part(header, "survey footprint", "footprint", footprint)
    table = ["| Class | Meaning | Records |", "|---|---|---:|"]
    table.extend(f"| {c} | {meaning} | {counts[c]} |" for c, meaning in CLASSES.items())
    header = replace_part(header, "classes", "classes", "\n".join(table))
    groups = list(dict.fromkeys(p["group"] for p in entries))
    sections = [header + MARKER]
    sections.append("\n".join(f"* [{g}](#{g.lower().replace(' ', '-').replace(',', '')})" for g in groups))
    for group in groups:
        sections.append("## " + group)
        sections.extend(card(p) for p in entries if p["group"] == group)
    return "\n\n".join(sections) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    content = render()
    if args.check:
        require(content == REPORT.read_text(encoding="utf-8"), "Regenerate with catalog.py")
    else:
        REPORT.write_text(content, encoding="utf-8")
